# Versioned runtime control ABI

NeoOS core exports a small C ABI for process-wide runtime lifecycle control.

## Version 1

Header: `engine/c/include/neo_runtime_abi.h`

All functions use scalar integer values only. No pointers, buffers, Java objects,
Android file descriptors, or borrowed memory cross this boundary.

| Function | Result |
|---|---|
| `neo_runtime_initialize()` | Initialize the process-wide runtime |
| `neo_runtime_start()` | Start a ready runtime |
| `neo_runtime_stop()` | Stop a running or ready runtime |
| `neo_runtime_state()` | Read the stable numeric lifecycle state |

The ABI is backed by a process-wide `OnceLock<Mutex<NeoRuntime>>`. Calls are
serialized. A poisoned lock returns the documented internal-error result.

## Stable values

Status values: 0 success, 1 already initialized, 2 not ready,
3 cannot restart, 4 internal error.

State values: 0 Created, 1 Initializing, 2 Ready, 3 Running,
4 Stopped, 5 Failed. State query returns -1 on internal error.

## Safety and integration status

The Rust exports contain no unsafe code and accept no pointer arguments.
The C header defines the caller contract. This milestone exports the ABI from
the Rust `cdylib`; it does **not yet link that library into the Android JNI
shared library**, and the Java host does not call these functions yet.
That integration requires building the Rust artifact for each Android ABI,
linking it explicitly, and adding device-level lifecycle tests.
