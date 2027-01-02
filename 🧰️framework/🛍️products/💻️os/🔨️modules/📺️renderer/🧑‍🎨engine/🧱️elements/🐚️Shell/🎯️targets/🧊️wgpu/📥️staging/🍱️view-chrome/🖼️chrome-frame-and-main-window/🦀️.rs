//! 🍱️ `shell-view-chrome` staging of `chrome-frame-and-main-window`: RENDERER-WP4 steps S0 and T1, the part of the former chunk that plan Appendix B and C (re-homed by the call graph) assign to this crate.
//!
//! Members of tier-1 crates are methods of their component struct with the lower components as parameters; use-case members stay `impl ShellState` and address the components as `self.<component>.<field>`; a private item that crossed a module boundary was widened to `pub(super)`.

use super::*;
use semio_renderer_wgpu_ui_engine::retained_ui_engine::{insert_slot, DropPlaceState, DropRect};

//#region ShellChrome

#[derive(Default)]
pub struct ShellChromeChildCursor {
    pub empty_notice_lines: Vec<(std::ops::Range<usize>, Rect)>,
    pub empty_notice_text: &'static str,
    pub phase: u16,
    pub item: usize,
    pub scalar: usize,
    pub x: f32,
    pub right: f32,
    pub flag: bool,
    pub fault: bool,
    pub group_phase: u8,
    pub navbar_controls: Vec<ShellNavbarControl>,
    pub navbar_role_chip: Option<&'static str>,
    pub utility_has_leading_neighbor: bool,
    pub window_chrome_body: Option<Rect>,
    pub window_history_cell: Option<Rect>,
    pub window_unsaved_cell: Option<Rect>,
    pub utility_window_active: bool,
    pub utility_page_start: usize,
    pub utility_page_next: Option<usize>,
    pub shared_border_plan: HashMap<String, Vec<ChromeBorderPaint>>,
    pub shared_border_rects: HashMap<String, Rect>,
    pub shared_border_frames: Vec<ChromeBorderFrame>,
    pub shared_border_sweep: usize,
    pub shared_border_planned: bool,
    pub document: UiDocumentFrameCursor,
    pub pane_document_owner: Option<ui_contract::UiDocumentRootIdentity>,
    pub window: Option<UiText>,
    pub rect: Option<Rect>,
    pub path: ShellUtilityPath,
    pub depth: usize,
    pub band_glass: usize,
    pub find_rejected: Option<ShellFindItem>,
    pub glyph: RetainedGlyphCursor,
}

/// 🕘️ The device-local key of the recently used colours, shared with the React swatches.
const RECENT_COLOUR_STORAGE_KEY: &str = "semio.color.recent";

impl<'ctx> ChromeViewCtx<'ctx> {
    /// ⏭️ Advances one bounded field or preview page and retains every remaining owner.
    ///
    /// 🏷️ React's `shouldPersistIntroductionSeen(brand)`: a `replayIntroductionOnLoad` or
    /// `ephemeral` brand answers its tour without ever writing a device-local flag, so the next
    /// load replays it. The in-memory answer still stands for THIS session (the tour does not
    /// come back on a republication) — that is React's `dismissedIntroductionAppIds` half.
    pub fn advance_chrome_maintenance_step(&mut self) -> bool {
        if let Some(colours) = semio_ui_wgpu_layout::colour_picker::take_unsaved_recent_colours() {
            if let Ok(text) = serde_json::to_string(&colours) {
                stored_field_set(RECENT_COLOUR_STORAGE_KEY, &text);
            }
        }
        if self.chrome.chrome_present.maintenance.load_requested {
            if semio_ui_wgpu_layout::colour_picker::recent_colours().is_empty() {
                let stored = stored_field_get(RECENT_COLOUR_STORAGE_KEY).and_then(|text| serde_json::from_str::<Vec<String>>(&text).ok()).unwrap_or_default();
                semio_ui_wgpu_layout::colour_picker::restore_recent_colours(&stored);
            }
            self.docs.advance_chrome_preferences_load_step(&mut self.chrome, &mut self.prefs);
        } else if let Some(seen_key) = self.chrome.chrome_present.maintenance.introduction_read.take() {
            let key = format!("{UI_INTRODUCTION_SEEN_STORAGE_KEY_PREFIX}{seen_key}");
            let seen = stored_field_get(&key).as_deref() == Some("true");
            self.chrome.chrome_build.introduction_seen.insert(seen_key.clone(), seen);
            self.docs.auto_start_introduction(&seen_key, seen, &mut self.chrome, &self.tutorial);
        } else if let Some(seen_key) = self.chrome.chrome_present.maintenance.introduction_write.take() {
            if semio_renderer_wgpu_host_base::boot_brand().persists_introduction_seen() {
                let key = format!("{UI_INTRODUCTION_SEEN_STORAGE_KEY_PREFIX}{seen_key}");
                stored_field_set(&key, "true");
            }
        } else if self.chrome.chrome_present.maintenance.layout_requested {
            self.dock.advance_panel_layout_persist_step(&mut self.chrome, &self.docs);
        } else if self.chrome.chrome_present.maintenance.presence_requested {
            self.advance_presence_preview_step();
        } else if self.chrome.chrome_present.maintenance.persist_requested {
            self.prefs.advance_chrome_preferences_persist_step(&mut self.chrome);
        }
        self.surfaces.chrome_maintenance_pending(&self.chrome)
    }

    pub fn advance_presence_preview_step(&mut self) {
        self.chrome.chrome_present.maintenance.presence_requested = false;
        let Some(channel) = self.sync.sync_channel.as_ref() else { return };
        if channel.document_id.len() > SHELL_CHROME_IO_FIELD_BYTES || channel.plugin_id.len() > SHELL_CHROME_IO_FIELD_BYTES || channel.app_id.len() > SHELL_CHROME_IO_FIELD_BYTES {
            return;
        }
        let actor = self.directory.current_shell_actor(channel.instance_id);
        if actor.len() > SHELL_CHROME_IO_FIELD_BYTES {
            return;
        }
        let _document_id = channel.document_id.clone();
        let connected_at_ms = channel.connected_at_ms;
        let label = Some(shell_presence_label(self.directory.identity.as_ref(), &actor)).filter(|value| value.len() <= SHELL_CHROME_IO_FIELD_BYTES);
        let user_id = self.directory.identity.as_ref().map(|identity| identity.user_id.clone()).filter(|value| value.len() <= SHELL_CHROME_IO_FIELD_BYTES);
        let views = self.directory.board_presence_views(&self.surfaces);
        let Some(owner) = self.docs.session.iter().chain(self.docs.spawned_session.iter())
            .find(|session| channel.owns_program(&session.plugin_id, &session.app.id, session.instance_id)) else { return };
        let active_tool = owner.view_state.active_tool_id.clone();
        let ephemeral = self.plugins.plugins.iter().find(|entry| entry.plugin_id == channel.plugin_id).and_then(|plugin| plugin.ephemeral_snapshot(channel.instance_id)).unwrap_or_default();
        let (presence_pack, interaction) = (ephemeral.presence, ephemeral.interaction);
        let peer = PresencePeer { actor, label, presence_pack, connected_at_ms, user_id, role: None, drag_ghost_json: None, interaction, color: None, surface: None, views, ui: None, tool_run: ephemeral.tool_run, principal_kind: None, active_tool, history_edit: ephemeral.history_edit, typing: Vec::new() };
        self.sync.document_host.presence_heartbeat_key(&channel.document_key, chrome_now_ms() as u64, peer);
    }

