use crate::ai_panel;
use crate::canvas;
use crate::design::{EnterAnim, Icon, Palette, Side, SidebarSlide, components, geo, icon, shadow};
use crate::home;
use crate::inspector;
use crate::left_rail;
use crate::settings_modal;
use crate::slide_strip;
use crate::updater::{
    CURRENT_VERSION, UpdateStatus, check_for_updates as fetch_latest_release,
    download_and_install_update, relaunch_app,
};
use deisgnr_agent::{
    AgentKind, AgentProvider, AgentPtySession, ChatEvent, ChatMessage, ChatRole, ChatTurnHandle,
    CliUsageReport, PermissionMode, PromptContext, Skill, StepStatus, TerminalSnapshot, ToolStep,
    build_chat_prompt, detect_providers, discover_skills, fetch_all_cli_usage,
};
use deisgnr_core::{
    Deck, DeckTemplate, DesignFormat, Element, ElementKind, ExportQuality, Fill, FrameCategory,
    FrameMask, History, ProjectHandle, RecentEntry, RecentStore, ShapeCategory, ShapeKind, Slide,
    Stroke, build_sized_deck, create_new_project_dir, export_deck_pdf_with_scale, export_deck_pngs,
    list_local_images,
};
use gpui::{
    ClipboardItem, Context, FocusHandle, InteractiveElement, IntoElement, KeyDownEvent,
    MouseButton, ObjectFit, ParentElement, PathPromptOptions, Pixels, Point, Render,
    StatefulInteractiveElement, Styled, StyledImage, Window, div, img, px,
    prelude::FluentBuilder,
};
use notify::{Event, RecommendedWatcher, RecursiveMode, Watcher};
use std::path::PathBuf;
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};
use std::time::Duration;
use web_time::Instant;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AppRoute {
    Home,
    Editor,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum HomeSection {
    All,
    Recents,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SettingsTab {
    General,
    Appearance,
    Shortcuts,
    Models,
    Usage,
    Permissions,
    Skills,
    Project,
}

impl SettingsTab {
    pub fn title(self) -> &'static str {
        match self {
            SettingsTab::General => "General",
            SettingsTab::Appearance => "Appearance",
            SettingsTab::Shortcuts => "Keyboard Shortcuts",
            SettingsTab::Models => "Models",
            SettingsTab::Usage => "Usage & Model Credits",
            SettingsTab::Permissions => "Permissions",
            SettingsTab::Skills => "Skills & Plugins",
            SettingsTab::Project => "Project",
        }
    }
}

#[derive(Clone)]
pub struct RecentCard {
    pub entry: RecentEntry,
    pub cover_slide: Option<Slide>,
    pub deck_w: f32,
    pub deck_h: f32,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ToolTab {
    Element,
    Text,
    Image,
    Layers,
    /// Opened transiently from the top contextual bar's current-color circle (hidden from the rail).
    ColorPicker,
    /// Bottom pinned Settings icon on the left rail.
    Settings,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PositionTab {
    Arrange,
    Layers,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum LayersFilter {
    All,
    Overlapping,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PageAlign {
    Top,
    Middle,
    Bottom,
    Left,
    Center,
    Right,
    CenterBoth,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum LayerField {
    Width,
    Height,
    X,
    Y,
    Rotate,
}

#[derive(Clone, Debug)]
pub struct DraggedLayer(pub String);

pub struct DragLayerPreview(pub String);

impl Render for DragLayerPreview {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .px(px(12.0))
            .py(px(7.0))
            .rounded(px(8.0))
            .bg(Palette::popover())
            .border_2()
            .border_color(Palette::selection_blue())
            .shadow(shadow::popover())
            .text_size(px(12.0))
            .font_weight(gpui::FontWeight::MEDIUM)
            .text_color(Palette::foreground())
            .child(self.0.clone())
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TopDropdown {
    None,
    FontFamily,
    FontSize,
    FrameMask,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ComposerMenu {
    None,
    Plus,
    Model,
    Permission,
}

#[derive(Clone, Debug)]
pub struct DraggedLocalImage(pub PathBuf);

pub struct DragImagePreview(pub PathBuf);

impl Render for DragImagePreview {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .w(px(64.0))
            .h(px(64.0))
            .rounded(px(10.0))
            .overflow_hidden()
            .bg(Palette::popover())
            .border_2()
            .border_color(Palette::selection_blue())
            .shadow(shadow::popover())
            .child(img(self.0.clone()).size_full().object_fit(ObjectFit::Cover))
    }
}

pub fn is_supported_image(path: &std::path::Path) -> bool {
    const EXTS: &[&str] = &["png", "jpg", "jpeg", "webp", "gif", "svg"];
    path.is_file()
        && path
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|ext| EXTS.contains(&ext.to_ascii_lowercase().as_str()))
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AiMode {
    Chat,
    Terminal,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ElementsView {
    Home,
    Shapes,
    Frames,
    ShapeCategory(ShapeCategory),
    FrameCategory(FrameCategory),
    RecentAll,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RecentElement {
    Shape(ShapeKind),
    Frame(FrameMask),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ExportFormat {
    Png,
    Pdf,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ExportQualityTier {
    Low,
    High,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum HighResolution {
    Hd1080p,
    Ultra4K,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum InputFocus {
    Canvas,
    SlideStrip,
    Prompt,
    Terminal,
    InlineText,
    FontSize,
    HexColor,
    DeckName,
    HomeSearch,
    ElementSearch,
    LayerField(LayerField),
    CreateTitle,
    CreateWidth,
    CreateHeight,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ResizeHandle {
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
    Left,
    Right,
}

#[derive(Clone, Debug)]
pub enum DragMode {
    Move {
        element_id: String,
        start_mouse: Point<Pixels>,
        orig_x: f32,
        orig_y: f32,
        moved: bool,
    },
    Resize {
        element_id: String,
        handle: ResizeHandle,
        start_mouse: Point<Pixels>,
        orig_x: f32,
        orig_y: f32,
        orig_w: f32,
        orig_h: f32,
    },
}

#[derive(Clone, Debug)]
pub struct ActivityItem {
    pub role: &'static str,
    pub text: String,
    pub is_sync_event: bool,
}

pub struct DeisgnrWorkspace {
    pub route: AppRoute,
    pub home_section: HomeSection,
    pub home_search: String,
    pub recents: RecentStore,
    pub recent_cards: Vec<RecentCard>,

    // Create New Design Modal
    pub create_modal_open: bool,
    pub create_format: DesignFormat,
    pub create_title_draft: String,
    pub create_width_draft: String,
    pub create_height_draft: String,

    // Settings Modal + Per-CLI Usage Telemetry
    pub settings_open: bool,
    pub settings_tab: SettingsTab,
    pub send_on_cmd_enter: bool,
    pub cli_usage_reports: Vec<CliUsageReport>,
    pub usage_selected_cli: AgentKind,
    pub usage_loading: bool,
    pub auto_check_updates: bool,
    pub update_status: UpdateStatus,
    pub text_all_selected: bool,

    pub handle: ProjectHandle,
    pub deck: Deck,
    pub slide_revs: std::collections::HashMap<String, u64>,
    pub history: History,
    pub active_slide: usize,
    pub selected_id: Option<String>,
    pub hovered_id: Option<String>,
    pub presenting: bool,
    pub zoom: f32,
    pub stage_scale: f32,

    // Left rail + tool drawer
    pub tool_tab: ToolTab,
    pub left_slide: SidebarSlide,
    pub elements_view: ElementsView,
    pub elements_search: String,
    pub recent_elements: Vec<RecentElement>,
    pub position_tab: PositionTab,
    pub layers_filter: LayersFilter,
    pub lock_aspect_ratio: bool,
    pub layer_field_draft: String,
    pub assets_folder: PathBuf,
    pub local_images: Vec<PathBuf>,

    // Export options & folder state
    pub export_format: ExportFormat,
    pub export_quality_tier: ExportQualityTier,
    pub export_high_res: HighResolution,
    pub last_export_dir: Option<PathBuf>,
    pub export_in_progress: bool,

    // Canvas interaction
    pub drag: Option<DragMode>,
    pub snap_x: Option<f32>,
    pub snap_y: Option<f32>,
    pub inspector_anim: EnterAnim,
    pub top_dropdown: TopDropdown,
    pub font_size_draft: String,
    pub hex_color_draft: String,
    pub slide_name_draft: String,
    pub input_focus: InputFocus,
    pub focus_handle: FocusHandle,

    // AI Chat & Skills state
    pub ai_slide: SidebarSlide,
    pub ai_mode: AiMode,
    pub composer_menu: ComposerMenu,
    pub model_picker_family: Option<&'static str>,
    pub share_menu_open: bool,
    pub providers: Vec<AgentProvider>,
    pub active_provider_kind: AgentKind,
    pub selected_model_id: String,
    pub selected_effort_id: String,
    pub chat_messages: Vec<ChatMessage>,
    pub chat_session_id: Option<String>,
    pub active_turn: Option<ChatTurnHandle>,
    pub permission_mode: PermissionMode,
    pub last_user_prompt: Option<String>,
    pub skills: Vec<Skill>,
    pub attached_skill_ids: Vec<String>,
    pub pty: Option<AgentPtySession>,
    pub pty_snapshot: TerminalSnapshot,
    pub prompt_draft: String,
    pub activity: Vec<ActivityItem>,

    // Live file watcher & notifications
    _watcher: Option<RecommendedWatcher>,
    dirty_from_disk: Arc<AtomicBool>,
    last_disk_poll: Instant,
    last_disk_fingerprint: Option<(PathBuf, u64, std::time::SystemTime)>,
    last_assets_mtime: Option<std::time::SystemTime>,
    reload_retry_until: Option<Instant>,
    pub toast: Option<(String, Instant)>,
}

impl DeisgnrWorkspace {
    pub fn new(
        project_dir: PathBuf,
        initial_route: AppRoute,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let (handle, deck) = ProjectHandle::open_or_create(&project_dir)
            .expect("open or create starter deisgnr project");
        let assets_folder = handle.assets_dir();
        let local_images = list_local_images(&assets_folder);

        let mut recents = RecentStore::load();
        recents.record_project(&handle.root, &deck);
        let _ = recents.save();
        let recent_cards = build_recent_cards(&recents);

        let providers = detect_providers();
        let default_kind = providers
            .iter()
            .find(|p| p.kind == AgentKind::Antigravity && p.is_installed())
            .or_else(|| {
                providers
                    .iter()
                    .find(|p| p.kind == AgentKind::ClaudeCode && p.is_installed())
            })
            .or_else(|| providers.iter().find(|p| p.is_installed()))
            .map(|p| p.kind)
            .unwrap_or(AgentKind::Shell);
        let (default_model_id, default_effort_id) = default_kind.default_selection();

        let dirty_from_disk = Arc::new(AtomicBool::new(false));
        let watcher = start_file_watcher(&handle.root, Arc::clone(&dirty_from_disk));
        let last_disk_fingerprint = handle.disk_fingerprint();
        let last_assets_mtime = handle.assets_mtime();

        let focus_handle = cx.focus_handle();

        let skills = discover_skills(&handle.root);

        let mut ws = Self {
            route: initial_route,
            home_section: HomeSection::All,
            home_search: String::new(),
            recents,
            recent_cards,
            create_modal_open: false,
            create_format: DesignFormat::Slides,
            create_title_draft: "Untitled Design".into(),
            create_width_draft: "1920".into(),
            create_height_draft: "1080".into(),
            settings_open: false,
            settings_tab: SettingsTab::General,
            send_on_cmd_enter: false,
            cli_usage_reports: Vec::new(),
            usage_selected_cli: AgentKind::Antigravity,
            usage_loading: false,
            auto_check_updates: true,
            update_status: UpdateStatus::Idle,
            text_all_selected: false,
            handle,
            deck,
            slide_revs: std::collections::HashMap::new(),
            history: History::new(),
            active_slide: 0,
            selected_id: None,
            hovered_id: None,
            presenting: false,
            zoom: 1.0,
            stage_scale: 0.44,
            tool_tab: ToolTab::Element,
            left_slide: SidebarSlide::settled(true),
            elements_view: ElementsView::Home,
            elements_search: String::new(),
            recent_elements: Vec::new(),
            position_tab: PositionTab::Layers,
            layers_filter: LayersFilter::All,
            lock_aspect_ratio: false,
            layer_field_draft: String::new(),
            assets_folder,
            local_images,
            export_format: ExportFormat::Png,
            export_quality_tier: ExportQualityTier::High,
            export_high_res: HighResolution::Ultra4K,
            last_export_dir: None,
            export_in_progress: false,
            drag: None,
            snap_x: None,
            snap_y: None,
            inspector_anim: EnterAnim::start(Side::Bottom),
            top_dropdown: TopDropdown::None,
            font_size_draft: String::new(),
            hex_color_draft: String::new(),
            slide_name_draft: String::new(),
            input_focus: InputFocus::Canvas,
            focus_handle,
            ai_slide: SidebarSlide::settled(true),
            ai_mode: AiMode::Chat,
            composer_menu: ComposerMenu::None,
            model_picker_family: None,
            share_menu_open: false,
            providers,
            active_provider_kind: default_kind,
            selected_model_id: default_model_id.to_string(),
            selected_effort_id: default_effort_id.to_string(),
            chat_messages: Vec::new(),
            chat_session_id: None,
            active_turn: None,
            permission_mode: PermissionMode::Edit,
            last_user_prompt: None,
            skills,
            attached_skill_ids: Vec::new(),
            pty: None,
            pty_snapshot: TerminalSnapshot {
                rows: Vec::new(),
                cursor_row: 0,
                cursor_col: 0,
                alive: false,
                transcript_tail: Vec::new(),
            },
            prompt_draft: String::new(),
            activity: Vec::new(),
            _watcher: watcher,
            dirty_from_disk,
            last_disk_poll: Instant::now(),
            last_disk_fingerprint,
            last_assets_mtime,
            reload_retry_until: None,
            toast: None,
        };

        ws.start_background_ticker(cx);
        cx.background_executor()
            .spawn(async move {
                deisgnr_core::warm_font_database();
            })
            .detach();
        ws.prewarm_adjacent_slides(cx);
        if ws.auto_check_updates {
            ws.check_for_updates(cx);
        }
        ws
    }

    fn start_background_ticker(&self, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            loop {
                let fast = this
                    .update(cx, |ws, cx| {
                        let now = Instant::now();
                        let mut changed = false;

                        // Lightweight periodic mtime/size safety-net poll (500ms) in Editor view
                        // in case macOS FSEvents drops or coalesces an external write.
                        if ws.route == AppRoute::Editor
                            && now.saturating_duration_since(ws.last_disk_poll)
                                >= Duration::from_millis(500)
                        {
                            ws.last_disk_poll = now;
                            let fp = ws.handle.disk_fingerprint();
                            if fp != ws.last_disk_fingerprint {
                                ws.dirty_from_disk.store(true, Ordering::SeqCst);
                            }
                            let assets_mt = ws.handle.assets_mtime();
                            if assets_mt != ws.last_assets_mtime {
                                ws.last_assets_mtime = assets_mt;
                                let updated_imgs = list_local_images(&ws.assets_folder);
                                if updated_imgs != ws.local_images {
                                    ws.local_images = updated_imgs;
                                    changed = true;
                                }
                            }
                        }

                        // Retry briefly if an earlier reload hit a mid-write partial JSON error
                        let retry_due = match ws.reload_retry_until {
                            Some(deadline) if now <= deadline => true,
                            Some(_) => {
                                ws.reload_retry_until = None;
                                false
                            }
                            None => false,
                        };

                        if ws.dirty_from_disk.swap(false, Ordering::SeqCst) || retry_due {
                            match ws.handle.reload_if_externally_changed() {
                                Ok(Some(reloaded)) => {
                                    ws.reload_retry_until = None;
                                    ws.last_disk_fingerprint = ws.handle.disk_fingerprint();
                                    ws.deck = reloaded;
                                    ws.bump_all_slide_revs();
                                    if ws.active_slide >= ws.deck.slides.len() {
                                        ws.active_slide = ws.deck.slides.len().saturating_sub(1);
                                    }
                                    if let Some(sel) = ws.selected_id.as_deref() {
                                        if ws.active_slide().element_by_id(sel).is_none() {
                                            ws.selected_id = None;
                                        }
                                    }
                                    let msg = format!(
                                        "Updated canvas ({} slides)",
                                        ws.deck.slides.len()
                                    );
                                    ws.push_toast(msg);
                                    if let Some(last) = ws
                                        .chat_messages
                                        .iter_mut()
                                        .rev()
                                        .find(|m| m.role == ChatRole::Assistant)
                                    {
                                        if !last.steps.iter().any(|s| s.label == "Updated canvas") {
                                            last.steps.push(ToolStep {
                                                step_index: None,
                                                label: "Updated canvas".into(),
                                                detail: None,
                                                status: StepStatus::Done,
                                            });
                                        }
                                    }
                                    changed = true;
                                }
                                Ok(None) => {
                                    ws.reload_retry_until = None;
                                    ws.last_disk_fingerprint = ws.handle.disk_fingerprint();
                                }
                                Err(_) => {
                                    // External agent may still be mid-write; retry on upcoming ticks
                                    ws.reload_retry_until.get_or_insert_with(|| {
                                        now + Duration::from_secs(2)
                                    });
                                }
                            }
                            ws.last_assets_mtime = ws.handle.assets_mtime();
                            let updated_imgs = list_local_images(&ws.assets_folder);
                            if updated_imgs != ws.local_images {
                                ws.local_images = updated_imgs;
                                changed = true;
                            }
                        }

                        // Drain structured streaming ChatEvents from active headless turn
                        if let Some(turn) = &ws.active_turn {
                            let evs = turn.drain_events();
                            let is_done = turn.is_done();
                            for ev in evs {
                                changed = true;
                                match ev {
                                    ChatEvent::SessionInit(sid) => {
                                        ws.chat_session_id = Some(sid);
                                    }
                                    ChatEvent::TextDelta(delta) => {
                                        if let Some(last) = ws.chat_messages.last_mut() {
                                            if last.role == ChatRole::Assistant {
                                                last.text.push_str(&delta);
                                            }
                                        }
                                    }
                                    ChatEvent::ToolStep(step) => {
                                        if let Some(last) = ws.chat_messages.last_mut() {
                                            if last.role == ChatRole::Assistant {
                                                let existing = if let Some(idx) = step.step_index {
                                                    last.steps
                                                        .iter_mut()
                                                        .find(|s| s.step_index == Some(idx))
                                                } else {
                                                    last.steps
                                                        .iter_mut()
                                                        .find(|s| s.label == step.label)
                                                };
                                                if let Some(ex) = existing {
                                                    ex.label = step.label;
                                                    ex.status = step.status;
                                                    if step.detail.is_some() {
                                                        ex.detail = step.detail;
                                                    }
                                                } else {
                                                    last.steps.push(step);
                                                }
                                            }
                                        }
                                    }
                                    ChatEvent::Finished { final_text } => {
                                        if let Some(last) = ws.chat_messages.last_mut() {
                                            if last.role == ChatRole::Assistant {
                                                if last.text.trim().is_empty() {
                                                    if let Some(ft) = final_text {
                                                        last.text = ft;
                                                    } else {
                                                        last.text = "Done.".into();
                                                    }
                                                }
                                                last.streaming = false;
                                            }
                                        }
                                    }
                                    ChatEvent::Error(err) => {
                                        if let Some(last) = ws.chat_messages.last_mut() {
                                            let is_empty_or_done = last.text.trim().is_empty()
                                                || last.text.trim() == "Done.";
                                            if last.role == ChatRole::Assistant && is_empty_or_done {
                                                last.role = ChatRole::Error;
                                                last.text = err;
                                                last.streaming = false;
                                            } else {
                                                last.streaming = false;
                                                ws.chat_messages.push(ChatMessage {
                                                    role: ChatRole::Error,
                                                    text: err,
                                                    steps: Vec::new(),
                                                    skills_used: Vec::new(),
                                                    streaming: false,
                                                });
                                            }
                                        }
                                    }
                                }
                            }
                            if is_done {
                                if let Some(last) = ws.chat_messages.last_mut() {
                                    last.streaming = false;
                                }
                                ws.active_turn = None;
                                changed = true;
                            }
                        }

                        if let Some(pty) = &ws.pty {
                            let snap = pty.snapshot();
                            if snap.rows != ws.pty_snapshot.rows
                                || snap.alive != ws.pty_snapshot.alive
                            {
                                ws.pty_snapshot = snap;
                                changed = true;
                            }
                        }

                        if let Some((_, since)) = &ws.toast {
                            if now.saturating_duration_since(*since) > Duration::from_millis(3200) {
                                ws.toast = None;
                                changed = true;
                            }
                        }

                        let animating = ws.left_slide.is_animating(now)
                            || ws.ai_slide.is_animating(now)
                            || ws.inspector_anim.progress(now) < 1.0
                            || ws.active_turn.is_some();

                        if changed || animating {
                            cx.notify();
                        }
                        animating
                    })
                    .unwrap_or(false);

                let delay = if fast {
                    Duration::from_millis(8)
                } else {
                    Duration::from_millis(90)
                };
                cx.background_executor().timer(delay).await;
            }
        })
        .detach();
    }

    pub fn push_toast(&mut self, msg: impl Into<String>) {
        self.toast = Some((msg.into(), Instant::now()));
    }

    pub fn active_slide(&self) -> &Slide {
        &self.deck.slides[self.active_slide.min(self.deck.slides.len().saturating_sub(1))]
    }

    pub fn active_slide_mut(&mut self) -> &mut Slide {
        let idx = self.active_slide.min(self.deck.slides.len().saturating_sub(1));
        &mut self.deck.slides[idx]
    }

    pub fn selected_element(&self) -> Option<&Element> {
        let id = self.selected_id.as_deref()?;
        self.active_slide().element_by_id(id)
    }

    pub fn select_element(&mut self, id: Option<String>) {
        if self.selected_id != id {
            self.selected_id = id;
            self.top_dropdown = TopDropdown::None;
            if self.selected_id.is_some() {
                self.inspector_anim = EnterAnim::start(Side::Bottom);
            }
            if matches!(
                self.input_focus,
                InputFocus::InlineText | InputFocus::FontSize
            ) {
                self.input_focus = InputFocus::Canvas;
            }
        }
    }

    /// Returns the primary color hex string for the currently selected element (or slide background).
    pub fn selected_color_hex(&self) -> String {
        if let Some(el) = self.selected_element() {
            match &el.kind {
                ElementKind::Text { color, .. } => return color.clone(),
                ElementKind::Shape { fill, .. } => {
                    return match fill {
                        Fill::Solid { color } => color.clone(),
                        Fill::LinearGradient { from, .. } => from.clone(),
                    };
                }
                ElementKind::Badge { bg, .. } => return bg.clone(),
                ElementKind::ImageFrame { border, .. } => {
                    return border
                        .as_ref()
                        .map(|s| s.color.clone())
                        .unwrap_or_else(|| "#E5E5E5".into());
                }
            }
        }
        match &self.active_slide().background {
            Fill::Solid { color } => color.clone(),
            Fill::LinearGradient { from, .. } => from.clone(),
        }
    }

    pub fn open_color_picker(&mut self) {
        self.top_dropdown = TopDropdown::None;
        self.hex_color_draft = self.selected_color_hex();
        self.tool_tab = ToolTab::ColorPicker;
        self.left_slide.set_open(true);
    }

    pub fn apply_font_size_draft(&mut self) {
        let Ok(parsed) = self.font_size_draft.trim().parse::<f32>() else {
            return;
        };
        let clamped = parsed.clamp(10.0, 240.0);
        if let Some(id) = self.selected_id.clone() {
            self.mutate_deck(|ws| {
                if let Some(el) = ws.active_slide_mut().element_by_id_mut(&id) {
                    if let ElementKind::Text { font_size, .. } = &mut el.kind {
                        *font_size = clamped;
                    }
                }
            });
        }
    }

    pub fn slide_rev(&self, slide_id: &str) -> u64 {
        self.slide_revs.get(slide_id).copied().unwrap_or(0)
    }

    pub fn bump_active_slide_rev(&mut self) {
        if let Some(slide) = self.deck.slides.get(self.active_slide) {
            let entry = self.slide_revs.entry(slide.id.clone()).or_insert(0);
            *entry = entry.wrapping_add(1);
        }
    }

    pub fn bump_all_slide_revs(&mut self) {
        for slide in &self.deck.slides {
            let entry = self.slide_revs.entry(slide.id.clone()).or_insert(0);
            *entry = entry.wrapping_add(1);
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn spawn_slide_thumb_render(
        &self,
        key: u64,
        slide: Slide,
        deck_w: f32,
        deck_h: f32,
        pw: u32,
        ph: u32,
        project_root: Option<PathBuf>,
        cx: &mut Context<Self>,
    ) {
        cx.spawn(async move |this, cx| {
            let updated = cx
                .background_executor()
                .spawn(async move {
                    crate::element_cache::render_slide_thumbnail_bg(
                        key,
                        slide,
                        deck_w,
                        deck_h,
                        pw,
                        ph,
                        project_root,
                    )
                })
                .await;
            if updated {
                let _ = this.update(cx, |_, cx| cx.notify());
            }
        })
        .detach();
    }

    pub fn record_and_save(&mut self) {
        self.bump_active_slide_rev();
        let _ = self.handle.save(&self.deck);
        self.last_disk_fingerprint = self.handle.disk_fingerprint();
    }

    pub fn mutate_deck<F: FnOnce(&mut Self)>(&mut self, f: F) {
        self.history.push(self.deck.clone());
        f(self);
        self.record_and_save();
    }

    pub fn apply_color(&mut self, hex_color: &str) {
        let color = hex_color.to_string();
        if let Some(id) = self.selected_id.clone() {
            self.mutate_deck(|ws| {
                if let Some(el) = ws.active_slide_mut().element_by_id_mut(&id) {
                    match &mut el.kind {
                        ElementKind::Text { color: c, .. } => *c = color,
                        ElementKind::Shape { fill, .. } => *fill = Fill::Solid { color },
                        ElementKind::Badge { bg, .. } => *bg = color,
                        ElementKind::ImageFrame { border, .. } => {
                            *border = Some(deisgnr_core::Stroke { color, width: 3.0 });
                        }
                    }
                }
            });
        } else {
            self.mutate_deck(|ws| {
                ws.active_slide_mut().background = Fill::Solid { color };
            });
        }
    }

    pub fn undo(&mut self) {
        if let Some(prev) = self.history.undo(self.deck.clone()) {
            self.deck = prev;
            if self.active_slide >= self.deck.slides.len() {
                self.active_slide = self.deck.slides.len().saturating_sub(1);
            }
            self.bump_all_slide_revs();
            self.record_and_save();
            self.push_toast("Undo");
        }
    }

    pub fn redo(&mut self) {
        if let Some(next) = self.history.redo(self.deck.clone()) {
            self.deck = next;
            self.bump_all_slide_revs();
            self.record_and_save();
            self.push_toast("Redo");
        }
    }

    pub fn add_slide(&mut self) {
        let n = self.deck.slides.len() + 1;
        self.mutate_deck(|ws| {
            let mut s = Slide::blank(format!("{n:02} · Untitled"));
            s.elements.push(Element::new_text(
                "Heading",
                "New slide headline",
                112.0,
                140.0,
                960.0,
                140.0,
            ));
            s.elements.push(Element::new_image_frame(
                "Image Frame",
                FrameMask::RoundedRect,
                112.0,
                320.0,
                840.0,
                620.0,
            ));
            ws.deck.slides.push(s);
            ws.active_slide = ws.deck.slides.len() - 1;
            ws.selected_id = None;
        });
    }

    pub fn delete_active_slide(&mut self) {
        if self.deck.slides.len() <= 1 {
            return;
        }
        self.mutate_deck(|ws| {
            ws.deck.slides.remove(ws.active_slide);
            if ws.active_slide >= ws.deck.slides.len() {
                ws.active_slide = ws.deck.slides.len() - 1;
            }
            ws.selected_id = None;
        });
    }

    pub fn insert_element(&mut self, el: Element) {
        let id = el.id.clone();
        self.mutate_deck(|ws| {
            ws.active_slide_mut().elements.push(el);
        });
        self.select_element(Some(id));
    }

    pub fn duplicate_selected(&mut self) {
        let Some(el) = self.selected_element().cloned() else {
            return;
        };
        let mut copy = el;
        copy.id = deisgnr_core::short_id("el");
        copy.name = format!("{} Copy", copy.name);
        copy.x += 36.0;
        copy.y += 36.0;
        self.insert_element(copy);
    }

    pub fn delete_selected(&mut self) {
        let Some(id) = self.selected_id.clone() else {
            return;
        };
        self.mutate_deck(|ws| {
            ws.active_slide_mut().elements.retain(|e| e.id != id);
        });
        self.select_element(None);
    }

    pub fn prewarm_adjacent_slides(&self, cx: &mut Context<Self>) {
        let total = self.deck.slides.len();
        if total == 0 {
            return;
        }
        let mut indices = vec![self.active_slide];
        if self.active_slide > 0 {
            indices.push(self.active_slide - 1);
        }
        if self.active_slide + 1 < total {
            indices.push(self.active_slide + 1);
        }
        let slides: Vec<Slide> = indices
            .into_iter()
            .filter_map(|i| self.deck.slides.get(i).cloned())
            .collect();
        let deck_w = self.deck.width;
        let deck_h = self.deck.height;
        let scale = self.stage_scale;
        let root = self.handle.root.clone();

        cx.background_executor()
            .spawn(async move {
                for slide in &slides {
                    crate::element_cache::prewarm_slide(slide, deck_w, deck_h, scale, &root);
                }
            })
            .detach();
    }

    pub fn go_prev_slide(&mut self) {
        if self.active_slide > 0 {
            self.active_slide -= 1;
            self.select_element(None);
        }
    }

    pub fn go_next_slide(&mut self) {
        if self.active_slide + 1 < self.deck.slides.len() {
            self.active_slide += 1;
            self.select_element(None);
        }
    }

    pub fn reorder_selected(&mut self, forward: bool) {
        let Some(id) = self.selected_id.clone() else {
            return;
        };
        self.mutate_deck(|ws| {
            let els = &mut ws.active_slide_mut().elements;
            if let Some(pos) = els.iter().position(|e| e.id == id) {
                if forward && pos + 1 < els.len() {
                    els.swap(pos, pos + 1);
                } else if !forward && pos > 0 {
                    els.swap(pos, pos - 1);
                }
            }
        });
    }

    pub fn reorder_element_by_id(&mut self, id: &str, forward: bool) {
        let id = id.to_string();
        self.mutate_deck(|ws| {
            let els = &mut ws.active_slide_mut().elements;
            if let Some(pos) = els.iter().position(|e| e.id == id) {
                if forward && pos + 1 < els.len() {
                    els.swap(pos, pos + 1);
                } else if !forward && pos > 0 {
                    els.swap(pos, pos - 1);
                }
            }
        });
    }

    pub fn reorder_selected_extreme(&mut self, to_front: bool) {
        let Some(id) = self.selected_id.clone() else {
            return;
        };
        self.mutate_deck(|ws| {
            let els = &mut ws.active_slide_mut().elements;
            if let Some(pos) = els.iter().position(|e| e.id == id) {
                let item = els.remove(pos);
                if to_front {
                    els.push(item);
                } else {
                    els.insert(0, item);
                }
            }
        });
    }

    pub fn move_layer_to_target(&mut self, dragged_id: &str, target_id: &str) {
        if dragged_id == target_id {
            return;
        }
        let dragged = dragged_id.to_string();
        let target = target_id.to_string();
        self.mutate_deck(|ws| {
            reorder_elements_vec(&mut ws.active_slide_mut().elements, &dragged, &target);
        });
    }

    pub fn toggle_element_visibility(&mut self, id: &str) {
        let id = id.to_string();
        self.mutate_deck(|ws| {
            if let Some(el) = ws.active_slide_mut().element_by_id_mut(&id) {
                el.visible = !el.visible;
            }
        });
    }

    pub fn align_selected(&mut self, align: PageAlign) {
        let Some(id) = self.selected_id.clone() else {
            return;
        };
        let deck_w = self.deck.width;
        let deck_h = self.deck.height;
        self.mutate_deck(|ws| {
            if let Some(el) = ws.active_slide_mut().element_by_id_mut(&id) {
                apply_page_alignment(el, deck_w, deck_h, align);
            }
        });
    }

    pub fn commit_layer_field(&mut self, field: LayerField) {
        let Some(id) = self.selected_id.clone() else {
            return;
        };
        let Ok(val) = self.layer_field_draft.trim().parse::<f32>() else {
            return;
        };
        let lock_ratio = self.lock_aspect_ratio;
        self.mutate_deck(|ws| {
            if let Some(el) = ws.active_slide_mut().element_by_id_mut(&id) {
                match field {
                    LayerField::Width => {
                        let new_w = val.clamp(16.0, 8000.0).round();
                        if lock_ratio && el.w > 1.0 {
                            let ratio = el.h / el.w;
                            el.h = (new_w * ratio).clamp(16.0, 8000.0).round();
                        }
                        el.w = new_w;
                    }
                    LayerField::Height => {
                        let new_h = val.clamp(16.0, 8000.0).round();
                        if lock_ratio && el.h > 1.0 {
                            let ratio = el.w / el.h;
                            el.w = (new_h * ratio).clamp(16.0, 8000.0).round();
                        }
                        el.h = new_h;
                    }
                    LayerField::X => {
                        el.x = val.clamp(-4000.0, 8000.0).round();
                    }
                    LayerField::Y => {
                        el.y = val.clamp(-4000.0, 8000.0).round();
                    }
                    LayerField::Rotate => {
                        el.rotation = val.rem_euclid(360.0);
                    }
                }
            }
        });
    }

    pub fn place_local_image(&mut self, path: &PathBuf) {
        let selected_frame = self
            .selected_element()
            .filter(|e| matches!(e.kind, ElementKind::ImageFrame { .. }))
            .map(|e| e.id.clone());
        self.place_local_image_into_frame(path, selected_frame.as_deref());
    }

    pub fn place_local_image_into_frame(
        &mut self,
        path: &PathBuf,
        target_frame_id: Option<&str>,
    ) {
        let rel = match self.handle.import_local_image(path) {
            Ok(r) => r,
            Err(e) => {
                self.push_toast(format!("Image import failed: {e}"));
                return;
            }
        };
        self.local_images = list_local_images(&self.assets_folder);

        if let Some(frame_id) = target_frame_id {
            let id = frame_id.to_string();
            self.mutate_deck(|ws| {
                if let Some(el) = ws.active_slide_mut().element_by_id_mut(&id) {
                    if let ElementKind::ImageFrame { src, .. } = &mut el.kind {
                        *src = Some(rel.clone());
                    }
                }
            });
            self.select_element(Some(id));
            self.push_toast("Placed image into frame");
        } else {
            let mut frame = Element::new_image_frame(
                "Local Photo",
                FrameMask::RoundedRect,
                240.0,
                180.0,
                760.0,
                620.0,
            );
            if let ElementKind::ImageFrame { src, .. } = &mut frame.kind {
                *src = Some(rel);
            }
            self.insert_element(frame);
            self.push_toast("Inserted Image Frame");
        }
    }

    pub fn pick_local_image_dialog(&mut self, cx: &mut Context<Self>) {
        let rx = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some("Choose a local image".into()),
        });
        cx.spawn(async move |this, cx| {
            if let Ok(Ok(Some(paths))) = rx.await {
                if let Some(first) = paths.into_iter().next() {
                    let _ = this.update(cx, |ws, cx| {
                        ws.place_local_image(&first);
                        cx.notify();
                    });
                }
            }
        })
        .detach();
    }

    pub fn pick_assets_folder_dialog(&mut self, cx: &mut Context<Self>) {
        let rx = cx.prompt_for_paths(PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: Some("Browse local image folder".into()),
        });
        cx.spawn(async move |this, cx| {
            if let Ok(Ok(Some(paths))) = rx.await {
                if let Some(dir) = paths.into_iter().next() {
                    let _ = this.update(cx, |ws, cx| {
                        ws.assets_folder = dir;
                        ws.local_images = list_local_images(&ws.assets_folder);
                        ws.tool_tab = ToolTab::Image;
                        ws.left_slide.set_open(true);
                        ws.push_toast(format!("Found {} local image(s)", ws.local_images.len()));
                        cx.notify();
                    });
                }
            }
        })
        .detach();
    }

    pub fn open_project(
        &mut self,
        dir: PathBuf,
        focus_ai: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Ok((handle, deck)) = ProjectHandle::open_or_create(&dir) {
            self.cancel_active_turn();
            self.handle = handle;
            self.deck = deck;
            self.active_slide = 0;
            self.selected_id = None;
            self.presenting = false;
            self.history = History::new();
            self.chat_messages.clear();
            self.chat_session_id = None;
            self.skills = discover_skills(&self.handle.root);
            self.assets_folder = self.handle.assets_dir();
            self.local_images = list_local_images(&self.assets_folder);
            self.dirty_from_disk.store(false, Ordering::SeqCst);
            self.reload_retry_until = None;
            self.last_disk_fingerprint = self.handle.disk_fingerprint();
            self.last_assets_mtime = self.handle.assets_mtime();
            self.last_disk_poll = Instant::now();
            self._watcher = start_file_watcher(&self.handle.root, Arc::clone(&self.dirty_from_disk));
            self.recents.record_project(&self.handle.root, &self.deck);
            let _ = self.recents.save();
            self.bump_all_slide_revs();
            self.route = AppRoute::Editor;
            self.prewarm_adjacent_slides(cx);
            if focus_ai {
                self.ai_slide.set_open(true);
                self.ai_mode = AiMode::Chat;
                self.focus_handle.focus(window, cx);
                self.input_focus = InputFocus::Prompt;
            } else {
                self.input_focus = InputFocus::Canvas;
            }
            self.push_toast(format!("Opened {}", self.deck.title));
        }
    }

    pub fn open_settings_modal(&mut self, cx: &mut Context<Self>) {
        self.dismiss_popups();
        self.settings_open = true;
        if self.cli_usage_reports.is_empty() && !self.usage_loading {
            self.refresh_usage(cx);
        }
    }

    pub fn refresh_usage(&mut self, cx: &mut Context<Self>) {
        self.usage_loading = true;
        cx.spawn(async move |this, cx| {
            let reports = cx
                .background_executor()
                .spawn(async move { fetch_all_cli_usage() })
                .await;
            let _ = this.update(cx, |ws, cx| {
                ws.usage_loading = false;
                ws.cli_usage_reports = reports;
                cx.notify();
            });
        })
        .detach();
    }

    pub fn check_for_updates(&mut self, cx: &mut Context<Self>) {
        if matches!(
            self.update_status,
            UpdateStatus::Checking | UpdateStatus::Downloading { .. }
        ) {
            return;
        }
        self.update_status = UpdateStatus::Checking;
        cx.spawn(async move |this, cx| {
            let status = cx
                .background_executor()
                .spawn(async move { fetch_latest_release() })
                .await;
            let _ = this.update(cx, |ws, cx| {
                ws.update_status = status;
                cx.notify();
            });
        })
        .detach();
    }

    pub fn install_available_update(&mut self, cx: &mut Context<Self>) {
        let UpdateStatus::Available(release) = self.update_status.clone() else {
            return;
        };
        if release.asset_url.is_none() {
            let _ = std::process::Command::new("open")
                .arg(&release.html_url)
                .spawn();
            return;
        }
        let ver = release.version.clone();
        self.update_status = UpdateStatus::Downloading {
            version: ver.clone(),
        };
        cx.spawn(async move |this, cx| {
            let res = cx
                .background_executor()
                .spawn(async move { download_and_install_update(&release) })
                .await;
            let _ = this.update(cx, |ws, cx| {
                match res {
                    Ok(launch_path) => {
                        ws.update_status = UpdateStatus::ReadyToRestart {
                            version: ver.clone(),
                            launch_path,
                        };
                        ws.push_toast(format!("Updated to v{ver}. Click Restart to apply."));
                    }
                    Err(e) => {
                        ws.update_status = UpdateStatus::Error(format!("{e}"));
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub fn restart_to_apply_update(&self) {
        if let UpdateStatus::ReadyToRestart { launch_path, .. } = &self.update_status {
            relaunch_app(launch_path);
        }
    }

    pub fn app_version(&self) -> &'static str {
        CURRENT_VERSION
    }

    pub fn open_create_modal(&mut self, format: DesignFormat) {
        self.dismiss_popups();
        self.create_format = format;
        let (w, h) = format.default_dimensions();
        self.create_title_draft = if format == DesignFormat::Custom {
            "Custom Design".into()
        } else {
            format.label().into()
        };
        self.create_width_draft = format!("{}", w as i32);
        self.create_height_draft = format!("{}", h as i32);
        self.create_modal_open = true;
        self.input_focus = InputFocus::CreateTitle;
        self.text_all_selected = false;
    }

    pub fn create_sized_project(
        &mut self,
        title: &str,
        width: f32,
        height: f32,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let base = dirs::document_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("designr");
        let dir = create_new_project_dir(&base, title);
        if let Ok((mut handle, _)) = ProjectHandle::open_or_create(&dir) {
            let deck = build_sized_deck(title, width, height);
            let _ = handle.save(&deck);
        }
        self.create_modal_open = false;
        self.open_project(dir, false, window, cx);
    }

    pub fn submit_create_modal(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let title = {
            let t = self.create_title_draft.trim();
            if t.is_empty() {
                "Untitled Design"
            } else {
                t
            }
        }
        .to_string();
        let w = self
            .create_width_draft
            .trim()
            .parse::<f32>()
            .unwrap_or(1920.0)
            .clamp(200.0, 8192.0);
        let h = self
            .create_height_draft
            .trim()
            .parse::<f32>()
            .unwrap_or(1080.0)
            .clamp(200.0, 8192.0);
        self.create_sized_project(&title, w, h, window, cx);
    }

    pub fn dismiss_popups(&mut self) {
        self.composer_menu = ComposerMenu::None;
        self.model_picker_family = None;
        self.top_dropdown = TopDropdown::None;
        self.share_menu_open = false;
        if self.prompt_draft.starts_with('/') && self.input_focus != InputFocus::Prompt {
            self.prompt_draft.clear();
        }
    }

    #[allow(dead_code)]
    pub fn create_from_template(
        &mut self,
        template: DeckTemplate,
        focus_ai: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let base = dirs::document_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("designr");
        let dir = create_new_project_dir(&base, template.label());
        if let Ok((mut handle, _)) = ProjectHandle::open_or_create(&dir) {
            let deck = template.build(template.label());
            let _ = handle.save(&deck);
        }
        self.open_project(dir, focus_ai, window, cx);
    }

    pub fn go_home(&mut self) {
        self.record_and_save();
        self.recents.record_project(&self.handle.root, &self.deck);
        let _ = self.recents.save();
        self.recent_cards = build_recent_cards(&self.recents);
        self.top_dropdown = TopDropdown::None;
        self.share_menu_open = false;
        self.composer_menu = ComposerMenu::None;
        self.presenting = false;
        self.input_focus = InputFocus::Canvas;
        self.route = AppRoute::Home;
    }

    pub fn remove_recent(&mut self, path: &PathBuf) {
        self.recents.remove(path);
        let _ = self.recents.save();
        self.recent_cards = build_recent_cards(&self.recents);
    }

    pub fn open_project_folder_dialog(&mut self, cx: &mut Context<Self>) {
        let rx = cx.prompt_for_paths(PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: Some("Open or create designr project folder".into()),
        });
        cx.spawn(async move |this, cx| {
            if let Ok(Ok(Some(paths))) = rx.await {
                if let Some(dir) = paths.into_iter().next() {
                    let _ = this.update(cx, |ws, cx| {
                        if let Ok((handle, deck)) = ProjectHandle::open_or_create(&dir) {
                            ws.cancel_active_turn();
                            ws.handle = handle;
                            ws.deck = deck;
                            ws.bump_all_slide_revs();
                            ws.active_slide = 0;
                            ws.selected_id = None;
                            ws.history = History::new();
                            ws.chat_messages.clear();
                            ws.chat_session_id = None;
                            ws.skills = discover_skills(&ws.handle.root);
                            ws.assets_folder = ws.handle.assets_dir();
                            ws.local_images = list_local_images(&ws.assets_folder);
                            ws.dirty_from_disk.store(false, Ordering::SeqCst);
                            ws.reload_retry_until = None;
                            ws.last_disk_fingerprint = ws.handle.disk_fingerprint();
                            ws.last_assets_mtime = ws.handle.assets_mtime();
                            ws.last_disk_poll = Instant::now();
                            ws._watcher =
                                start_file_watcher(&ws.handle.root, Arc::clone(&ws.dirty_from_disk));
                            ws.recents.record_project(&ws.handle.root, &ws.deck);
                            let _ = ws.recents.save();
                            ws.recent_cards = build_recent_cards(&ws.recents);
                            ws.route = AppRoute::Editor;
                            ws.push_toast(format!("Opened {}", ws.deck.title));
                            cx.notify();
                        }
                    });
                }
            }
        })
        .detach();
    }

    pub fn record_recent_element(&mut self, item: RecentElement) {
        self.recent_elements.retain(|x| *x != item);
        self.recent_elements.insert(0, item);
        if self.recent_elements.len() > 16 {
            self.recent_elements.truncate(16);
        }
    }

    pub fn insert_shape(&mut self, kind: ShapeKind) {
        let (w, h) = kind.default_size();
        let x = ((self.deck.width - w) * 0.5).max(40.0).round();
        let y = ((self.deck.height - h) * 0.5).max(40.0).round();
        let mut el = Element::new_shape(kind.label(), kind, x, y, w, h);
        if let ElementKind::Shape {
            fill,
            stroke,
            corner_radius,
            ..
        } = &mut el.kind
        {
            if kind.is_line_like() {
                *stroke = Some(Stroke {
                    color: "#171717".into(),
                    width: 4.0,
                });
                *corner_radius = 0.0;
            } else {
                *fill = Fill::Solid {
                    color: "#E5E7EB".into(),
                };
                *stroke = Some(Stroke {
                    color: "#D1D5DB".into(),
                    width: 1.5,
                });
                *corner_radius = match kind {
                    ShapeKind::Rect => 0.0,
                    ShapeKind::RoundedRect => 24.0,
                    _ => 16.0,
                };
            }
        }
        self.record_recent_element(RecentElement::Shape(kind));
        self.insert_element(el);
    }

    pub fn insert_frame(&mut self, mask: FrameMask) {
        let (w, h) = mask.default_size();
        let x = ((self.deck.width - w) * 0.5).max(40.0).round();
        let y = ((self.deck.height - h) * 0.5).max(40.0).round();
        self.record_recent_element(RecentElement::Frame(mask));
        self.insert_element(Element::new_image_frame(
            format!("{} Frame", mask.label()),
            mask,
            x,
            y,
            w,
            h,
        ));
    }

    pub fn active_export_quality(&self) -> ExportQuality {
        match self.export_quality_tier {
            ExportQualityTier::Low => ExportQuality::Low,
            ExportQualityTier::High => match self.export_high_res {
                HighResolution::Hd1080p => ExportQuality::High1080p,
                HighResolution::Ultra4K => ExportQuality::High4K,
            },
        }
    }

    pub fn start_export_with_folder_picker(&mut self, cx: &mut Context<Self>) {
        if self.export_in_progress {
            return;
        }
        let format = self.export_format;
        let quality = self.active_export_quality();
        let prompt = match format {
            ExportFormat::Png => format!("Choose folder to export {} PNG slides", quality.label()),
            ExportFormat::Pdf => format!("Choose folder to export {} PDF deck", quality.label()),
        };

        let rx = cx.prompt_for_paths(PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: Some(prompt.into()),
        });

        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(paths))) = rx.await else {
                return;
            };
            let Some(chosen_dir) = paths.into_iter().next() else {
                return;
            };

            let prep = this.update(cx, |ws, cx| {
                ws.export_in_progress = true;
                ws.last_export_dir = Some(chosen_dir.clone());
                ws.share_menu_open = false;
                let (pw, ph) = quality.pixel_dimensions(ws.deck.width, ws.deck.height);
                ws.push_toast(format!("Exporting ({pw}×{ph})…"));
                cx.notify();
                (ws.deck.clone(), ws.handle.root.clone())
            });
            let Ok((deck, project_root)) = prep else {
                return;
            };

            let scale = quality.scale_for_deck(deck.width, deck.height);
            let (pw, ph) = quality.pixel_dimensions(deck.width, deck.height);
            let dir_for_work = chosen_dir.clone();

            let result: anyhow::Result<String> = cx
                .background_executor()
                .spawn(async move {
                    let folder_name = dir_for_work
                        .file_name()
                        .and_then(|n| n.to_str())
                        .unwrap_or("folder")
                        .to_string();
                    match format {
                        ExportFormat::Png => {
                            let files = export_deck_pngs(
                                &deck,
                                Some(&project_root),
                                &dir_for_work,
                                scale,
                            )?;
                            Ok(format!(
                                "Exported {} PNG(s) ({pw}×{ph}) → {folder_name}/",
                                files.len()
                            ))
                        }
                        ExportFormat::Pdf => {
                            let slug: String = deck
                                .title
                                .chars()
                                .map(|c| {
                                    if c.is_ascii_alphanumeric() {
                                        c.to_ascii_lowercase()
                                    } else {
                                        '-'
                                    }
                                })
                                .collect::<String>()
                                .trim_matches('-')
                                .to_string();
                            let file_name = if slug.is_empty() {
                                "deck.pdf".to_string()
                            } else {
                                format!("{slug}.pdf")
                            };
                            let out = dir_for_work.join(&file_name);
                            export_deck_pdf_with_scale(&deck, Some(&project_root), &out, scale)?;
                            Ok(format!(
                                "Exported {file_name} ({pw}×{ph}) → {folder_name}/"
                            ))
                        }
                    }
                })
                .await;

            let _ = this.update(cx, |ws, cx| {
                ws.export_in_progress = false;
                match result {
                    Ok(msg) => ws.push_toast(msg),
                    Err(e) => ws.push_toast(format!("Export error: {e}")),
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub fn reveal_last_export_in_finder(&mut self) {
        if let Some(dir) = &self.last_export_dir {
            let _ = std::process::Command::new("open").arg(dir).spawn();
            self.push_toast("Opened export folder in Finder");
        }
    }

    pub fn reveal_project_in_finder(&mut self) {
        let _ = std::process::Command::new("open")
            .arg(&self.handle.root)
            .spawn();
        self.push_toast("Opened project folder in Finder");
    }

    pub fn redetect_providers(&mut self) {
        self.providers = detect_providers();
        let count = self.providers.iter().filter(|p| p.is_installed()).count();
        self.push_toast(format!("Detected {count} installed CLI(s)"));
        self.spawn_active_provider();
    }

    pub fn spawn_active_provider(&mut self) {
        let Some(mut provider) = self
            .providers
            .iter()
            .find(|p| p.kind == self.active_provider_kind)
            .cloned()
        else {
            self.pty = None;
            return;
        };

        if !provider.is_installed() {
            self.pty = None;
            self.pty_snapshot.alive = false;
            self.pty_snapshot.rows.clear();
            self.pty_snapshot.transcript_tail.clear();
            return;
        }

        provider.args = provider
            .kind
            .cli_args_for_selection(&self.selected_model_id, &self.selected_effort_id);

        match AgentPtySession::spawn(provider.clone(), &self.handle.root, 64, 28) {
            Ok(session) => {
                self.pty = Some(session);
                self.push_toast(format!("Started {}", provider.kind.display_name()));
            }
            Err(e) => {
                self.pty = None;
                self.activity.push(ActivityItem {
                    role: "system",
                    text: format!("Could not launch {}: {e}", provider.kind.display_name()),
                    is_sync_event: false,
                });
            }
        }
    }

    pub fn toggle_attach_skill(&mut self, skill_id: &str) {
        if let Some(pos) = self.attached_skill_ids.iter().position(|s| s == skill_id) {
            self.attached_skill_ids.remove(pos);
        } else {
            self.attached_skill_ids.push(skill_id.to_string());
        }
    }

    pub fn reload_skills(&mut self) {
        self.skills = discover_skills(&self.handle.root);
        self.push_toast(format!("Loaded {} skill(s)", self.skills.len()));
    }

    pub fn open_skills_folder(&mut self) {
        if let Some(dir) = deisgnr_agent::skills::user_skills_dir() {
            let _ = std::fs::create_dir_all(&dir);
            let _ = std::process::Command::new("open").arg(&dir).spawn();
            self.push_toast("Opened ~/.designr/skills in Finder");
        }
    }

    pub fn new_chat(&mut self) {
        self.cancel_active_turn();
        self.chat_messages.clear();
        self.chat_session_id = None;
        self.push_toast("Started new chat");
    }

    pub fn cancel_active_turn(&mut self) {
        if let Some(turn) = self.active_turn.take() {
            turn.cancel();
        }
        if let Some(last) = self.chat_messages.last_mut() {
            last.streaming = false;
        }
    }

    pub fn switch_provider(&mut self, kind: AgentKind) {
        self.active_provider_kind = kind;
        let (fam, eff) = kind.default_selection();
        self.selected_model_id = fam.to_string();
        self.selected_effort_id = eff.to_string();
        self.chat_session_id = None;
        if self.ai_mode == AiMode::Terminal {
            self.spawn_active_provider();
        }
    }

    pub fn switch_model_and_effort(&mut self, family_id: &str, effort_id: &str) {
        self.selected_model_id = family_id.to_string();
        self.selected_effort_id = effort_id.to_string();
        if self.ai_mode == AiMode::Terminal {
            self.spawn_active_provider();
        }
    }

    pub fn retry_in_turbo(&mut self) {
        self.permission_mode = PermissionMode::Turbo;
        self.push_toast("Switched to Turbo mode");
        if let Some(prompt) = self.last_user_prompt.clone() {
            self.send_ai_prompt(&prompt);
        }
    }

    pub fn send_ai_prompt(&mut self, raw_prompt: &str) {
        let trimmed = raw_prompt.trim();
        if trimmed.is_empty() {
            return;
        }
        self.last_user_prompt = Some(trimmed.to_string());
        let slide = self.active_slide();
        let selected_element = self
            .selected_element()
            .map(|e| (e.id.clone(), e.name.clone()));
        let available_assets = list_local_images(&self.handle.assets_dir())
            .into_iter()
            .filter_map(|p| {
                p.file_name()
                    .and_then(|n| n.to_str())
                    .map(|n| format!("assets/{n}"))
            })
            .collect();

        let ctx = PromptContext {
            deck_title: self.deck.title.clone(),
            slide_index: self.active_slide,
            slide_name: slide.name.clone(),
            slide_id: slide.id.clone(),
            selected_element,
            available_assets,
        };

        let attached_skills: Vec<Skill> = self
            .attached_skill_ids
            .iter()
            .filter_map(|id| self.skills.iter().find(|s| &s.id == id).cloned())
            .collect();
        let skill_names: Vec<String> = attached_skills.iter().map(|s| s.name.clone()).collect();
        let full = build_chat_prompt(trimmed, &ctx, &attached_skills);

        // If user is in Raw Terminal mode, send to PTY directly
        if self.ai_mode == AiMode::Terminal {
            if let Some(pty) = &self.pty {
                let _ = pty.send_line(&full);
            }
            self.prompt_draft.clear();
            return;
        }

        // Cancel any previous in-flight turn
        self.cancel_active_turn();

        self.chat_messages.push(ChatMessage {
            role: ChatRole::User,
            text: trimmed.to_string(),
            steps: Vec::new(),
            skills_used: skill_names,
            streaming: false,
        });
        self.chat_messages.push(ChatMessage {
            role: ChatRole::Assistant,
            text: String::new(),
            steps: Vec::new(),
            skills_used: Vec::new(),
            streaming: true,
        });

        let Some(provider) = self
            .providers
            .iter()
            .find(|p| p.kind == self.active_provider_kind)
            .cloned()
        else {
            if let Some(last) = self.chat_messages.last_mut() {
                last.role = ChatRole::Error;
                last.text = "No agent CLI selected.".into();
                last.streaming = false;
            }
            self.prompt_draft.clear();
            return;
        };

        match ChatTurnHandle::spawn(
            &provider,
            &self.handle.root,
            &full,
            &self.selected_model_id,
            &self.selected_effort_id,
            self.chat_session_id.as_deref(),
            self.permission_mode,
        ) {
            Ok(handle) => {
                self.active_turn = Some(handle);
            }
            Err(e) => {
                if let Some(last) = self.chat_messages.last_mut() {
                    last.role = ChatRole::Error;
                    last.text = format!("{e}");
                    last.streaming = false;
                }
            }
        }
        self.prompt_draft.clear();
    }

    pub fn enter_present_mode(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.presenting = true;
        self.selected_id = None;
        self.top_dropdown = TopDropdown::None;
        self.share_menu_open = false;
        self.composer_menu = ComposerMenu::None;
        self.input_focus = InputFocus::Canvas;
        self.focus_handle.focus(window, cx);
    }

    pub fn exit_present_mode(&mut self) {
        self.presenting = false;
    }

    pub fn next_slide(&mut self) {
        if self.active_slide + 1 < self.deck.slides.len() {
            self.active_slide += 1;
        }
    }

    pub fn prev_slide(&mut self) {
        if self.active_slide > 0 {
            self.active_slide -= 1;
        }
    }

    pub fn handle_key_down(&mut self, ev: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let key = ev.keystroke.key.as_str();
        let cmd = ev.keystroke.modifiers.platform;
        let shift = ev.keystroke.modifiers.shift;
        let ctrl = ev.keystroke.modifiers.control;

        // Present Mode navigation & exit
        if self.presenting {
            match key {
                "escape" => self.exit_present_mode(),
                "right" | "down" | "space" | "enter" => self.next_slide(),
                "left" | "up" | "backspace" => self.prev_slide(),
                _ => {}
            }
            cx.notify();
            return;
        }

        // Close modals on Escape first
        if key == "escape" && (self.settings_open || self.create_modal_open) {
            self.settings_open = false;
            self.create_modal_open = false;
            self.input_focus = InputFocus::Canvas;
            self.text_all_selected = false;
            cx.notify();
            return;
        }

        // Standard macOS text clipboard & select-all shortcuts (Cmd+A / Cmd+C / Cmd+X / Cmd+V)
        if cmd && matches!(key, "a" | "c" | "x" | "v") && self.is_text_input_focused() {
            match key {
                "a" => {
                    self.text_all_selected = true;
                }
                "c" => {
                    if let Some(txt) = self.current_text_input_value() {
                        cx.write_to_clipboard(ClipboardItem::new_string(txt));
                    }
                }
                "x" => {
                    if let Some(txt) = self.current_text_input_value() {
                        cx.write_to_clipboard(ClipboardItem::new_string(txt));
                        self.clear_current_text_input();
                    }
                    self.text_all_selected = false;
                }
                "v" => {
                    if let Some(pasted) = cx.read_from_clipboard().and_then(|c| c.text()) {
                        if self.text_all_selected {
                            self.clear_current_text_input();
                            self.text_all_selected = false;
                        }
                        self.append_to_current_text_input(&pasted);
                    }
                }
                _ => {}
            }
            cx.notify();
            return;
        }

        if cmd && key == "enter" && self.input_focus == InputFocus::Prompt {
            let draft = self.prompt_draft.clone();
            self.send_ai_prompt(&draft);
            self.text_all_selected = false;
            cx.notify();
            return;
        }

        if cmd && key == "enter" && self.route == AppRoute::Editor && !self.settings_open {
            self.enter_present_mode(window, cx);
            cx.notify();
            return;
        }

        if cmd && key == "z" && !shift {
            self.undo();
            cx.notify();
            return;
        }
        if cmd && key == "z" && shift {
            self.redo();
            cx.notify();
            return;
        }
        if cmd && shift && key == "a" {
            self.ai_slide.toggle();
            cx.notify();
            return;
        }
        if cmd && key == "\\" {
            self.left_slide.toggle();
            cx.notify();
            return;
        }
        if cmd && key == "d" && self.input_focus == InputFocus::Canvas {
            self.duplicate_selected();
            cx.notify();
            return;
        }

        match self.input_focus {
            InputFocus::Prompt => {
                match key {
                    "enter" => {
                        if self.send_on_cmd_enter {
                            self.prompt_draft.push('\n');
                        } else {
                            let draft = self.prompt_draft.clone();
                            self.send_ai_prompt(&draft);
                        }
                        self.text_all_selected = false;
                    }
                    "backspace" => {
                        if self.text_all_selected {
                            self.prompt_draft.clear();
                            self.text_all_selected = false;
                        } else {
                            self.prompt_draft.pop();
                        }
                    }
                    "escape" => {
                        self.dismiss_popups();
                        self.input_focus = InputFocus::Canvas;
                        self.text_all_selected = false;
                    }
                    _ => {
                        if let Some(ch) = &ev.keystroke.key_char {
                            if self.text_all_selected {
                                self.prompt_draft.clear();
                                self.text_all_selected = false;
                            }
                            self.prompt_draft.push_str(ch);
                        }
                    }
                }
                cx.notify();
            }
            InputFocus::InlineText => {
                let Some(id) = self.selected_id.clone() else {
                    self.input_focus = InputFocus::Canvas;
                    return;
                };
                match key {
                    "escape" => {
                        self.input_focus = InputFocus::Canvas;
                        self.text_all_selected = false;
                        self.record_and_save();
                    }
                    "enter" => {
                        let clear_first = self.text_all_selected;
                        if let Some(el) = self.active_slide_mut().element_by_id_mut(&id) {
                            if let ElementKind::Text { content, .. } = &mut el.kind {
                                if clear_first {
                                    content.clear();
                                }
                                content.push('\n');
                            }
                        }
                        self.text_all_selected = false;
                        self.record_and_save();
                    }
                    "backspace" => {
                        let clear_first = self.text_all_selected;
                        if let Some(el) = self.active_slide_mut().element_by_id_mut(&id) {
                            if let ElementKind::Text { content, .. } = &mut el.kind {
                                if clear_first {
                                    content.clear();
                                } else {
                                    content.pop();
                                }
                            }
                        }
                        self.text_all_selected = false;
                        self.record_and_save();
                    }
                    _ => {
                        if let Some(ch) = &ev.keystroke.key_char {
                            let clear_first = self.text_all_selected;
                            if let Some(el) = self.active_slide_mut().element_by_id_mut(&id) {
                                if let ElementKind::Text { content, .. } = &mut el.kind {
                                    if clear_first {
                                        content.clear();
                                    }
                                    content.push_str(ch);
                                }
                            }
                            self.text_all_selected = false;
                            self.record_and_save();
                        }
                    }
                }
                cx.notify();
            }
            InputFocus::Terminal => {
                if let Some(pty) = &self.pty {
                    if ctrl && key == "c" {
                        let _ = pty.interrupt();
                    } else {
                        match key {
                            "enter" => {
                                let _ = pty.send_bytes(b"\r");
                            }
                            "backspace" => {
                                let _ = pty.send_bytes(&[0x7f]);
                            }
                            "tab" => {
                                let _ = pty.send_bytes(b"\t");
                            }
                            "escape" => {
                                let _ = pty.send_bytes(&[0x1b]);
                            }
                            "up" => {
                                let _ = pty.send_bytes(b"\x1b[A");
                            }
                            "down" => {
                                let _ = pty.send_bytes(b"\x1b[B");
                            }
                            "right" => {
                                let _ = pty.send_bytes(b"\x1b[C");
                            }
                            "left" => {
                                let _ = pty.send_bytes(b"\x1b[D");
                            }
                            _ => {
                                if let Some(ch) = &ev.keystroke.key_char {
                                    let _ = pty.send_bytes(ch.as_bytes());
                                }
                            }
                        }
                    }
                }
                cx.notify();
            }
            InputFocus::FontSize => {
                match key {
                    "enter" => {
                        self.apply_font_size_draft();
                        self.top_dropdown = TopDropdown::None;
                        self.input_focus = InputFocus::Canvas;
                    }
                    "escape" => {
                        self.top_dropdown = TopDropdown::None;
                        self.input_focus = InputFocus::Canvas;
                    }
                    "backspace" => {
                        self.font_size_draft.pop();
                    }
                    _ => {
                        if let Some(ch) = &ev.keystroke.key_char {
                            if ch.chars().all(|c| c.is_ascii_digit() || c == '.')
                                && self.font_size_draft.len() < 4
                            {
                                self.font_size_draft.push_str(ch);
                            }
                        }
                    }
                }
                cx.notify();
            }
            InputFocus::HexColor => {
                match key {
                    "enter" => {
                        let raw = self.hex_color_draft.trim().to_string();
                        let hex = if raw.starts_with('#') {
                            raw
                        } else {
                            format!("#{raw}")
                        };
                        if hex.len() == 7 || hex.len() == 9 {
                            self.apply_color(&hex);
                        }
                        self.input_focus = InputFocus::Canvas;
                    }
                    "escape" => {
                        self.input_focus = InputFocus::Canvas;
                    }
                    "backspace" => {
                        self.hex_color_draft.pop();
                    }
                    _ => {
                        if let Some(ch) = &ev.keystroke.key_char {
                            if ch.chars().all(|c| c.is_ascii_hexdigit() || c == '#')
                                && self.hex_color_draft.len() < 9
                            {
                                self.hex_color_draft.push_str(&ch.to_ascii_uppercase());
                            }
                        }
                    }
                }
                cx.notify();
            }
            InputFocus::DeckName => {
                match key {
                    "enter" => {
                        let new_name = self.slide_name_draft.trim().to_string();
                        if !new_name.is_empty() {
                            self.mutate_deck(|ws| {
                                ws.deck.title = new_name;
                            });
                            self.recents.record_project(&self.handle.root, &self.deck);
                            let _ = self.recents.save();
                            self.recent_cards = build_recent_cards(&self.recents);
                        }
                        self.input_focus = InputFocus::Canvas;
                        self.text_all_selected = false;
                    }
                    "escape" => {
                        self.input_focus = InputFocus::Canvas;
                        self.text_all_selected = false;
                    }
                    "backspace" => {
                        if self.text_all_selected {
                            self.slide_name_draft.clear();
                            self.text_all_selected = false;
                        } else {
                            self.slide_name_draft.pop();
                        }
                    }
                    _ => {
                        if let Some(ch) = &ev.keystroke.key_char {
                            if self.text_all_selected {
                                self.slide_name_draft.clear();
                                self.text_all_selected = false;
                            }
                            if self.slide_name_draft.len() < 64 {
                                self.slide_name_draft.push_str(ch);
                            }
                        }
                    }
                }
                cx.notify();
            }
            InputFocus::CreateTitle => {
                match key {
                    "enter" => self.submit_create_modal(window, cx),
                    "backspace" => {
                        if self.text_all_selected {
                            self.create_title_draft.clear();
                            self.text_all_selected = false;
                        } else {
                            self.create_title_draft.pop();
                        }
                    }
                    _ => {
                        if let Some(ch) = &ev.keystroke.key_char {
                            if self.text_all_selected {
                                self.create_title_draft.clear();
                                self.text_all_selected = false;
                            }
                            if self.create_title_draft.len() < 48 {
                                self.create_title_draft.push_str(ch);
                            }
                        }
                    }
                }
                cx.notify();
            }
            InputFocus::CreateWidth => {
                match key {
                    "enter" => self.submit_create_modal(window, cx),
                    "backspace" => {
                        if self.text_all_selected {
                            self.create_width_draft.clear();
                            self.text_all_selected = false;
                        } else {
                            self.create_width_draft.pop();
                        }
                    }
                    _ => {
                        if let Some(ch) = &ev.keystroke.key_char {
                            if ch.chars().all(|c| c.is_ascii_digit()) {
                                if self.text_all_selected {
                                    self.create_width_draft.clear();
                                    self.text_all_selected = false;
                                }
                                if self.create_width_draft.len() < 4 {
                                    self.create_width_draft.push_str(ch);
                                }
                            }
                        }
                    }
                }
                cx.notify();
            }
            InputFocus::CreateHeight => {
                match key {
                    "enter" => self.submit_create_modal(window, cx),
                    "backspace" => {
                        if self.text_all_selected {
                            self.create_height_draft.clear();
                            self.text_all_selected = false;
                        } else {
                            self.create_height_draft.pop();
                        }
                    }
                    _ => {
                        if let Some(ch) = &ev.keystroke.key_char {
                            if ch.chars().all(|c| c.is_ascii_digit()) {
                                if self.text_all_selected {
                                    self.create_height_draft.clear();
                                    self.text_all_selected = false;
                                }
                                if self.create_height_draft.len() < 4 {
                                    self.create_height_draft.push_str(ch);
                                }
                            }
                        }
                    }
                }
                cx.notify();
            }
            InputFocus::HomeSearch => {
                match key {
                    "escape" => {
                        self.home_search.clear();
                        self.input_focus = InputFocus::Canvas;
                    }
                    "backspace" => {
                        self.home_search.pop();
                    }
                    _ => {
                        if let Some(ch) = &ev.keystroke.key_char {
                            if self.home_search.len() < 48 {
                                self.home_search.push_str(ch);
                            }
                        }
                    }
                }
                cx.notify();
            }
            InputFocus::ElementSearch => {
                match key {
                    "escape" => {
                        self.elements_search.clear();
                        self.input_focus = InputFocus::Canvas;
                        self.text_all_selected = false;
                    }
                    "backspace" => {
                        if self.text_all_selected {
                            self.elements_search.clear();
                            self.text_all_selected = false;
                        } else {
                            self.elements_search.pop();
                        }
                    }
                    _ => {
                        if let Some(ch) = &ev.keystroke.key_char {
                            if self.text_all_selected {
                                self.elements_search.clear();
                                self.text_all_selected = false;
                            }
                            if self.elements_search.len() < 48 {
                                self.elements_search.push_str(ch);
                            }
                        }
                    }
                }
                cx.notify();
            }
            InputFocus::LayerField(field) => {
                match key {
                    "enter" => {
                        self.commit_layer_field(field);
                        self.input_focus = InputFocus::Canvas;
                        self.text_all_selected = false;
                    }
                    "escape" => {
                        self.input_focus = InputFocus::Canvas;
                        self.text_all_selected = false;
                    }
                    "backspace" => {
                        if self.text_all_selected {
                            self.layer_field_draft.clear();
                            self.text_all_selected = false;
                        } else {
                            self.layer_field_draft.pop();
                        }
                    }
                    _ => {
                        if let Some(ch) = &ev.keystroke.key_char {
                            if ch.chars().all(|c| c.is_ascii_digit() || c == '.' || c == '-') {
                                if self.text_all_selected {
                                    self.layer_field_draft.clear();
                                    self.text_all_selected = false;
                                }
                                if self.layer_field_draft.len() < 8 {
                                    self.layer_field_draft.push_str(ch);
                                }
                            }
                        }
                    }
                }
                cx.notify();
            }
            InputFocus::SlideStrip => {
                match key {
                    "left" | "up" => {
                        self.go_prev_slide();
                        self.prewarm_adjacent_slides(cx);
                        cx.notify();
                    }
                    "right" | "down" => {
                        self.go_next_slide();
                        self.prewarm_adjacent_slides(cx);
                        cx.notify();
                    }
                    "escape" => {
                        self.input_focus = InputFocus::Canvas;
                        cx.notify();
                    }
                    _ => {}
                }
            }
            InputFocus::Canvas => {
                let step = if shift { 40.0 } else { 10.0 };
                match key {
                    "backspace" | "delete" => {
                        self.delete_selected();
                        cx.notify();
                    }
                    "escape" => {
                        self.top_dropdown = TopDropdown::None;
                        self.select_element(None);
                        cx.notify();
                    }
                    "left" => {
                        if self.selected_id.is_some() {
                            self.nudge_selected(-step, 0.0, cx);
                        } else {
                            self.go_prev_slide();
                            self.prewarm_adjacent_slides(cx);
                            cx.notify();
                        }
                    }
                    "right" => {
                        if self.selected_id.is_some() {
                            self.nudge_selected(step, 0.0, cx);
                        } else {
                            self.go_next_slide();
                            self.prewarm_adjacent_slides(cx);
                            cx.notify();
                        }
                    }
                    "up" => self.nudge_selected(0.0, -step, cx),
                    "down" => self.nudge_selected(0.0, step, cx),
                    _ => {}
                }
            }
        }
    }

    fn nudge_selected(&mut self, dx: f32, dy: f32, cx: &mut Context<Self>) {
        let Some(id) = self.selected_id.clone() else {
            return;
        };
        self.mutate_deck(|ws| {
            if let Some(el) = ws.active_slide_mut().element_by_id_mut(&id) {
                el.x += dx;
                el.y += dy;
            }
        });
        cx.notify();
    }

    fn is_text_input_focused(&self) -> bool {
        matches!(
            self.input_focus,
            InputFocus::Prompt
                | InputFocus::InlineText
                | InputFocus::FontSize
                | InputFocus::HexColor
                | InputFocus::DeckName
                | InputFocus::HomeSearch
                | InputFocus::CreateTitle
                | InputFocus::CreateWidth
                | InputFocus::CreateHeight
        )
    }

    fn current_text_input_value(&self) -> Option<String> {
        match self.input_focus {
            InputFocus::Prompt => Some(self.prompt_draft.clone()),
            InputFocus::FontSize => Some(self.font_size_draft.clone()),
            InputFocus::HexColor => Some(self.hex_color_draft.clone()),
            InputFocus::DeckName => Some(self.slide_name_draft.clone()),
            InputFocus::HomeSearch => Some(self.home_search.clone()),
            InputFocus::CreateTitle => Some(self.create_title_draft.clone()),
            InputFocus::CreateWidth => Some(self.create_width_draft.clone()),
            InputFocus::CreateHeight => Some(self.create_height_draft.clone()),
            InputFocus::InlineText => self.selected_element().and_then(|el| match &el.kind {
                ElementKind::Text { content, .. } => Some(content.clone()),
                _ => None,
            }),
            _ => None,
        }
    }

    fn clear_current_text_input(&mut self) {
        match self.input_focus {
            InputFocus::Prompt => self.prompt_draft.clear(),
            InputFocus::FontSize => self.font_size_draft.clear(),
            InputFocus::HexColor => self.hex_color_draft.clear(),
            InputFocus::DeckName => self.slide_name_draft.clear(),
            InputFocus::HomeSearch => self.home_search.clear(),
            InputFocus::CreateTitle => self.create_title_draft.clear(),
            InputFocus::CreateWidth => self.create_width_draft.clear(),
            InputFocus::CreateHeight => self.create_height_draft.clear(),
            InputFocus::InlineText => {
                if let Some(id) = self.selected_id.clone() {
                    if let Some(el) = self.active_slide_mut().element_by_id_mut(&id) {
                        if let ElementKind::Text { content, .. } = &mut el.kind {
                            content.clear();
                        }
                    }
                    self.record_and_save();
                }
            }
            _ => {}
        }
    }

    fn append_to_current_text_input(&mut self, text: &str) {
        match self.input_focus {
            InputFocus::Prompt => self.prompt_draft.push_str(text),
            InputFocus::FontSize => {
                for c in text.chars().filter(|c| c.is_ascii_digit() || *c == '.') {
                    if self.font_size_draft.len() < 4 {
                        self.font_size_draft.push(c);
                    }
                }
            }
            InputFocus::HexColor => {
                for c in text.chars().filter(|c| c.is_ascii_hexdigit() || *c == '#') {
                    if self.hex_color_draft.len() < 9 {
                        self.hex_color_draft.push(c.to_ascii_uppercase());
                    }
                }
            }
            InputFocus::DeckName => {
                let clean = text.replace('\n', " ");
                for c in clean.chars() {
                    if self.slide_name_draft.len() < 64 {
                        self.slide_name_draft.push(c);
                    }
                }
            }
            InputFocus::HomeSearch => {
                let clean = text.replace('\n', " ");
                for c in clean.chars() {
                    if self.home_search.len() < 48 {
                        self.home_search.push(c);
                    }
                }
            }
            InputFocus::CreateTitle => {
                let clean = text.replace('\n', " ");
                for c in clean.chars() {
                    if self.create_title_draft.len() < 48 {
                        self.create_title_draft.push(c);
                    }
                }
            }
            InputFocus::CreateWidth => {
                for c in text.chars().filter(|c| c.is_ascii_digit()) {
                    if self.create_width_draft.len() < 4 {
                        self.create_width_draft.push(c);
                    }
                }
            }
            InputFocus::CreateHeight => {
                for c in text.chars().filter(|c| c.is_ascii_digit()) {
                    if self.create_height_draft.len() < 4 {
                        self.create_height_draft.push(c);
                    }
                }
            }
            InputFocus::InlineText => {
                if let Some(id) = self.selected_id.clone() {
                    if let Some(el) = self.active_slide_mut().element_by_id_mut(&id) {
                        if let ElementKind::Text { content, .. } = &mut el.kind {
                            content.push_str(text);
                        }
                    }
                    self.record_and_save();
                }
            }
            _ => {}
        }
    }

    /// Top global bar: Home + Entire Deck Name (click to rename) + Folder + Undo/Redo on left,
    /// `✦ Ask AI` + `▶ Present` + single `Share ▾` popover on top-right.
    fn render_top_header(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let renaming = self.input_focus == InputFocus::DeckName;
        let deck_title = if renaming {
            format!("{}|", self.slide_name_draft)
        } else {
            self.deck.title.clone()
        };

        div()
            .h(px(46.0))
            .w_full()
            .pl(px(82.0)) // clear macOS traffic light buttons
            .pr(px(14.0))
            .border_b_1()
            .border_color(Palette::border())
            .bg(Palette::background())
            .flex()
            .items_center()
            .justify_between()
            // Left: Home button + Active Slide Name (click to rename) + Folder + Undo/Redo
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.0))
                    .child(
                        div()
                            .id("btn-go-home")
                            .h(px(28.0))
                            .w(px(28.0))
                            .rounded(geo::radius_row())
                            .hover(|s| s.bg(Palette::accent_hover()))
                            .cursor_pointer()
                            .flex()
                            .items_center()
                            .justify_center()
                            .on_click(cx.listener(|ws, _, _, cx| {
                                ws.go_home();
                                cx.notify();
                            }))
                            .child(icon(Icon::Home, 15.0, Palette::foreground())),
                    )
                    .child(div().w(px(1.0)).h(px(18.0)).bg(Palette::border()))
                    .child(
                        div()
                            .id("header-slide-name")
                            .px(px(8.0))
                            .py(px(4.0))
                            .rounded(geo::radius_row())
                            .bg(if renaming {
                                Palette::secondary()
                            } else {
                                gpui::transparent_black()
                            })
                            .border_1()
                            .border_color(if renaming {
                                Palette::selection_blue()
                            } else {
                                gpui::transparent_black()
                            })
                            .hover(|s| s.bg(Palette::accent_hover()))
                            .cursor_text()
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|ws, _, window, cx| {
                                    cx.stop_propagation();
                                    ws.focus_handle.focus(window, cx);
                                    ws.slide_name_draft = ws.deck.title.clone();
                                    ws.input_focus = InputFocus::DeckName;
                                    ws.text_all_selected = false;
                                    cx.notify();
                                }),
                            )
                            .text_size(px(13.5))
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .text_color(Palette::foreground())
                            .child(deck_title),
                    )
                    .child(
                        components::ghost_button("open-folder", "Folder", false).on_click(
                            cx.listener(|ws, _, _, cx| ws.open_project_folder_dialog(cx)),
                        ),
                    )
                    .child(div().w(px(1.0)).h(px(18.0)).bg(Palette::border()))
                    .child(
                        components::ghost_button("btn-undo", "Undo", false)
                            .opacity(if self.history.can_undo() { 1.0 } else { 0.4 })
                            .on_click(cx.listener(|ws, _, _, cx| {
                                ws.undo();
                                cx.notify();
                            })),
                    )
                    .child(
                        components::ghost_button("btn-redo", "Redo", false)
                            .opacity(if self.history.can_redo() { 1.0 } else { 0.4 })
                            .on_click(cx.listener(|ws, _, _, cx| {
                                ws.redo();
                                cx.notify();
                            })),
                    ),
            )
            // Top-Right: `✦ Ask AI` + `▶ Present` + Single `Share ▾` button
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.0))
                    .child(
                        div()
                            .id("toggle-ai")
                            .h(px(28.0))
                            .px(px(10.0))
                            .rounded(geo::radius_control())
                            .border_1()
                            .border_color(if self.ai_slide.open {
                                Palette::selection_blue()
                            } else {
                                Palette::input()
                            })
                            .bg(Palette::background())
                            .hover(|s| s.bg(Palette::accent_hover()))
                            .cursor_pointer()
                            .flex()
                            .items_center()
                            .gap(px(5.0))
                            .on_click(cx.listener(|ws, _, _, cx| {
                                ws.share_menu_open = false;
                                ws.ai_slide.toggle();
                                cx.notify();
                            }))
                            .child(icon(
                                Icon::Sparkles,
                                13.0,
                                if self.ai_slide.open {
                                    Palette::selection_blue()
                                } else {
                                    Palette::foreground()
                                },
                            ))
                            .child(
                                div()
                                    .text_size(px(12.5))
                                    .font_weight(gpui::FontWeight::MEDIUM)
                                    .text_color(if self.ai_slide.open {
                                        Palette::selection_blue()
                                    } else {
                                        Palette::foreground()
                                    })
                                    .child("Ask AI"),
                            ),
                    )
                    .child(
                        div()
                            .id("btn-present")
                            .h(px(28.0))
                            .px(px(10.0))
                            .rounded(geo::radius_control())
                            .border_1()
                            .border_color(Palette::input())
                            .bg(Palette::background())
                            .hover(|s| s.bg(Palette::accent_hover()))
                            .cursor_pointer()
                            .flex()
                            .items_center()
                            .gap(px(5.0))
                            .on_click(cx.listener(|ws, _, window, cx| {
                                ws.enter_present_mode(window, cx);
                                cx.notify();
                            }))
                            .child(icon(Icon::Play, 12.0, Palette::foreground()))
                            .child(
                                div()
                                    .text_size(px(12.5))
                                    .font_weight(gpui::FontWeight::MEDIUM)
                                    .text_color(Palette::foreground())
                                    .child("Present"),
                            ),
                    )
                    .child(
                        div()
                            .id("btn-share")
                            .h(px(28.0))
                            .px(px(11.0))
                            .rounded(geo::radius_control())
                            .bg(Palette::primary())
                            .hover(|s| s.opacity(0.9))
                            .cursor_pointer()
                            .flex()
                            .items_center()
                            .gap(px(5.0))
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|_, _, _, cx| cx.stop_propagation()),
                            )
                            .on_click(cx.listener(|ws, _, _, cx| {
                                ws.share_menu_open = !ws.share_menu_open;
                                cx.notify();
                            }))
                            .child(
                                div()
                                    .text_size(px(12.5))
                                    .font_weight(gpui::FontWeight::MEDIUM)
                                    .text_color(Palette::primary_foreground())
                                    .child("Share"),
                            )
                            .child(icon(Icon::ChevronDown, 12.0, Palette::primary_foreground())),
                    ),
            )
    }

    fn render_share_popover(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let quality = self.active_export_quality();
        let (pw, ph) = quality.pixel_dimensions(self.deck.width, self.deck.height);
        let quality_hint = match quality {
            ExportQuality::Low => format!("{pw} × {ph} px · Compact file size"),
            ExportQuality::High1080p => format!("{pw} × {ph} px · Crisp Full HD"),
            ExportQuality::High4K => format!("{pw} × {ph} px · 4K Ultra HD"),
        };
        let is_png = self.export_format == ExportFormat::Png;
        let is_low = self.export_quality_tier == ExportQualityTier::Low;
        let is_4k = self.export_high_res == HighResolution::Ultra4K;
        let export_label = if self.export_in_progress {
            "Exporting…".to_string()
        } else if is_png {
            "Choose Folder & Export PNGs…".to_string()
        } else {
            "Choose Folder & Export PDF…".to_string()
        };

        div()
            .id("share-popover")
            .absolute()
            .top(px(50.0))
            .right(px(14.0))
            .w(px(284.0))
            .p(px(12.0))
            .rounded(geo::radius_control())
            .bg(Palette::popover())
            .border_1()
            .border_color(Palette::border())
            .shadow(shadow::popover())
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|_, _, _, cx| cx.stop_propagation()),
            )
            .flex()
            .flex_col()
            .gap(px(10.0))
            // Header
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .text_size(px(13.0))
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .text_color(Palette::foreground())
                            .child("Export Deck"),
                    )
                    .child(
                        div()
                            .text_size(px(10.5))
                            .text_color(Palette::muted_foreground())
                            .child(format!("{} slide(s)", self.deck.slides.len())),
                    ),
            )
            // Format segmented selector
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(4.0))
                    .child(
                        div()
                            .text_size(px(10.5))
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .text_color(Palette::muted_foreground())
                            .child("FORMAT"),
                    )
                    .child(
                        div()
                            .p(px(3.0))
                            .rounded(geo::radius_row())
                            .bg(Palette::secondary())
                            .flex()
                            .gap(px(3.0))
                            .child(
                                div()
                                    .id("exp-fmt-png")
                                    .flex_1()
                                    .h(px(28.0))
                                    .rounded(px(6.0))
                                    .bg(if is_png {
                                        Palette::popover()
                                    } else {
                                        gpui::transparent_black()
                                    })
                                    .when(is_png, |d| d.shadow(shadow::xs()))
                                    .cursor_pointer()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .text_size(px(12.0))
                                    .font_weight(if is_png {
                                        gpui::FontWeight::MEDIUM
                                    } else {
                                        gpui::FontWeight::NORMAL
                                    })
                                    .text_color(Palette::foreground())
                                    .on_click(cx.listener(|ws, _, _, cx| {
                                        ws.export_format = ExportFormat::Png;
                                        cx.notify();
                                    }))
                                    .child("PNG Slides"),
                            )
                            .child(
                                div()
                                    .id("exp-fmt-pdf")
                                    .flex_1()
                                    .h(px(28.0))
                                    .rounded(px(6.0))
                                    .bg(if !is_png {
                                        Palette::popover()
                                    } else {
                                        gpui::transparent_black()
                                    })
                                    .when(!is_png, |d| d.shadow(shadow::xs()))
                                    .cursor_pointer()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .text_size(px(12.0))
                                    .font_weight(if !is_png {
                                        gpui::FontWeight::MEDIUM
                                    } else {
                                        gpui::FontWeight::NORMAL
                                    })
                                    .text_color(Palette::foreground())
                                    .on_click(cx.listener(|ws, _, _, cx| {
                                        ws.export_format = ExportFormat::Pdf;
                                        cx.notify();
                                    }))
                                    .child("PDF Deck"),
                            ),
                    ),
            )
            // Quality selector (Low vs High up to 4K)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(5.0))
                    .child(
                        div()
                            .text_size(px(10.5))
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .text_color(Palette::muted_foreground())
                            .child("QUALITY"),
                    )
                    .child(
                        div()
                            .p(px(3.0))
                            .rounded(geo::radius_row())
                            .bg(Palette::secondary())
                            .flex()
                            .gap(px(3.0))
                            .child(
                                div()
                                    .id("exp-q-low")
                                    .flex_1()
                                    .h(px(28.0))
                                    .rounded(px(6.0))
                                    .bg(if is_low {
                                        Palette::popover()
                                    } else {
                                        gpui::transparent_black()
                                    })
                                    .when(is_low, |d| d.shadow(shadow::xs()))
                                    .cursor_pointer()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .text_size(px(12.0))
                                    .font_weight(if is_low {
                                        gpui::FontWeight::MEDIUM
                                    } else {
                                        gpui::FontWeight::NORMAL
                                    })
                                    .text_color(Palette::foreground())
                                    .on_click(cx.listener(|ws, _, _, cx| {
                                        ws.export_quality_tier = ExportQualityTier::Low;
                                        cx.notify();
                                    }))
                                    .child("Low"),
                            )
                            .child(
                                div()
                                    .id("exp-q-high")
                                    .flex_1()
                                    .h(px(28.0))
                                    .rounded(px(6.0))
                                    .bg(if !is_low {
                                        Palette::popover()
                                    } else {
                                        gpui::transparent_black()
                                    })
                                    .when(!is_low, |d| d.shadow(shadow::xs()))
                                    .cursor_pointer()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .text_size(px(12.0))
                                    .font_weight(if !is_low {
                                        gpui::FontWeight::MEDIUM
                                    } else {
                                        gpui::FontWeight::NORMAL
                                    })
                                    .text_color(Palette::foreground())
                                    .on_click(cx.listener(|ws, _, _, cx| {
                                        ws.export_quality_tier = ExportQualityTier::High;
                                        cx.notify();
                                    }))
                                    .child("High (up to 4K)"),
                            ),
                    )
                    // High-quality resolution sub-selector (1080p vs 4K)
                    .when(!is_low, |d| {
                        d.child(
                            div()
                                .flex()
                                .gap(px(6.0))
                                .child(
                                    div()
                                        .id("exp-res-1080")
                                        .flex_1()
                                        .h(px(26.0))
                                        .rounded(px(6.0))
                                        .border_1()
                                        .border_color(if !is_4k {
                                            Palette::selection_blue()
                                        } else {
                                            Palette::border()
                                        })
                                        .bg(if !is_4k {
                                            Palette::selection_fill()
                                        } else {
                                            Palette::popover()
                                        })
                                        .cursor_pointer()
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .text_size(px(11.5))
                                        .font_weight(gpui::FontWeight::MEDIUM)
                                        .text_color(if !is_4k {
                                            Palette::selection_blue()
                                        } else {
                                            Palette::foreground()
                                        })
                                        .on_click(cx.listener(|ws, _, _, cx| {
                                            ws.export_high_res = HighResolution::Hd1080p;
                                            cx.notify();
                                        }))
                                        .child("1080p HD"),
                                )
                                .child(
                                    div()
                                        .id("exp-res-4k")
                                        .flex_1()
                                        .h(px(26.0))
                                        .rounded(px(6.0))
                                        .border_1()
                                        .border_color(if is_4k {
                                            Palette::selection_blue()
                                        } else {
                                            Palette::border()
                                        })
                                        .bg(if is_4k {
                                            Palette::selection_fill()
                                        } else {
                                            Palette::popover()
                                        })
                                        .cursor_pointer()
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .text_size(px(11.5))
                                        .font_weight(gpui::FontWeight::MEDIUM)
                                        .text_color(if is_4k {
                                            Palette::selection_blue()
                                        } else {
                                            Palette::foreground()
                                        })
                                        .on_click(cx.listener(|ws, _, _, cx| {
                                            ws.export_high_res = HighResolution::Ultra4K;
                                            cx.notify();
                                        }))
                                        .child("4K Ultra HD"),
                                ),
                        )
                    })
                    .child(
                        div()
                            .text_size(px(10.5))
                            .text_color(Palette::muted_foreground())
                            .child(quality_hint),
                    ),
            )
            // Primary Export button (opens native macOS folder picker)
            .child(
                components::primary_button("share-export-run", export_label)
                    .w_full()
                    .h(px(34.0))
                    .when(self.export_in_progress, |d| d.opacity(0.6))
                    .on_click(cx.listener(|ws, _, _, cx| {
                        ws.start_export_with_folder_picker(cx);
                    })),
            )
            .child(div().h(px(1.0)).w_full().bg(Palette::border()))
            // Quick Finder links
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(2.0))
                    .when_some(self.last_export_dir.clone(), |d, dir| {
                        let name = dir
                            .file_name()
                            .and_then(|n| n.to_str())
                            .unwrap_or("Export Folder")
                            .to_string();
                        d.child(
                            div()
                                .id("share-last-export")
                                .px(px(8.0))
                                .py(px(6.0))
                                .rounded(geo::radius_row())
                                .hover(|s| s.bg(Palette::accent_hover()))
                                .cursor_pointer()
                                .on_click(cx.listener(|ws, _, _, cx| {
                                    ws.share_menu_open = false;
                                    ws.reveal_last_export_in_finder();
                                    cx.notify();
                                }))
                                .flex()
                                .items_center()
                                .gap(px(6.0))
                                .child(icon(Icon::Folder, 13.0, Palette::selection_blue()))
                                .child(
                                    div()
                                        .text_size(px(11.5))
                                        .text_color(Palette::foreground())
                                        .child(format!("Open {name}/ in Finder")),
                                ),
                        )
                    })
                    .child(
                        div()
                            .id("share-finder")
                            .px(px(8.0))
                            .py(px(6.0))
                            .rounded(geo::radius_row())
                            .hover(|s| s.bg(Palette::accent_hover()))
                            .cursor_pointer()
                            .on_click(cx.listener(|ws, _, _, cx| {
                                ws.share_menu_open = false;
                                ws.reveal_project_in_finder();
                                cx.notify();
                            }))
                            .flex()
                            .items_center()
                            .gap(px(6.0))
                            .child(icon(Icon::Folder, 13.0, Palette::muted_foreground()))
                            .child(
                                div()
                                    .text_size(px(11.5))
                                    .text_color(Palette::muted_foreground())
                                    .child("Open Project Folder in Finder"),
                            ),
                    ),
            )
    }
}

