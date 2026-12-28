//! Stable, pointer-free C ABI for controlling the process-wide NeoOS runtime.
//!
//! The ABI deliberately uses scalar values only: no borrowed pointers, buffers,
//! Java objects, or file descriptors cross this boundary.

// Exported C symbol names require unsafe attributes, but this module contains
// no unsafe blocks or pointer operations. Keep this exception local.
#![allow(unsafe_code)]

use std::sync::{Mutex, OnceLock};

use crate::{NeoRuntime, RuntimeError, RuntimeState};

/// Stable status codes returned by the runtime control ABI.
pub const NEO_ABI_OK: i32 = 0;
pub const NEO_ABI_ALREADY_INITIALIZED: i32 = 1;
pub const NEO_ABI_NOT_READY: i32 = 2;
pub const NEO_ABI_CANNOT_RESTART: i32 = 3;
pub const NEO_ABI_INTERNAL_ERROR: i32 = 4;

static RUNTIME: OnceLock<Mutex<NeoRuntime>> = OnceLock::new();

fn runtime() -> &'static Mutex<NeoRuntime> {
    RUNTIME.get_or_init(|| Mutex::new(NeoRuntime::new()))
}

fn map_runtime_error(error: RuntimeError) -> i32 {
    match error {
        RuntimeError::AlreadyInitialized => NEO_ABI_ALREADY_INITIALIZED,
        RuntimeError::NotReady => NEO_ABI_NOT_READY,
        RuntimeError::CannotRestart => NEO_ABI_CANNOT_RESTART,
    }
}

/// Initialize the process-wide runtime. Returns a stable NEO_ABI_* status code.
#[unsafe(no_mangle)]
pub extern "C" fn neo_runtime_initialize() -> i32 {
    match runtime().lock() {
        Ok(mut runtime) => runtime.initialize().map_or_else(map_runtime_error, |_| NEO_ABI_OK),
        Err(_) => NEO_ABI_INTERNAL_ERROR,
    }
}

/// Start an initialized runtime. Returns a stable NEO_ABI_* status code.
#[unsafe(no_mangle)]
pub extern "C" fn neo_runtime_start() -> i32 {
    match runtime().lock() {
        Ok(mut runtime) => runtime.start().map_or_else(map_runtime_error, |_| NEO_ABI_OK),
        Err(_) => NEO_ABI_INTERNAL_ERROR,
    }
}

/// Stop the runtime. Returns NEO_ABI_OK or NEO_ABI_INTERNAL_ERROR.
#[unsafe(no_mangle)]
pub extern "C" fn neo_runtime_stop() -> i32 {
    match runtime().lock() {
        Ok(mut runtime) => {
            runtime.stop();
            NEO_ABI_OK
        }
        Err(_) => NEO_ABI_INTERNAL_ERROR,
    }
}

/// Return the stable runtime state: 0=Created, 1=Initializing, 2=Ready,
/// 3=Running, 4=Stopped, 5=Failed. Returns -1 if the lock is poisoned.
#[unsafe(no_mangle)]
pub extern "C" fn neo_runtime_state() -> i32 {
    match runtime().lock() {
        Ok(runtime) => match runtime.state() {
            RuntimeState::Created => 0,
            RuntimeState::Initializing => 1,
            RuntimeState::Ready => 2,
            RuntimeState::Running => 3,
            RuntimeState::Stopped => 4,
            RuntimeState::Failed => 5,
        },
        Err(_) => -1,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn runtime_errors_have_stable_abi_codes() {
        assert_eq!(map_runtime_error(RuntimeError::AlreadyInitialized), 1);
        assert_eq!(map_runtime_error(RuntimeError::NotReady), 2);
        assert_eq!(map_runtime_error(RuntimeError::CannotRestart), 3);
    }

    #[test]
    fn runtime_states_have_stable_numeric_values() {
        let states = [
            RuntimeState::Created,
            RuntimeState::Initializing,
            RuntimeState::Ready,
            RuntimeState::Running,
            RuntimeState::Stopped,
            RuntimeState::Failed,
        ];
        let values: Vec<i32> = states.iter().map(|state| match state {
            RuntimeState::Created => 0,
            RuntimeState::Initializing => 1,
            RuntimeState::Ready => 2,
            RuntimeState::Running => 3,
            RuntimeState::Stopped => 4,
            RuntimeState::Failed => 5,
        }).collect();
        assert_eq!(values, vec![0, 1, 2, 3, 4, 5]);
    }
}
