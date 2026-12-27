use serde::{Deserialize, Serialize};
use std::env;
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AgentKind {
    ClaudeCode,
    Codex,
    Antigravity,
    Shell,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EffortOption {
    pub id: &'static str,
    pub label: &'static str,
    pub cli_model: Option<&'static str>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ModelFamily {
    pub id: &'static str,
    pub label: &'static str,
    pub badge: Option<&'static str>,
    pub default_effort_id: &'static str,
    pub efforts: &'static [EffortOption],
}

const AGY_NEON_EFFORTS: &[EffortOption] = &[
    EffortOption { id: "low", label: "Low", cli_model: Some("gemini-4-neon-low") },
    EffortOption { id: "medium", label: "Medium", cli_model: Some("gemini-4-neon-medium") },
    EffortOption { id: "high", label: "High", cli_model: Some("gemini-4-neon-high") },
    EffortOption { id: "xhigh", label: "Extra", cli_model: Some("gemini-4-neon-xhigh") },
];

const AGY_CARBON_EFFORTS: &[EffortOption] = &[
    EffortOption { id: "low", label: "Low", cli_model: Some("gemini-4-carbon-low") },
    EffortOption { id: "medium", label: "Medium", cli_model: Some("gemini-4-carbon-medium") },
    EffortOption { id: "high", label: "High", cli_model: Some("gemini-4-carbon-high") },
];

const AGY_HELIUM_EFFORTS: &[EffortOption] = &[
    EffortOption { id: "low", label: "Low", cli_model: Some("gemini-helium-low") },
    EffortOption { id: "medium", label: "Medium", cli_model: Some("gemini-helium-medium") },
    EffortOption { id: "high", label: "High", cli_model: Some("gemini-helium-high") },
    EffortOption { id: "xhigh", label: "Extra", cli_model: Some("gemini-helium-xhigh") },
];

const AGY_HYDROGEN_EFFORTS: &[EffortOption] = &[
    EffortOption { id: "low", label: "Low", cli_model: Some("gemini-4-hydrogen-low") },
    EffortOption { id: "medium", label: "Medium", cli_model: Some("gemini-4-hydrogen-medium") },
    EffortOption { id: "high", label: "High", cli_model: Some("gemini-4-hydrogen-high") },
    EffortOption { id: "xhigh", label: "Extra", cli_model: Some("gemini-4-hydrogen-xhigh") },
];

const AGY_ORCH_EFFORTS: &[EffortOption] = &[
    EffortOption { id: "neon", label: "Gemini Neon High", cli_model: Some("gemini-pro-orchestrator-neon") },
    EffortOption { id: "carbon", label: "Gemini Carbon", cli_model: Some("gemini-pro-orchestrator") },
];

const AGY_OPUS_EFFORTS: &[EffortOption] = &[
    EffortOption { id: "low", label: "Low", cli_model: Some("claude-opus-5-5-low") },
    EffortOption { id: "medium", label: "Medium", cli_model: Some("claude-opus-5-5-medium") },
    EffortOption { id: "high", label: "High", cli_model: Some("claude-opus-5-5-high") },
];

const AGY_SONNET_EFFORTS: &[EffortOption] = &[
    EffortOption { id: "low", label: "Low", cli_model: Some("claude-sonnet-5-5-low") },
    EffortOption { id: "medium", label: "Medium", cli_model: Some("claude-sonnet-5-5-medium") },
    EffortOption { id: "high", label: "High", cli_model: Some("claude-sonnet-5-5-high") },
];

const AGY_FAMILIES: &[ModelFamily] = &[
    ModelFamily { id: "neon", label: "Gemini Neon", badge: Some("New"), default_effort_id: "medium", efforts: AGY_NEON_EFFORTS },
    ModelFamily { id: "carbon", label: "Gemini Carbon", badge: None, default_effort_id: "medium", efforts: AGY_CARBON_EFFORTS },
    ModelFamily { id: "helium", label: "Gemini Helium", badge: Some("New"), default_effort_id: "medium", efforts: AGY_HELIUM_EFFORTS },
    ModelFamily { id: "hydrogen", label: "Gemini Hydrogen", badge: None, default_effort_id: "medium", efforts: AGY_HYDROGEN_EFFORTS },
    ModelFamily { id: "orchestrator", label: "Orchestrator", badge: Some("New"), default_effort_id: "neon", efforts: AGY_ORCH_EFFORTS },
    ModelFamily { id: "claude-opus", label: "Claude Opus 5.5", badge: None, default_effort_id: "medium", efforts: AGY_OPUS_EFFORTS },
    ModelFamily { id: "claude-sonnet", label: "Claude Sonnet 5.5", badge: None, default_effort_id: "medium", efforts: AGY_SONNET_EFFORTS },
];

const CLAUDE_FAMILIES: &[ModelFamily] = &[
    ModelFamily {
        id: "sonnet",
        label: "Claude Sonnet",
        badge: None,
        default_effort_id: "default",
        efforts: &[EffortOption { id: "default", label: "Default", cli_model: Some("sonnet") }],
    },
    ModelFamily {
        id: "opus",
        label: "Claude Opus",
        badge: None,
        default_effort_id: "default",
        efforts: &[EffortOption { id: "default", label: "Default", cli_model: Some("opus") }],
    },
    ModelFamily {
        id: "haiku",
        label: "Claude Haiku",
        badge: None,
        default_effort_id: "default",
        efforts: &[EffortOption { id: "default", label: "Default", cli_model: Some("haiku") }],
    },
];

const CODEX_FAMILIES: &[ModelFamily] = &[
    ModelFamily {
        id: "o4-mini",
        label: "o4-mini",
        badge: None,
        default_effort_id: "medium",
        efforts: &[
            EffortOption { id: "low", label: "Low", cli_model: Some("o4-mini") },
            EffortOption { id: "medium", label: "Medium", cli_model: Some("o4-mini") },
            EffortOption { id: "high", label: "High", cli_model: Some("o4-mini") },
        ],
    },
    ModelFamily {
        id: "o3",
        label: "o3",
        badge: None,
        default_effort_id: "medium",
        efforts: &[
            EffortOption { id: "low", label: "Low", cli_model: Some("o3") },
            EffortOption { id: "medium", label: "Medium", cli_model: Some("o3") },
            EffortOption { id: "high", label: "High", cli_model: Some("o3") },
        ],
    },
];

const SHELL_FAMILIES: &[ModelFamily] = &[ModelFamily {
    id: "zsh",
    label: "Local Shell",
    badge: None,
    default_effort_id: "zsh",
    efforts: &[EffortOption { id: "zsh", label: "zsh", cli_model: None }],
}];

impl AgentKind {
    pub fn all() -> &'static [AgentKind] {
        &[
            AgentKind::Antigravity,
            AgentKind::ClaudeCode,
            AgentKind::Codex,
            AgentKind::Shell,
        ]
    }

    pub fn model_families(self) -> &'static [ModelFamily] {
        match self {
            AgentKind::Antigravity => AGY_FAMILIES,
            AgentKind::ClaudeCode => CLAUDE_FAMILIES,
            AgentKind::Codex => CODEX_FAMILIES,
            AgentKind::Shell => SHELL_FAMILIES,
        }
    }

    pub fn default_selection(self) -> (&'static str, &'static str) {
        let fam = &self.model_families()[0];
        (fam.id, fam.default_effort_id)
    }

    pub fn selection_display(self, family_id: &str, effort_id: &str) -> (String, String) {
        let fam = self
            .model_families()
            .iter()
            .find(|f| f.id == family_id)
            .unwrap_or(&self.model_families()[0]);
        let eff = fam
            .efforts
            .iter()
            .find(|e| e.id == effort_id)
            .unwrap_or(&fam.efforts[0]);
        (fam.label.to_string(), eff.label.to_string())
    }

    pub fn cli_args_for_selection(self, family_id: &str, effort_id: &str) -> Vec<String> {
        let Some(fam) = self.model_families().iter().find(|f| f.id == family_id) else {
            return Vec::new();
        };
        let Some(eff) = fam.efforts.iter().find(|e| e.id == effort_id) else {
            return Vec::new();
        };
        match eff.cli_model {
            Some(val) => vec!["--model".into(), val.into()],
            None => Vec::new(),
        }
    }

    pub fn display_name(self) -> &'static str {
        match self {
            AgentKind::ClaudeCode => "Claude Code",
            AgentKind::Codex => "Codex CLI",
            AgentKind::Antigravity => "Antigravity (agy)",
            AgentKind::Shell => "Local Shell",
        }
    }

    pub fn short_name(self) -> &'static str {
        match self {
            AgentKind::ClaudeCode => "Claude",
            AgentKind::Codex => "Codex",
            AgentKind::Antigravity => "agy",
            AgentKind::Shell => "Shell",
        }
    }

    pub fn default_binary(self) -> &'static str {
        match self {
            AgentKind::ClaudeCode => "claude",
            AgentKind::Codex => "codex",
            AgentKind::Antigravity => "agy",
            AgentKind::Shell => "/bin/zsh",
        }
    }
}