impl Render for DeisgnrWorkspace {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.route == AppRoute::Home {
            return home::render_home_page(self, cx).into_any_element();
        }

        let win_size = window.viewport_size();

        // Full-window theater Present Mode
        if self.presenting {
            let pad_x = 48.0;
            let pad_y = 72.0;
            let avail_w = (f32::from(win_size.width) - pad_x).max(320.0);
            let avail_h = (f32::from(win_size.height) - pad_y).max(180.0);
            let scale = (avail_w / self.deck.width).min(avail_h / self.deck.height);
            let stage_w = self.deck.width * scale;
            let stage_h = self.deck.height * scale;
            let current_num = self.active_slide + 1;
            let total_num = self.deck.slides.len();

            return div()
                .id("deisgnr-present-root")
                .track_focus(&self.focus_handle)
                .on_key_down(cx.listener(Self::handle_key_down))
                .size_full()
                .bg(gpui::rgb(0x0A0A0A))
                .font_family(".SystemUIFont")
                .relative()
                .flex()
                .items_center()
                .justify_center()
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|ws, _, window, cx| {
                        ws.focus_handle.focus(window, cx);
                        ws.next_slide();
                        cx.notify();
                    }),
                )
                .child(canvas::render_present_stage(self, stage_w, stage_h, scale))
                // Minimal floating bottom-center Present HUD
                .child(
                    div()
                        .id("present-hud")
                        .absolute()
                        .bottom(px(18.0))
                        .px(px(12.0))
                        .py(px(6.0))
                        .rounded(px(20.0))
                        .bg(gpui::rgba(0x1C1C1CE6))
                        .border_1()
                        .border_color(gpui::rgba(0xFFFFFF22))
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(|_, _, _, cx| cx.stop_propagation()),
                        )
                        .flex()
                        .items_center()
                        .gap(px(10.0))
                        .child(
                            div()
                                .id("pres-prev")
                                .px(px(8.0))
                                .py(px(3.0))
                                .rounded(px(10.0))
                                .hover(|s| s.bg(gpui::rgba(0xFFFFFF18)))
                                .cursor_pointer()
                                .text_size(px(12.5))
                                .text_color(gpui::rgb(0xFAFAFA))
                                .on_click(cx.listener(|ws, _, _, cx| {
                                    ws.prev_slide();
                                    cx.notify();
                                }))
                                .child("←"),
                        )
                        .child(
                            div()
                                .text_size(px(12.0))
                                .font_weight(gpui::FontWeight::MEDIUM)
                                .text_color(gpui::rgb(0xD4D4D4))
                                .child(format!("{current_num} / {total_num}")),
                        )
                        .child(
                            div()
                                .id("pres-next")
                                .px(px(8.0))
                                .py(px(3.0))
                                .rounded(px(10.0))
                                .hover(|s| s.bg(gpui::rgba(0xFFFFFF18)))
                                .cursor_pointer()
                                .text_size(px(12.5))
                                .text_color(gpui::rgb(0xFAFAFA))
                                .on_click(cx.listener(|ws, _, _, cx| {
                                    ws.next_slide();
                                    cx.notify();
                                }))
                                .child("→"),
                        )
                        .child(div().w(px(1.0)).h(px(14.0)).bg(gpui::rgba(0xFFFFFF22)))
                        .child(
                            div()
                                .id("pres-exit")
                                .px(px(8.0))
                                .py(px(3.0))
                                .rounded(px(10.0))
                                .hover(|s| s.bg(gpui::rgba(0xFFFFFF18)))
                                .cursor_pointer()
                                .text_size(px(11.5))
                                .text_color(gpui::rgb(0xA1A1A1))
                                .on_click(cx.listener(|ws, _, _, cx| {
                                    ws.exit_present_mode();
                                    cx.notify();
                                }))
                                .child("Exit (Esc)"),
                        ),
                )
                .into_any_element();
        }

        let now = Instant::now();
        let target_drawer_w = match self.tool_tab {
            ToolTab::Element | ToolTab::Layers => 280.0,
            _ => 232.0,
        };
        let drawer_w = (target_drawer_w * self.left_slide.progress(now)).round();
        let left_total_w = 64.0 + drawer_w;
        let right_w = (geo::ai_panel_w() * self.ai_slide.progress(now)).round();

        // Compute responsive 16:9 stage scale inside center viewport (accounting for top bar & bottom slide strip)
        let avail_w = (f32::from(win_size.width) - left_total_w - right_w - 72.0).max(320.0);
        let avail_h = (f32::from(win_size.height) - 260.0).max(180.0);
        let base_scale = (avail_w / self.deck.width).min(avail_h / self.deck.height);
        self.stage_scale = (base_scale * self.zoom).clamp(0.18, 1.25);

        let toast_el = self.toast.as_ref().map(|(msg, _)| {
            div()
                .absolute()
                .top(px(58.0))
                .right(px(20.0))
                .px(px(14.0))
                .py(px(8.0))
                .rounded(geo::radius_control())
                .bg(Palette::popover())
                .shadow(shadow::popover())
                .text_size(px(12.0))
                .font_weight(gpui::FontWeight::MEDIUM)
                .text_color(Palette::foreground())
                .child(msg.clone())
        });

        div()
            .id("deisgnr-root")
            .track_focus(&self.focus_handle)
            .on_key_down(cx.listener(Self::handle_key_down))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|ws, _, _, cx| {
                    ws.dismiss_popups();
                    cx.notify();
                }),
            )
            .size_full()
            .flex()
            .flex_col()
            .font_family(".SystemUIFont")
            .text_color(Palette::foreground())
            .relative()
            // Top bar with project controls on left and Export PNG/PDF on top-right
            .child(self.render_top_header(cx))
            // Main 3-column studio body
            .child(
                div()
                    .flex_1()
                    .w_full()
                    .overflow_hidden()
                    .flex()
                    .flex_row()
                    // 1. Left side: translucent rail + expandable element/color/frame/image drawer
                    .child(left_rail::render_left_panel(self, drawer_w, cx))
                    // 2. Center: Top contextual action bar + 16:9 canvas + bottom-middle slide strip
                    .child(
                        div()
                            .flex_1()
                            .h_full()
                            .bg(Palette::desk())
                            .shadow(shadow::plane())
                            .flex()
                            .flex_col()
                            .relative()
                            .overflow_hidden()
                            // Canvas viewport (with floating top contextual selection bar)
                            .child(
                                div()
                                    .flex_1()
                                    .w_full()
                                    .relative()
                                    .overflow_hidden()
                                    .flex()
                                    .flex_col()
                                    .child(canvas::render_stage(self, cx))
                                    .when_some(
                                        inspector::render_top_contextual_bar(self, now, cx),
                                        |d, bar| d.child(bar),
                                    ),
                            )
                            // 3. Bottom-middle horizontal slide filmstrip
                            .child(slide_strip::render_bottom_slide_strip(self, cx)),
                    )
                    // Right collapsible Hybrid AI CLI side tab
                    .when(right_w > 1.0, |d| {
                        d.child(ai_panel::render_ai_panel(self, right_w, cx))
                    }),
            )
            .when(self.share_menu_open, |d| {
                d.child(self.render_share_popover(cx))
            })
            .when(self.settings_open, |d| {
                d.child(settings_modal::render_settings_modal(self, cx))
            })
            .when_some(toast_el, |d, t| d.child(t))
            .into_any_element()
    }
}

