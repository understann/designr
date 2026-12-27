use crate::model::Deck;
use crate::storage::{DECK_FILENAME, LEGACY_DECK_FILENAME};
use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct RecentEntry {
    pub path: PathBuf,
    pub title: String,
    pub slide_count: usize,
    pub updated_unix: u64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RecentStore {
    pub entries: Vec<RecentEntry>,
}

impl RecentStore {
    pub fn store_path() -> Option<PathBuf> {
        env::var_os("HOME").map(|h| PathBuf::from(h).join(".designr").join("recents.json"))
    }

    fn legacy_store_path() -> Option<PathBuf> {
        env::var_os("HOME").map(|h| PathBuf::from(h).join(".deisgnr").join("recents.json"))
    }

    pub fn load_from(path: &Path) -> Self {
        let Ok(bytes) = fs::read(path) else {
            return Self::default();
        };
        serde_json::from_slice(&bytes).unwrap_or_default()
    }

    pub fn save_to(&self, path: &Path) -> Result<()> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let json = serde_json::to_vec_pretty(self)?;
        fs::write(path, json)?;
        Ok(())
    }

    pub fn load() -> Self {
        let mut store = Self::store_path()
            .filter(|p| p.is_file())
            .or_else(|| Self::legacy_store_path().filter(|p| p.is_file()))
            .map(|p| Self::load_from(&p))
            .unwrap_or_default();
        store.prune_missing();

        // Seed default ~/Documents/deisgnr-starter if it exists and isn't tracked yet
        if let Some(home) = env::var_os("HOME") {
            let starter = PathBuf::from(home).join("Documents").join("deisgnr-starter");
            let deck_file = if starter.join(DECK_FILENAME).is_file() {
                Some(starter.join(DECK_FILENAME))
            } else if starter.join(LEGACY_DECK_FILENAME).is_file() {
                Some(starter.join(LEGACY_DECK_FILENAME))
            } else {
                None
            };
            if let Some(deck_file) = deck_file {
                if !store.entries.iter().any(|e| e.path == starter) {
                    if let Ok(bytes) = fs::read(deck_file) {
                        if let Ok(deck) = serde_json::from_slice::<Deck>(&bytes) {
                            store.record_project(&starter, &deck);
                            let _ = store.save();
                        }
                    }
                }
            }
        }
        store
    }

    pub fn save(&self) -> Result<()> {
        if let Some(p) = Self::store_path() {
            self.save_to(&p)?;
        }
        Ok(())
    }

    pub fn record_project(&mut self, project_root: &Path, deck: &Deck) {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        self.entries.retain(|e| e.path != project_root);
        self.entries.insert(
            0,
            RecentEntry {
                path: project_root.to_path_buf(),
                title: deck.title.clone(),
                slide_count: deck.slides.len(),
                updated_unix: now,
            },
        );
        self.entries.truncate(24);
    }

    pub fn remove(&mut self, project_root: &Path) {
        self.entries.retain(|e| e.path != project_root);
    }

    pub fn prune_missing(&mut self) {
        self.entries.retain(|e| {
            e.path.join(DECK_FILENAME).is_file() || e.path.join(LEGACY_DECK_FILENAME).is_file()
        });
    }
}

/// Generate a unique new project directory under `base_dir` (e.g. `~/Documents/deisgnr/untitled-deck`).
pub fn create_new_project_dir(base_dir: &Path, title: &str) -> PathBuf {
    let slug: String = title
        .to_ascii_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect::<String>()
        .split('-')
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join("-");
    let slug = if slug.is_empty() {
        "untitled-deck".to_string()
    } else {
        slug
    };

    let mut candidate = base_dir.join(&slug);
    let mut n = 2u32;
    while candidate.exists() {
        candidate = base_dir.join(format!("{slug}-{n}"));
        n += 1;
    }
    candidate
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::templates::DeckTemplate;

    #[test]
    fn recents_roundtrip_dedup_and_prune() {
        let dir = tempfile::tempdir().unwrap();
        let store_file = dir.path().join("recents.json");
        let proj_a = dir.path().join("proj-a");
        fs::create_dir_all(&proj_a).unwrap();
        let deck_a = DeckTemplate::Blank.build("Deck A");
        fs::write(
            proj_a.join(DECK_FILENAME),
            serde_json::to_vec(&deck_a).unwrap(),
        )
        .unwrap();

        let mut store = RecentStore::default();
        store.record_project(&proj_a, &deck_a);
        store.record_project(&proj_a, &deck_a);
        assert_eq!(store.entries.len(), 1);

        store.save_to(&store_file).unwrap();
        let mut loaded = RecentStore::load_from(&store_file);
        loaded.prune_missing();
        assert_eq!(loaded.entries.len(), 1);
        assert_eq!(loaded.entries[0].title, "Deck A");

        fs::remove_dir_all(&proj_a).unwrap();
        loaded.prune_missing();
        assert!(loaded.entries.is_empty());
    }

    #[test]
    fn all_deck_templates_validate_cleanly() {
        for tpl in DeckTemplate::all() {
            let deck = tpl.build(tpl.label());
            assert!(
                deck.validate().is_empty(),
                "Template {:?} failed validation: {:?}",
                tpl,
                deck.validate()
            );
        }
    }
}
