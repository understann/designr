use crate::model::Deck;
use crate::templates::starter_deck;
use anyhow::{Context, Result};
use sha2::{Digest, Sha256};
use std::fs;
use std::path::{Path, PathBuf};

pub const DECK_FILENAME: &str = "deck.designr.json";
pub const LEGACY_DECK_FILENAME: &str = "deck.deisgnr.json";
pub const ASSETS_DIR: &str = "assets";
pub const META_DIR: &str = ".designr";

const IMAGE_EXTENSIONS: &[&str] = &["png", "jpg", "jpeg", "webp", "gif", "svg"];

#[derive(Debug, Clone)]
pub struct ProjectHandle {
    pub root: PathBuf,
    last_saved_hash: Option<[u8; 32]>,
}

impl ProjectHandle {
    pub fn deck_path(&self) -> PathBuf {
        let primary = self.root.join(DECK_FILENAME);
        if primary.exists() {
            return primary;
        }
        let legacy = self.root.join(LEGACY_DECK_FILENAME);
        if legacy.exists() {
            return legacy;
        }
        primary
    }

    pub fn assets_dir(&self) -> PathBuf {
        self.root.join(ASSETS_DIR)
    }

    pub fn meta_dir(&self) -> PathBuf {
        self.root.join(META_DIR)
    }

    /// Open an existing project folder or initialize a fresh starter deck in it.
    pub fn open_or_create(root: impl AsRef<Path>) -> Result<(Self, Deck)> {
        let root = root.as_ref().to_path_buf();
        fs::create_dir_all(&root).with_context(|| format!("create project dir {:?}", root))?;
        fs::create_dir_all(root.join(ASSETS_DIR))?;
        fs::create_dir_all(root.join(META_DIR))?;

        let mut handle = Self {
            root,
            last_saved_hash: None,
        };

        let deck = if handle.deck_path().exists() {
            handle.load()?
        } else {
            let deck = starter_deck();
            handle.save(&deck)?;
            deck
        };

        handle.write_agent_guide()?;
        Ok((handle, deck))
    }

    pub fn load(&mut self) -> Result<Deck> {
        let bytes = fs::read(self.deck_path())
            .with_context(|| format!("read {:?}", self.deck_path()))?;
        let hash = sha256_bytes(&bytes);
        let deck: Deck = serde_json::from_slice(&bytes)
            .with_context(|| format!("parse {:?}", self.deck_path()))?;
        self.last_saved_hash = Some(hash);
        Ok(deck)
    }

    /// Atomic write (temp file + rename) and records content hash to ignore self-write FSEvents.
    pub fn save(&mut self, deck: &Deck) -> Result<()> {
        let json = serde_json::to_vec_pretty(deck)?;
        let hash = sha256_bytes(&json);
        let tmp = self.root.join(".deck.designr.json.tmp");
        fs::write(&tmp, &json)?;
        fs::rename(&tmp, self.deck_path())?;
        self.last_saved_hash = Some(hash);
        Ok(())
    }

    /// Lightweight stat fingerprint of the active deck file (`deck.designr.json` or legacy `deck.deisgnr.json`)
    /// used as a fallback poll alongside FSEvents.
    pub fn disk_fingerprint(&self) -> Option<(PathBuf, u64, std::time::SystemTime)> {
        let path = self.deck_path();
        let meta = fs::metadata(&path).ok()?;
        let modified = meta.modified().ok()?;
        Some((path, meta.len(), modified))
    }

    /// Lightweight stat timestamp of the `assets/` folder for detecting externally added/removed images.
    pub fn assets_mtime(&self) -> Option<std::time::SystemTime> {
        fs::metadata(self.assets_dir()).ok()?.modified().ok()
    }

    /// Returns `Ok(Some(deck))` only if the on-disk file changed externally (hash differs from last save/load).
    pub fn reload_if_externally_changed(&mut self) -> Result<Option<Deck>> {
        let path = self.deck_path();
        if !path.exists() {
            return Ok(None);
        }
        let bytes = fs::read(&path)?;
        let hash = sha256_bytes(&bytes);
        if self.last_saved_hash == Some(hash) {
            return Ok(None);
        }
        let deck: Deck = serde_json::from_slice(&bytes)?;
        self.last_saved_hash = Some(hash);
        Ok(Some(deck))
    }