    pub fn navbar_leading_tab_row_item(&self, index: usize) -> Option<(PanelAnchor, DockTabNode)> {
        self.dock.anchor_tab_row_item(PanelAnchor::TopLeft, index)
    }

    pub fn navbar_center_tab_row_item(&self, index: usize) -> Option<(PanelAnchor, DockTabNode)> {
        self.dock.anchor_tab_row_item(PanelAnchor::TopMiddle, index)
    }

    pub fn navbar_trailing_tab_row_item(&self, index: usize) -> Option<(PanelAnchor, DockTabNode)> {
        let tabs = self.dock.dock_tabs.tabs(PanelAnchor::TopRight);
        let last = tabs.len().checked_sub(1)?;
        tabs.get(last.checked_sub(index)?).cloned().map(|node| (PanelAnchor::TopRight, node))
    }

    pub fn footer_tab_row_item(&self, index: usize) -> Option<(PanelAnchor, DockTabNode)> {
        let mut seen = 0;
        for anchor in [PanelAnchor::BottomLeft, PanelAnchor::BottomMiddle, PanelAnchor::BottomRight] {
            let tabs = self.dock.dock_tabs.tabs(anchor);
            if index < seen + tabs.len() {
                return Some((anchor, tabs[index - seen].clone()));
            }
            seen += tabs.len();
        }
        None
    }

    pub fn navbar_control_band_width(&self, atlas: &mut FontAtlas, theme: &Theme, controls: &[ShellNavbarControl]) -> f32 {
        controls.iter().map(|control| self.navbar_control_width(atlas, theme, control).unwrap_or(0.0)).sum()
    }

    /// 📐️ The one width resolver used by both centred-band reservation and retained paint.
    pub fn navbar_control_width(&self, atlas: &mut FontAtlas, theme: &Theme, control: &ShellNavbarControl) -> Option<f32> {
        let label = self.chrome.chrome_control_label(&control.control_id, &control.label);
        let item = ChromeGroupItem { control_id: control.control_id.as_str(), icon_id: control.icon_id, label: Some(label.as_str()), active: control.active, disabled: false, kind: HitKind::NavbarItem };
        retained_chrome_group_item_width(atlas, theme, &item).map(|width| resolve_shell_navbar_control_width(width.max(theme.control_height), control.width_policy, theme.root_rem_pixels))
    }

    pub fn navbar_center_width(&self, atlas: &mut FontAtlas, theme: &Theme) -> f32 {
        let (controls, role_chip) = self.navbar_center_controls(false);
        let title = self.docs.session.as_ref().map_or_else(|| SHELL_NAVBAR_SESSIONLESS_TITLE.to_string(), |session| shell_navbar_title(&session.app, &self.prefs.terminology_id, self.prefs.active_locale()));
        let logo = theme.gap_standard * SHELL_NAVBAR_LOGO_UI_SPACING;
        let mut logo_title = logo + theme.gap_standard + atlas.measure_text(&title, theme.font_size_body).0 + theme.padding_standard * 2.0;
        if let Some(label) = role_chip {
            let item = ChromeGroupItem { control_id: "", icon_id: None, label: Some(label), active: false, disabled: false, kind: HitKind::Button };
            logo_title += retained_chrome_group_item_width(atlas, theme, &item).unwrap_or(0.0);
        }
        logo_title + self.navbar_control_band_width(atlas, theme, &controls) + self.dock.chrome_tab_band_width(atlas, theme, PanelAnchor::TopMiddle)
    }

    /// 🧩 Composes the app controls in their paint order and the role label when the switcher is absent.
    pub(super) fn navbar_center_controls(&self, mobile: bool) -> (Vec<ShellNavbarControl>, Option<&'static str>) {
        let Some(session) = self.docs.session.as_ref() else { return (Vec::new(), None) };
        let is_de = self.prefs.locale_id == "de";
        let terminology = self.prefs.active_terminology();
        let locale = self.prefs.active_locale();
        let roles = self.plugins.plugins.iter().find(|entry| entry.plugin_id == session.plugin_id)
            .map(|entry| shell_role_controls(&entry.manifest.apps, &session.app, terminology, locale, &self.chrome.shortcut_table()))
            .unwrap_or_default();
        let role_chip = roles.is_empty().then(|| shell_surface_role_chip_text(session.app.role, is_de));
        let menu_control = |control_id: String, label: String| ShellNavbarControl { control_id, icon_id: None, label, active: false, width_policy: None };
        let titles = if self.prefs.menu_bar_hidden { Vec::new() } else { self.docs.menu_bar_titles(self.dock.menu_window(&self.docs, &self.windows, &self.plugins, None), &self.plugins, &self.prefs) };
        if mobile {
            let compact = (!titles.is_empty()).then(|| menu_control(semio_renderer_wgpu_shell_docs::SHELL_MENU_COMPACT_CONTROL_ID.to_owned(), if is_de { "Menü" } else { "Menu" }.to_owned()));
            return (compact.into_iter().chain(roles).collect(), role_chip);
        }
        let menus = titles.into_iter().map(|(id, label)| menu_control(format!("{}{id}", semio_renderer_wgpu_shell_docs::SHELL_MENU_CONTROL_PREFIX), label.to_owned()));
        let rows = if semio_renderer_wgpu_host_base::boot_locks().example_id.is_empty() { self.docs.session_example_rows(&self.plugins, &self.prefs) } else { Vec::new() };
        let modes = shell_mode_controls(&session.app, session.view_state.active_mode_id.as_deref(), terminology, locale);
        let example = shell_example_control(&rows, matches!(&self.input.overlay_state, OverlayState::Dropdown(id) if id == "example"), is_de);
        (menus.chain(example).chain(modes).chain(roles).collect(), role_chip)
    }

    pub fn navbar_chrome_layout(&self, atlas: &mut FontAtlas, theme: &Theme, width: f32) -> ShellNavbarChromeLayout {
        let leading_right = theme.padding_standard + self.dock.chrome_tab_band_width(atlas, theme, PanelAnchor::TopLeft);
        let fullscreen_width = self.prefs.fullscreen_item_width(atlas, theme, &self.chrome);
        let top_right_width = self.dock.chrome_tab_band_width(atlas, theme, PanelAnchor::TopRight);
        let fullscreen_left = (width - theme.padding_standard - fullscreen_width).max(theme.padding_standard);
        let trailing_right = fullscreen_left;
        let trailing_left = (trailing_right - top_right_width).max(0.0);
        let occupied = [ShellChromeBandSpan { left: 0.0, right: leading_right }, ShellChromeBandSpan { left: trailing_left, right: width }];
        ShellNavbarChromeLayout { center: shell_chrome_centered_band(width, &occupied, self.navbar_center_width(atlas, theme)), trailing_right }
    }

    pub fn footer_band_width(&self, atlas: &mut FontAtlas, theme: &Theme, anchor: PanelAnchor) -> f32 {
        self.dock.chrome_tab_band_width(atlas, theme, anchor)
    }

    pub fn navbar_leading_tab_row_rect(&self, atlas: &mut FontAtlas, theme: &Theme, index: usize, lead_x: f32, btn_y: f32, btn_h: f32) -> Option<(PanelAnchor, DockTabNode, Rect)> {
        let (anchor, node) = self.navbar_leading_tab_row_item(index)?;
        let item = ChromeGroupItem { control_id: "", icon_id: Some(node.icon_id.as_str()), label: Some(node.label.as_str()), active: false, disabled: false, kind: HitKind::Toggle };
        let item_w = retained_panel_chrome_item_width(atlas, theme, &item)?;
        Some((anchor, node, Rect::new(lead_x.max(theme.padding_standard), btn_y, item_w, btn_h)))
    }

