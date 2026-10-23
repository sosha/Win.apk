# Issue #8: EV Code Signing & Single-EXE NSIS Installer Packaging

## Description
Set up Microsoft Authenticode Code Signing for release binaries to prevent SmartScreen untrusted publisher warnings on Windows 10/11, and configure an NSIS / WiX installer script for distribution.

## Requirements & Technical Scope
- [ ] Configure `signtool.exe` or Azure Key Vault Code Signing action in GitHub Actions release workflow.
- [ ] Configure NSIS installer script (`installer.nsi`) with custom branding, desktop shortcut creation, and protocol handler registration (`fdroid://`).
- [ ] Implement seamless auto-updater using Tauri updater plugin.
- [ ] Test installation and uninstallation on clean Windows 10 & 11 builds.

## Acceptance Criteria
- Executable binaries are digitally signed with a valid Authenticode certificate.
- Windows SmartScreen does not block launcher installation.
- Installer installs application to `%LOCALAPPDATA%` and creates start menu shortcuts.
