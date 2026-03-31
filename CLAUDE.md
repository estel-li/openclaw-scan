# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

This is a Tauri 2 desktop application with a Vue 3 + TypeScript frontend and Rust backend. The app uses pnpm as the package manager.

## Common Commands

```bash
pnpm dev              # Start Vite dev server (frontend only)
pnpm tauri dev        # Start full Tauri app with hot reload
pnpm build            # Build frontend for production
pnpm tauri build       # Build complete Tauri app (production)
pnpm preview          # Preview built frontend
```

## Architecture

### Frontend (Vue 3 + TypeScript)
- Entry point: `src/main.ts`
- Root component: `src/App.vue`
- Build config: `vite.config.ts` (port 1420, ignores `src-tauri`)

### Backend (Rust)
- Entry function: `src-tauri/src/lib.rs` → `pub fn run()`
- Binary: `src-tauri/src/main.rs` calls `openclaw_scan_lib::run()`
- **Note**: The lib is named `openclaw_scan_lib` with the `_lib` suffix—this is intentional for Windows compatibility and must not be removed.
- Tauri commands use `#[tauri::command]` attribute in `lib.rs`

### Frontend ↔ Backend Communication
- Frontend calls Rust via `invoke()` from `@tauri-apps/api/core`
- Example: `await invoke("greet", { name: name.value })`
- Command handlers are registered in `tauri::Builder::default().invoke_handler(tauri::generate_handler![...])`

### Tauri Configuration
- App config: `src-tauri/tauri.conf.json`
- Identifier: `com.estel.openclaw-scan`
- Bundle targets: `all` platforms

## Key Files

- `package.json` — frontend dependencies and scripts
- `src-tauri/Cargo.toml` — Rust dependencies
- `src-tauri/tauri.conf.json` — Tauri app configuration
- `src-tauri/capabilities/default.json` — permissions/capabilities for Tauri 2