    /// 🧭️ This frame's box for one OPEN anchor: `anchor_panel_rect` plus the anchor's slot in its own
    /// column, so two open anchors in one column band it between them instead of painting over each
    /// other — and the anchor's MEASURED content height, so the panel hugs its content exactly as
    /// React's `<Panel>` does instead of filling its band.
    pub fn anchor_rect(&self, anchor: PanelAnchor, body: Rect, theme: &Theme) -> Rect {
        let mut slots = 0;
        let mut index = 0;
        let mut band_anchor = anchor;
        for candidate in ANCHOR_COLUMN_ORDER {
            if candidate.horizontal() != anchor.horizontal() || !self.dock.anchor_open(candidate) {
                continue;
            }
            if candidate == anchor {
                index = slots;
            }
            if candidate.vertical() != "middle" {
                band_anchor = candidate;
            }
            slots += 1;
        }
        let body = panel_band(band_anchor, body, theme);
        anchor_panel_rect(anchor, self.dock.anchor_state(anchor).size, self.dock.anchor_content_height(anchor, theme), slots, index, body, theme)
    }

    /// 🪟️ Solves this frame's dock layout into `dock_window_plan` and the three drop/pick registries
    /// (`dock_drop_bodies`, `dock_drop_tab_bars`, `window_content_rects`/`window_frames`), which
    /// had no production writer at all before this call site existed. A spawned studio surface is the
    /// one non-dock case and stays a single full-bounds pane.
    ///
    /// 🈳️ A stack holding no tabs answers `stack_body_rects_with_frames` with an EMPTY window id.
    /// It stays a DROP body — React's `WindowChrome` still renders for an empty stack — but it is no
    /// window: React's `activeDescriptor` is `undefined` there and its body renders nothing
    /// (`🖱️ui/🧱️elements/🎨️Canvas/🟦️.tsx:1212`). Carried into the plan it became a real window with an
    /// empty id: the engine-surface census reported `windows=["", "tool.fill", …]`, the chrome census
    /// published a `window:` surface, and the body registered a full-bounds `HitKind::ScrollRegion`
    /// with an empty control id over the whole canvas — the row that swallowed the journey's
    /// `zoom-wheel` notch (ticket 26/09/17/WGPU-RENDERER-REACT-PARITY,
    /// `📓️w12c-chords-and-camera-live.md` §4.3, `🗑️generated/w12c-parity-run-19/steps.json` step 18's
    /// `surfacesAdded: ["window:"]`).
    ///
    /// 📱️ React reads `UI_MOBILE_MEDIA_QUERY` off the VIEWPORT, not the dock canvas — see
    /// `mobile_panel_active`. One assignment per plan keeps every tab-width
    /// and hit-registration pass of this frame on the same answer.
    ///
    /// 🖼️ One derivation per frame: the mobile flat stack, the docked-out tree of a live drag, or
    /// the committed tree — everything below (plan, drop registries, chrome, hits) reads THIS.
    pub fn plan_dock_windows(&mut self, rect: Rect, theme: &Theme, atlas: &mut FontAtlas) {
        self.dock.dock_canvas_bounds = rect;
        self.dock.dock_axis_separator = 0.0;
        self.dock.dock.mobile = self.chrome.mobile_panel_active();
        self.dock.dock.coarse_pointer = self.dock.shell_hooks.last_input_was_touch();
        let owner = self.dock.input_session(self.docs, self.windows.active_window_id.as_deref(), self.plugins);
        let has_selection = self.docs.interaction_selection_for(owner).values().any(|selection| !selection.ids.is_empty());
        self.dock.shell_hooks.note_selection(has_selection);
        if let Some(session) = self.docs.session.as_ref() {
            if let Some(key) = self.dock.shell_hooks.prefs_to_load(&session.plugin_id, &session.app.id) {
                self.dock.shell_hooks.supply_prefs(stored_field_get(&key));
            }
        }
        if let Some(session) = self.docs.session.as_ref() {
            self.dock.shell_hooks.note_platform(&session.plugin_id, semio_renderer_wgpu_host_base::host_platform_prefs());
        }
        self.dock.observe_device_hooks(&self.docs, self.chrome.screen_w, if self.prefs.locale_id == "de" { "de" } else { "en" });
        self.dock.dock_view = self.dock.dock.render_view(self.dock.dock_drag.as_ref().map(|drag| &drag.payload));
        let hosted = self.dock.hosted_workspace.as_ref().zip(self.docs.spawned_session.as_ref()).filter(|(workspace, session)| {
            self.plugins.space_mode && workspace.owner == (session.plugin_id.clone(), session.instance_id, session.app.id.clone())
        }).and_then(|(workspace, session)| {
            let mut view = workspace.dock.clone();
            for (id, _) in view.window_instances() {
                if !self.docs.window_ui.contains_key(&id) { view.close_window(&id); }
            }
            if view.window_instances().is_empty() { return None; }
            view.mobile = self.chrome.mobile_panel_active();
            let labels: HashMap<String, String> = view.window_instances().into_iter().map(|(id, kind_id)| {
                let label = session.app.window_kinds.iter().find(|kind| kind.id == kind_id).map_or(kind_id, |kind| kind.label.resolve(self.prefs.active_terminology(), self.prefs.active_locale()).to_string());
                (id, label)
            }).collect();
            let drag = self.dock.hosted_gesture.as_ref().filter(|gesture| self.dock.hosted_gesture_current(gesture, &self.docs, &self.windows)).and_then(|_| self.dock.dock_drag.as_ref().map(|drag| &drag.payload));
            Some((view.render_view(drag), labels))
        });
        if let Some((view, labels)) = hosted {
            self.dock.dock_view = view;
            let (bodies, frames) = self.dock.dock_view.stack_body_rects_with_frames(rect, theme, &labels, atlas);
            self.dock.dock_window_plan = bodies.iter().filter(|(_, _, id)| !id.is_empty()).map(|(_, body, id)| (id.clone(), *body)).collect();
            self.dock.window_content_rects = bodies.iter().filter(|(_, _, id)| !id.is_empty()).map(|(_, body, id)| (id.clone(), *body)).collect();
            self.dock.window_frames = frames;
            self.dock.dock_drop_tab_bars = self.dock.dock_view.stack_corner_tab_bar_rects(rect, theme, atlas, &labels);
            self.dock.dock_drop_bodies = bodies;
            return;
        }
        if let Some(window) = self.dock.hosted_body_window_id(&self.docs).filter(|_| self.plugins.space_mode) {
            self.dock.dock_window_plan = vec![(window.to_owned(), rect)];
            self.dock.dock_drop_bodies = Vec::new();
            self.dock.dock_drop_tab_bars = Vec::new();
            self.dock.window_content_rects = HashMap::from([(window.to_owned(), rect)]);
            self.dock.window_frames = HashMap::new();
            return;
        }
        let (labels, _icon_ids) = self.dock.dock_chrome_maps(&self.prefs, &self.docs, &self.windows);
        for (window_id, label) in &labels {
            note_dock_control_name(window_id, semio_renderer_wgpu_dock::DockControlName::Body(label), self.prefs.locale_id == "de");
        }
        let (bodies, frames) = self.dock.dock_view.stack_body_rects_with_frames(rect, theme, &labels, atlas);
        self.dock.dock_drop_tab_bars = self.dock.dock_view.stack_corner_tab_bar_rects(rect, theme, atlas, &labels);
        self.dock.dock_window_plan = bodies.iter().filter(|(_, _, window_id)| !window_id.is_empty()).map(|(_, body, window_id)| (window_id.clone(), *body)).collect();
        self.dock.window_content_rects = bodies.iter().filter(|(_, _, window_id)| !window_id.is_empty()).map(|(_, body, window_id)| (window_id.clone(), *body)).collect();
        self.dock.window_frames = frames;
        self.dock.dock_drop_bodies = bodies;
        let plan = self.dock.dock_window_plan.iter().map(|(id, body)| format!("{id}@{}x{}+{},{}", body.w.round(), body.h.round(), body.x.round(), body.y.round())).collect::<Vec<_>>().join(" ");
        if self.dock.dock_plan_trace.as_deref() != Some(plan.as_str()) {
            debug_log(&format!("[TRACE] wgpu-shell dock plan canvas={}x{} windows={} {plan}", rect.w.round(), rect.h.round(), self.dock.dock_window_plan.len()));
            self.dock.dock_plan_trace = Some(plan);
        }
    }

