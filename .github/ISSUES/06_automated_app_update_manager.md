# Issue #6: Background App Auto-Update Manager

## Description
Implement an automated background service that checks installed Android packages against updated F-Droid index releases, notifies users of pending updates, and supports one-click silent bulk updates.

## Requirements & Technical Scope
- [ ] Read list of installed packages via `adb shell pm list packages` and extract version codes.
- [ ] Compare installed version codes with latest releases from cached F-Droid index.
- [ ] Expose update notifications in the UI marketplace view.
- [ ] Add "Update All" queue manager that streams APK downloads and executes batch `adb install -r -g`.

## Acceptance Criteria
- App launcher automatically flags installed apps that have newer versions in F-Droid.
- "Update All" processes update tasks sequentially with progress updates.
- Installed package list updates after successful installation.
