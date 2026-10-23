# Issue #1: Implement Bootstrap Engine & Asset Extractor for ADB & Runtime Dependencies

## Description
The bootstrap engine needs to detect the presence of `adb` platform-tools and the Android execution runtime (e.g. WSL2/Waydroid or Android-x86 runtime) on first application boot. If missing, it should handle downloading, extracting, and configuring local binaries under `%LOCALAPPDATA%\WinAndroidFDroid\runtime`.

## Requirements & Technical Scope
- [ ] Implement ZIP/TAR archive extraction using `flate2` / `tar` / `zip` crates in Rust.
- [ ] Add background HTTP stream downloader in Rust using `reqwest` with progress reporting callbacks.
- [ ] Implement local SQLite / JSON storage for app configuration, runtime state, and local metadata caching.
- [ ] Implement checksum (SHA-256) validation for downloaded platform tool archives.

## Acceptance Criteria
- Running the app on a fresh system automatically downloads platform-tools if absent.
- Download progress is surfaced via progress events to the UI/log.
- Archive checksums are verified before extraction.
- Unit tests verify archive extraction and SHA-256 validation.
