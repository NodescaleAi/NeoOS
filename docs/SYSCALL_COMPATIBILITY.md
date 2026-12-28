# NeoOS syscall compatibility layer

## Scope

NeoOS implements a small, project-owned syscall ABI inside its hosted runtime.
It does not invoke XNU/Mach traps, replace the Android kernel, or make Apple
system calls executable. The initial layer is safe Rust and uses virtual
resources rather than raw pointers or host file descriptors.

## ABI v1

The syscall identifiers are NeoOS-specific and are not Linux or XNU syscall numbers.

| Call | ID | Behaviour |
|---|---:|---|
| read | 0x4E00 | Reads from a runtime-owned virtual descriptor |
| write | 0x4E01 | Appends request bytes to a virtual descriptor |
| close | 0x4E02 | Closes a non-standard virtual descriptor |
| getpid | 0x4E03 | Returns the NeoOS process identifier |

Errors are returned as typed Errno values. NoSys is returned for unknown
identifiers. File descriptor 0 is read-only, while 1 and 2 are write-only
standard streams. Additional in-memory descriptors can be registered by the
runtime. Buffers are passed as owned byte vectors; no user pointer is
dereferenced.

## Next compatibility milestones

1. Add process and thread lifecycle objects with explicit ownership.
2. Add a bounded virtual address-space model; do not map arbitrary host memory.
3. Add message-based IPC and synchronization primitives.
4. Add a VFS interface with Android app-sandbox-backed storage adapters.
5. Define a documented POSIX-like compatibility profile separately from any
   future Mach message/trap research.

## Redmi 9 Power profile

The 6 GB physical RAM + 2 GB virtual-memory extension and 128 GB storage are
device test parameters, not guaranteed runtime capacity. Android may reclaim
memory and virtual RAM is not equivalent to physical RAM. Keep the dispatcher
allocation-light and measure actual peak resident memory on-device.
