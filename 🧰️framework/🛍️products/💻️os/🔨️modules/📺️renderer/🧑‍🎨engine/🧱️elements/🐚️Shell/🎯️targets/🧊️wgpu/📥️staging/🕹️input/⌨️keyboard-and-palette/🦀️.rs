//! 🕹️ `shell-input` staging of `keyboard-and-palette`: RENDERER-WP4 steps S0 and T1, the part of the former chunk that plan Appendix B and C (re-homed by the call graph) assign to this crate.
//!
//! Members of tier-1 crates are methods of their component struct with the lower components as parameters; use-case members stay `impl ShellState` and address the components as `self.<component>.<field>`; a private item that crossed a module boundary was widened to `pub(super)`.

use super::*;
use semio_renderer_wgpu_shell_chrome_state::keyboard_window_stop;

//#region ShellInput
impl ShellInputState {
    pub fn update_tree_hover(&mut self, input: &InputState<ActionDescriptor>, settle: &mut SettleState) {
        let hovered = input.hovered_id.as_deref().and_then(tree_hit_item_id);
        if self.tree_hovered_id.as_deref() == hovered {
            return;
        }
        if let Some(prev) = self.tree_hovered_id.take() {
            if let Some(action) = self.widget_maps.tree_unhover_commands.get(&prev) {
                settle.deferred_actions.push(action.clone());
            }
        }
        if let Some(id) = hovered {
            if let Some(action) = self.widget_maps.tree_hover_commands.get(id) {
                settle.deferred_actions.push(action.clone());
            }
            self.tree_hovered_id = Some(id.to_string());
        }
    }

    pub fn queue_tree_selection(&mut self, item_id: &str, settle: &mut SettleState) {
        let Some(action) = self.widget_maps.tree_selection_change.clone() else {
            return;
        };
        settle.deferred_actions.push(ActionDescriptor { controller_id: action.controller_id, action: action.action, args: semio_renderer_wgpu_host_base::action_args_json!({ "ids": [item_id] }) });
    }

    /// 🌳️ Arms one tree-selection dispatch on the settle lane — a selection is a pointer gesture, and
    /// a gesture never converges its own chain (see [`Self::handle_pointer_button`]).
    pub fn dispatch_tree_selection(&mut self, item_id: &str, settle: &mut SettleState) {
        self.queue_tree_selection(item_id, settle);
        settle.owe_settle();
    }

    pub fn retained_window_body_rect(&self, window_id: &str) -> Option<Rect> {
        self.retained_hit_windows.values().find_map(|(owner, body)| (owner == window_id).then_some(*body))
    }

    /// 👻️ Catalogue ghosts while dragging from a retained document tree (panel catalogue) — not shell `tree_drag`.
    pub fn sync_world3d_catalogue_drop_preview_from_retained_ui(&mut self, surfaces: &mut SurfaceState, input: &InputState<ActionDescriptor>, theme: &Theme) {
        let sessions = semio_renderer_wgpu_ui_engine::retained_ui_engine::active_retained_drag_sessions();
        if sessions.is_empty() {
            if self.tree_drag.is_none() && self.pending_tree_drag.is_none() {
                surfaces.clear_world3d_catalogue_drop_previews();
            }
            return;
        }
        for (window_id, local_x, local_y, drag_data) in sessions {
            let Some(body) = self.retained_window_body_rect(&window_id) else { continue };
            let (x, y) = (body.x + local_x, body.y + local_y);
            let target = self.scene_pointer_target_at(x, y, input, theme);
            surfaces.sync_world3d_catalogue_drop_preview(target.as_ref(), x, y, &drag_data);
            return;
        }
        surfaces.clear_world3d_catalogue_drop_previews();
    }

    pub fn retained_scene_point(&self, x: f32, y: f32, input: &InputState<ActionDescriptor>) -> Option<(String, f32, f32)> {
        let hit = input.hit_at(x, y)?;
        if hit.kind != HitKind::ComponentScene {
            return None;
        }
        let (window_id, body) = self.retained_hit_window(hit)?;
        Some((window_id, x - body.x, y - body.y))
    }