    /// Copies a local image into `assets/` (deduplicating filename if needed) and returns its relative path `assets/<file>`.
    pub fn import_local_image(&self, source: &Path) -> Result<String> {
        fs::create_dir_all(self.assets_dir())?;
        // If already inside project root, just return relative path
        if let Ok(rel) = source.strip_prefix(&self.root) {
            return Ok(rel.to_string_lossy().replace('\\', "/"));
        }

        let file_name = source
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("image.png");
        let stem = Path::new(file_name)
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("image");
        let ext = Path::new(file_name)
            .extension()
            .and_then(|s| s.to_str())
            .unwrap_or("png");

        let mut target = self.assets_dir().join(file_name);
        let mut counter = 1u32;
        while target.exists() {
            target = self.assets_dir().join(format!("{stem}-{counter}.{ext}"));
            counter += 1;
        }
        fs::copy(source, &target)
            .with_context(|| format!("copy image {:?} to {:?}", source, target))?;

        let rel = target.strip_prefix(&self.root).unwrap_or(&target);
        Ok(rel.to_string_lossy().replace('\\', "/"))
    }

    /// Resolve a deck image `src` (relative to project root or absolute) to a local `PathBuf`.
    pub fn resolve_asset_path(&self, src: &str) -> PathBuf {
        let p = PathBuf::from(src);
        if p.is_absolute() {
            p
        } else {
            self.root.join(p)
        }
    }

    pub fn write_agent_guide(&self) -> Result<()> {
        fs::create_dir_all(self.meta_dir())?;
        let guide = r##"# designr — AI Agent Co-Editing Guide

This folder is a live **designr** presentation project.
When you edit `deck.designr.json` (or legacy `deck.deisgnr.json`), the open **designr** Mac app hot-reloads your changes immediately.

## File Layout
- `deck.designr.json` — Scene graph (`1920 × 1080` logical coordinates by default).
- `assets/` — Local images referenced by relative paths (e.g. `"assets/hero.png"`).

## Element Types (`kind.type`)
1. `text`: `{ "type": "text", "content", "font_family", "font_size", "font_weight", "color", "align", "line_height", "letter_spacing" }`
2. `image_frame`: `{ "type": "image_frame", "mask": "rounded_rect" | "circle" | "arch" | "squircle" | "pill" | "rect", "src": "assets/..." | null, "fit": "cover" | "contain", "focal_x": 0.5, "focal_y": 0.5, "zoom": 1.0, "corner_radius": 24, "border": { "color": "#E5E5E5", "width": 2 }, "placeholder_label": "..." }`
3. `shape`: `{ "type": "shape", "shape": "rect" | "ellipse" | "line" | "pill", "fill": { "type": "solid", "color": "#F5F5F5" } | { "type": "linear_gradient", "from": "#...", "to": "#...", "angle_deg": 135 }, "stroke": { "color": "#...", "width": 1.5 } | null, "corner_radius": 20 }`
4. `badge`: `{ "type": "badge", "label", "bg", "fg", "border", "radius" }`

## Design Guidelines for Beautiful Slides
- Edit `deck.designr.json` (or `deck.deisgnr.json` if present) directly using file tools (`write_to_file` / `replace_file_content`); avoid shell scripts (`python3`, `bash`, etc.).
- Keep generous whitespace (80–120px outer margins on `1920 × 1080`).
- Use clear typographic hierarchy: Display `72–96px` (weight `700`), Subtitle `28–34px` (`#737373`), Body `24–28px`, Eyebrow/Badge `18–20px`.
- Prefer Canva-style `image_frame` elements (`arch`, `rounded_rect`, `circle`, `squircle`) paired with editorial copy rather than dense text walls.
- Always keep valid JSON and unique `id`s per slide/element.
"##;
        fs::write(self.meta_dir().join("AGENT.md"), guide)?;
        Ok(())
    }
}

