# Issue #4: Single-EXE Packaging, Resource Optimization & End-to-End Windows Testing

## Description
Package the complete application into a single, self-contained `.exe` binary for Windows 10/11, optimize memory and binary footprint, and execute end-to-end integration tests on clean Windows environments.

## Requirements & Technical Scope
- [ ] Configure Tauri v2 single-file executable bundler (`tauri build`).
- [ ] Optimize executable size (<15 MB target for application shell) and RAM usage (<50 MB baseline UI overhead).
- [ ] Configure `include_bytes!` or runtime payload bundling for embedded resources.
- [ ] Write CI/CD GitHub Actions workflow (`.github/workflows/build-release.yml`) for automated cross-compilation and executable release tagging.
- [ ] Conduct end-to-end integration tests on clean Windows 10 and Windows 11 sandbox environments.

## Acceptance Criteria
- `cargo build --release` / `tauri build` generates a standalone executable file.
- Single EXE launches cleanly without requiring pre-installed system dependencies.
- CI/CD workflow builds release binaries automatically on tag creation.