    pub fn sync_canvas2d_catalogue_drag(&self, x: f32, y: f32, drag_data: &HashMap<String, String>, input: &mut InputState<ActionDescriptor>) {
        let Some((window_id, local_x, local_y)) = self.retained_scene_point(x, y, input) else {
            semio_renderer_wgpu_scene_render::cancel_canvas_catalogue_drag(input);
            return;
        };
        semio_renderer_wgpu_ui_engine::retained_ui_engine::canvas_catalogue_drag_over(&window_id, local_x, local_y, drag_data, input);
    }

    pub fn finish_canvas2d_catalogue_drop(&self, x: f32, y: f32, drag_data: &HashMap<String, String>, input: &mut InputState<ActionDescriptor>) -> bool {
        let Some((window_id, local_x, local_y)) = self.retained_scene_point(x, y, input) else {
            semio_renderer_wgpu_scene_render::cancel_canvas_catalogue_drag(input);
            return false;
        };
        semio_renderer_wgpu_ui_engine::retained_ui_engine::canvas_catalogue_drop(&window_id, local_x, local_y, drag_data, input)
    }

    /// 🔽️ Closes every open `Select` popup and drops the two `scroll_offsets` slots each one owned —
    /// a reopened popup starts at its first page, like a freshly mounted `SelectContent`, and neither
    /// slot outlives the popup that minted it (ticket 26/09/17 packet W15a). The ONE close path, so
    /// the outside-press, item-commit, Escape and toggle routes cannot disagree about the state they
    /// leave behind.
    pub fn close_open_selects(&mut self) {
        for key in self.open_selects.keys().cloned().collect::<Vec<_>>() {
            semio_ui_wgpu_controls::select::clear_select_scroll(&mut self.scroll_offsets, &key);
            self.open_selects.insert(key, false);
        }
    }

    /** 🖱️ Which SURFACE a right-click belongs to, and that kind's own `hits`/`selection`/
     * `text` — the `surface` half of React's `openSurfaceContextMenu` request, resolved for EVERY
     * scene kind rather than the four the shell happens to keep a state map for.
     *
     * The component scene under the pointer is asked first (`interpreter::surface_context_menu_target`
     * → `scenes::scene_context_menu_target`), because every one of the fifteen kinds IS a
     * `ComponentScene` leaf in the window's retained tree — that is the one lookup that covers
     * tables, feeds, canvases, editors, graphs, boards and maps alike, and it resolves against the
     * SAME rect the surface painted at. `World3d` is the single kind whose hover/selection authority
     * lives outside the tree (the shell's own `world3d_states`), so its target is filled from
     * `infinite_world::world::world3d_context_menu_surface` here.
     *
     * A point over chrome no scene owns answers the shell's own `"window"` menu, carrying the
     * node/edge the hit control id named as a fallback (a chrome-registered graph row).
     */
    pub fn resolve_context_menu_surface(&self, x: f32, y: f32, node_id: Option<&str>, edge_id: Option<&str>, surfaces: &SurfaceState) -> ContextMenuSurfaceResolution {
        let mut fallback_hits = Vec::new();
        if let Some(node_id) = node_id {
            fallback_hits.push(semio_ui_declaration::ui::ContextMenuHit { domain: "node".into(), id: node_id.into(), label: None });
        }
        if let Some(edge_id) = edge_id {
            fallback_hits.push(semio_ui_declaration::ui::ContextMenuHit { domain: "edge".into(), id: edge_id.into(), label: None });
        }
        if let Some((window_id, body)) = self.retained_context_menu_window(x, y) {
            if let Some(resolved) = semio_renderer_wgpu_ui_engine::scene_interaction::surface_context_menu_target(&window_id, x - body.x, y - body.y) {
                let kind = semio_renderer_wgpu_scene_render::context_menu_surface_kind_id(resolved.kind).to_string();
                let semio_renderer_wgpu_scene_render::SceneContextMenuTarget { mut hits, mut selection, text } = resolved.target;
                if resolved.kind == semio_ui_declaration::ui::SurfaceKind::World3d {
                    if let Some(state) = surfaces.world3d_state_for_window(&window_id) {
                        let (world_hits, world_selection) = infinite_world::world::world3d_context_menu_surface(&state.selection);
                        hits = world_hits;
                        selection = world_selection;
                    }
                }
                if hits.is_empty() {
                    hits = fallback_hits;
                }
                return ContextMenuSurfaceResolution { surface_id: resolved.surface_id, kind, hits, selection, text };
            }
        }
        ContextMenuSurfaceResolution { surface_id: "shell".into(), kind: "window".into(), hits: fallback_hits, selection: Vec::new(), text: None }
    }

