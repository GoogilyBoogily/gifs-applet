# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

A COSMIC desktop environment panel applet for searching and copying GIFs. Built in Rust on the libcosmic framework. Runs as a panel applet (not standalone) with a popup-based UI triggered from the panel button.

**APP_ID:** `com.github.googilyboogily.gifs-applet`

## Build & Development Commands

Uses `just` (command runner) for all build tasks:

- `just run` — Build **release** and run with full backtrace (note: uses `--release`, not debug)
- `just build-debug` — Debug build only
- `just build-release` — Optimized release build
- `just check` — Run clippy (pedantic + nursery + cargo lint groups)
- `just install` — Install binary, desktop entry, icon, and metainfo
- `just vendor` — Create vendored dependency tarball for distro packaging
- `just tag <version>` — Bump version in Cargo.toml and create git tag

## Architecture

**Message-driven COSMIC applet pattern.** All state mutations flow through a central `Message` enum dispatched in `update()`, which returns async `Task`s that resolve to new `Message`s.

### Module Structure

- `src/main.rs` — Entry point; initializes i18n and launches the applet runtime
- `src/config.rs` — Persistent configuration (API key) via cosmic-config with version tracking
- `src/i18n.rs` — Fluent-based localization with compile-time embedded assets; use `fl!()` macro for string lookups
- `src/app/` — Core applet logic, split by concern:
  - `applet.rs` — `cosmic::Application` trait impl (init, view, update, subscription)
  - `model.rs` — `AppModel` struct holding all mutable state
  - `message.rs` — `Message` enum and `CopyOutcome` enum
  - `view.rs` — UI rendering (panel button + popup content with search, grid, feedback)
  - `subscription.rs` — Config file watcher subscription
  - `update/` — Message handlers split by domain:
    - `mod.rs` — Central dispatcher routing each `Message` variant
    - `search.rs` — Search input debounce, API calls, result/error handling
    - `media.rs` — GIF download, clipboard copy with fallback, thumbnail caching
    - `popup.rs` — Popup window create/destroy and state cleanup
- `src/api/` — Giphy API integration:
  - `client.rs` — HTTP client (search, trending, image download) using a lazy-static pooled `reqwest::Client`
  - `types.rs` — Response structs (`GiphyResponse`, `GifData`, `GifImages`, `GifRendition`)
  - `error.rs` — `ApiError` enum
- `src/clipboard/` — Wayland clipboard operations via `wl-clipboard-rs`:
  - `operations.rs` — `copy_gif()`, `copy_as_png()`, `copy_url()` with fallback chain (GIF → PNG → URL)
  - `error.rs` — `ClipboardError` enum

### Async Patterns

- **Debounced search:** `SearchInput` sets a pending query and spawns a 400ms delay task; `DebouncedSearch` only fires the API call if the query hasn't changed
- **Parallel thumbnail download:** `SearchResults` spawns concurrent download tasks for all thumbnails
- **Copy with fallback:** Downloads full-res GIF, then tries clipboard copy as GIF → PNG (first frame) → URL (plain text), reporting the outcome
- **Auto-dismiss feedback:** Copy result message clears after 2 seconds via a timed task

**Localization files:** `i18n/en/gifs_applet.ftl` (English). Add new locale directories under `i18n/`.

## Key Dependencies

- **libcosmic** — COSMIC UI framework (git dep from pop-os/libcosmic)
- **tokio** — Async runtime (full features)
- **reqwest** — HTTP client (rustls-tls, JSON)
- **wl-clipboard-rs** — Wayland clipboard access
- **image** — GIF decoding / PNG encoding for clipboard fallback
- **i18n-embed-fl** + **rust-embed** — Compile-time localization embedding

## Conventions

- All source files must have `SPDX-License-Identifier: GPL-3.0-or-later` header
- `unsafe_code` is forbidden
- Clippy pedantic, nursery, and cargo lint groups are enforced as warnings; `unwrap_used` is also warned — use `expect()` or proper error handling instead
- Async-first I/O via tokio; clipboard operations use `spawn_blocking` (they block on Wayland IPC)
