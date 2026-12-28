pub mod export;
pub mod geometry;
pub mod history;
pub mod model;
pub mod recents;
pub mod storage;
pub mod templates;

pub use export::{
    ExportQuality, export_deck_pdf, export_deck_pdf_with_scale, export_deck_pngs, export_slide_png,
    rasterize_svg_bgra, rasterize_svg_png, render_background_svg, render_single_element_svg,
    render_slide_svg, warm_font_database,
};
pub use history::History;
pub use model::*;
pub use recents::{RecentEntry, RecentStore, create_new_project_dir};
pub use storage::{ProjectHandle, list_local_images};
pub use templates::{DeckTemplate, DesignFormat, build_sized_deck, starter_deck};