    /// ☑️ The pointed canvas layer or tree row a right-click selects alone before its menu opens, as `(domain, granularity, id)`; `None` when it is already selected or nothing picks.
    pub fn context_menu_pick(&self, x: f32, y: f32, tree_item_id: Option<&str>, selection: &HashMap<String, semio_framework::DomainSelection>) -> Option<(String, String, String)> {
        if let Some(id) = tree_item_id {
            let (domain, granularity) = semio_renderer_wgpu_ui_engine::retained_ui_engine::retained_tree_row_pick(id)?;
            let selected = selection.get(&domain).map(|selection| selection.ids.as_slice()).unwrap_or_default();
            return semio_renderer_wgpu_scene_render::context_pick(Some(id), selected).map(|id| (domain, granularity, id.to_string()));
        }
        let (window_id, body) = self.retained_context_menu_window(x, y)?;
        let target = semio_renderer_wgpu_ui_engine::scene_interaction::surface_canvas_context_target(&window_id, x - body.x, y - body.y)?;
        let pick = target.pick?;
        semio_renderer_wgpu_scene_render::context_pick(target.hit.as_deref(), &target.selected).map(|id| (pick.domain_id, pick.granularity, id.to_string()))
    }

    /// ✋️ Whether a running gesture of the canvas under a point takes the secondary press, so no menu opens.
    pub fn canvas_gesture_takes_secondary(&self, x: f32, y: f32) -> bool {
        self.retained_context_menu_window(x, y).and_then(|(window_id, body)| semio_renderer_wgpu_ui_engine::scene_interaction::surface_canvas_context_target(&window_id, x - body.x, y - body.y)).is_some_and(|target| target.gesture_takes_secondary)
    }

    /// 🫳️ The context press the canvas under a point sends before its menu opens.
    pub fn canvas_context_press(&self, x: f32, y: f32) -> Option<ActionDescriptor> {
        let (window_id, body) = self.retained_context_menu_window(x, y)?;
        semio_renderer_wgpu_ui_engine::scene_interaction::surface_canvas_context_press(&window_id, x - body.x, y - body.y)
    }

    /// 🔍️ Answers an activated canvas view row on the canvas under the point the row carries. `true` means it was one.
    pub fn claim_canvas_view_action(&self, action: &ActionDescriptor) -> bool {
        if action.controller_id != CANVAS_VIEW_CONTROLLER {
            return false;
        }
        let coordinate = |name: &str| action.args.as_ref().and_then(|args| args.get(name)).and_then(semio_framework_value::DslValue::as_f64).map(|value| value as f32);
        let (Some(x), Some(y)) = (coordinate("x"), coordinate("y")) else { return true };
        if let Some((window_id, body)) = self.retained_context_menu_window(x, y) {
            semio_renderer_wgpu_ui_engine::scene_interaction::fit_canvas_at(&window_id, x - body.x, y - body.y, action.action == "fitSelection");
        }
        true
    }

    /// 🎯️ Runs one key on the keyboard cursor of the canvas under `point`, `false` when it leaves the key to the app.
    pub fn canvas_keyboard_under(&self, point: (f32, f32), key: &semio_ui_wgpu_input::KeyAction, modifiers: &semio_ui_wgpu_input::PointerModifiers, input: &mut semio_ui_wgpu_input::InputState<ActionDescriptor>) -> bool {
        self.retained_context_menu_window(point.0, point.1).is_some_and(|(window_id, body)| semio_renderer_wgpu_ui_engine::scene_interaction::canvas_keyboard_key_at(&window_id, point.0 - body.x, point.1 - body.y, key, modifiers, input))
    }

