# Issue #2: Develop Tauri + React/TS F-Droid App Marketplace Frontend

## Description
Develop a clean, fast UI shell using Tauri v2, React, TypeScript, and Tailwind CSS. The UI should display F-Droid apps parsed by the Rust backend, allow real-time search/filtering, show app detail cards, and handle one-click install/launch triggers.

## Requirements & Technical Scope
- [ ] Setup Tauri v2 frontend project structure with React + Vite + TypeScript + Tailwind CSS.
- [ ] Implement UI views:
  - App Marketplace / Catalog Grid view with category filters and search bar.
  - App Detail View displaying app metadata, description, version history, screenshots, and permissions.
  - Downloads & Queue Management drawer displaying active APK downloads and installation progress.
- [ ] Wire Tauri IPC commands between Rust backend (`FDroidParser`, `AdbManager`) and React frontend.
- [ ] Add dark mode support and modern native Windows 11 Fluent design styling.

## Acceptance Criteria
- User can browse F-Droid apps, search by name/summary, and view app details.
- Clicking "Install" initiates background download and triggers ADB silent installation.
- Download progress and installation state are reflected in real time in the UI.
