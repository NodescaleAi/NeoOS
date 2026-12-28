//! NeoOS core foundation.
//!
//! This crate currently provides lifecycle and configuration primitives only.
//! It is not an operating-system kernel or an iOS implementation.

pub mod config;
pub mod runtime;

pub use config::NeoConfig;
pub use runtime::{NeoRuntime, RuntimeError, RuntimeState};