fn build_recent_cards(store: &RecentStore) -> Vec<RecentCard> {
    store
        .entries
        .iter()
        .map(|entry| {
            let deck_file = if entry.path.join("deck.designr.json").is_file() {
                entry.path.join("deck.designr.json")
            } else {
                entry.path.join("deck.deisgnr.json")
            };
            let parsed = std::fs::read(&deck_file)
                .ok()
                .and_then(|b| serde_json::from_slice::<Deck>(&b).ok());
            match parsed {
                Some(deck) => RecentCard {
                    entry: RecentEntry {
                        title: deck.title.clone(),
                        slide_count: deck.slides.len(),
                        ..entry.clone()
                    },
                    cover_slide: deck.slides.first().cloned(),
                    deck_w: deck.width,
                    deck_h: deck.height,
                },
                None => RecentCard {
                    entry: entry.clone(),
                    cover_slide: None,
                    deck_w: 1920.0,
                    deck_h: 1080.0,
                },
            }
        })
        .collect()
}

fn start_file_watcher(
    root: &PathBuf,
    dirty_flag: Arc<AtomicBool>,
) -> Option<RecommendedWatcher> {
    let watch_root = std::fs::canonicalize(root).unwrap_or_else(|_| root.clone());
    let mut watcher = notify::recommended_watcher(move |res: notify::Result<Event>| {
        if res.is_ok() {
            dirty_flag.store(true, Ordering::SeqCst);
        }
    })
    .ok()?;
    let _ = watcher.watch(&watch_root, RecursiveMode::Recursive);
    Some(watcher)
}

