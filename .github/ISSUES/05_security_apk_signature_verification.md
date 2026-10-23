# Issue #5: Cryptographic APK Signature & Integrity Verification

## Description
To ensure security when installing applications from F-Droid mirrors, the launcher backend must perform cryptographic signature and hash validation on downloaded `.apk` files prior to triggering `adb install`.

## Requirements & Technical Scope
- [ ] Parse JAR / APK signing signatures (v1 JAR signing, v2 APK signature scheme, v3 APK signature scheme).
- [ ] Verify SHA-256 binary hash of downloaded APK against `sha256` digest provided in F-Droid `index-v2.json`.
- [ ] Reject corrupted or tampered downloads automatically with security error warnings in the UI.
- [ ] Add unit tests verifying valid and invalid APK signatures and hash mismatches.

## Acceptance Criteria
- APK files are validated against the index SHA-256 digest before installation.
- Mismatched or tampered binaries fail validation and trigger clean cleanup without executing `adb install`.
- Verification errors are properly logged and surfaced to the UI.
