/// Runtime configuration with conservative defaults.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NeoConfig {
    /// Enable the graphics subsystem when it is available.
    pub graphics_enabled: bool,
    /// Permit the host to request hardware-accelerated rendering.
    pub hardware_acceleration: bool,
    /// Enable additional diagnostic logging.
    pub debug_mode: bool,
}

impl Default for NeoConfig {
    fn default() -> Self {
        Self {
            graphics_enabled: true,
            hardware_acceleration: true,
            debug_mode: false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::NeoConfig;

    #[test]
    fn defaults_are_conservative_and_predictable() {
        let config = NeoConfig::default();
        assert!(config.graphics_enabled);
        assert!(config.hardware_acceleration);
        assert!(!config.debug_mode);
    }
}