pub fn elements_overlap(a: &Element, b: &Element) -> bool {
    a.x < b.x + b.w && a.x + a.w > b.x && a.y < b.y + b.h && a.y + a.h > b.y
}

pub fn apply_page_alignment(el: &mut Element, deck_w: f32, deck_h: f32, align: PageAlign) {
    match align {
        PageAlign::Top => el.y = 0.0,
        PageAlign::Middle => el.y = ((deck_h - el.h) * 0.5).round(),
        PageAlign::Bottom => el.y = (deck_h - el.h).round(),
        PageAlign::Left => el.x = 0.0,
        PageAlign::Center => el.x = ((deck_w - el.w) * 0.5).round(),
        PageAlign::Right => el.x = (deck_w - el.w).round(),
        PageAlign::CenterBoth => {
            el.x = ((deck_w - el.w) * 0.5).round();
            el.y = ((deck_h - el.h) * 0.5).round();
        }
    }
}

pub fn reorder_elements_vec(els: &mut Vec<Element>, dragged_id: &str, target_id: &str) {
    let Some(from) = els.iter().position(|e| e.id == dragged_id) else {
        return;
    };
    let Some(to) = els.iter().position(|e| e.id == target_id) else {
        return;
    };
    if from == to {
        return;
    }
    let item = els.remove(from);
    let insert_idx = to.min(els.len());
    els.insert(insert_idx, item);
}

