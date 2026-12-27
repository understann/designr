use crate::providers::AgentProvider;
use anyhow::{Context, Result};
use portable_pty::{CommandBuilder, MasterPty, PtySize, native_pty_system};
use std::io::{Read, Write};
use std::num::NonZeroU16;
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::thread;

#[derive(Debug, Clone)]
pub struct TerminalCell {
    pub text: String,
    pub fg: u32,
    pub bold: bool,
}

#[derive(Debug, Clone)]
pub struct TerminalSnapshot {
    pub rows: Vec<String>,
    pub cursor_row: u16,
    pub cursor_col: u16,
    pub alive: bool,
    pub transcript_tail: Vec<String>,
}

struct SharedState {
    parser: vt100::Parser,
    alive: bool,
    transcript_lines: Vec<String>,
}

pub struct AgentPtySession {
    writer: Arc<Mutex<Box<dyn Write + Send>>>,
    master: Arc<Mutex<Box<dyn MasterPty + Send>>>,
    state: Arc<Mutex<SharedState>>,
    pub provider: AgentProvider,
}

impl AgentPtySession {
    pub fn spawn(
        provider: AgentProvider,
        working_dir: &Path,
        cols: u16,
        rows: u16,
    ) -> Result<Self> {
        let pty_system = native_pty_system();
        let pair = pty_system
            .openpty(PtySize {
                rows,
                cols,
                pixel_width: 0,
                pixel_height: 0,
            })
            .context("open native pty")?;

        let Some(bin_path) = provider.binary_path.as_ref() else {
            anyhow::bail!(
                "`{}` CLI is not installed on PATH. Install it and click Re-detect CLIs.",
                provider.kind.default_binary()
            );
        };
        let bin = bin_path.to_string_lossy().into_owned();

        let mut cmd = CommandBuilder::new(&bin);
        for arg in &provider.args {
            cmd.arg(arg);
        }
        cmd.cwd(working_dir);
        cmd.env("TERM", "xterm-256color");
        cmd.env("COLORTERM", "truecolor");
        // Ensure Homebrew & local bins are visible inside child CLI
        let existing_path = std::env::var("PATH").unwrap_or_default();
        cmd.env(
            "PATH",
            format!("/opt/homebrew/bin:/usr/local/bin:{existing_path}"),
        );

        let _child = pair
            .slave
            .spawn_command(cmd)
            .with_context(|| format!("spawn CLI `{bin}` in {:?}", working_dir))?;

        let mut reader = pair.master.try_clone_reader()?;
        let writer = pair.master.take_writer()?;

        let nz_rows = NonZeroU16::new(rows.max(1)).unwrap();
        let nz_cols = NonZeroU16::new(cols.max(1)).unwrap();
        let state = Arc::new(Mutex::new(SharedState {
            parser: vt100::Parser::new(nz_rows, nz_cols, 500),
            alive: true,
            transcript_lines: Vec::new(),
        }));
        let state_bg = Arc::clone(&state);

        thread::spawn(move || {
            let mut buf = [0u8; 4096];
            loop {
                match reader.read(&mut buf) {
                    Ok(0) => {
                        if let Ok(mut guard) = state_bg.lock() {
                            guard.alive = false;
                        }
                        break;
                    }
                    Ok(n) => {
                        if let Ok(mut guard) = state_bg.lock() {
                            guard.parser.process(&buf[..n]);
                            let screen = guard.parser.screen();
                            let (sr, sc) = screen.size();
                            let mut non_empty = Vec::new();
                            for r in 0..sr.get() {
                                let line = screen.contents_between(r, 0, r, sc.get());
                                let trimmed = line.trim_end().to_string();
                                if !trimmed.is_empty() {
                                    non_empty.push(trimmed);
                                }
                            }
                            if !non_empty.is_empty() {
                                guard.transcript_lines = non_empty;
                            }
                        }
                    }
                    Err(_) => {
                        if let Ok(mut guard) = state_bg.lock() {
                            guard.alive = false;
                        }
                        break;
                    }
                }
            }
        });

        Ok(Self {
            writer: Arc::new(Mutex::new(writer)),
            master: Arc::new(Mutex::new(pair.master)),
            state,
            provider,
        })
    }

    pub fn send_bytes(&self, bytes: &[u8]) -> Result<()> {
        let mut w = self
            .writer
            .lock()
            .map_err(|_| anyhow::anyhow!("pty writer lock poisoned"))?;
        w.write_all(bytes)?;
        w.flush()?;
        Ok(())
    }

    pub fn send_line(&self, line: &str) -> Result<()> {
        let mut payload = line.as_bytes().to_vec();
        payload.push(b'\r');
        self.send_bytes(&payload)
    }

    pub fn interrupt(&self) -> Result<()> {
        self.send_bytes(&[0x03])
    }

    pub fn resize(&self, cols: u16, rows: u16) -> Result<()> {
        if let Ok(m) = self.master.lock() {
            let _ = m.resize(PtySize {
                rows,
                cols,
                pixel_width: 0,
                pixel_height: 0,
            });
        }
        if let Ok(mut s) = self.state.lock() {
            if let (Some(r), Some(c)) = (NonZeroU16::new(rows), NonZeroU16::new(cols)) {
                s.parser.screen_mut().set_size(r, c);
            }
        }
        Ok(())
    }

    pub fn snapshot(&self) -> TerminalSnapshot {
        let Ok(guard) = self.state.lock() else {
            return TerminalSnapshot {
                rows: Vec::new(),
                cursor_row: 0,
                cursor_col: 0,
                alive: false,
                transcript_tail: Vec::new(),
            };
        };
        let screen = guard.parser.screen();
        let (nrows, ncols) = screen.size();
        let nrows_u = nrows.get();
        let ncols_u = ncols.get();
        let mut rows = Vec::with_capacity(nrows_u as usize);
        for r in 0..nrows_u {
            rows.push(screen.contents_between(r, 0, r, ncols_u));
        }
        let (cursor_row, cursor_col) = screen.cursor_position();
        let tail_start = guard.transcript_lines.len().saturating_sub(24);
        TerminalSnapshot {
            rows,
            cursor_row,
            cursor_col,
            alive: guard.alive,
            transcript_tail: guard.transcript_lines[tail_start..].to_vec(),
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::providers::{AgentKind, PromptContext, build_contextual_prompt, detect_providers};

    #[test]
    fn provider_detection_finds_shell() {
        let providers = detect_providers();
        assert!(providers.iter().any(|p| p.kind == AgentKind::Shell && p.is_installed()));
    }

    #[test]
    fn contextual_prompt_includes_slide_and_selection() {
        let ctx = PromptContext {
            deck_title: "Pitch".into(),
            slide_index: 1,
            slide_name: "02 · Visual Story".into(),
            slide_id: "slide_editorial".into(),
            selected_element: Some(("ed_main_frame".into(), "Feature Photo Frame".into())),
            available_assets: vec!["assets/hero.png".into()],
        };
        let prompt = build_contextual_prompt("Make the headline bolder", &ctx);
        assert!(prompt.contains("deck.deisgnr.json"));
        assert!(prompt.contains("slide_editorial"));
        assert!(prompt.contains("ed_main_frame"));
        assert!(prompt.contains("assets/hero.png"));
    }
}
