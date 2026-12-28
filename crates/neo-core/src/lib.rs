//! NeoOS core foundation.
//! NeoOS is an Android-hosted compatibility runtime, not Apple's XNU kernel.

pub mod config;
pub mod ffi;
pub mod message;
pub mod runtime;
pub mod syscall;

pub use config::NeoConfig;
pub use runtime::{NeoRuntime, RuntimeError, RuntimeState};
pub use syscall::{Errno as SyscallErrno, NeoSyscall, SyscallContext,
    SyscallDispatcher, SyscallReply, SyscallRequest, NEO_SYSCALL_ABI_VERSION};

pub use message::{MessageError, MessageKind, RuntimeMessage, RuntimeMessageQueue, MAX_MESSAGE_PAYLOAD_BYTES, MAX_QUEUE_CAPACITY};
