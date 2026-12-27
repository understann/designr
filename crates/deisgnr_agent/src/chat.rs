use crate::providers::{AgentKind, AgentProvider};
use anyhow::{Context, Result, bail};
use serde_json::Value;
use std::io::{BufRead, BufReader};
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::thread;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PermissionMode {
    Plan,
    Edit,
    Auto,
    Turbo,
}

impl PermissionMode {
    pub fn all() -> &'static [PermissionMode] {
        &[
            PermissionMode::Plan,
            PermissionMode::Edit,
            PermissionMode::Auto,
            PermissionMode::Turbo,
        ]
    }

    pub fn label(self) -> &'static str {
        match self {
            PermissionMode::Plan => "Plan",
            PermissionMode::Edit => "Edit",
            PermissionMode::Auto => "Auto",
            PermissionMode::Turbo => "Turbo",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            PermissionMode::Plan => "Plan slide changes without modifying files",
            PermissionMode::Edit => "Auto-approve file edits; block shell commands",
            PermissionMode::Auto => "Auto-approve edits, reads & safe commands",
            PermissionMode::Turbo => "Auto-approve all tools & scripts without stopping",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChatRole {
    User,
    Assistant,
    Error,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StepStatus {
    Running,
    Done,
    Failed,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToolStep {
    pub step_index: Option<u64>,
    pub label: String,
    pub detail: Option<String>,
    pub status: StepStatus,
}

#[derive(Debug, Clone)]
pub struct ChatMessage {
    pub role: ChatRole,
    pub text: String,
    pub steps: Vec<ToolStep>,
    pub skills_used: Vec<String>,
    pub streaming: bool,
}

#[derive(Debug, Clone)]
pub enum ChatEvent {
    SessionInit(String),
    TextDelta(String),
    ToolStep(ToolStep),
    Finished { final_text: Option<String> },
    Error(String),
}

pub struct ChatTurnHandle {
    events: Arc<Mutex<Vec<ChatEvent>>>,
    child: Arc<Mutex<Option<Child>>>,
    done: Arc<Mutex<bool>>,
}

impl ChatTurnHandle {
    /// Spawns a structured headless streaming turn (`--output-format stream-json`) for `agy`, `claude`, or `codex`.
    pub fn spawn(
        provider: &AgentProvider,
        working_dir: &Path,
        prompt: &str,
        family_id: &str,
        effort_id: &str,
        resume_session_id: Option<&str>,
        permission_mode: PermissionMode,
    ) -> Result<Self> {
        let Some(bin_path) = provider.binary_path.as_ref() else {
            bail!(
                "`{}` CLI is not installed on PATH. Install it or switch Agent CLI in `+`.",
                provider.kind.default_binary()
            );
        };

        let mut cmd = Command::new(bin_path);
        cmd.current_dir(working_dir)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());

        let existing_path = std::env::var("PATH").unwrap_or_default();
        if let Some(home) = std::env::var_os("HOME") {
            let local_bin = Path::new(&home).join(".local/bin");
            cmd.env(
                "PATH",
                format!(
                    "{}:/opt/homebrew/bin:/usr/local/bin:{existing_path}",
                    local_bin.display()
                ),
            );
        }

        let model_args = provider.kind.cli_args_for_selection(family_id, effort_id);

        match provider.kind {
            AgentKind::Antigravity => {
                cmd.args(["-p", prompt, "--output-format", "stream-json"]);
                match permission_mode {
                    PermissionMode::Plan => {
                        cmd.args(["--mode", "plan"]);
                    }
                    PermissionMode::Edit => {
                        cmd.args(["--mode", "accept-edits"]);
                    }
                    PermissionMode::Auto => {
                        cmd.args(["--mode", "auto"]);
                    }
                    PermissionMode::Turbo => {
                        cmd.arg("--dangerously-skip-permissions");
                    }
                }
                for a in &model_args {
                    cmd.arg(a);
                }
                if let Some(sid) = resume_session_id {
                    cmd.args(["--resume", sid]);
                }
            }
            AgentKind::ClaudeCode => {
                let perm = match permission_mode {
                    PermissionMode::Plan => "plan",
                    PermissionMode::Edit => "acceptEdits",
                    PermissionMode::Auto => "auto",
                    PermissionMode::Turbo => "bypassPermissions",
                };
                cmd.args([
                    "-p",
                    prompt,
                    "--output-format",
                    "stream-json",
                    "--verbose",
                    "--include-partial-messages",
                    "--permission-mode",
                    perm,
                ]);
                for a in &model_args {
                    cmd.arg(a);
                }
                if let Some(sid) = resume_session_id {
                    cmd.args(["--resume", sid]);
                }
            }
            AgentKind::Codex => {
                cmd.args(["exec", prompt]);
                for a in &model_args {
                    cmd.arg(a);
                }
            }
            AgentKind::Shell => {
                cmd.args(["-lc", prompt]);
            }
        }

        let mut child = cmd
            .spawn()
            .with_context(|| format!("spawn {} headless turn", provider.kind.display_name()))?;

        let stdout = child.stdout.take();
        let stderr = child.stderr.take();

        let events = Arc::new(Mutex::new(Vec::new()));
        let done = Arc::new(Mutex::new(false));
        let child_arc = Arc::new(Mutex::new(Some(child)));

        let events_bg = Arc::clone(&events);
        let done_bg = Arc::clone(&done);
        let child_bg = Arc::clone(&child_arc);
        let kind = provider.kind;

        let stderr_buf = Arc::new(Mutex::new(String::new()));
        let stderr_bg = Arc::clone(&stderr_buf);
        let stderr_thread = stderr.map(|err_stream| {
            thread::spawn(move || {
                let reader = BufReader::new(err_stream);
                for line in reader.lines().map_while(Result::ok) {
                    if let Ok(mut s) = stderr_bg.lock() {
                        if !s.is_empty() {
                            s.push('\n');
                        }
                        s.push_str(&line);
                    }
                }
            })
        });

        thread::spawn(move || {
            let mut saw_finished = false;
            let mut saw_text = false;
            let mut saw_tool_failure = false;

            if let Some(out_stream) = stdout {
                let reader = BufReader::new(out_stream);
                for line in reader.lines().map_while(Result::ok) {
                    let trimmed = line.trim();
                    if trimmed.is_empty() {
                        continue;
                    }
                    let parsed = match kind {
                        AgentKind::Antigravity => parse_agy_ndjson_line(trimmed),
                        AgentKind::ClaudeCode => parse_claude_ndjson_line(trimmed),
                        AgentKind::Codex | AgentKind::Shell => {
                            vec![ChatEvent::TextDelta(format!("{line}\n"))]
                        }
                    };
                    if let Ok(mut q) = events_bg.lock() {
                        for ev in parsed {
                            match &ev {
                                ChatEvent::TextDelta(t) if !t.trim().is_empty() => saw_text = true,
                                ChatEvent::ToolStep(s) if s.status == StepStatus::Failed => {
                                    saw_tool_failure = true;
                                }
                                ChatEvent::Finished { final_text } => {
                                    saw_finished = true;
                                    if final_text.as_ref().is_some_and(|t| !t.trim().is_empty()) {
                                        saw_text = true;
                                    }
                                }
                                _ => {}
                            }
                            q.push(ev);
                        }
                    }
                }
            }

            let exit_ok = child_bg
                .lock()
                .ok()
                .and_then(|mut guard| guard.as_mut().and_then(|c| c.wait().ok()))
                .map(|st| st.success())
                .unwrap_or(false);

            if let Some(handle) = stderr_thread {
                let _ = handle.join();
            }

            let err_text = stderr_buf
                .lock()
                .map(|s| s.trim().to_string())
                .unwrap_or_default();

            if let Ok(mut q) = events_bg.lock() {
                // Surface stderr notices even on exit 0 if a tool was soft-denied or no text arrived!
                if !err_text.is_empty() && (!exit_ok || saw_tool_failure || !saw_text) {
                    q.push(ChatEvent::Error(err_text));
                } else if !saw_finished {
                    q.push(ChatEvent::Finished { final_text: None });
                }
            }

            if let Ok(mut d) = done_bg.lock() {
                *d = true;
            }
        });

        Ok(Self {
            events,
            child: child_arc,
            done,
        })
    }

    pub fn drain_events(&self) -> Vec<ChatEvent> {
        self.events
            .lock()
            .map(|mut q| std::mem::take(&mut *q))
            .unwrap_or_default()
    }

    pub fn is_done(&self) -> bool {
        self.done.lock().map(|d| *d).unwrap_or(true)
    }

    pub fn cancel(&self) {
        if let Ok(mut guard) = self.child.lock() {
            if let Some(child) = guard.as_mut() {
                let _ = child.kill();
            }
        }
        if let Ok(mut q) = self.events.lock() {
            q.push(ChatEvent::Finished { final_text: None });
        }
        if let Ok(mut d) = self.done.lock() {
            *d = true;
        }
    }
}

/// Parse one NDJSON event line emitted by `agy -p ... --output-format stream-json`.
pub fn parse_agy_ndjson_line(line: &str) -> Vec<ChatEvent> {
    let Ok(v) = serde_json::from_str::<Value>(line) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    let event = v.get("event").and_then(Value::as_str).unwrap_or("");

    match event {
        "init" => {
            if let Some(cid) = v.get("conversation_id").and_then(Value::as_str) {
                if !cid.is_empty() {
                    out.push(ChatEvent::SessionInit(cid.to_string()));
                }
            }
        }
        "step_update" => {
            if let Some(su) = v.get("step_update") {
                if let Some(cid) = su.get("conversation_id").and_then(Value::as_str) {
                    if !cid.is_empty() {
                        out.push(ChatEvent::SessionInit(cid.to_string()));
                    }
                }
                let step_index = su.get("step_index").and_then(Value::as_u64);
                let step_type = su.get("step_type").and_then(Value::as_str).unwrap_or("");
                let state = su.get("state").and_then(Value::as_str).unwrap_or("");

                if step_type == "agent_response" {
                    if let Some(delta) = su.get("text_delta").and_then(Value::as_str) {
                        if !delta.is_empty() {
                            out.push(ChatEvent::TextDelta(delta.to_string()));
                        }
                    }
                } else if !matches!(step_type, "" | "user_input" | "checkpoint" | "thinking") {
                    let status = match state {
                        "DONE" | "COMPLETED" => StepStatus::Done,
                        "ERROR" | "FAILED" | "DENIED" | "CANCELLED" => StepStatus::Failed,
                        _ => StepStatus::Running,
                    };

                    let tool_info = su.get("tool_info");
                    let raw_name = su
                        .get("tool_name")
                        .and_then(Value::as_str)
                        .or_else(|| {
                            tool_info
                                .and_then(|ti| ti.get("name"))
                                .and_then(Value::as_str)
                        })
                        .unwrap_or(step_type);

                    let target = extract_tool_target(tool_info);
                    let label = match target {
                        Some(t) => format!("{} · {t}", format_tool_label(raw_name)),
                        None => format_tool_label(raw_name),
                    };

                    let detail = if status == StepStatus::Failed {
                        tool_info
                            .and_then(|ti| {
                                ti.get("error")
                                    .or_else(|| ti.get("output"))
                                    .and_then(Value::as_str)
                            })
                            .or_else(|| su.get("error").and_then(Value::as_str))
                            .map(|s| s.trim().to_string())
                            .filter(|s| !s.is_empty())
                    } else {
                        None
                    };

                    out.push(ChatEvent::ToolStep(ToolStep {
                        step_index,
                        label,
                        detail,
                        status,
                    }));
                }
            }
        }
        "result" => {
            // agy nests the result payload under `v["result"]`
            let res = v.get("result").unwrap_or(&v);
            if let Some(cid) = res.get("conversation_id").and_then(Value::as_str) {
                if !cid.is_empty() {
                    out.push(ChatEvent::SessionInit(cid.to_string()));
                }
            }
            let status = res.get("status").and_then(Value::as_str).unwrap_or("");
            if let Some(err) = res.get("error").and_then(Value::as_str) {
                if !err.trim().is_empty() {
                    out.push(ChatEvent::Error(err.trim().to_string()));
                    return out;
                }
            }
            let final_text = res
                .get("response")
                .and_then(Value::as_str)
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty());
            if status.eq_ignore_ascii_case("ERROR") || status.eq_ignore_ascii_case("FAILED") {
                out.push(ChatEvent::Error(
                    final_text.unwrap_or_else(|| format!("CLI finished with status: {status}")),
                ));
            } else {
                out.push(ChatEvent::Finished { final_text });
            }
        }
        _ => {}
    }
    out
}

fn extract_tool_target(tool_info: Option<&Value>) -> Option<String> {
    let params = tool_info?.get("parameters")?;
    for key in ["Path", "TargetFile", "path", "file_path"] {
        if let Some(p) = params.get(key).and_then(Value::as_str) {
            let name = Path::new(p)
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or(p);
            return Some(name.to_string());
        }
    }
    if let Some(cmd) = params.get("CommandLine").and_then(Value::as_str) {
        let single_line = cmd.split_whitespace().collect::<Vec<_>>().join(" ");
        let short: String = single_line.chars().take(24).collect();
        return Some(short);
    }
    None
}

/// Parse one NDJSON event line emitted by `claude -p ... --output-format stream-json --verbose --include-partial-messages`.
pub fn parse_claude_ndjson_line(line: &str) -> Vec<ChatEvent> {
    let Ok(v) = serde_json::from_str::<Value>(line) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    let kind = v.get("type").and_then(Value::as_str).unwrap_or("");

    if let Some(sid) = v.get("session_id").and_then(Value::as_str) {
        if !sid.is_empty() {
            out.push(ChatEvent::SessionInit(sid.to_string()));
        }
    }

    match kind {
        "stream_event" => {
            if let Some(ev) = v.get("event") {
                if ev.get("type").and_then(Value::as_str) == Some("content_block_delta") {
                    if let Some(txt) = ev
                        .get("delta")
                        .and_then(|d| d.get("text"))
                        .and_then(Value::as_str)
                    {
                        out.push(ChatEvent::TextDelta(txt.to_string()));
                    }
                }
            }
        }
        "assistant" => {
            if let Some(blocks) = v
                .get("message")
                .and_then(|m| m.get("content"))
                .and_then(Value::as_array)
            {
                for b in blocks {
                    if b.get("type").and_then(Value::as_str) == Some("tool_use") {
                        let name = b.get("name").and_then(Value::as_str).unwrap_or("tool");
                        out.push(ChatEvent::ToolStep(ToolStep {
                            step_index: None,
                            label: format_tool_label(name),
                            detail: None,
                            status: StepStatus::Done,
                        }));
                    }
                }
            }
        }
        "result" => {
            let is_err = v.get("is_error").and_then(Value::as_bool).unwrap_or(false);
            let res = v
                .get("result")
                .and_then(Value::as_str)
                .map(|s| s.to_string())
                .filter(|s| !s.is_empty());
            if is_err {
                out.push(ChatEvent::Error(
                    res.unwrap_or_else(|| "Claude CLI returned an error.".into()),
                ));
            } else {
                out.push(ChatEvent::Finished { final_text: res });
            }
        }
        _ => {}
    }
    out
}

fn format_tool_label(raw: &str) -> String {
    let clean = raw.replace(['_', '-'], " ");
    let mut chars = clean.chars();
    match chars.next() {
        Some(first) => format!("{}{}", first.to_uppercase(), chars.as_str()),
        None => "Tool step".into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_real_agy_stream_json_tool_and_nested_result() {
        let tool = r#"{"event":"step_update","step_update":{"conversation_id":"conv-1","step_index":2,"state":"DONE","step_type":"tool","tool_name":"read_file","tool_info":{"name":"read_file","parameters":{"Path":"/Users/me/.gemini/config/skills/solveserve/SKILL.md"},"output":"43 lines"}}}"#;
        let evs = parse_agy_ndjson_line(tool);
        assert!(evs.iter().any(|e| matches!(
            e,
            ChatEvent::ToolStep(s) if s.step_index == Some(2) && s.label == "Read file · SKILL.md" && s.status == StepStatus::Done
        )));

        let failed_tool = r#"{"event":"step_update","step_update":{"step_index":3,"state":"DENIED","step_type":"tool","tool_name":"write_to_file","tool_info":{"name":"write_to_file","parameters":{"Path":"deck.deisgnr.json"},"error":"Permission denied in headless mode"}}}"#;
        let evs = parse_agy_ndjson_line(failed_tool);
        assert!(evs.iter().any(|e| matches!(
            e,
            ChatEvent::ToolStep(s) if s.status == StepStatus::Failed && s.label == "Write to file · deck.deisgnr.json" && s.detail.as_deref() == Some("Permission denied in headless mode")
        )));

        let nested_res = r#"{"event":"result","result":{"conversation_id":"conv-1","status":"SUCCESS","response":"Updated slide 4!"}}"#;
        let evs = parse_agy_ndjson_line(nested_res);
        assert!(evs.iter().any(|e| matches!(
            e,
            ChatEvent::Finished { final_text: Some(t) } if t == "Updated slide 4!"
        )));

        let nested_err = r#"{"event":"result","result":{"status":"ERROR","error":"invalid model"}}"#;
        let evs = parse_agy_ndjson_line(nested_err);
        assert!(evs.iter().any(|e| matches!(e, ChatEvent::Error(e) if e == "invalid model")));
    }

    #[test]
    fn parses_claude_stream_json_events() {
        let delta = r#"{"type":"stream_event","session_id":"sess-42","event":{"type":"content_block_delta","delta":{"type":"text_delta","text":"Hello"}}}"#;
        let evs = parse_claude_ndjson_line(delta);
        assert!(evs.iter().any(|e| matches!(e, ChatEvent::SessionInit(id) if id == "sess-42")));
        assert!(evs.iter().any(|e| matches!(e, ChatEvent::TextDelta(t) if t == "Hello")));

        let done = r#"{"type":"result","is_error":false,"result":"All set."}"#;
        let evs = parse_claude_ndjson_line(done);
        assert!(evs.iter().any(|e| matches!(e, ChatEvent::Finished { final_text: Some(t) } if t == "All set.")));
    }
}
