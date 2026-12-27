# Contributing to `designr`

Thank you for your interest in contributing to **`designr`**!

## Development Setup

1. Ensure macOS Xcode Command Line Tools are installed:
   ```bash
   xcode-select --install
   ```
2. Install Rust via [rustup](https://rustup.rs/). The repository includes a `rust-toolchain.toml` that pins the compatible Rust version for GPUI `0.3.0`.
3. Clone and run tests:
   ```bash
   git clone https://github.com/understann/designr.git
   cd designr
   cargo test --workspace
   cargo run --bin designr
   ```

> **Note:** `gpui_platform` is configured with the `runtime_shaders` feature so Metal shaders compile at runtime without requiring a full Xcode.app installation.

## Code Guidelines

- Keep `cargo test --workspace` green before opening a PR.
- Reuse the design tokens in `src/design/tokens.rs` and the monochrome SVG icon set in `src/design/icons.rs` rather than hardcoding colors or system emojis.
- Maintain backwards compatibility with existing `deck.deisgnr.json` and `deck.designr.json` project folders.

## Pull Request Process

1. Fork the repository and create a topic branch from `main`.
2. Make focused, well-tested changes.
3. Update `CHANGELOG.md` under `[Unreleased]` for user-visible features or fixes.
4. Open a pull request describing the motivation, changes, and how you verified them.