    /// 🎯️ Completes a tab drag: the anchor under the pointer wins, and a drop back on the tab's own
    /// anchor is a no-op — React's `handleTabDockDrop` over `computeTabDockDropZone`'s anchor pick.
    ///
    /// 🫳️ The index the preview pill painted, so what drops is what was shown: the chip half the
    /// pointer released over, or the row's end.
    pub fn finish_dock_tab_drag(&mut self, tab_id: &str, from_anchor: PanelAnchor, x: f32, y: f32, theme: &Theme) {
        let Some(target_anchor) = self.anchor_at_point(x, y, theme) else { return };
        if target_anchor == from_anchor {
            return;
        }
        let target = match self.dock_tab_nest_branch(target_anchor, x, y, theme) {
            Some((branch_id, child_count)) => DockTabMoveTarget { anchor: target_anchor, parent_path: vec![branch_id], index: child_count },
            None => {
                let index = self.dock_tab_drop_index(target_anchor, x, y, theme).unwrap_or_else(|| self.dock.dock_tabs.tabs(target_anchor).len());
                DockTabMoveTarget { anchor: target_anchor, parent_path: Vec::new(), index }
            }
        };
        if self.as_session().move_dock_tab(tab_id, &target) {
            self.dock.anchor_state_mut(target_anchor).visible = true;
            debug_log(&format!("[TRACE] wgpu-shell dock tab {tab_id} re-anchored {} -> {}", from_anchor.as_str(), target_anchor.as_str()));
        }
    }

    /// 🫳️ The ROOT-ROW index a drop at `(x, y)` lands at inside `anchor`, over the same chip-half rule
    /// the insert preview paints — `None` when the point is not on that anchor's own root tab row (a
    /// drop anywhere else in the anchor appends, React's own `index: buttons.length` fallback).
    pub fn dock_tab_drop_index(&mut self, anchor: PanelAnchor, x: f32, y: f32, theme: &Theme) -> Option<usize> {
        if !self.dock.anchor_open(anchor) {
            return None;
        }
        let body = self.as_session().body_rect(theme);
        let panel = self.anchor_rect(anchor, body, theme);
        let rows = self.dock.anchor_tab_rows(anchor);
        let row_y = flowed_anchor_tab_row_y(anchor.flow().block, panel, 0, rows.len(), theme.control_height);
        let row_rect = Rect::new(panel.x, row_y, panel.w, theme.control_height);
        if !row_rect.contains(x, y) {
            return None;
        }
        let row = self.dock.dock_tabs.tabs(anchor);
        let dragged = self.dock.dock_tab_drag.as_ref().map(|(tab_id, _)| tab_id.as_str());
        let offset = self.input.scroll_offsets.get(&panel_tab_scroll_id(anchor, 0)).copied().unwrap_or_default();
        let mut cursor = panel.x - offset;
        let mut atlas = FontAtlas::builtin();
        for (index, node) in row.iter().enumerate() {
            let item = ChromeGroupItem { control_id: node.id.as_str(), icon_id: Some(node.icon_id.as_str()), label: Some(node.label.as_str()), active: false, disabled: false, kind: HitKind::PanelTab };
            let chip_w = retained_panel_chrome_item_width(&mut atlas, theme, &item).unwrap_or(theme.control_height);
            if dragged != Some(node.id.as_str()) && x >= cursor && x < cursor + chip_w {
                let fraction = if chip_w > 0.0 { (x - cursor) / chip_w } else { 0.5 };
                return Some(if fraction >= 0.5 { index + 1 } else { index });
            }
            cursor += chip_w;
        }
        Some(row.len())
    }

    /// 🪺️ The branch of `anchor`'s root row a drop at `(x, y)` nests into — its id and child count, React's `child` target (`appendPanelTabAsChild`: the dragged tab becomes the branch's last child).
    pub fn dock_tab_nest_branch(&mut self, anchor: PanelAnchor, x: f32, y: f32, theme: &Theme) -> Option<(String, usize)> {
        if !self.dock.anchor_open(anchor) {
            return None;
        }
        let body = self.as_session().body_rect(theme);
        let panel = self.anchor_rect(anchor, body, theme);
        let rows = self.dock.anchor_tab_rows(anchor);
        let row_y = flowed_anchor_tab_row_y(anchor.flow().block, panel, 0, rows.len(), theme.control_height);
        let row_rect = Rect::new(panel.x, row_y, panel.w, theme.control_height);
        let row = self.dock.dock_tabs.tabs(anchor);
        let mut atlas = FontAtlas::builtin();
        let offset = self.input.scroll_offsets.get(&panel_tab_scroll_id(anchor, 0)).copied().unwrap_or_default();
        let index = self.dock.dock_tab_nest_target(row, &mut atlas, theme, row_rect, offset, x, y)?;
        row.get(index).map(|node| (node.id.clone(), node.children.len()))
    }

    /// 🧭️ Which anchor a screen point belongs to: an open anchor's own painted box first, then the
    /// body quadrant the point falls in, so a tab can be dropped onto a FOLDED anchor too.
    pub fn anchor_at_point(&mut self, x: f32, y: f32, theme: &Theme) -> Option<PanelAnchor> {
        let body = self.as_session().body_rect(theme);
        for anchor in self.dock.open_anchors() {
            if self.anchor_rect(anchor, body, theme).contains(x, y) {
                return Some(anchor);
            }
        }
        if !body.contains(x, y) {
            return None;
        }
        let third = |value: f32, origin: f32, extent: f32| ((value - origin) / (extent / 3.0)).floor().clamp(0.0, 2.0) as u8;
        let column = third(x, body.x, body.w);
        let row = third(y, body.y, body.h);
        Some(match (column, row) {
            (0, 0) => PanelAnchor::TopLeft,
            (0, 1) => PanelAnchor::LeftMiddle,
            (0, _) => PanelAnchor::BottomLeft,
            (1, 0) => PanelAnchor::TopMiddle,
            (1, 1) => return None,
            (1, _) => PanelAnchor::BottomMiddle,
            (_, 0) => PanelAnchor::TopRight,
            (_, 1) => PanelAnchor::RightMiddle,
            (_, _) => PanelAnchor::BottomRight,
        })
    }