    /// 📍️ The `x`/`y` drop position arguments of the canvas under `point`, in the surface's world units.
    pub fn canvas_drop_position(&self, point: (f32, f32)) -> Option<semio_framework::DslValue> {
        let (window_id, body) = self.retained_context_menu_window(point.0, point.1)?;
        let (x, y) = semio_renderer_wgpu_ui_engine::scene_interaction::canvas_world_at(&window_id, point.0 - body.x, point.1 - body.y)?;
        Some(semio_framework::DslValue::object([("x".to_string(), semio_framework::DslValue::from(&serde_json::json!(x))), ("y".to_string(), semio_framework::DslValue::from(&serde_json::json!(y)))]))
    }

    /// 🔍️ Fits the canvas under `point` to all of its layers or to the selection. `false` when no canvas is there or nothing is to be framed.
    pub fn fit_canvas_under(&self, point: (f32, f32), selection_only: bool) -> bool {
        self.retained_context_menu_window(point.0, point.1).is_some_and(|(window_id, body)| semio_renderer_wgpu_ui_engine::scene_interaction::fit_canvas_at(&window_id, point.0 - body.x, point.1 - body.y, selection_only))
    }

    /// 🍿️ Hands one activated context-menu row to the text editor under the menu's own origin when
    /// that row is local to the editor (`interpreter::text_editor_claim_menu_action`). `true` means
    /// the row is answered on the surface and must NOT be dispatched to the guest.
    pub fn claim_text_editor_menu_action(&self, action: &ActionDescriptor, x: f32, y: f32) -> bool {
        let Some((window_id, body)) = self.retained_context_menu_window(x, y) else {
            return false;
        };
        semio_renderer_wgpu_ui_engine::scene_interaction::text_editor_claim_menu_action(&window_id, x - body.x, y - body.y, &action.action)
    }

    /// 📖️ The non-empty selection of the text editor under a screen point — what a secondary press on selected text offers the text-selection menu for.
    pub fn text_selection_at(&self, x: f32, y: f32) -> Option<String> {
        let (window_id, body) = self.retained_context_menu_window(x, y)?;
        semio_renderer_wgpu_ui_engine::scene_interaction::text_editor_selection_at(&window_id, x - body.x, y - body.y)
    }

    /// 📖️ Whether a secondary press at a screen point offers the text-selection menu, and whether a selection is there to cut or copy: a non-empty text-editor selection, or any retained text field (single or multiline), which offers Paste and Select all even while collapsed, as the browser's own input menu does.
    pub fn text_selection_menu_at(&self, x: f32, y: f32) -> Option<bool> {
        if self.text_selection_at(x, y).is_some() {
            return Some(true);
        }
        let (window_id, body) = self.retained_context_menu_window(x, y)?;
        semio_renderer_wgpu_ui_engine::scene_interaction::text_input_selection_at(&window_id, x - body.x, y - body.y).map(|selection| !selection.is_empty())
    }

    /// 🖱️ Answers an activated text-selection row on the text editor under the press point the row carries (Cut, Copy, Paste, Select all run on the surface, never reach the guest). `true` means the row was a text-selection row.
    pub fn claim_text_selection_action(&self, action: &ActionDescriptor) -> bool {
        let Some(verb) = text_selection_verb_of(action) else { return false };
        let coordinate = |name: &str| action.args.as_ref().and_then(|args| args.get(name)).and_then(semio_framework_value::DslValue::as_f64).map(|value| value as f32);
        let (Some(x), Some(y)) = (coordinate("x"), coordinate("y")) else { return true };
        if let Some((window_id, body)) = self.retained_context_menu_window(x, y) {
            let (local_x, local_y) = (x - body.x, y - body.y);
            if !semio_renderer_wgpu_ui_engine::scene_interaction::queue_text_selection_verb_at(&window_id, local_x, local_y, verb) {
                semio_renderer_wgpu_ui_engine::scene_interaction::queue_text_input_verb_at(&window_id, local_x, local_y, verb);
            }
        }
        true
    }