#[derive(Debug, Clone)]
pub struct AgentProvider {
    pub kind: AgentKind,
    pub binary_path: Option<PathBuf>,
    pub version: Option<String>,
    pub verified: bool,
    pub args: Vec<String>,
}

impl AgentProvider {
    pub fn is_installed(&self) -> bool {
        self.binary_path.is_some()
    }

    pub fn status_label(&self) -> String {
        if let Some(ver) = &self.version {
            format!("Verified · {ver}")
        } else if self.is_installed() {
            "Installed".into()
        } else {
            format!("`{}` not found on PATH", self.kind.default_binary())
        }
    }
}

/// Discover installed agent CLIs across PATH, Homebrew, and Antigravity macOS bin dirs,
/// and run a lightweight `--version` verification check.
pub fn detect_providers() -> Vec<AgentProvider> {
    AgentKind::all()
        .iter()
        .copied()
        .map(|kind| {
            let binary_path = find_binary(kind.default_binary());
            let (verified, version) = match &binary_path {
                Some(path) => verify_binary(kind, path),
                None => (false, None),
            };
            AgentProvider {
                kind,
                binary_path,
                version,
                verified,
                args: Vec::new(),
            }
        })
        .collect()
}

fn verify_binary(kind: AgentKind, path: &Path) -> (bool, Option<String>) {
    if kind == AgentKind::Shell {
        return (path.is_file(), Some("zsh".into()));
    }
    let output = Command::new(path).arg("--version").output();
    match output {
        Ok(out) if out.status.success() => {
            let stdout = String::from_utf8_lossy(&out.stdout);
            let stderr = String::from_utf8_lossy(&out.stderr);
            let raw = if !stdout.trim().is_empty() {
                stdout.trim()
            } else {
                stderr.trim()
            };
            let first_line = raw.lines().next().unwrap_or("ok").trim();
            let short: String = first_line.chars().take(42).collect();
            (true, Some(short))
        }
        Ok(_) => (false, None),
        Err(_) => (false, None),
    }
}

