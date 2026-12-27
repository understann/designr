pub mod export;
pub mod history;
pub mod model;
pub mod recents;
pub mod storage;
pub mod templates;

pub use export::{export_deck_pdf, export_deck_pngs, export_slide_png, render_slide_svg};
pub use history::History;
pub use model::*;
pub use recents::{RecentEntry, RecentStore, create_new_project_dir};
pub use storage::{ProjectHandle, list_local_images};
pub use templates::{DeckTemplate, DesignFormat, build_sized_deck, starter_deck};