/// List local image files in a directory (sorted alphabetically, non-recursive).
pub fn list_local_images(dir: &Path) -> Vec<PathBuf> {
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut files: Vec<PathBuf> = entries
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            p.is_file()
                && p.extension()
                    .and_then(|e| e.to_str())
                    .is_some_and(|ext| IMAGE_EXTENSIONS.contains(&ext.to_ascii_lowercase().as_str()))
        })
        .collect();
    files.sort();
    files
}

fn sha256_bytes(bytes: &[u8]) -> [u8; 32] {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    hasher.finalize().into()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Slide;
    use uuid::Uuid;

    fn temp_project_dir(label: &str) -> PathBuf {
        std::env::temp_dir().join(format!("designr-storage-{label}-{}", Uuid::new_v4()))
    }

    #[test]
    fn external_edit_reloads_deck_and_ignores_self_save() {
        let dir = temp_project_dir("reload");
        let (mut handle, mut deck) = ProjectHandle::open_or_create(&dir).expect("create project");

        // Self-save should not report an external change
        deck.title = "Self Saved".into();
        handle.save(&deck).expect("save");
        assert!(handle.reload_if_externally_changed().expect("check").is_none());

        let orig_slides = deck.slides.len();

        // External write to deck.designr.json should reload
        let mut external_deck = deck.clone();
        external_deck.title = "Edited by External AI".into();
        external_deck.slides.push(Slide::blank("Slide 2"));
        fs::write(
            dir.join(DECK_FILENAME),
            serde_json::to_vec_pretty(&external_deck).expect("serialize"),
        )
        .expect("external write");

        let reloaded = handle
            .reload_if_externally_changed()
            .expect("reload")
            .expect("external change detected");
        assert_eq!(reloaded.title, "Edited by External AI");
        assert_eq!(reloaded.slides.len(), orig_slides + 1);

        // Subsequent check without changes returns None
        assert!(handle.reload_if_externally_changed().expect("recheck").is_none());

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn legacy_filename_external_edit_reloads() {
        let dir = temp_project_dir("legacy");
        fs::create_dir_all(&dir).expect("mkdir");
        let initial = Deck::new("Legacy Initial");
        fs::write(
            dir.join(LEGACY_DECK_FILENAME),
            serde_json::to_vec_pretty(&initial).expect("serialize"),
        )
        .expect("write legacy");

        let (mut handle, deck) = ProjectHandle::open_or_create(&dir).expect("open legacy");
        assert_eq!(deck.title, "Legacy Initial");
        assert_eq!(handle.deck_path(), dir.join(LEGACY_DECK_FILENAME));

        let updated = Deck::new("Legacy Updated");
        fs::write(
            dir.join(LEGACY_DECK_FILENAME),
            serde_json::to_vec_pretty(&updated).expect("serialize"),
        )
        .expect("write legacy update");

        let reloaded = handle
            .reload_if_externally_changed()
            .expect("reload legacy")
            .expect("legacy change detected");
        assert_eq!(reloaded.title, "Legacy Updated");

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn partial_write_error_recovers_on_subsequent_valid_write() {
        let dir = temp_project_dir("partial");
        let (mut handle, mut deck) = ProjectHandle::open_or_create(&dir).expect("create");

        // Simulate truncated mid-write JSON
        fs::write(dir.join(DECK_FILENAME), b"{\"title\": \"Incomplete").expect("partial write");
        assert!(handle.reload_if_externally_changed().is_err());

        // Complete the write; hash was not overwritten so reload must still succeed
        deck.title = "Recovered After Partial Write".into();
        fs::write(
            dir.join(DECK_FILENAME),
            serde_json::to_vec_pretty(&deck).expect("serialize"),
        )
        .expect("complete write");

        let reloaded = handle
            .reload_if_externally_changed()
            .expect("reload after recovery")
            .expect("change still detected");
        assert_eq!(reloaded.title, "Recovered After Partial Write");

        let _ = fs::remove_dir_all(&dir);
    }
}
