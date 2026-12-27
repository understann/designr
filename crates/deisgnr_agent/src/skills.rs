use crate::providers::PromptContext;
use serde::{Deserialize, Serialize};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SkillSource {
    BuiltIn,
    Project,
    UserGlobal,
    Antigravity,
}

impl SkillSource {
    pub fn label(self) -> &'static str {
        match self {
            SkillSource::BuiltIn => "Built-in",
            SkillSource::Project => "Project",
            SkillSource::UserGlobal => "~/.designr",
            SkillSource::Antigravity => "Antigravity",
        }
    }
}

#[derive(Debug, Clone)]
pub struct Skill {
    pub id: String,
    pub name: String,
    pub description: String,
    pub source: SkillSource,
    pub path: Option<PathBuf>,
    pub body: String,
}

/// Future-ready plugin bundle manifest (`.deisgnr/plugins/<name>/plugin.json`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginManifest {
    pub name: String,
    #[serde(default)]
    pub version: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub skills: Vec<String>,
}

pub fn user_skills_dir() -> Option<PathBuf> {
    env::var_os("HOME").map(|h| PathBuf::from(h).join(".designr").join("skills"))
}

/// Built-in starter slide design skills always available in `deisgnr`.
pub fn builtin_skills() -> Vec<Skill> {
    vec![
        Skill {
            id: "editorial-deck".into(),
            name: "editorial-deck".into(),
            description: "Quiet / Apple Keynote minimal editorial typography & whitespace".into(),
            source: SkillSource::BuiltIn,
            path: None,
            body: "Design with generous 100–120px margins, bold tight-tracked SF Pro Display titles (76–96px), muted #737373 subtitles (28–32px), and at most 4–5 crisp elements per 1920x1080 slide.".into(),
        },
        Skill {
            id: "bento-metrics".into(),
            name: "bento-metrics".into(),
            description: "Crisp 3-card or 4-card Bento grid for metrics & product pillars".into(),
            source: SkillSource::BuiltIn,
            path: None,
            body: "Arrange a balanced Bento grid of rounded cards (corner_radius: 24, crisp 1.5px #E5E5E5 borders) with 1 high-contrast anchor card (#171717 fill, #FAFAFA text), bold KPI figures (72–84px), and concise 2-line captions.".into(),
        },
        Skill {
            id: "visual-story".into(),
            name: "visual-story".into(),
            description: "Photo-forward layouts pairing Arch/Circle/Squircle ImageFrames with assets/".into(),
            source: SkillSource::BuiltIn,
            path: None,
            body: "Lead with a large Canva-style ImageFrame (arch, rounded_rect, squircle, or circle) paired with an eyebrow badge, punchy 2-line headline, and concise editorial copy. Reference available images in assets/ when present.".into(),
        },
    ]
}

/// Discover skills from Built-in, Project `.deisgnr/skills/`, `~/.deisgnr/skills/`,
/// and shared Antigravity `~/.gemini/config/skills/`.
pub fn discover_skills(project_root: &Path) -> Vec<Skill> {
    let mut skills = builtin_skills();
    let mut seen: std::collections::HashSet<String> =
        skills.iter().map(|s| s.id.clone()).collect();

    let mut roots: Vec<(PathBuf, SkillSource)> = vec![
        (
            project_root.join(".designr").join("skills"),
            SkillSource::Project,
        ),
        (
            project_root.join(".deisgnr").join("skills"),
            SkillSource::Project,
        ),
    ];

    if let Some(home) = env::var_os("HOME") {
        let home = PathBuf::from(home);
        roots.push((home.join(".designr").join("skills"), SkillSource::UserGlobal));
        roots.push((home.join(".deisgnr").join("skills"), SkillSource::UserGlobal));
        roots.push((
            home.join(".gemini").join("config").join("skills"),
            SkillSource::Antigravity,
        ));
    }

    for (dir, source) in roots {
        for skill in scan_skills_dir(&dir, source) {
            if seen.insert(skill.id.clone()) {
                skills.push(skill);
            }
        }
    }

    skills
}