    /// 📋️ Alt + secondary press on a text editor opens its completions dropdown instead of a menu.
    pub fn claim_text_editor_alt_completions(&self, x: f32, y: f32) -> bool {
        let Some((window_id, body)) = self.retained_context_menu_window(x, y) else {
            return false;
        };
        semio_renderer_wgpu_ui_engine::scene_interaction::text_editor_claim_alt_completions(&window_id, x - body.x, y - body.y)
    }

    /// 🌪️ The vortex-suggestions request of one gesture on a world surface — React's `onContextMenu` Alt and brush-armed branches, the long press and the `ContextMenu` / `Shift+F10` chord. `None` leaves the gesture to the caller; `Some(None)` consumes it with no marker to ask about; `Some(Some(action))` is the `openVortexSuggestions` dispatch. `gesture` is an Alt press, a long press or the key chord; the brush utility with a hovered marker arms it without one.
    pub fn world3d_suggestions_request(&self, x: f32, y: f32, surfaces: &SurfaceState, gesture: bool) -> Option<Option<ActionDescriptor>> {
        let (window_id, _) = self.retained_context_menu_window(x, y)?;
        let state = surfaces.world3d_state_for_window(&window_id)?;
        let brush_armed = state.session.active_utility == "brush" && state.selection.hovered_vortex_id.as_deref().is_some_and(|id| !id.is_empty());
        if !gesture && !brush_armed {
            return None;
        }
        Some(infinite_world::world::world3d_open_vortex_suggestions(&state.session, &state.selection, x, y, &window_id))
    }

    /// 🪟️ The retained body a right-click landed in, as `(window_id, body_rect)` — the hit registry's
    /// own owner map first (a press on a registered row inside the body), then the dock body the point
    /// falls in, so a click on a scene that registers no target of its own still resolves its window.
    pub fn retained_context_menu_window(&self, x: f32, y: f32) -> Option<(String, Rect)> {
        if let Some(window_id) = self.context_window_instance_id(x, y) {
            if let Some(body) = self.retained_window_body_rect(window_id) {
                return Some((window_id.to_string(), body));
            }
        }
        self.retained_hit_windows.values().find(|(_, body)| body.contains(x, y)).cloned()
    }

    pub fn sync_context_menu_hover(&mut self, input: &InputState<ActionDescriptor>) {
        let Some(menu) = self.context_menu.as_mut() else {
            return;
        };
        let Some(item_id) = input.hovered_id.as_deref() else {
            return;
        };
        let mut prefix = Vec::new();
        if let Some(path) = context_menu_path_for_item_id(&menu.items, item_id, &mut prefix) {
            menu.active = path;
            menu.submenu_collapsed_at = None;
        }
    }