pub fn candidate_search_dirs() -> Vec<PathBuf> {
    let mut search_dirs: Vec<PathBuf> = env::var_os("PATH")
        .map(|paths| env::split_paths(&paths).collect())
        .unwrap_or_default();

    for extra in ["/opt/homebrew/bin", "/usr/local/bin", "/usr/bin", "/bin"] {
        let ep = PathBuf::from(extra);
        if !search_dirs.contains(&ep) {
            search_dirs.push(ep);
        }
    }
    if let Some(home) = env::var_os("HOME") {
        let home = PathBuf::from(home);
        for rel in [
            ".gemini/antigravity/bin",
            "Library/Application Support/Antigravity/bin",
            ".local/bin",
            ".npm-global/bin",
            ".bun/bin",
            ".cargo/bin",
        ] {
            let ep = home.join(rel);
            if !search_dirs.contains(&ep) {
                search_dirs.push(ep);
            }
        }
    }
    search_dirs
}

fn find_binary(name: &str) -> Option<PathBuf> {
    let p = Path::new(name);
    if p.is_absolute() && p.is_file() {
        return Some(p.to_path_buf());
    }
    for dir in candidate_search_dirs() {
        let candidate = dir.join(name);
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    None
}

#[derive(Debug, Clone)]
pub struct PromptContext {
    pub deck_title: String,
    pub slide_index: usize,
    pub slide_name: String,
    pub slide_id: String,
    pub selected_element: Option<(String, String)>,
    pub available_assets: Vec<String>,
}

/// Builds a concise, agent-ready prompt referencing `deck.deisgnr.json` and active selection.
pub fn build_contextual_prompt(user_prompt: &str, ctx: &PromptContext) -> String {
    let sel = match &ctx.selected_element {
        Some((id, name)) => format!("Selected element: `{id}` ({name})."),
        None => "No specific element selected (feel free to edit the slide layout).".into(),
    };
    let assets = if ctx.available_assets.is_empty() {
        "No images in assets/ yet.".into()
    } else {
        format!("Local assets: {}.", ctx.available_assets.join(", "))
    };
    format!(
        "Edit `deck.designr.json` (or `deck.deisgnr.json` if present) directly (follow `.designr/AGENT.md`). Deck: \"{}\". Active slide #{}: `{}` ({}). {} {} Task: {}",
        ctx.deck_title,
        ctx.slide_index + 1,
        ctx.slide_id,
        ctx.slide_name,
        sel,
        assets,
        user_prompt.trim()
    )
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UsageQuota {
    pub group: String,
    pub window: String,
    pub percent_remaining: u8,
    pub resets_at: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CliUsageReport {
    pub kind: AgentKind,
    pub installed: bool,
    pub connected: bool,
    pub status_label: String,
    pub subtitle: Option<String>,
    pub quotas: Vec<UsageQuota>,
    pub metrics: Vec<(String, String)>,
    pub error: Option<String>,
}

/// Parse TSV output from `agy usage`.
pub fn parse_agy_usage(raw: &str) -> Vec<UsageQuota> {
    let mut out = Vec::new();
    for line in raw.lines() {
        let parts: Vec<&str> = line.split('\t').map(str::trim).collect();
        if parts.len() >= 3 {
            let pct = parts[2]
                .trim_end_matches('%')
                .parse::<u8>()
                .unwrap_or(0)
                .min(100);
            let resets_at = parts.get(3).copied().unwrap_or("").to_string();
            out.push(UsageQuota {
                group: parts[0].to_string(),
                window: parts[1].to_string(),
                percent_remaining: pct,
                resets_at,
            });
        }
    }
    out
}

/// Query live model credit/quota usage from `agy usage`.
pub fn fetch_agy_usage() -> anyhow::Result<Vec<UsageQuota>> {
    let Some(bin) = find_binary("agy") else {
        anyhow::bail!("`agy` CLI not installed on PATH.");
    };
    let out = Command::new(bin).arg("usage").output()?;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr);
        anyhow::bail!("{}", err.trim());
    }
    let stdout = String::from_utf8_lossy(&out.stdout);
    Ok(parse_agy_usage(&stdout))
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClaudeAuthInfo {
    pub logged_in: bool,
    pub auth_method: String,
    pub api_provider: String,
}

pub fn parse_claude_auth_status(raw: &str) -> Option<ClaudeAuthInfo> {
    let v: serde_json::Value = serde_json::from_str(raw.trim()).ok()?;
    Some(ClaudeAuthInfo {
        logged_in: v.get("loggedIn").and_then(|x| x.as_bool()).unwrap_or(false),
        auth_method: v
            .get("authMethod")
            .and_then(|x| x.as_str())
            .unwrap_or("none")
            .to_string(),
        api_provider: v
            .get("apiProvider")
            .and_then(|x| x.as_str())
            .unwrap_or("unknown")
            .to_string(),
    })
}

fn fetch_agy_report() -> CliUsageReport {
    let Some(bin) = find_binary("agy") else {
        return CliUsageReport {
            kind: AgentKind::Antigravity,
            installed: false,
            connected: false,
            status_label: "Not installed".into(),
            subtitle: Some("Install Antigravity CLI (`agy`) to view live model quotas.".into()),
            quotas: Vec::new(),
            metrics: Vec::new(),
            error: None,
        };
    };

    match Command::new(bin).arg("usage").output() {
        Ok(out) if out.status.success() => {
            let stdout = String::from_utf8_lossy(&out.stdout);
            let quotas = parse_agy_usage(&stdout);
            CliUsageReport {
                kind: AgentKind::Antigravity,
                installed: true,
                connected: !quotas.is_empty(),
                status_label: if quotas.is_empty() {
                    "Signed out".into()
                } else {
                    "Connected".into()
                },
                subtitle: Some("Live model quotas from `agy usage`.".into()),
                quotas,
                metrics: Vec::new(),
                error: None,
            }
        }
        Ok(out) => {
            let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
            CliUsageReport {
                kind: AgentKind::Antigravity,
                installed: true,
                connected: false,
                status_label: "Auth required".into(),
                subtitle: Some("Run `agy login` in Terminal to connect your account.".into()),
                quotas: Vec::new(),
                metrics: Vec::new(),
                error: if err.is_empty() { None } else { Some(err) },
            }
        }
        Err(e) => CliUsageReport {
            kind: AgentKind::Antigravity,
            installed: true,
            connected: false,
            status_label: "Error".into(),
            subtitle: None,
            quotas: Vec::new(),
            metrics: Vec::new(),
            error: Some(e.to_string()),
        },
    }
}

fn fetch_claude_report() -> CliUsageReport {
    let Some(bin) = find_binary("claude") else {
        return CliUsageReport {
            kind: AgentKind::ClaudeCode,
            installed: false,
            connected: false,
            status_label: "Not installed".into(),
            subtitle: Some("Install Claude Code CLI (`claude`) to track usage here.".into()),
            quotas: Vec::new(),
            metrics: Vec::new(),
            error: None,
        };
    };

    let mut metrics = Vec::new();
    if let Some(home) = env::var_os("HOME") {
        let hist = PathBuf::from(&home).join(".claude").join("history.jsonl");
        if let Ok(content) = std::fs::read_to_string(&hist) {
            let count = content.lines().filter(|l| !l.trim().is_empty()).count();
            metrics.push(("Local Prompts Recorded".into(), count.to_string()));
        }
        let proj_dir = PathBuf::from(&home).join(".claude").join("projects");
        if let Ok(rd) = std::fs::read_dir(&proj_dir) {
            let proj_count = rd.flatten().count();
            metrics.push(("Tracked Workspaces".into(), proj_count.to_string()));
        }
    }

    match Command::new(bin).args(["auth", "status"]).output() {
        Ok(out) => {
            let stdout = String::from_utf8_lossy(&out.stdout);
            if let Some(info) = parse_claude_auth_status(&stdout) {
                metrics.insert(0, ("Auth Method".into(), info.auth_method.clone()));
                metrics.insert(1, ("API Provider".into(), info.api_provider.clone()));
                CliUsageReport {
                    kind: AgentKind::ClaudeCode,
                    installed: true,
                    connected: info.logged_in,
                    status_label: if info.logged_in {
                        "Connected".into()
                    } else {
                        "Not signed in".into()
                    },
                    subtitle: Some(if info.logged_in {
                        "Authenticated via `claude auth status`. Quota limits are managed inside Claude Code (`/usage`).".into()
                    } else {
                        "Run `claude auth login` in Terminal to connect your Anthropic account.".into()
                    }),
                    quotas: Vec::new(),
                    metrics,
                    error: None,
                }
            } else {
                CliUsageReport {
                    kind: AgentKind::ClaudeCode,
                    installed: true,
                    connected: false,
                    status_label: "Unknown".into(),
                    subtitle: Some("Run `claude auth login` to authenticate Claude Code.".into()),
                    quotas: Vec::new(),
                    metrics,
                    error: None,
                }
            }
        }
        Err(e) => CliUsageReport {
            kind: AgentKind::ClaudeCode,
            installed: true,
            connected: false,
            status_label: "Error".into(),
            subtitle: None,
            quotas: Vec::new(),
            metrics,
            error: Some(e.to_string()),
        },
    }
}

fn fetch_codex_report() -> CliUsageReport {
    let installed = find_binary("codex").is_some();
    let mut metrics = Vec::new();
    let mut has_auth = false;

    if let Some(home) = env::var_os("HOME") {
        let codex_dir = PathBuf::from(home).join(".codex");
        if codex_dir.join("auth.json").is_file() {
            has_auth = true;
            metrics.push(("Local Auth File".into(), "~/.codex/auth.json".into()));
        }
        if let Ok(rd) = std::fs::read_dir(codex_dir.join("archived_sessions")) {
            let count = rd.flatten().count();
            metrics.push(("Archived Sessions".into(), count.to_string()));
        }
    }

    if !installed {
        return CliUsageReport {
            kind: AgentKind::Codex,
            installed: false,
            connected: false,
            status_label: "Not installed".into(),
            subtitle: Some(
                "Install OpenAI Codex CLI (`npm i -g @openai/codex`) to use and track Codex here."
                    .into(),
            ),
            quotas: Vec::new(),
            metrics,
            error: None,
        };
    }

    CliUsageReport {
        kind: AgentKind::Codex,
        installed: true,
        connected: has_auth,
        status_label: if has_auth {
            "Connected".into()
        } else {
            "Not signed in".into()
        },
        subtitle: Some(if has_auth {
            "Codex CLI is installed and authenticated locally.".into()
        } else {
            "Run `codex login` in Terminal to connect your OpenAI account.".into()
        }),
        quotas: Vec::new(),
        metrics,
        error: None,
    }
}

/// Query usage & auth status separately for each AI agent CLI (`agy`, `claude`, `codex`).
pub fn fetch_all_cli_usage() -> Vec<CliUsageReport> {
    vec![
        fetch_agy_report(),
        fetch_claude_report(),
        fetch_codex_report(),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn search_dirs_include_antigravity_paths() {
        let dirs = candidate_search_dirs();
        assert!(dirs.iter().any(|d| d.ends_with(".gemini/antigravity/bin")));
    }

    #[test]
    fn detect_providers_covers_all_four_kinds() {
        let list = detect_providers();
        assert_eq!(list.len(), 4);
        let shell = list.iter().find(|p| p.kind == AgentKind::Shell).unwrap();
        assert!(shell.verified);
    }

    #[test]
    fn parses_agy_usage_tsv() {
        let sample = "Gemini Models\tWeekly Limit Remaining\t64%\t2026-12-30T04:48:10Z\nClaude and GPT models\tFive Hour Limit Remaining\t96%\t2026-12-27T12:55:47Z\n";
        let quotas = parse_agy_usage(sample);
        assert_eq!(quotas.len(), 2);
        assert_eq!(quotas[0].group, "Gemini Models");
        assert_eq!(quotas[0].percent_remaining, 64);
        assert_eq!(quotas[1].percent_remaining, 96);
    }

    #[test]
    fn parses_claude_auth_status() {
        let sample = r#"{"loggedIn":false,"authMethod":"none","apiProvider":"firstParty"}"#;
        let info = parse_claude_auth_status(sample).expect("parse claude auth");
        assert!(!info.logged_in);
        assert_eq!(info.auth_method, "none");
        assert_eq!(info.api_provider, "firstParty");
    }
}
