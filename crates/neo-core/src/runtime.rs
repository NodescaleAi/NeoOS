use std::time::SystemTime;

/// Lifecycle state of the hosted NeoOS runtime.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RuntimeState {
    Created,
    Initializing,
    Ready,
    Running,
    Stopped,
    Failed,
}

/// Errors returned by invalid lifecycle transitions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RuntimeError {
    AlreadyInitialized,
    NotReady,
    CannotRestart,
}

/// Minimal runtime coordinator. Subsystems will be registered in later milestones.
#[derive(Debug)]
pub struct NeoRuntime {
    name: String,
    version: String,
    state: RuntimeState,
    started_at: Option<SystemTime>,
}

impl NeoRuntime {
    pub fn new() -> Self {
        Self {
            name: "NeoOS".into(),
            version: env!("CARGO_PKG_VERSION").into(),
            state: RuntimeState::Created,
            started_at: None,
        }
    }

    pub fn initialize(&mut self) -> Result<(), RuntimeError> {
        if self.state != RuntimeState::Created {
            return Err(RuntimeError::AlreadyInitialized);
        }
        self.state = RuntimeState::Initializing;
        self.started_at = Some(SystemTime::now());
        self.state = RuntimeState::Ready;
        Ok(())
    }

    pub fn start(&mut self) -> Result<(), RuntimeError> {
        match self.state {
            RuntimeState::Ready => {
                self.state = RuntimeState::Running;
                Ok(())
            }
            RuntimeState::Stopped => Err(RuntimeError::CannotRestart),
            _ => Err(RuntimeError::NotReady),
        }
    }

    pub fn stop(&mut self) {
        if self.state == RuntimeState::Running || self.state == RuntimeState::Ready {
            self.state = RuntimeState::Stopped;
        }
    }

    pub fn name(&self) -> &str { &self.name }
    pub fn version(&self) -> &str { &self.version }
    pub fn state(&self) -> RuntimeState { self.state }
    pub fn started_at(&self) -> Option<SystemTime> { self.started_at }
}

impl Default for NeoRuntime {
    fn default() -> Self { Self::new() }
}

#[cfg(test)]
mod tests {
    use super::{NeoRuntime, RuntimeError, RuntimeState};

    #[test]
    fn lifecycle_moves_from_created_to_running_to_stopped() {
        let mut runtime = NeoRuntime::new();
        assert_eq!(runtime.state(), RuntimeState::Created);
        runtime.initialize().unwrap();
        assert_eq!(runtime.state(), RuntimeState::Ready);
        runtime.start().unwrap();
        assert_eq!(runtime.state(), RuntimeState::Running);
        runtime.stop();
        assert_eq!(runtime.state(), RuntimeState::Stopped);
    }

    #[test]
    fn cannot_start_before_initialization() {
        let mut runtime = NeoRuntime::new();
        assert_eq!(runtime.start(), Err(RuntimeError::NotReady));
    }

    #[test]
    fn cannot_initialize_twice() {
        let mut runtime = NeoRuntime::new();
        runtime.initialize().unwrap();
        assert_eq!(runtime.initialize(), Err(RuntimeError::AlreadyInitialized));
    }

    #[test]
    fn stopped_runtime_cannot_restart_yet() {
        let mut runtime = NeoRuntime::new();
        runtime.initialize().unwrap();
        runtime.start().unwrap();
        runtime.stop();
        assert_eq!(runtime.start(), Err(RuntimeError::CannotRestart));
    }
}