    /** ⌨️ Routes keyboard input to the open shell context menu. */
    pub fn context_menu_handle_key(&mut self, action: semio_ui_wgpu_input::KeyAction) -> ContextMenuKeyOutcome {
        let Some(menu) = self.context_menu.as_mut() else {
            return ContextMenuKeyOutcome::Ignored;
        };
        let root = menu.items.clone();
        let path = menu.active.clone();
        match action {
            semio_ui_wgpu_input::KeyAction::Escape => {
                if menu.active.len() > 1 {
                    menu.active.pop();
                    menu.submenu_collapsed_at = Some(menu.active.clone());
                    return ContextMenuKeyOutcome::Consumed;
                }
                self.context_menu = None;
                return ContextMenuKeyOutcome::CloseMenu;
            }
            semio_ui_wgpu_input::KeyAction::Char(ref key) if key.len() == 1 && key.chars().next().is_some_and(|ch| ch.is_ascii_digit() && ch != '0') => {
                let ordinal = key.parse::<usize>().ok();
                let Some(ordinal) = ordinal else {
                    return ContextMenuKeyOutcome::Ignored;
                };
                if let Some(next) = context_menu_path_for_ordinal(&root, &path, ordinal) {
                    menu.active = next;
                    return ContextMenuKeyOutcome::Consumed;
                }
                return ContextMenuKeyOutcome::Ignored;
            }
            semio_ui_wgpu_input::KeyAction::ArrowUp => {
                menu.active = context_menu_move_active(&root, &path, false);
                return ContextMenuKeyOutcome::Consumed;
            }
            semio_ui_wgpu_input::KeyAction::ArrowDown => {
                menu.active = context_menu_move_active(&root, &path, true);
                return ContextMenuKeyOutcome::Consumed;
            }
            semio_ui_wgpu_input::KeyAction::ArrowLeft => {
                if menu.active.len() > 1 {
                    let parent = menu.active[..menu.active.len() - 1].to_vec();
                    menu.active = parent.clone();
                    menu.submenu_collapsed_at = Some(parent);
                }
                return ContextMenuKeyOutcome::Consumed;
            }
            semio_ui_wgpu_input::KeyAction::ArrowRight => {
                if let Some(next) = context_menu_open_submenu_path(&root, &menu.active) {
                    menu.active = next;
                }
                return ContextMenuKeyOutcome::Consumed;
            }
            semio_ui_wgpu_input::KeyAction::Enter | semio_ui_wgpu_input::KeyAction::Space(true) => {
                let active = menu.active.clone();
                let Some(item) = context_menu_item_at_path(&root, &active) else {
                    return ContextMenuKeyOutcome::Ignored;
                };
                if item.disabled {
                    return ContextMenuKeyOutcome::Ignored;
                }
                if !item.children.is_empty() {
                    if let Some(next) = context_menu_open_submenu_path(&root, &active) {
                        menu.active = next;
                    }
                    return ContextMenuKeyOutcome::Consumed;
                }
                if let Some(action) = item.action.clone() {
                    if !self.suggestion_search.as_ref().is_some_and(|search| search.popup) {
                        self.context_menu = None;
                    }
                    return ContextMenuKeyOutcome::Activate(action);
                }
                return ContextMenuKeyOutcome::Ignored;
            }
            semio_ui_wgpu_input::KeyAction::Char(ref key) if matches!(key.as_str(), "w" | "W") => {
                menu.active = context_menu_move_active(&root, &path, false);
                return ContextMenuKeyOutcome::Consumed;
            }
            semio_ui_wgpu_input::KeyAction::Char(ref key) if matches!(key.as_str(), "s" | "S") => {
                menu.active = context_menu_move_active(&root, &path, true);
                return ContextMenuKeyOutcome::Consumed;
            }
            semio_ui_wgpu_input::KeyAction::Char(ref key) if matches!(key.as_str(), "a" | "A") => {
                if menu.active.len() > 1 {
                    menu.active.pop();
                    menu.submenu_collapsed_at = Some(menu.active.clone());
                }
                return ContextMenuKeyOutcome::Consumed;
            }
            semio_ui_wgpu_input::KeyAction::Char(ref key) if matches!(key.as_str(), "d" | "D") => {
                if let Some(next) = context_menu_open_submenu_path(&root, &menu.active) {
                    menu.active = next;
                }
                return ContextMenuKeyOutcome::Consumed;
            }
            _ => ContextMenuKeyOutcome::Ignored,
        }
    }

    /// ⎋️ Closes every open DISMISSABLE LAYER — a retained widget's `Select` and the navbar's own
    /// example dropdown — and answers whether one was open.
    ///
    /// ⚖️ React's twin is Radix's `DismissableLayer`: it closes on the Escape KEYDOWN and does not
    /// stop that keydown reaching `handleAppKeydown`, so `example-picker-dismiss` journals the app's
    /// `engagementAbort` in the reference while this target journalled nothing at all
    /// (`🗑️generated/w11a-parity-run-14/steps.json`, ticket 26/09/17/WGPU-RENDERER-REACT-PARITY
    /// `📓️w12c`). It is therefore called BEFORE `handle_keyboard_async` computes `idle` and the
    /// chord carries on down the ladder — the same law W10a gave the context menu's `CloseMenu`.
    ///
    /// 🧯️ The quick-search and find overlays are deliberately NOT dismissable layers: they are
    /// focus-trapping dialogs with a focused query field, which is exactly React's `isEditableTarget`
    /// early return in `handleAppKeydown`, and `idle`'s `focused_id` term already reproduces it.
    pub fn dismiss_dismissable_layers(&mut self) -> bool {
        let mut dismissed = false;
        if self.open_selects.values().any(|open| *open) {
            self.close_open_selects();
            dismissed = true;
        }
        if matches!(self.overlay_state, OverlayState::Dropdown(_)) {
            self.overlay_state = OverlayState::None;
            dismissed = true;
        }
        dismissed
    }