fn scan_skills_dir(dir: &Path, source: SkillSource) -> Vec<Skill> {
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for entry in entries.flatten() {
        let skill_md = entry.path().join("SKILL.md");
        if skill_md.is_file() {
            if let Ok(content) = fs::read_to_string(&skill_md) {
                let fallback_name = entry
                    .file_name()
                    .to_string_lossy()
                    .to_string();
                let skill = parse_skill_md(&content, &fallback_name, source, Some(skill_md));
                out.push(skill);
            }
        }
    }
    out.sort_by(|a, b| a.name.cmp(&b.name));
    out
}

pub fn parse_skill_md(
    content: &str,
    fallback_name: &str,
    source: SkillSource,
    path: Option<PathBuf>,
) -> Skill {
    let mut name = fallback_name.to_string();
    let mut description = String::new();
    let mut body = content.trim().to_string();

    if let Some(rest) = content.strip_prefix("---") {
        if let Some(end_idx) = rest.find("\n---") {
            let fm = &rest[..end_idx];
            body = rest[end_idx + 4..].trim().to_string();
            for line in fm.lines() {
                if let Some(v) = line.strip_prefix("name:") {
                    let v = v.trim().trim_matches('"').trim_matches('\'');
                    if !v.is_empty() {
                        name = v.to_string();
                    }
                } else if let Some(v) = line.strip_prefix("description:") {
                    let v = v.trim().trim_matches('"').trim_matches('\'');
                    if !v.is_empty() {
                        description = v.to_string();
                    }
                }
            }
        }
    }

    if description.is_empty() {
        description = body
            .lines()
            .find(|l| !l.trim().is_empty() && !l.trim().starts_with('#'))
            .unwrap_or("Custom skill")
            .trim()
            .chars()
            .take(80)
            .collect();
    }

    Skill {
        id: name.clone(),
        name,
        description,
        source,
        path,
        body,
    }
}

/// Build the structured prompt sent to `agy` / `claude` including slide context and attached skills.
pub fn build_chat_prompt(
    user_prompt: &str,
    ctx: &PromptContext,
    attached_skills: &[Skill],
) -> String {
    let sel = match &ctx.selected_element {
        Some((id, name)) => format!("Selected element: `{id}` ({name})."),
        None => "No specific element selected.".into(),
    };
    let assets = if ctx.available_assets.is_empty() {
        "No images in assets/ yet.".into()
    } else {
        format!("Local assets: {}.", ctx.available_assets.join(", "))
    };

    let mut skill_block = String::new();
    if !attached_skills.is_empty() {
        skill_block.push_str("\n\nActive Skills to follow:\n");
        for sk in attached_skills {
            // Inline the skill body directly so headless agents don't need an outside-workspace read_file call
            let snippet: String = sk.body.chars().take(6000).collect();
            if !snippet.is_empty() {
                skill_block.push_str(&format!("\n### Skill `/{}`\n{}\n", sk.name, snippet));
            } else {
                skill_block.push_str(&format!("- Skill `/{}`: {}\n", sk.name, sk.description));
            }
        }
    }

    format!(
        "You are designing slides inside designr. Edit `deck.designr.json` (or `deck.deisgnr.json` if present) directly using file-editing tools (`write_to_file` / `replace_file_content`) — do NOT run shell commands (`python3`, `bash`, `node`) unless explicitly asked. Follow `.designr/AGENT.md`, then reply concisely in plain prose summarizing what you changed.\nDeck: \"{}\" | Active slide #{}: `{}` ({}) | {} {}{}\n\nUser request: {}",
        ctx.deck_title,
        ctx.slide_index + 1,
        ctx.slide_id,
        ctx.slide_name,
        sel,
        assets,
        skill_block,
        user_prompt.trim()
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_skill_frontmatter_and_discovers_project_skills() {
        let dir = tempfile::tempdir().unwrap();
        let sk_dir = dir.path().join(".deisgnr/skills/brand-deck");
        fs::create_dir_all(&sk_dir).unwrap();
        fs::write(
            sk_dir.join("SKILL.md"),
            "---\nname: brand-deck\ndescription: Custom brand presentation rules\n---\nAlways use #3A85F7 accent.",
        )
        .unwrap();

        let skills = discover_skills(dir.path());
        assert!(skills.iter().any(|s| s.id == "editorial-deck" && s.source == SkillSource::BuiltIn));
        let found = skills.iter().find(|s| s.id == "brand-deck").unwrap();
        assert_eq!(found.description, "Custom brand presentation rules");
        assert_eq!(found.source, SkillSource::Project);
    }
}
