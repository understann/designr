# designr

[![CI](https://github.com/understann/designr/actions/workflows/ci.yml/badge.svg)](https://github.com/understann/designr/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/understann/designr?display_name=tag)](https://github.com/understann/designr/releases)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)
![Platform: macOS](https://img.shields.io/badge/platform-macOS-lightgrey)

A native macOS slide and visual content design studio built with **Rust + GPUI**, pairing direct Canva-style canvas editing with local-first AI agent co-editing (**Antigravity `agy`**, **Claude Code `claude`**, **OpenAI Codex `codex`**).

## Highlights

- **Local-First Scene Graph**: Every project is a plain local folder (`deck.designr.json` + `assets/`) that hot-reloads in real time whenever you or your AI CLI edits it.
- **Direct Visual Editor**: Drag, resize, inline-edit text, drop local images from Finder into masked frames (`rounded_rect`, `circle`, `arch`, `squircle`, `pill`), undo/redo, Present Mode (`⌘Enter`), and export to PNG/PDF.
- **Multi-Format Canvas**: Start with **Slides** (`1920×1080`), **Instagram Post** (`1080×1350`), **Square** (`1080×1080`), or any custom pixel size.
- **Native Streaming AI Chat & Skills**: Switch between `agy`, `claude`, and `codex`, pick models & reasoning effort, attach `SKILL.md` design skills (`/`), and control execution with inline **Plan / Edit / Auto / Turbo** permission modes.
- **Built-in Update Checker**: Check GitHub Releases from **Settings → General → Version & Updates** and install new macOS builds in one click.

## Download & Install (macOS)

### One-Line Install (Recommended — no Gatekeeper warning)
```bash
curl -fsSL https://raw.githubusercontent.com/understann/designr/main/scripts/install.sh | bash
```
Then launch with `open -a designr` (or from Spotlight / Applications).

### Manual `.dmg` Install
1. Download **`designr-macos-arm64.dmg`** from [GitHub Releases](https://github.com/understann/designr/releases).
2. Open the disk image and drag **`designr.app`** into **Applications**.
3. Because `designr` is a free open-source build without a paid Apple Developer ID certificate, clear macOS's browser quarantine flag once before first launch:
   ```bash
   xattr -cr /Applications/designr.app
   ```

> A companion `designr-macos-arm64.zip` archive is also attached to each release for silent in-app one-click updates.

## Build from Source

### Prerequisites
- macOS (Apple Silicon or Intel) with Xcode Command Line Tools (`xcode-select --install`)
- Rust toolchain (automatically selected via `rust-toolchain.toml`)

### Run
```bash
git clone https://github.com/understann/designr.git
cd designr
cargo run --bin designr
```

### Run Tests
```bash
cargo test --workspace
```

### Package `designr.app`
```bash
./scripts/bundle-macos.sh
```

## AI CLI Integration

`designr` automatically detects installed CLIs on your `PATH`:

| CLI | Install / Auth | Features |
| --- | --- | --- |
| **Antigravity (`agy`)** | `agy login` | Streaming chat, model & effort picker, live quota tracking (`agy usage`) |
| **Claude Code (`claude`)** | `claude auth login` | Streaming chat, model picker, auth & session stats |
| **OpenAI Codex (`codex`)** | `codex login` | Interactive terminal & local auth status |

Drop custom `SKILL.md` folders into `~/.designr/skills/` or `<project>/.designr/skills/` to invoke them with `/skill-name` in the chat composer.

## Workspace Layout

```text
designr/
├── src/                      # Native macOS GPUI desktop application
│   ├── design/               # Nova Neutral tokens, motion, unified Lucide SVG icons
│   ├── updater.rs            # GitHub Releases update checker & one-click installer
│   ├── settings_modal.rs     # Preferences, per-CLI usage, skills, updates
│   └── ...                   # Home, canvas, inspector, left rail, slide strip, AI panel
├── crates/
│   ├── deisgnr_core/         # Scene graph model, atomic storage, recents, PNG/PDF export
│   ├── deisgnr_agent/        # Streaming CLI chat engine, providers, usage, SKILL.md discovery
│   └── deisgnr_cli/          # Companion CLI (`designr-cli`)
└── scripts/bundle-macos.sh   # macOS .app bundle & zip packager
```

## Keyboard Shortcuts

| Action | Shortcut |
| --- | --- |
| Undo / Redo | `⌘Z` / `⌘⇧Z` |
| Select All / Copy / Cut / Paste | `⌘A` / `⌘C` / `⌘X` / `⌘V` |
| Duplicate Selected Element | `⌘D` |
| Start Present Mode | `⌘Enter` |
| Toggle Ask AI Panel | `⌘⇧A` |
| Toggle Left Tool Drawer | `⌘\` |
| Nudge Element (10px / 40px) | `Arrow Keys` / `⇧ + Arrow Keys` |

## Contributing

Contributions are welcome! Please read [CONTRIBUTING.md](CONTRIBUTING.md) and [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md) before opening a pull request.

## License

MIT © 2026 Nattapon Howong — see [LICENSE](LICENSE).