    /// 💧️ While a tab drag is live, every EMPTY anchor paints React's `PanelEmptyDockZone`: the passive secondary-accent fill (`dropZoneReadyFillClass`), the grip glyph in the emphasized border colour, turning accent when that anchor is the one the pointer would drop onto.
    pub fn paint_empty_anchor_drop_zones(&mut self, draw: &mut DrawList, icons: &IconAtlas, input: &InputState<ActionDescriptor>, theme: &Theme) {
        if self.dock.dock_tab_drag.is_none() {
            return;
        }
        let body = self.as_session().body_rect(theme);
        let hovered = self.anchor_at_point(input.pointer_x, input.pointer_y, theme);
        for anchor in PanelAnchor::ALL {
            if !self.dock.dock_tabs.tabs(anchor).is_empty() {
                continue;
            }
            let zone = semio_renderer_wgpu_shell_dock::empty_anchor_drop_zone_rect(anchor, anchor_panel_rect(anchor, self.dock.anchor_state(anchor).size, Some(theme.control_height), 1, 0, body, theme), theme);
            let state = if hovered == Some(anchor) { DropPlaceState::Active } else { DropPlaceState::Available };
            draw.push_solid([zone.x, zone.y, zone.w, zone.h], theme.accent.with_alpha(theme.accent.a * state.tint_alpha()));
            let tint = if state == DropPlaceState::Active { theme.accent } else { theme.border_emphasized };
            chrome_icon(draw, icons, "grip-vertical", zone.x + (zone.w - PANEL_CHROME_GRIP_SIZE) * 0.5, zone.y + (zone.h - PANEL_CHROME_GRIP_SIZE) * 0.5, PANEL_CHROME_GRIP_SIZE, tint);
        }
    }

    /// 📑️ Paints and hit-tests one anchor's tab bar: a branch row toggles open/shut, a leaf row selects,
    /// and every row is a `PanelTab` drag source so a tab can be carried to another anchor.
    ///
    /// 🫳️ While a tab drag is live every tab row is a drop place tinted `DROP_TINT_AVAILABLE_PERCENT`, every branch chip a nest place, and the row under the pointer paints the INSERT SLOT
    /// (`insert_slot` of `🔨️modules/🫳️pointer-drag/places.rs`, React's `PanelTabInsertSlot`): the rectangle inside the row that is the first half of the chip the drop would land in front of (the second half of
    /// the last chip when the drop index is past the end), tinted `DROP_TINT_ACTIVE_PERCENT`, as is the branch the pointer nests into. The index is React's own rule: the half of the chip the pointer is
    /// over (`fraction >= 0.5` → after), or the row's length when the pointer is past every chip.
    pub fn paint_anchor_tab_bar(&mut self, anchor: PanelAnchor, draw: &mut DrawList, atlas: &mut FontAtlas, icons: &IconAtlas, input: &mut InputState<ActionDescriptor>, theme: &Theme, panel: Rect) {
        let rows = self.dock.anchor_panel_tab_rows(anchor);
        let active: Vec<String> = self.dock.anchor_state(anchor).path.clone();
        let active_offset = usize::from(matches!(anchor.vertical(), "top" | "bottom"));
        let row_h = theme.control_height;
        let dragging = self.dock.dock_tab_drag.is_some();
        for (row_index, row) in rows.iter().enumerate() {
            let y = flowed_anchor_tab_row_y(anchor.flow().block, panel, row_index, rows.len(), row_h);
            let row_rect = Rect::new(panel.x, y, panel.w, row_h);
            let Some(row_rect) = row_rect.intersection(panel) else { continue };
            let widths: Vec<f32> = row
                .iter()
                .map(|node| {
                    let item = ChromeGroupItem { control_id: node.id.as_str(), icon_id: Some(node.icon_id.as_str()), label: Some(node.label.as_str()), active: false, disabled: false, kind: HitKind::PanelTab };
                    retained_panel_chrome_item_width(atlas, theme, &item).unwrap_or(theme.control_height)
                })
                .collect();
            let total_width = widths.iter().sum::<f32>();
            let max_offset = (total_width - row_rect.w).max(0.0);
            let scroll_id = panel_tab_scroll_id(anchor, row_index);
            let offset = self.input.scroll_offsets.get(&scroll_id).copied().unwrap_or_default().clamp(0.0, max_offset);
            self.input.scroll_offsets.insert(scroll_id.clone(), offset);
            input.register_hit(HitTarget { rect: row_rect, event: None, control_id: Some(scroll_id.clone()), kind: HitKind::ScrollRegion, drag_axis: None, drag_data: None });
            let mut x = row_rect.x - offset;
            let insert = dragging.then(|| self.dock.dock_tab_insert_index(row, atlas, theme, row_rect, offset, input.pointer_x, input.pointer_y)).flatten();
            let nest = dragging.then(|| self.dock.dock_tab_nest_target(row, atlas, theme, row_rect, offset, input.pointer_x, input.pointer_y)).flatten();
            let tint = |state: DropPlaceState| theme.accent.with_alpha(theme.accent.a * state.tint_alpha());
            if dragging {
                draw.push_solid([row_rect.x, row_rect.y, row_rect.w, row_rect.h], tint(DropPlaceState::Available));
            }
            draw.push_scissor(row_rect);
            let mut chips = Vec::with_capacity(row.len());
            let mut frames = Vec::with_capacity(row.len());
            for (node_index, node) in row.iter().enumerate() {
                let is_active = active.get(row_index + active_offset).is_some_and(|id| id == &node.id);
                let item = ChromeGroupItem { control_id: node.id.as_str(), icon_id: Some(node.icon_id.as_str()), label: Some(node.label.as_str()), active: is_active, disabled: false, kind: HitKind::PanelTab };
                let chip_w = widths[node_index];
                let chip = Rect::new(x, y + (row_h - theme.control_height) * 0.5, chip_w, theme.control_height);
                chips.push(DropRect::from_frame([chip.x, chip.y, chip.w, chip.h]));
                x += chip_w;
                let Some(visible) = chip.intersection(row_rect) else { continue };
                let glass = draw.push_glass([visible.x, visible.y, visible.w, visible.h], 0.0, theme.chip_glass(Level::Panel));
                draw.begin_glass_content(glass);
                if is_active {
                    draw.push_solid([chip.x, chip.y, chip.w, chip.h], theme.accent);
                }
                let fg = if is_active { theme.active_foreground } else { theme.text_muted };
                let icon_id = if node.is_branch() && self.dock.dock_branch_collapsed(anchor, &node.id) { "chevron-right" } else { node.icon_id.as_str() };
                chrome_icon(draw, icons, icon_id, chip.x + theme.padding_standard, chip.y + (chip.h - PANEL_CHROME_ICON_TINY) * 0.5, PANEL_CHROME_ICON_TINY, fg);
                chrome_text(draw, atlas, input, theme, &node.label, chip.x + theme.padding_standard + PANEL_CHROME_ICON_TINY + theme.gap_standard, chip.y + (chip.h + theme.font_size_small) * 0.5 - 1.0, theme.font_size_small, fg);
                let label_x = chip.x + theme.padding_standard + PANEL_CHROME_ICON_TINY + theme.gap_standard;
                note_chrome_label_span(&node.id, atlas, &node.label, label_x, chip.y + (chip.h + theme.font_size_small) * 0.5 - 1.0, (chip.x + chip.w - theme.padding_standard - PANEL_CHROME_GRIP_SIZE - theme.gap_standard - label_x).max(1.0), theme.font_size_small, fg, is_active);
                chrome_icon(draw, icons, "grip-vertical", chip.x + chip.w - theme.padding_standard - PANEL_CHROME_GRIP_SIZE, chip.y + (chip.h - PANEL_CHROME_GRIP_SIZE) * 0.5, PANEL_CHROME_GRIP_SIZE, fg);
                note_chrome_group_item(&item);
                input.register_hit(HitTarget { rect: visible, event: None, control_id: Some(node.id.clone()), kind: HitKind::PanelTab, drag_axis: Some(DragAxis::Both), drag_data: None });
                self.chrome.chrome_build.register_element_rect(panel_tab_introduction_element_id(&node.id), visible);
                let state = if visible.contains(input.pointer_x, input.pointer_y) { BorderState::Hover } else if is_active { BorderState::Active } else { BorderState::Normal };
                frames.push(ChromeBorderFrame { owner: node.id.clone(), rect: [chip.x, chip.y, chip.w, chip.h], state });
                draw.end_glass_content();
            }
            if let Ok(plan) = chrome_border_plan(&frames, theme.stroke_hairline) {
                for edge in plan.values().flatten() {
                    let color = match edge.state { BorderState::Hover => theme.border_emphasized, BorderState::Active => theme.selected, _ => theme.border_normal };
                    draw.push_solid(edge.rect, color);
                }
            }
            if dragging {
                for (node_index, chip) in chips.iter().enumerate().filter(|(node_index, _)| row[*node_index].is_branch()) {
                    let state = if nest == Some(node_index) { DropPlaceState::Active } else { DropPlaceState::Available };
                    draw.push_solid(chip.frame(), tint(state));
                }
            }
            if let Some(index) = insert {
                let slot = insert_slot(DropRect::from_frame([row_rect.x, y, row_rect.w, row_h]), &chips, index as i64);
                draw.push_solid(slot.frame(), tint(DropPlaceState::Active));
            }
            draw.pop_scissor();
            paint_scroll_thumb(draw, input, theme, &scroll_id, row_rect, total_width, offset, false);
        }

    }