#[cfg(test)]
mod layer_tests {
    use super::*;

    #[test]
    fn overlap_detection_works() {
        let a = Element::new_shape("A", ShapeKind::Rect, 100.0, 100.0, 200.0, 200.0);
        let b = Element::new_shape("B", ShapeKind::Rect, 250.0, 250.0, 200.0, 200.0);
        let c = Element::new_shape("C", ShapeKind::Rect, 400.0, 100.0, 100.0, 100.0);
        assert!(elements_overlap(&a, &b));
        assert!(!elements_overlap(&a, &c));
    }

    #[test]
    fn page_alignment_positions_correctly() {
        let mut el = Element::new_shape("Box", ShapeKind::Rect, 12.0, 34.0, 400.0, 200.0);
        apply_page_alignment(&mut el, 1920.0, 1080.0, PageAlign::CenterBoth);
        assert_eq!((el.x, el.y), (760.0, 440.0));
        apply_page_alignment(&mut el, 1920.0, 1080.0, PageAlign::Top);
        assert_eq!(el.y, 0.0);
        apply_page_alignment(&mut el, 1920.0, 1080.0, PageAlign::Right);
        assert_eq!(el.x, 1520.0);
        apply_page_alignment(&mut el, 1920.0, 1080.0, PageAlign::Bottom);
        assert_eq!(el.y, 880.0);
        apply_page_alignment(&mut el, 1920.0, 1080.0, PageAlign::Left);
        assert_eq!(el.x, 0.0);
    }

    #[test]
    fn reorder_elements_moves_dragged_to_target_index() {
        let mut els = vec![
            Element::new_shape("Back", ShapeKind::Rect, 0.0, 0.0, 100.0, 100.0),
            Element::new_shape("Mid", ShapeKind::Rect, 0.0, 0.0, 100.0, 100.0),
            Element::new_shape("Front", ShapeKind::Rect, 0.0, 0.0, 100.0, 100.0),
        ];
        let back_id = els[0].id.clone();
        let front_id = els[2].id.clone();
        reorder_elements_vec(&mut els, &back_id, &front_id);
        assert_eq!(els[2].id, back_id);
        assert_eq!(els.len(), 3);
    }
}
