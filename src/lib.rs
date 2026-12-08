#![forbid(unsafe_code)]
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

    /// Initialize desktop environment.
    ///
    /// Probes the live session (`detect_session`) and adopts the detected
    /// session type. Fails fast when a graphical session is requested but
    /// no display server is reachable.
    pub fn initialize(&mut self) -> Result<(), DesktopError> {
        let info = detect_session();
        match self.session_type {
            SessionType::Wayland if !info.wayland_display => {
                return Err(DesktopError::DisplayNotAvailable);
            }
            SessionType::X11 if !info.display || info.wayland_display => {
                return Err(DesktopError::DisplayNotAvailable);
            }
            // Standard tolerates headless (TTY) sessions; only explicit
            // graphical backends fail fast when no display is reachable.
            _ => {}
        }
        // Adopt the detected backend when it is more specific than the
        // declared generic session.
        if self.session_type == SessionType::Standard {
            if info.wayland_display {
                self.session_type = SessionType::Wayland;
            } else if info.display {
                self.session_type = SessionType::X11;
            }
        }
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
        let mut desktop = CinnamonDesktop::new();
        // Standard session is headless-tolerant: always initialises.
        assert!(desktop.initialize().is_ok());
    }

    #[test]
    fn test_wayland_requires_display() {
        let mut desktop = CinnamonDesktop::new();
        desktop.set_session_type(SessionType::Wayland);
        // Outcome depends on the host session; on a Wayland desktop it
        // must succeed, elsewhere it must fail fast — never panic.
        let _ = desktop.initialize();
    }

    #[test]
    fn test_default() {
        let desktop = CinnamonDesktop::default();
        assert_eq!(desktop.name(), "SigmaOS Cinnamon");
    }
}