    #[allow(clippy::too_many_arguments, reason = "one retained panel document opportunity forwards the host frame context")]
    pub fn render_panel_document_opportunity(
        &mut self,
        cursor: &mut ShellChromeChildCursor,
        window: &str,
        content: Rect,
        panel_draw: &mut DrawList,
        overlay: Option<&mut DrawList>,
        atlas: &mut FontAtlas,
        icons: &IconAtlas,
        input: &mut InputState<ActionDescriptor>,
        theme: &Theme,
        world_resources: &mut infinite_world::world::World3dBuildContext,
        anchor: PanelAnchor,
        cx:&mut semio_framework_job::StepContext<'_>,
    ) -> Option<bool> {
        let controller = self.docs.document_controller_id(&self.plugins);
        let document = self.docs.panel_documents.remove(window)?;
        semio_renderer_wgpu_ui_engine::retained_document_consumer::set_ui_document_flow(window, anchor.flow());
        let complete = {
            let scroll_offsets = &mut self.input.scroll_offsets;
            let collapsed_sections = &mut self.input.collapsed_sections;
            let open_selects = &mut self.input.open_selects;
            let widget_maps = &mut self.input.widget_maps_staging;
            let mut hosts = semio_renderer_wgpu_scene_state::SceneEngineHosts { chrome_labels: scene_chrome_labels(self.prefs.locale_id == "de"), world3d_states: &mut self.surfaces.world3d_states, world_resources, window_id: window };
            let viewport_height_for_widgets = panel_draw.screen_height();
            let mut ctx = framework_widget_context(panel_draw, overlay, atlas, Some(icons), input, theme, scroll_offsets, collapsed_sections, open_selects, Some(widget_maps), viewport_height_for_widgets);
            ctx.pick_clip = Some(content);
            cursor.document.set_authored_raster_roster(false);
            render_ui_document_step(&mut cursor.document, &document, content, semio_ui_theme::Level::Panel, &mut ctx, window, controller.as_str(), self.chrome.chrome_build.driver.drag, &mut hosts, cx)
        };
        self.docs.panel_documents.insert(window.to_string(), document);
        Some(complete)
    }

    /// 🧭️ One OPEN anchor's floating panel: its own tab bar (branch toggles and leaf tabs, hit-tested and
    /// draggable between anchors), then the active leaf's retained document, then its resize handle — the
    /// wgpu twin of React's `<Panel anchor=… />` from the `ANCHORS.map` loop in `📐️Layout/🟦️.tsx`.
    ///
    /// 🧭️ React wraps every anchored `Panel` in a `FlowProvider` keyed by its anchor
    /// (`🖼️Panel/🟦️.tsx:516`); this is that provider. An `End`-anchored panel therefore
    /// mirrors its overlays, its Select inline edge and its inline arrow keys, exactly as
    /// React's does — the seam `Ui::set_window_flow` was built for and never given
    /// (ticket 26/09/17 packet W15a).
    ///
    /// ↔ A corner or edge-middle anchor grows inward, so its one handle sits on the
    /// canvas-facing edge; a middle-column anchor is centred and grows both ways, so it
    /// carries one on each edge — React's `resizeSides` in `🖼️Panel/🟦️.tsx`.
    pub fn render_panel_step(
        &mut self,
        cursor: &mut ShellChromeChildCursor,
        anchor: PanelAnchor,
        panel_draw: &mut DrawList,
        overlay: Option<&mut DrawList>,
        atlas: &mut FontAtlas,
        icons: &IconAtlas,
        input: &mut InputState<ActionDescriptor>,
        theme: &Theme,
        body: Rect,
        world_resources: &mut infinite_world::world::World3dBuildContext,
        cx:&mut semio_framework_job::StepContext<'_>,
    ) -> bool {
        match cursor.phase {
            0 => {
                cursor.rect = Some(self.anchor_rect(anchor, body, theme));
                cursor.window = self.dock.anchor_state(anchor).active_tab().and_then(UiText::try_from_str);
                cursor.flag = cursor.window.as_ref().is_none_or(|window| !self.docs.panel_documents.contains_key(window.as_str()));
                cursor.phase = 1;
            }
            1 => {
                let Some(window) = cursor.window.clone() else {
                    cursor.flag = true;
                    cursor.phase = 2;
                    return false;
                };
                if !cursor.flag {
                    let Some(panel) = cursor.rect else {
                        cursor.phase = u16::MAX;
                        return false;
                    };
                    let content = self.dock.anchor_content_rect(anchor, panel, theme);
                    let _ = self.render_panel_document_opportunity(cursor, window.as_str(), content, panel_draw, overlay, atlas, icons, input, theme, world_resources, anchor, cx);
                    if !cursor.document.layout_is_accepted() && !cursor.document.terminal_is_fault() {
                        return false;
                    }
                    if cursor.document.layout_is_accepted() {
                        let measured = self.anchor_rect(anchor, body, theme);
                        if measured != panel {
                            cursor.document.restart_viewport_after_host_reflow();
                        }
                        cursor.rect = Some(measured);
                    }
                    cursor.flag = true;
                }
                let Some(panel) = cursor.rect else {
                    cursor.phase = u16::MAX;
                    return false;
                };
                cursor.scalar = panel_draw.push_glass([panel.x, panel.y, panel.w, panel.h], 0.0, theme.glass(Level::Panel));
                cursor.phase = 2;
            }
            2 => {
                panel_draw.begin_glass_content(cursor.scalar);
                cursor.phase = 3;
            }
            3..=6 => {
                let Some(panel) = cursor.rect else {
                    cursor.phase = u16::MAX;
                    return false;
                };
                let hair = theme.stroke_hairline;
                let rect = match cursor.phase {
                    3 => [panel.x, panel.y, panel.w, hair],
                    4 => [panel.x, panel.y + panel.h - hair, panel.w, hair],
                    5 => [panel.x, panel.y, hair, panel.h],
                    _ => [panel.x + panel.w - hair, panel.y, hair, panel.h],
                };
                panel_draw.push_solid(rect, theme.border_normal);
                cursor.phase += 1;
            }
            7 => {
                let Some(panel) = cursor.rect else {
                    cursor.phase = u16::MAX;
                    return false;
                };
                panel_draw.push_scissor(panel);
                cursor.phase = 8;
            }
            8 => {
                let Some(window) = cursor.window.clone() else {
                    cursor.phase = 9;
                    return false;
                };
                let Some(panel) = cursor.rect else {
                    cursor.phase = u16::MAX;
                    return false;
                };
                if !self.docs.panel_documents.contains_key(window.as_str()) {
                    cursor.phase = 9;
                    return false;
                }
                let content = self.dock.anchor_content_rect(anchor, panel, theme);
                let complete = self.render_panel_document_opportunity(cursor, window.as_str(), content, panel_draw, overlay, atlas, icons, input, theme, world_resources, anchor, cx).unwrap_or(false);
                if !complete {
                    if !cursor.document.terminal_is_fault() {
                        return false;
                    }
                    self.as_session().record_document_paint_fault(window.as_str());
                } else {
                    self.as_session().note_retained_body_painted(window.as_str());
                }
                self.input.register_retained_panel_scroll_region(window.as_str(), content, input);
                self.input.register_retained_body_hits(window.as_str(), content, input);
                cursor.phase = 9;
            }
            9 => {
                panel_draw.pop_scissor();
                if let Some(panel) = cursor.rect {
                    self.paint_anchor_tab_bar(anchor, panel_draw, atlas, icons, input, theme, panel);
                }
                cursor.phase = 10;
            }
            10 => {
                panel_draw.end_glass_content();
                cursor.phase = 11;
            }
            11 => {
                let Some(panel) = cursor.rect else {
                    cursor.phase = u16::MAX;
                    return false;
                };
                let sides: &[(bool, &str)] = match anchor.horizontal() {
                    "left" => &[(false, "outer")],
                    "right" => &[(true, "inner")],
                    _ => &[(true, "inner"), (false, "outer")],
                };
                for &(left, suffix) in sides {
                    let id = format!("panel.resize.{}.{suffix}", anchor.as_str());
                    let width = theme.panel_inset.min(panel.w / sides.len() as f32);
                    let x = if left { panel.x } else { panel.x + (panel.w - width) };
                    let handle = Rect::new(x, panel.y, width, panel.h);
                    input.register_hit(HitTarget { rect: handle, event: None, control_id: Some(id.into()), kind: HitKind::PanelResize, drag_axis: Some(DragAxis::Horizontal), drag_data: None });
                }
                cursor.phase = 12;
            }
            12 => return true,
            _ => return false,
        }
        false
    }

