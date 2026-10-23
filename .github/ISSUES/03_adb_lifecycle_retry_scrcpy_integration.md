# Issue #3: Implement ADB Process Retry Loops & Scrcpy Display Window Integration

## Description
Integrate robust health checks and retry loops for the background ADB bridge connection, and embed/launch Scrcpy for seamless windowed display streaming of running Android apps.

## Requirements & Technical Scope
- [ ] Implement exponential backoff connection retries in `AdbManager` when waiting for Android runtime startup.
- [ ] Add process lifecycle monitoring to detect app crashes or runtime terminations.
- [ ] Integrate Scrcpy execution wrapper with parameters for window title customization, display scaling, and frame rate control:
  ```bash
  scrcpy.exe --serial=127.0.0.1:58526 --window-title="[App Name]" --always-on-top --no-audio
  ```
- [ ] Implement grace shutdown routines to kill orphaned `adb` or `scrcpy` processes when closing the main app.

## Acceptance Criteria
- App launcher automatically connects to the ADB daemon once the runtime port opens.
- Launching an app opens a clean windowed view powered by Scrcpy with correct window title.
- App termination cleanly releases system resources without orphaned processes.
