# Changelog

## Unreleased

### Fixed
- Propagate directory enumeration failures instead of panicking while packing a root filesystem.
- Reject ambiguous archive paths and fail when entry lengths exceed the `newc` format's 32-bit fields.

## [0.1.0] - 2026-12-02

### Added
- Initial SigmaOS SigmaOS-initramfs component