    /// 📱️ The ONE mobile panel every anchor flattens into below React's breakpoint — React's
    /// `LayoutMobilePanel` (`🖱️ui/🧱️elements/📐️Layout/🟦️.tsx`): not a floating box but an in-flow pane
    /// filling the body while the canvas is hidden, carrying one tab row over
    /// {@link ShellState::mobile_panel_tabs} and the active leaf's retained document beneath it.
    /// Toggled by `ui.mobilePanel.toggle`, invisible until then, exactly as React's own
    /// `mobilePanelVisible` gate.
    #[allow(clippy::too_many_arguments, reason = "the chrome walk's own paint context, forwarded unchanged")]
    pub fn render_mobile_panel_step(
        &mut self,
        cursor: &mut ShellChromeChildCursor,
        panel_draw: &mut DrawList,
        atlas: &mut FontAtlas,
        icons: &IconAtlas,
        input: &mut InputState<ActionDescriptor>,
        theme: &Theme,
        body: Rect,
        world_resources: &mut infinite_world::world::World3dBuildContext,
        cx:&mut semio_framework_job::StepContext<'_>,
    ) -> bool {
        let tabs = self.as_session().mobile_panel_tabs();
        if !self.dock.mobile_panel_visible || tabs.is_empty() {
            return true;
        }
        match cursor.phase {
            0 => {
                let mut path = mobile_panel_reconcile_path(&tabs, &self.dock.mobile_panel_path, &self.dock.panel_path_memory);
                let folded = self.dock.mobile_panel_folded.as_ref().is_some_and(|id| self.dock.mobile_panel_path.last() == Some(id))
                    && path.starts_with(&self.dock.mobile_panel_path) && path.len() > self.dock.mobile_panel_path.len();
                if folded {
                    path.truncate(self.dock.mobile_panel_path.len());
                } else {
                    self.dock.mobile_panel_folded = None;
                }
                let tool_branch = path.last().is_some_and(|id| id == FRAMEWORK_CATEGORY_TOOL_ID);
                let levels = path.len() + usize::from(folded || tool_branch);
                let height = theme.control_height.min(body.h / (levels + 1) as f32);
                cursor.window_chrome_body = Some(Rect::new(body.x, body.y + height * levels as f32, body.w, (body.h - height * levels as f32).max(0.0)));
                cursor.window = if folded || tool_branch { None } else { path.last().and_then(|id| UiText::try_from_str(id)) };
                self.dock.mobile_panel_path = path;
                cursor.rect = Some(if tool_branch { Rect::new(body.x, body.y, body.w, height * levels as f32) } else { body });
                cursor.phase = 1;
            }
            1 => {
                let Some(rect) = cursor.rect else {
                    cursor.phase = u16::MAX;
                    return false;
                };
                panel_draw.push_solid([rect.x, rect.y, rect.w, rect.h], theme.panel);
                cursor.phase = 2;
            }
            2 => {
                let Some(content) = cursor.window_chrome_body else {
                    cursor.phase = u16::MAX;
                    return false;
                };
                let Some(window) = cursor.window.clone() else {
                    cursor.phase = 3;
                    return false;
                };
                let controller = self.docs.document_controller_id(&self.plugins);
                let Some(document) = self.docs.panel_documents.remove(window.as_str()) else {
                    cursor.phase = 3;
                    return false;
                };
                let complete = {
                    let scroll_offsets = &mut self.input.scroll_offsets;
                    let collapsed_sections = &mut self.input.collapsed_sections;
                    let open_selects = &mut self.input.open_selects;
                    let widget_maps = &mut self.input.widget_maps_staging;
                    let mut hosts = semio_renderer_wgpu_scene_state::SceneEngineHosts { chrome_labels: scene_chrome_labels(self.prefs.locale_id == "de"), world3d_states: &mut self.surfaces.world3d_states, world_resources, window_id: window.as_str() };
                    let viewport_height_for_widgets = panel_draw.screen_height();
                    let mut ctx = framework_widget_context(panel_draw, None, atlas, Some(icons), input, theme, scroll_offsets, collapsed_sections, open_selects, Some(widget_maps), viewport_height_for_widgets);
                    ctx.pick_clip = Some(content);
                    cursor.document.set_authored_raster_roster(false);
                    render_ui_document_step(&mut cursor.document, &document, content, semio_ui_theme::Level::Panel, &mut ctx, window.as_str(), controller.as_str(), self.chrome.chrome_build.driver.drag, &mut hosts, cx)
                };
                self.docs.panel_documents.insert(window.as_str().to_string(), document);
                if !complete {
                    if !cursor.document.terminal_is_fault() {
                        return false;
                    }
                    self.as_session().record_document_paint_fault(window.as_str());
                } else {
                    self.as_session().note_retained_body_painted(window.as_str());
                }
                self.input.register_retained_panel_scroll_region(window.as_str(), content, input);
                self.input.register_retained_body_hits(window.as_str(), content, input);
                cursor.phase = 3;
            }
            3 => {
                if let Some(rect) = cursor.rect {
                    self.paint_mobile_tab_bar(panel_draw, atlas, icons, input, theme, rect, &tabs);
                }
                return true;
            }
            _ => return false,
        }
        false
    }

