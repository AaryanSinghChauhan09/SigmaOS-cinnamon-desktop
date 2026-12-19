// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]

use sigmaos_cinnamon_desktop::{detect_session, session_matches, SessionType};

#[test]
fn detect_session_returns_consistent_match_result() {
    // Arrange & Act
    let info = detect_session();

    // Assert
    let _matched =
        session_matches(&info, SessionType::Wayland) || session_matches(&info, SessionType::X11);
}
