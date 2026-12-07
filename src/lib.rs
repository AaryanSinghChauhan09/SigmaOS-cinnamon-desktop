// SPDX-License-Identifier: GPL-3.0-or-later
//! SigmaOS-cinnamon-desktop - Desktop Environment Component
//! SigmaOS-native component
//! Provides desktop environment functionality following SOLID principles

/// Desktop environment manager
pub struct CinnamonDesktop {
    /// Desktop name
    name: &'static str,
    /// Desktop version
    version: &'static str,
    /// Session type
    session_type: SessionType,
}

/// Session type enumeration
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionType {
    /// Standard desktop session
    Standard,
    /// Lightweight session
    Lightweight,
    /// Wayland session
    Wayland,
    /// X11 session
    X11,
}

impl CinnamonDesktop {
    /// Create a new Cinnamon desktop instance
    pub fn new() -> Self {
        Self {
            name: "SigmaOS Cinnamon",
            version: "0.1.0",
            session_type: SessionType::Standard,
        }
    }

    /// Get desktop name
    pub fn name(&self) -> &'static str {
        self.name
    }

    /// Get desktop version
    pub fn version(&self) -> &'static str {
        self.version
    }

    /// Get session type
    pub fn session_type(&self) -> SessionType {
        self.session_type
    }

    /// Set session type
    pub fn set_session_type(&mut self, session_type: SessionType) {
        self.session_type = session_type;
    }

    /// Initialize desktop environment
    pub fn initialize(&self) -> Result<(), DesktopError> {
        // SAFETY: This is a placeholder for actual initialization
        // In a real implementation, this would initialize:
        // - Display server connection
        // - Window manager
        // - Panel
        // - Desktop icons
        Ok(())
    }
}

/// Desktop error types
#[derive(Debug, PartialEq, Eq)]
pub enum DesktopError {
    /// Initialization failed
    InitializationFailed,
    /// Display server not available
    DisplayNotAvailable,
    /// Session type not supported
    SessionTypeNotSupported,
}

impl Default for CinnamonDesktop {
    fn default() -> Self {
        Self::new()
    }
}

/// Detected session environment from the process environment.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionInfo {
    /// XDG_SESSION_TYPE value (wayland/x11/tty/unspecified).
    pub session_type: String,
    /// XDG_CURRENT_DESKTOP value.
    pub desktop: String,
    /// WAYLAND_DISPLAY is set.
    pub wayland_display: bool,
    /// DISPLAY is set.
    pub display: bool,
    /// Describes the running display server socket, if any.
    pub display_server: String,
}

/// Probe the live session environment.
pub fn detect_session() -> SessionInfo {
    let env = |k: &str| std::env::var(k).unwrap_or_default();
    let wayland = env("WAYLAND_DISPLAY");
    let display = env("DISPLAY");
    let server = if !wayland.is_empty() {
        format!("wayland:{wayland}")
    } else if !display.is_empty() {
        format!("x11:{display}")
    } else {
        "none".to_string()
    };
    SessionInfo {
        session_type: env("XDG_SESSION_TYPE"),
        desktop: env("XDG_CURRENT_DESKTOP"),
        wayland_display: !wayland.is_empty(),
        display: !display.is_empty(),
        display_server: server,
    }
}

/// Whether the declared SessionType matches the detected environment.
pub fn session_matches(info: &SessionInfo, st: SessionType) -> bool {
    match st {
        SessionType::Wayland => info.wayland_display,
        SessionType::X11 => info.display && !info.wayland_display,
        _ => true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_desktop_creation() {
        let desktop = CinnamonDesktop::new();
        assert_eq!(desktop.name(), "SigmaOS Cinnamon");
        assert_eq!(desktop.version(), "0.1.0");
    }

    #[test]
    fn test_session_type() {
        let mut desktop = CinnamonDesktop::new();
        assert_eq!(desktop.session_type(), SessionType::Standard);

        desktop.set_session_type(SessionType::Wayland);
        assert_eq!(desktop.session_type(), SessionType::Wayland);
    }

    #[test]
    fn test_initialization() {
        let desktop = CinnamonDesktop::new();
        assert!(desktop.initialize().is_ok());
    }

    #[test]
    fn test_default() {
        let desktop = CinnamonDesktop::default();
        assert_eq!(desktop.name(), "SigmaOS Cinnamon");
    }
}
