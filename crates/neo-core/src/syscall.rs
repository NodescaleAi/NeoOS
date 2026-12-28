//! Safe, project-owned syscall compatibility model.
//! These are NeoOS ABI numbers, not XNU/Mach or Linux syscall numbers.
//! Calls are dispatched inside the hosted runtime and never enter the Android kernel.

use std::collections::BTreeMap;

pub const NEO_SYSCALL_ABI_VERSION: u32 = 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum NeoSyscall { Read = 0x4E00, Write = 0x4E01, Close = 0x4E02, GetPid = 0x4E03 }

impl TryFrom<u32> for NeoSyscall {
    type Error = Errno;
    fn try_from(value: u32) -> Result<Self, Self::Error> {
        match value {
            0x4E00 => Ok(Self::Read), 0x4E01 => Ok(Self::Write),
            0x4E02 => Ok(Self::Close), 0x4E03 => Ok(Self::GetPid),
            _ => Err(Errno::NoSys),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Errno { BadFileDescriptor, InvalidArgument, NoSys, PermissionDenied }

impl Errno {
    pub const fn code(self) -> u64 {
        match self { Self::PermissionDenied => 1, Self::BadFileDescriptor => 9,
            Self::InvalidArgument => 22, Self::NoSys => 38 }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SyscallRequest { pub number: u32, pub args: [u64; 6], pub input: Vec<u8> }

impl SyscallRequest {
    pub fn new(number: NeoSyscall, args: [u64; 6]) -> Self {
        Self { number: number as u32, args, input: Vec::new() }
    }
    pub fn with_input(mut self, input: Vec<u8>) -> Self { self.input = input; self }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SyscallReply { pub value: u64, pub output: Vec<u8> }

#[derive(Debug, Clone)]
struct VirtualFile { bytes: Vec<u8>, cursor: usize, readable: bool, writable: bool }

impl VirtualFile {
    fn new(readable: bool, writable: bool) -> Self {
        Self { bytes: Vec::new(), cursor: 0, readable, writable }
    }
}

/// Per-process virtual syscall context. It never exposes raw host pointers.
#[derive(Debug)]
pub struct SyscallContext { pid: u32, next_fd: i32, files: BTreeMap<i32, VirtualFile> }

impl SyscallContext {
    pub fn new(pid: u32) -> Self {
        let mut files = BTreeMap::new();
        files.insert(0, VirtualFile::new(true, false));
        files.insert(1, VirtualFile::new(false, true));
        files.insert(2, VirtualFile::new(false, true));
        Self { pid, next_fd: 3, files }
    }

    pub fn add_memory_file(&mut self, initial: Vec<u8>, readable: bool, writable: bool) -> i32 {
        let fd = self.next_fd;
        self.next_fd = self.next_fd.saturating_add(1);
        self.files.insert(fd, VirtualFile { bytes: initial, cursor: 0, readable, writable });
        fd
    }

    pub fn descriptor_bytes(&self, fd: i32) -> Option<&[u8]> {
        self.files.get(&fd).map(|file| file.bytes.as_slice())
    }
}

impl Default for SyscallContext { fn default() -> Self { Self::new(1) } }

#[derive(Debug, Default)]
pub struct SyscallDispatcher;

impl SyscallDispatcher {
    pub fn dispatch(&self, context: &mut SyscallContext, request: SyscallRequest)
        -> Result<SyscallReply, Errno>
    {
        match NeoSyscall::try_from(request.number)? {
            NeoSyscall::GetPid => Ok(SyscallReply { value: u64::from(context.pid), output: Vec::new() }),
            NeoSyscall::Close => {
                let fd = to_fd(request.args[0])?;
                if fd <= 2 || context.files.remove(&fd).is_none() {
                    return Err(Errno::BadFileDescriptor);
                }
                Ok(SyscallReply { value: 0, output: Vec::new() })
            }
            NeoSyscall::Read => {
                let fd = to_fd(request.args[0])?;
                let count = usize::try_from(request.args[2]).unwrap_or(usize::MAX);
                let file = context.files.get_mut(&fd).ok_or(Errno::BadFileDescriptor)?;
                if !file.readable { return Err(Errno::PermissionDenied); }
                let end = file.cursor.saturating_add(count).min(file.bytes.len());
                let output = file.bytes[file.cursor..end].to_vec();
                file.cursor = end;
                Ok(SyscallReply { value: output.len() as u64, output })
            }
            NeoSyscall::Write => {
                let fd = to_fd(request.args[0])?;
                let file = context.files.get_mut(&fd).ok_or(Errno::BadFileDescriptor)?;
                if !file.writable { return Err(Errno::PermissionDenied); }
                file.bytes.extend_from_slice(&request.input);
                Ok(SyscallReply { value: request.input.len() as u64, output: Vec::new() })
            }
        }
    }
}

fn to_fd(value: u64) -> Result<i32, Errno> { i32::try_from(value).map_err(|_| Errno::InvalidArgument) }

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn getpid_returns_context_pid() {
        let mut c = SyscallContext::new(4242);
        let r = SyscallDispatcher.dispatch(&mut c, SyscallRequest::new(NeoSyscall::GetPid, [0; 6])).unwrap();
        assert_eq!(r.value, 4242);
    }
    #[test] fn write_appends_to_virtual_descriptor() {
        let mut c = SyscallContext::new(7);
        let fd = c.add_memory_file(Vec::new(), true, true);
        let q = SyscallRequest::new(NeoSyscall::Write, [fd as u64, 0, 5, 0, 0, 0]).with_input(b"hello".to_vec());
        let r = SyscallDispatcher.dispatch(&mut c, q).unwrap();
        assert_eq!(r.value, 5);
        assert_eq!(c.descriptor_bytes(fd), Some(&b"hello"[..]));
    }
    #[test] fn read_advances_virtual_file_cursor() {
        let mut c = SyscallContext::new(7);
        let fd = c.add_memory_file(b"neoos".to_vec(), true, false);
        let a = SyscallDispatcher.dispatch(&mut c, SyscallRequest::new(NeoSyscall::Read, [fd as u64, 0, 3, 0, 0, 0])).unwrap();
        assert_eq!(a.output, b"neo");
        let b = SyscallDispatcher.dispatch(&mut c, SyscallRequest::new(NeoSyscall::Read, [fd as u64, 0, 8, 0, 0, 0])).unwrap();
        assert_eq!(b.output, b"os");
    }
    #[test] fn close_removes_virtual_descriptor() {
        let mut c = SyscallContext::new(7);
        let fd = c.add_memory_file(Vec::new(), true, true);
        assert!(SyscallDispatcher.dispatch(&mut c, SyscallRequest::new(NeoSyscall::Close, [fd as u64, 0, 0, 0, 0, 0])).is_ok());
        let r = SyscallDispatcher.dispatch(&mut c, SyscallRequest::new(NeoSyscall::Read, [fd as u64, 0, 1, 0, 0, 0]));
        assert_eq!(r, Err(Errno::BadFileDescriptor));
    }
    #[test] fn unknown_syscall_returns_nosys() {
        let mut c = SyscallContext::new(1);
        let r = SyscallDispatcher.dispatch(&mut c, SyscallRequest { number: 0xFFFF, args: [0; 6], input: Vec::new() });
        assert_eq!(r, Err(Errno::NoSys));
    }
}