    /// 📱 One touching row per visible branch, with a wrapping page control for overflow.
    #[allow(clippy::too_many_arguments, reason = "the chrome walk's own paint context, forwarded unchanged")]
    pub fn paint_mobile_tab_bar(&mut self, draw: &mut DrawList, atlas: &mut FontAtlas, icons: &IconAtlas, input: &mut InputState<ActionDescriptor>, theme: &Theme, panel: Rect, tabs: &[DockTabNode]) {
        let path = &self.dock.mobile_panel_path;
        let rows = DockTabNode::mobile_rows(tabs, path);
        let body_row = usize::from(path.last().is_none_or(|id| id != FRAMEWORK_CATEGORY_TOOL_ID));
        let height = theme.control_height.min(panel.h / (rows.len() + body_row).max(1) as f32);
        if panel.w <= 0.0 || height <= 0.0 { return; }
        for (depth, row) in rows.iter().enumerate() {
            let active = row.iter().position(|tab| path.get(depth) == Some(&tab.id));
            let requested = self.dock.mobile_panel_page.filter(|(level, _)| *level == depth).map(|(_, start)| start);
            let (start, count, next) = DockTabNode::mobile_page(panel.w, theme.control_height, row.len(), active.unwrap_or_default(), requested);
            let cells = count + usize::from(next.is_some());
            let edge = |index: usize| panel.x + panel.w * index as f32 / cells as f32;
            for index in 0..cells {
                let (control_id, label, icon, selected) = if index < count {
                    let tab = row[start + index];
                    (format!("shell.panel.tab.mobile.{}", tab.id), tab.label.as_str(), tab.icon_id.as_str(), active == Some(start + index))
                } else {
                    let Some(page) = next else { continue };
                    let label = match (self.prefs.locale_id == "de", page == 0) {
                        (true, true) => "Erste Registerkarten",
                        (true, false) => "Weitere Registerkarten",
                        (false, true) => "First tabs",
                        (false, false) => "More tabs",
                    };
                    (format!("shell.panel.page.mobile.{depth}.{page}"), label, if page == 0 { "chevrons-left" } else { "chevron-right" }, false)
                };
                if index == 0 && requested == Some(start) {
                    DockTabNode::focus_mobile_page(&mut self.input.accessibility_focused_control_id, depth, start, &control_id);
                }
                let chip = Rect::new(edge(index), panel.y + depth as f32 * height, edge(index + 1) - edge(index), height);
                draw.push_scissor(chip);
                let glass = draw.push_glass([chip.x, chip.y, chip.w, chip.h], 0.0, theme.chip_glass(Level::Panel));
                draw.begin_glass_content(glass);
                if selected { draw.push_solid([chip.x, chip.y, chip.w, chip.h], theme.accent); }
                let fg = if selected { theme.active_foreground } else { theme.text_muted };
                let text_width = atlas.measure_text(label, theme.font_size_small).0;
                let compact = chip.w < theme.padding_standard * 2.0 + CHROME_ICON_TINY + theme.gap_standard + text_width;
                let icon_x = chip.x + if compact { (chip.w - CHROME_ICON_TINY) * 0.5 } else { theme.padding_standard };
                chrome_icon(draw, icons, icon, icon_x, chip.y + (chip.h - CHROME_ICON_TINY) * 0.5, CHROME_ICON_TINY, fg);
                if !compact {
                    let label_x = icon_x + CHROME_ICON_TINY + theme.gap_standard;
                    let baseline = chip.y + (chip.h + theme.font_size_small) * 0.5 - 1.0;
                    chrome_text(draw, atlas, input, theme, label, label_x, baseline, theme.font_size_small, fg);
                    note_chrome_label_span(&control_id, atlas, label, label_x, baseline, text_width, theme.font_size_small, fg, selected);
                }
                note_chrome_group_item(&ChromeGroupItem { control_id: &control_id, icon_id: Some(icon), label: Some(label), active: selected, disabled: false, kind: HitKind::PanelTab });
                input.register_hit(HitTarget { rect: chip, event: None, control_id: Some(control_id), kind: HitKind::PanelTab, drag_axis: None, drag_data: None });
                if index > 0 { draw.push_solid([chip.x, chip.y, theme.stroke_hairline, chip.h], theme.border_normal); }
                draw.push_solid([chip.x, chip.y + chip.h - theme.stroke_hairline, chip.w, theme.stroke_hairline], theme.border_normal);
                draw.end_glass_content();
                draw.pop_scissor();
            }
        }
    }
}

/// 📐️ Extra vertical space a CHROME-HOSTED open panel overhangs its band by, the Rust twin of
/// React's `chromeHostedOpenPanelPositionStyle` (`🖱️ui/🎯️targets/⚛️react/🟦️.tsx:6894`):
/// `calc(-1 * (var(--size-large) + var(--size-medium)) / 2)` — from the body's edge back to the
/// centred `h-medium` row inside the `h-large` navbar/footer band, where `PanelChromeTabBar`
/// parked the folded toggle. So an open panel's own cap sits IN the chrome band, not below it.
pub fn chrome_hosted_panel_overhang(theme: &Theme) -> f32 {
    (theme.navbar_height + theme.control_height) * 0.5
}

/// 🧭️ A chrome-owned root occupies its own row. The remaining column ends at the canvas edge.
pub fn panel_band(anchor: PanelAnchor, body: Rect, theme: &Theme) -> Rect {
    if anchor.vertical() == "middle" {
        return body;
    }
    let extra = (chrome_hosted_panel_overhang(theme) - theme.control_height).max(0.0);
    Rect::new(body.x, body.y - extra, body.w, body.h + extra)
}

/// 📜️ A shell scroll region's thumb, React's `::-webkit-scrollbar-thumb`: shown while the region is hovered or its thumb dragged, `--scrollbar-thumb-hover` under the pointer, and registered as a `ScrollThumb` hit whose `drag_data` carries what the drag needs (the offset at the grab, the content-per-thumb-pixel ratio and the furthest offset).
#[allow(clippy::too_many_arguments, reason = "one scroll region's geometry plus the paint and input sinks")]
pub fn paint_scroll_thumb(draw: &mut DrawList, input: &mut InputState<ActionDescriptor>, theme: &Theme, scroll_id: &str, viewport: Rect, content_extent: f32, offset: f32, vertical: bool) {
    let Some(bar) = semio_ui_wgpu_layout::layout::scrollbar(viewport, content_extent, offset, vertical, false) else { return };
    let dragging = input.drag.active && input.drag.target_id.as_deref() == Some(scroll_id);
    if !(dragging || viewport.contains(input.pointer_x, input.pointer_y)) {
        return;
    }
    let hot = dragging || bar.thumb.contains(input.pointer_x, input.pointer_y);
    draw.push_solid_overlay([bar.thumb.x, bar.thumb.y, bar.thumb.w, bar.thumb.h], if hot { theme.text_muted } else { theme.border_normal });
    let drag_data = [("scrollOffset", offset), ("scrollRatio", bar.drag_ratio()), ("scrollMax", bar.max_offset)].into_iter().map(|(key, value)| (key.to_string(), value.to_string())).collect();
    input.register_hit(HitTarget { rect: bar.thumb, event: None, control_id: Some(scroll_id.to_string()), kind: HitKind::ScrollThumb, drag_axis: Some(if vertical { DragAxis::Vertical } else { DragAxis::Horizontal }), drag_data: Some(drag_data) });
}
//#endregion ShellChrome

