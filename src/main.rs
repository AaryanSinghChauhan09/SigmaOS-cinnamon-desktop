#![forbid(unsafe_code)]
//! SigmaOS-cinnamon-desktop — session info CLI.
//!
//! Commands: info | check [wayland|x11|standard|lightweight]

use sigmaos_cinnamon_desktop::{detect_session, session_matches, CinnamonDesktop, SessionType};
use std::io::Write;
use std::process::ExitCode;

fn out(s: &str) {
    let _ = writeln!(std::io::stdout().lock(), "{s}");
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let cmd = args.first().map(String::as_str).unwrap_or("");
    match cmd {
        "info" => {
            let d = CinnamonDesktop::new();
            let info = detect_session();
            out(&format!("desktop: {} {}", d.name(), d.version()));
            out(&format!("session_type: {:?}", d.session_type()));
            out(&format!("xdg_session_type: {}", info.session_type));
            out(&format!("xdg_current_desktop: {}", info.desktop));
            out(&format!("display_server: {}", info.display_server));
            out(&format!(
                "wayland_display={} display={}",
                info.wayland_display, info.display
            ));
            ExitCode::SUCCESS
        }
        "check" => {
            let want = args.get(1).map(String::as_str).unwrap_or("");
            let st = match want {
                "wayland" => SessionType::Wayland,
                "x11" => SessionType::X11,
                "lightweight" => SessionType::Lightweight,
                _ => SessionType::Standard,
            };
            let info = detect_session();
            if session_matches(&info, st) {
                out(&format!("session matches {want}"));
                ExitCode::SUCCESS
            } else {
                eprintln!("session does not match {want}");
                ExitCode::FAILURE
            }
        }
        _ => {
            eprintln!("usage: sigmaos-cinnamon-desktop info | check [wayland|x11|lightweight]");
            ExitCode::from(2)
        }
    }
}
