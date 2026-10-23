# Issue #7: WASAPI Audio Forwarding & Gamepad Input Mapping

## Description
Provide high-quality audio streaming from the Android execution runtime to Windows host audio endpoints (WASAPI/DirectSound) and support XInput gamepad controller input mapping for windowed app views.

## Requirements & Technical Scope
- [ ] Configure Scrcpy SND_BUF audio streaming protocol (`--audio-codec=opus` or `--audio-codec=raw`).
- [ ] Map Windows XInput controller button events to Android keycodes and touch events.
- [ ] Support custom keybinding overlay for touch controls in game titles.
- [ ] Ensure minimal audio latency (<50ms end-to-end).

## Acceptance Criteria
- Audio output from running Android apps streams smoothly through host Windows playback device.
- Connected Xbox / XInput controllers automatically function inside Android apps/games.
- Keybinding configuration can be toggled via UI overlay.
