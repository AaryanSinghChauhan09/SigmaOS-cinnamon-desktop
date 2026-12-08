# Changelog

## Unreleased

### Added
- `CinnamonDesktop::initialize` now probes the live session via
  `detect_session()`: explicit Wayland/X11 requests fail fast with
  `DisplayNotAvailable` when no display server is reachable; generic
  Standard sessions adopt the detected backend and tolerate headless TTY.

## [0.1.0]

- Initial implementation.