    /// ⌨️ The chrome control the keyboard ring focused, addressed the way an accessibility event addresses it —
    /// `None` when focus is on a window, on a text field, or on a control the presented chrome no longer carries.
    pub fn keyboard_focused_chrome_target(&self, input: &InputState<ActionDescriptor>, chrome: &ChromeState) -> Option<ui_render::AccessibilityTarget> {
        let key = self.accessibility_focused_control_id.as_deref().filter(|_| input.focused_id.is_none())?;
        let node = chrome.presented_chrome_accessibility.iter().find(|node| node.key == key && node.focusable && !node.disabled)?;
        Some(ui_render::AccessibilityTarget { window_id: semio_renderer_wgpu_ui_engine_dump::chrome_ledger::SHELL_CHROME_ACCESSIBILITY_WINDOW_ID.to_string(), window_generation: chrome.presented_chrome_accessibility_generation, node_id: node.node_id, node_key: node.key.clone() })
    }

    /// ⌨️🖼️ Where the keyboard focus ring goes this frame: around the focused chrome control's own hit rect.
    pub fn keyboard_focus_ring_rect(&self, input: &InputState<ActionDescriptor>) -> Option<Rect> {
        let key = self.accessibility_focused_control_id.as_deref()?;
        if let Some(window) = keyboard_window_stop(key) {
            return self.presented_input_geometry.retained_body_rects.iter().find(|(id, _)| id == window).map(|(_, rect)| *rect).or_else(|| self.retained_window_body_rect(window));
        }
        input.staged_hits().iter().rev().find(|hit| hit.control_id.as_deref() == Some(key)).map(|hit| hit.rect)
    }

    /// ⌨️🖼️ Where the ring of a keyboard-focused scene surface (the canvas) goes.
    pub fn keyboard_surface_ring_rect(&self, chrome: &ChromeState) -> Option<Rect> {
        let surface = chrome.chrome_build.focused_retained_surface.as_deref()?;
        let focus = chrome.chrome_build.content_focus.get(surface)?.as_ref()?;
        let local = semio_renderer_wgpu_ui_engine::retained_ui_engine::retained_focused_scene_rect(surface, focus.node)?;
        let body = self.retained_window_body_rect(surface)?;
        Some(Rect::new(body.x + local.x, body.y + local.y, local.w, local.h))
    }

    /// ⌨️ Writes the armed Keybindings row's override from one key event — the wgpu twin of React's
    /// `chordFromKeyboardEvent`: the fixed `ctrl, meta, alt, shift` modifier order then the key, with
    /// Escape cancelling the capture and a bare modifier press ignored. `true` when the event was
    /// consumed by the capture (which includes the Escape cancel).
    pub fn capture_keybinding_chord(&mut self, action: &semio_ui_wgpu_input::KeyAction, modifiers: &PointerModifiers, chrome: &mut ChromeState) -> bool {
        let Some(control_id) = self.keybinding_capture_control_id.clone() else { return false };
        if matches!(action, semio_ui_wgpu_input::KeyAction::Escape) {
            self.keybinding_capture_control_id = None;
            return true;
        }
        let Some(key) = keybinding_capture_key_token(action) else { return true };
        let mut parts: Vec<&str> = Vec::new();
        if modifiers.ctrl {
            parts.push("ctrl");
        }
        if modifiers.meta {
            parts.push("meta");
        }
        if modifiers.alt {
            parts.push("alt");
        }
        if modifiers.shift {
            parts.push("shift");
        }
        let chord = parts.into_iter().chain(std::iter::once(key.as_str())).collect::<Vec<_>>().join("+");
        chrome.chrome_build.preferences.keybinding_overrides.insert(control_id.clone(), chord.clone());
        self.keybinding_capture_control_id = None;
        debug_log(&format!("[TRACE] wgpu-shell keybinding override {control_id} -> {chord}"));
        true
    }
}

//#endregion ShellInput

