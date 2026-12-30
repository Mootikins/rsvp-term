# Changelog

## 0.8.0 - 2026-12-30

### Added

- `rsvp-term -` reads Markdown from stdin. `rsvp-term` without a file also reads from stdin, if stdin is a pipe ([#5](https://github.com/Mootikins/rsvp-term/issues/5)).
- The release has binaries for Linux, macOS and Windows.

### Fixed

- The reader skips a YAML frontmatter block at the start of a Markdown file ([#4](https://github.com/Mootikins/rsvp-term/issues/4)).

### Changed

- To build from source, use Rust 1.89 or later.
- All crates are at their latest versions.
