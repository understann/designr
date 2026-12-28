# Changelog

All notable changes to **`designr`** are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.2.0] - 2026-12-28

### Added
- **External AI Integration & MCP Server (#4):**
  - Custom `designr://open?path=...` and `designr://new?title=...&width=...&height=...` URL scheme registered in `Info.plist`.
  - `designr-cli open <project_dir>` wake/focus command and `designr-cli mcp` stdio JSON-RPC 2.0 MCP server (`create_deck`, `inspect_deck`, `add_slide`, `update_slide`, `open_in_designr`).
  - Bundled `designr-cli` inside `designr.app/Contents/MacOS/designr-cli` and symlinked to `~/.local/bin/designr-cli` via `scripts/install.sh`.
- **Canva-Style Element Picker (PR #8):** 35 vector shapes across 6 categories and 21 masked frames across 4 categories with live inline search, *Recently used* strip, and category browsing.
- **Low / 1080p / 4K Export & Folder Picker (PR #8):** `ExportQuality` (`Low`, `High1080p`, `High4K`), live output dimension preview, async background export to any chosen folder, and `--quality` flag in `designr-cli`.
- **Layers & Arrange Left-Rail Drawer (PR #8):** *All* / *Overlapping* layer filters, drag-and-drop z-order reordering, visibility toggles, alignment/quick-center controls, and editable geometry fields (`W`/`H`/`Ratio`/`X`/`Y`/`Rotate`).
- **Keyboard Slide Navigation & New Logo (PR #8):** Left/Right arrow navigation for slides and updated gradient circle `assets/logo.png` & `AppIcon.icns`.

### Fixed
- **Home Sidebar App Icon (#1):** Embedded `logo.png` inside `DesignrAssets` so the logo renders reliably in packaged `.app` builds.
- **Modal Scroll Lock (#2):** Blocked scroll propagation behind the Settings and Create New Design modals.
- **macOS Dock Reopen (#5):** Registered `Application::on_reopen` and standard `⌘Q` Quit menu so clicking the Dock icon reopens a window after closing.
- **Real-Time Hot-Reload (#6):** Canonicalized watched paths, added partial-JSON mid-write retries (up to 2s), added a 500ms metadata fallback poll covering `deck.designr.json`, legacy `deck.deisgnr.json`, and `assets/`, and cleared stale selection on external deletion.
- **Canvas Accuracy & Selection UX (PR #8):** Real `LinearGradient` & rotation rendering, zero-shift selection/hover outline overlay, 4px drag threshold, and 6 Canva-style resize handles.

### Performance
- Instant Frame-0 synchronous BGRA `RenderImage` SVG rendering with shared `Arc<fontdb::Database>` and async per-slide thumbnail caching.

## [0.1.0] - 2026-12-27

### Added
- Native macOS **Rust + GPUI** visual slide & content design studio (`designr`).
- Local-first JSON scene graph (`deck.designr.json` + `assets/`) with live external-edit hot-reload.
- Direct canvas editing: drag/resize elements, inline text editing, masked image frames (`rounded_rect`, `circle`, `arch`, `squircle`, `pill`), Finder & in-app image drag-and-drop, undo/redo, Present Mode, and PNG/PDF export.
- Home screen with **Slides** (`1920×1080`), **Instagram Post** (`1080×1350`), **Square** (`1080×1080`), and **Custom Size** creation modal.
- Native streaming AI Chat (`agy`, `claude`, `codex`) with model & reasoning effort picker, `SKILL.md` slash-command discovery, and inline **Plan / Edit / Auto / Turbo** permission modes.
- Centered Settings modal with live per-CLI usage telemetry and built-in GitHub Releases **Check for Updates** & one-click updater.
- Unified monochrome Lucide-style vector SVG icon set.
