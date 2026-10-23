# Windows Single-Executable Android Runner & F-Droid Marketplace Launcher

An open-source, single-executable application for Windows 10/11 that functions as a self-contained Android app runner with an integrated F-Droid app marketplace.

---

## 1. Architecture Overview

### High-Level System Architecture Diagram

```
+-----------------------------------------------------------------------------------+
|                               Windows 10 / 11 Host                                |
|                                                                                   |
|  +-----------------------------------------------------------------------------+  |
|  |             Single Executable App (Tauri v2 / Rust Core + Web UI)           |  |
|  |                                                                             |  |
|  |  +------------------+     +--------------------+     +-------------------+  |  |
|  |  |  F-Droid Frontend|     | ADB Lifecycle Mgr  |     | Bootstrap Engine  |  |  |
|  |  |  (React/TS UI)   |<--->| (Process Launcher) |<--->| (Asset Extractor) |  |  |
|  |  +--------+---------+     +---------+----------+     +---------+---------+  |  |
|  +-----------|-------------------------|---------------------------|-----------+  |
|              |                         |                           |              |
|              v                         v                           v              |
|    +------------------+      +------------------+        +------------------+     |
|    | F-Droid Mirrors  |      | ADB Bridge Core  |        | Local Storage    |     |
|    | index-v2 / APKs  |      | (TCP 127.0.0.1)  |        | Cache & APKs     |     |
|    +------------------+      +--------+---------+        +------------------+     |
|                                       |                                           |
|                                       v                                           |
|  +-----------------------------------------------------------------------------+  |
|  |                    Android Execution Subsystem / Runtime                    |  |
|  |                                                                             |  |
|  |  [Option A: Headless WSA / WSL2 + Waydroid]                                 |  |
|  |  [Option B: Bundled Portable Emulator / Android-x86 Runtime + Scrcpy]       |  |
|  +-----------------------------------------------------------------------------+  |
+-----------------------------------------------------------------------------------+
```

### Component Flow
1. **Bootstrap Engine:** Runs on application boot. Checks if ADB platform-tools and Android runtime (WSL2/Waydroid, headless WSA, or Android-x86 runtime) are present. Downloads/extracts lightweight portable binaries on demand into `%LOCALAPPDATA%\WinAndroidFDroid\runtime`.
2. **F-Droid Engine:** Fetches F-Droid repository index (`entry.json` / `index-v2.json` or `index.v1.json`), caches metadata locally, parses categories/apps, and streams APK downloads.
3. **ADB Lifecycle Manager:** Controls runtime lifecycle, sends `adb install`, `adb shell am start`, monitors running processes, and manages windowed display streaming via Scrcpy or Wayland/RDP/FreeRDP display bridge.

---

## 2. Recommended Tech Stack

### Framework Comparison

| Metric | Option 1: Tauri v2 (Rust + React/TS) [RECOMMENDED] | Option 2: C# / .NET 8 (WPF / WinUI 3) | Option 3: Electron (JS/Node) |
| :--- | :--- | :--- | :--- |
| **Binary Size** | ~10 MB - 15 MB | ~30 MB - 50 MB | ~80 MB - 120 MB |
| **RAM Overhead** | ~30 MB - 60 MB | ~80 MB - 120 MB | ~150 MB - 300 MB |
| **Native Integration** | High (Rust FFI, Windows API) | Native (Windows Runtime APIs) | Medium (Node Native Modules) |
| **Performance** | Excellent (Native compiled Rust backend) | Very Good | Moderate |
| **Bundling Portability** | Outstanding (Single EXE via `include_bytes!` / Enigma) | Good | Moderate |

### Final Stack Selection
* **UI Shell:** Tauri v2 with React + TypeScript & Tailwind CSS.
* **Core Backend:** Rust (handles HTTP streaming, gzip/tar decompression, JSON parsing, ADB process orchestration).
* **CLI Assets Bundled/Bootstrapped:**
  * `adb.exe` + `AdbWinApi.dll` (Android Platform Tools)
  * `scrcpy-server` & `scrcpy.exe` (Display streaming & window control)

---

## 3. F-Droid Repository Parsing

F-Droid repositories host index metadata in both legacy v1 (`index.v1.json`) and modern v2 (`index-v2.json` / `v2/index.json`) formats.

### Index v2 Schema Structure
Index v2 splits repository definitions into modular JSON files:
* `entry.json`: Repository fingerprint, timestamp, and package list pointer.
* `v2/index.json`: Maps package names to localized metadata (`name`, `summary`, `description`, `icon`) and releases (`versions`).

### Rust Implementation (Included in Proof-of-Concept)
The repository includes a complete production-grade implementation in `src/fdroid/`:

```rust
use win_android_fdroid::fdroid::FDroidParser;

let parser = FDroidParser::new("./cache")?;

// Parse F-Droid v2 index
let apps = parser.parse_v2_json(&json_content, None)?;
for app in apps {
    println!("App: {} ({}) - APK: {}", app.name, app.package_name, app.download_url);
}
```

---

## 4. ADB & Lifecycle Automation

### Process Control Commands

1. **Check Runtime Status:**
   ```bash
   adb devices
   ```
2. **Connect to Local Runtime:**
   ```bash
   adb connect 127.0.0.1:58526
   ```
3. **Silent APK Installation:**
   ```bash
   adb install -r -g "C:\path\to\downloaded_app.apk"
   ```
   * `-r`: Reinstall existing application, keeping data.
   * `-g`: Grant all runtime permissions automatically.

4. **Launch Application:**
   ```bash
   adb shell am start -n "org.example.app/org.example.app.MainActivity"
   # Or launch via category launcher intent fallback:
   adb shell monkey -p "org.example.app" -c android.intent.category.LAUNCHER 1
   ```

5. **Windowed Display Control (Scrcpy Integration):**
   ```bash
   scrcpy.exe --serial=127.0.0.1:58526 --window-title="F-Droid App" --always-on-top --no-audio
   ```

---

## 5. Step-by-Step Implementation Roadmap (4-Week MVP)

```
Week 1: Core Scaffolding & Bootstrap Launcher
  ├── Implement Tauri v2 + Rust project skeleton
  ├── Build Bootstrap Manager to detect/download ADB & runtime dependencies
  └── Setup local SQLite / JSON cache storage in %LOCALAPPDATA%

Week 2: F-Droid Parsing & Market UI
  ├── Complete F-Droid v1 & v2 JSON fetching, caching & delta parsing
  ├── Build React UI for app discovery, search, filtering, and app detail views
  └── Add background APK download queue manager with progress callbacks

Week 3: Runtime Execution & Lifecycle Bridge
  ├── Build AdbManager process wrapper for install/launch/uninstall operations
  ├── Integrate Scrcpy / WSL2 Waydroid window manager
  └── Implement automatic port connection and runtime health check retry loops

Week 4: Single-EXE Packaging, Optimization & Testing
  ├── Configure Tauri single-file executable bundler
  ├── Perform memory, startup time, and installer size optimization
  └── End-to-end integration testing on clean Windows 10 & 11 environments
```

---

## Running the Included Proof-of-Concept

The repository includes a complete, fully tested Rust proof-of-concept demonstrating F-Droid v1/v2 parsing, ADB lifecycle orchestration, and bootstrap environment management.

### Run Tests
```bash
cargo test
```

### Run POC Executable
```bash
cargo run
```
