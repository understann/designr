# designr

A native macOS slide and visual content design studio built with **Rust + GPUI**, pairing direct Canva-style canvas editing with local-first AI agent co-editing (`agy`, `claude`, `codex`).

## Features
- **Local-First Scene Graph**: Every project is a plain folder (`deck.designr.json` + `assets/`) that hot-reloads whenever you or an AI agent edits it.
- **Direct Visual Editor**: Drag, resize, inline-edit text, drop local images into masked frames (`rounded_rect`, `circle`, `arch`, `squircle`, `pill`), undo/redo, Present Mode, and export to PNG/PDF.
- **Native Streaming AI Chat**: Works with Antigravity (`agy`), Claude Code (`claude`), and OpenAI Codex (`codex`) with model & reasoning effort selectors, `SKILL.md` skills, and inline permission modes (`Plan`, `Edit`, `Auto`, `Turbo`).
- **Multi-Format Canvas**: Presets for Slides (`1920×1080`), Instagram Post (`1080×1350`), Square (`1080×1080`), or any custom pixel dimensions.

## Workspace Layout
- `src/` — Native macOS GPUI desktop application (`designr`)
- `crates/deisgnr_core/` — Scene graph model, atomic JSON storage, templates, recents, and PNG/PDF exporter
- `crates/deisgnr_agent/` — Streaming CLI chat engine, provider detection, per-CLI usage telemetry, and `SKILL.md` discovery
- `crates/deisgnr_cli/` — Companion CLI helper (`designr-cli`)

## Build & Run
```bash
cargo run --bin designr
```

Run tests:
```bash
cargo test --workspace
```
