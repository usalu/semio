//! 🪟️ The context menu, the release of a suggestion search and the key readings the rest of the Shell asks for. See [`super`].

use super::*;

/// 🌳️ The context-menu hit domain a tree row answers under, the domain React's Tree adapts its rows to.
const CONTEXT_MENU_TREE_HIT_DOMAIN: &str = "tree";

/// 🌳️ The context menu item of a node graph that tidies its selection, offered from two selected nodes on.
pub fn node_graph_tidy_menu_item(window_id: &str, selection_count: usize, is_de: bool) -> ContextMenuItem {
    ContextMenuItem {
        id: "graph.tidy-selection".into(),
        label: shell_chrome_string("graph.tidySelection", is_de).into(),
        shortcut: Some(format_keybinding_shortcut("shift+l")),
        separator: false,
        disabled: selection_count < 2,
        action: Some(ActionDescriptor { controller_id: "framework".into(), action: semio_renderer_wgpu_shell_vocab::NODE_GRAPH_TIDY_ACTION_ID.into(), args: Some(semio_framework::DslValue::from(serde_json::json!({ "windowId": window_id }))) }),
        ..Default::default()
    }
}

impl<'ctx> PointerCtx<'ctx> {
    pub async fn open_context_menu(&mut self, x: f32, y: f32, hit: Option<HitTarget<ActionDescriptor>>) {
        self.open_context_menu_for_scene(x, y, hit, None).await;
    }

    /// 🛡️ Keeps an asynchronously prepared canvas menu bound to its retained scene.
    pub(crate) async fn open_context_menu_for_scene(&mut self, x: f32, y: f32, hit: Option<HitTarget<ActionDescriptor>>, owner: Option<&semio_renderer_wgpu_contracts::ScenePointerTarget>) {
        if !self.context_menu_scene_current(owner, x, y) { return; }
        let unpointed = std::mem::take(&mut self.input.context_menu_unpointed);
        if !unpointed && self.input.canvas_gesture_takes_secondary(x, y) {
            return;
        }
        if let Some(has_selection) = self.input.text_selection_menu_at(x, y) {
            let items = text_selection_menu_items((x, y), true, has_selection, self.prefs.locale_id == "de", |keys| format_keybinding_shortcut(keys));
            self.release_suggestion_search().await;
            if !self.context_menu_scene_current(owner, x, y) { return; }
            self.input.context_menu = Some(ContextMenuState { x, y, items, active: Vec::new(), submenu_collapsed_at: None, scroll_offset: 0.0 });
            self.input.overlay_state = OverlayState::None;
            return;
        }
        let node_id = hit.as_ref().and_then(|hit| hit.control_id.as_deref().and_then(|id| id.rsplit_once(".node.").map(|(_, node_id)| node_id.to_string())));
        let edge_id = hit.as_ref().and_then(|hit| hit.control_id.as_deref().and_then(|id| id.rsplit_once(".edge.").map(|(_, edge_id)| edge_id.to_string())));
        let tree_item_id = hit.as_ref().and_then(|hit| hit.control_id.as_deref().and_then(tree_hit_item_id).map(str::to_string));
        if let Some(press) = (!unpointed && tree_item_id.is_none()).then(|| self.input.canvas_context_press(x, y)).flatten() {
            if let Err(error) = self.as_actions().dispatch_action(press).await {
                self.chrome.error = Some(error.to_string());
            }
        }
        if !self.context_menu_scene_current(owner, x, y) { return; }
        let source = owner.map(|target| target.window_id.as_str()).or_else(|| self.input.context_window_instance_id(x, y));
        let window_instance_id = self.dock.menu_window(&self.docs, &self.windows, &self.plugins, source).map(|(id, _)| id.to_owned());
        if source.is_some() && window_instance_id.is_none() { return; }
        let session = self.dock.input_session(self.docs, window_instance_id.as_deref(), &self.plugins);
        let selection = self.docs.interaction_selection_for(session);
        let picked = if unpointed && tree_item_id.is_none() { None } else { self.input.context_menu_pick(x, y, tree_item_id.as_deref(), selection) };
        if let (Some((domain_id, granularity, id)), Some(session)) = (&picked, session) {
            let owner = (session.plugin_id.clone(), session.instance_id);
            let controller_id = session.app.controller_id.clone();
            let targets = serde_json::json!([{ "granularity": granularity, "id": id }]).to_string();
            let args = semio_renderer_wgpu_host_base::action_args_json!({ "domainId": domain_id, "targets": targets, "merge": "replace", "method": "pick" });
            let mut descriptor = ActionDescriptor { controller_id, action: "interactionSelect".into(), args };
            if let Some(id) = window_instance_id.as_deref() { scope_action_to_window(&mut descriptor, id); }
            if let Err(error) = self.as_actions().dispatch_action_for_owner(descriptor, Some(owner)).await {
                self.chrome.error = Some(error.to_string());
            }
        }
        if !self.context_menu_scene_current(owner, x, y) { return; }
        let ContextMenuSurfaceResolution { surface_id, kind, mut hits, selection: mut selection_groups, text: text_context } = self.input.resolve_context_menu_surface(x, y, node_id.as_deref(), edge_id.as_deref(), &self.surfaces);
        if let Some(id) = tree_item_id.filter(|_| !hits.iter().any(|hit| hit.domain == CONTEXT_MENU_TREE_HIT_DOMAIN)) {
            hits.insert(0, semio_ui_declaration::ui::ContextMenuHit { domain: CONTEXT_MENU_TREE_HIT_DOMAIN.into(), id, label: None });
        }
        if kind == "canvas2d" {
            if unpointed {
                hits.clear();
            } else if let Some((_, _, id)) = picked {
                selection_groups = vec![semio_ui_declaration::ui::ContextMenuSelectionGroup { domain: "object".into(), ids: vec![id] }];
            }
        }
        let has_selection = !selection_groups.is_empty();
        let selection_count: usize = selection_groups.iter().map(|group| group.ids.len()).sum();
        let is_de = self.prefs.locale_id == "de";
        let mut items = Vec::new();
        if let Some(session) = self.dock.input_session(self.docs, window_instance_id.as_deref(), &self.plugins).cloned() {
            let bindings = keybindings_in_force(&session.app.keybindings, &self.chrome.chrome_build.preferences.keybinding_overrides);
            let view_state = self.as_session().live_view_state(&session);
            let selection = selection_groups.clone();
            let text: Option<Value> = text_context.as_ref().and_then(|text| serde_json::to_value(text).ok());
            let request = serde_json::json!({
                "menu": { "id": kind.clone() },
                "viewState": view_state,
                "windowInstanceId": window_instance_id,
                "surface": {
                    "surfaceId": surface_id,
                    "kind": kind.clone(),
                    "hits": hits,
                    "selection": selection,
                    "text": text,
                },
                "point": { "x": x as f64, "y": y as f64 },
            });
            if let Some(program) = self.plugins.plugins.iter().find(|plugin| plugin.plugin_id == session.plugin_id) {
                match program.context_menu(session.instance_id, request).await {
                    Ok(specs) => {
                        items = specs.into_iter().map(|spec| shell_context_menu_item_from_spec(spec, &session.app.controller_id, is_de)).collect();
                        fill_context_menu_shortcuts(&mut items, &bindings);
                    }
                    Err(error) => {
                        self.chrome.error = Some(error.to_string());
                    }
                }
            }
        }
        if !self.context_menu_scene_current(owner, x, y) { return; }
        let menu_surface = (!items.is_empty() && !surface_id.is_empty()).then_some(surface_id.as_str());
        if items.is_empty() {
            if let Some(session) = self.dock.input_session(self.docs, window_instance_id.as_deref(), &self.plugins) {
                let window_kind = window_instance_id.as_deref().and_then(|id| self.dock.menu_window(&self.docs, &self.windows, &self.plugins, Some(id))).map(|(_, kind)| kind);
                let actions: Vec<semio_ui_declaration::layout::ShellMenuAction> = window_kind
                    .map(|kind| semio_framework::resolve_window_actions(&session.app, kind))
                    .unwrap_or_default()
                    .into_iter()
                    .map(|action| semio_ui_declaration::layout::ShellMenuAction {
                        id: action.id.clone(),
                        label: action.label.resolve(self.prefs.active_terminology(), self.prefs.active_locale()).to_string(),
                        icon: Some(action.icon_id.as_str().to_string()),
                        keys: action.keys.clone(),
                        kind: context_menu_action_kind_str(action.kind),
                        category: action.category.clone(),
                        in_palette: action.in_palette,
                        arg_carrying: semio_framework::args_require_staged_form(&action.args),
                    })
                    .collect();
                let controller_id = session.app.controller_id.clone();
                items = semio_ui_declaration::layout::build_shell_context_menu_specs(&actions, true).into_iter().map(|spec| shell_context_menu_item_from_spec(spec, &controller_id, is_de)).collect();
            }
        }
        if let Some(window_id) = window_instance_id.as_deref() {
            scope_context_menu_items(&mut items, window_id, menu_surface);
        }
        if kind == "canvas2d" {
            for (id, label, fit) in [("canvas.view.fit", if is_de { "Auf Inhalt zoomen" } else { "Zoom to fit" }, "fitAll"), ("canvas.view.fit-selection", if is_de { "Auf Auswahl zoomen" } else { "Zoom to selection" }, "fitSelection")] {
                items.push(ContextMenuItem {
                    id: id.into(),
                    label: label.into(),
                    shortcut: Some(format_keybinding_shortcut(if fit == "fitAll" { "shift+1" } else { "shift+2" })),
                    separator: false,
                    disabled: fit == "fitSelection" && !has_selection,
                    action: Some(ActionDescriptor { controller_id: CANVAS_VIEW_CONTROLLER.into(), action: fit.into(), args: Some(semio_framework::DslValue::from(serde_json::json!({ "x": x, "y": y }))) }),
                    ..Default::default()
                });
            }
        }
        if kind == "nodeGraph" {
            if let Some(window_id) = window_instance_id.as_deref() {
                items.push(node_graph_tidy_menu_item(window_id, selection_count, is_de));
            }
        }
        if let Some(controller_id) = self.plugins.host_controller_id() {
            items.push(ContextMenuItem {
                id: "shell.context.home".into(),
                label: shell_chrome_string("contextMenu.goHome", is_de).to_string(),
                icon: None,
                destructive: false,
                action: Some(ActionDescriptor { controller_id, action: "goHome".into(), args: None }),
                ..Default::default()
            });
        }
        self.release_suggestion_search().await;
        if !self.context_menu_scene_current(owner, x, y) { return; }
        let mut search_open = None;
        if let Some(window_id) = window_instance_id.as_deref() {
            if let (Some((target, controller_id)), Some(source)) = (suggestion_submenu_target(&items), self.input.suggestion_source(&self.surfaces, window_id)) {
                let rows = suggestion_rows(source.menu.as_ref(), window_id, &source, is_de);
                let mut children: Vec<ContextMenuItem> = rows.iter().map(|row| row.item.clone()).collect();
                scope_context_menu_items(&mut children, window_id, None);
                if let Some(row_id) = with_suggestion_submenu(&mut items, &children) {
                    let args = semio_framework::DslValue::from(serde_json::json!({ "fullId": target, "x": x, "y": y, "windowId": window_id, "submenu": true }));
                    search_open = Some(ActionDescriptor { controller_id: controller_id.clone(), action: SUGGESTION_SUBMENU_OPEN_ACTION.into(), args: Some(args) });
                    let hovers = rows.into_iter().filter_map(|row| row.hover).collect();
                    self.input.suggestion_search = Some(SuggestionSearch { target, controller_id, window_id: window_id.to_owned(), row_id, kind: source.kind, popup: false, hovers, hovered: None });
                }
            }
        }
        let active = semio_renderer_wgpu_shell_input::context_menu_checked_path(&items, &[]).unwrap_or_default();
        self.input.context_menu = Some(ContextMenuState { x, y, items, active, submenu_collapsed_at: None, scroll_offset: 0.0 });
        self.input.overlay_state = OverlayState::None;
        if let Some(open) = search_open {
            if let Err(error) = self.as_actions().dispatch_action(open).await {
                debug_log(&format!("[TRACE] wgpu-shell suggestion search failed: {error}"));
            }
        }
    }

    pub(crate) fn context_menu_scene_current(&self, owner: Option<&semio_renderer_wgpu_contracts::ScenePointerTarget>, x: f32, y: f32) -> bool {
        owner.is_none_or(|target| {
            self.input.scene_pointer_target_is_published(target)
                && self.input.window_under_pointer(x, y) == Some(target.window_id.as_str())
                && self.input.retained_context_menu_window(x, y).is_some_and(|(window, _)| window == target.window_id)
        })
    }

    /// 🎣️ Releases the search or popup the closed (or retargeted) context menu stood for — React's `useSuggestionSubmenuSearch` cleanup and the popup's `onOpenChange(false)`: the hover focus is dropped and the close verb dispatched.
    pub async fn release_suggestion_search(&mut self) {
        let Some(search) = self.input.suggestion_search.take() else { return };
        self.focus_suggestion_trace(&search, None);
        let (action, args) = match (search.popup, search.kind) {
            (false, _) => (SUGGESTION_SUBMENU_CLOSE_ACTION, serde_json::json!({ "fullId": search.target })),
            (true, SuggestionKind::World) => (SUGGESTION_SUBMENU_CLOSE_ACTION, serde_json::json!({ "windowId": search.window_id })),
            (true, SuggestionKind::Board) => ("closeHandleSuggestions", serde_json::json!({ "windowId": search.window_id })),
        };
        if search.popup {
            self.input.suggestion_popup_suppressed = true;
        }
        if let Err(error) = self.as_actions().dispatch_action(ActionDescriptor { controller_id: search.controller_id, action: action.into(), args: Some(semio_framework::DslValue::from(args)) }).await {
            debug_log(&format!("[TRACE] wgpu-shell suggestion release failed: {error}"));
        }
        self.settle.owe_settle();
    }

    /// 🔦️ Points the viewport's trace at the ONE candidate a hovered row stands for, or back at the whole search with `None` — React's `suggestionFocus`.
    pub fn focus_suggestion_trace(&mut self, search: &SuggestionSearch, key: Option<u64>) {
        match search.kind {
            SuggestionKind::World => {
                if let Some(state) = self.surfaces.world3d_state_for_window_mut(&search.window_id) {
                    state.trace.tool_run_trace.focus = key;
                }
            }
            SuggestionKind::Board => {
                if let Some(host_key) = self.surfaces.board2d_states.iter().find(|(_, board)| board.window_id == search.window_id).map(|(host_key, _)| host_key.clone()) {
                    semio_renderer_wgpu_engine_board::board2d::board2d_set_suggestion_focus(&host_key, key);
                }
            }
        }
    }

    /// ☰ Where a keyboard-opened context menu appears: the centre of the control that has keyboard focus, else the centre of the active window body, else the centre of the dock canvas, so the menu is always anchored to what the user is working on without any pointer position.
    pub fn keyboard_context_menu_anchor(&self, input: &InputState<ActionDescriptor>) -> (f32, f32) {
        let focused = self.input.accessibility_focused_control_id.as_deref().and_then(|id| input.hits().iter().rev().find(|hit| hit.control_id.as_deref() == Some(id)));
        if let Some(hit) = focused {
            return (hit.rect.x + hit.rect.w / 2.0, hit.rect.y + hit.rect.h / 2.0);
        }
        let body = self.windows.active_window_id.as_deref().and_then(|id| self.input.retained_window_body_rect(id)).unwrap_or(self.input.presented_input_geometry.dock_canvas_bounds);
        (body.x + body.w / 2.0, body.y + body.h / 2.0)
    }

    /// ✏️ Focuses the cell a `focusRowControl` verb queued: the same accessibility focus a platform assistive technology sends, so the field takes the keyboard (its draft opens on the committed value) and its window becomes the active one. A cell that vanished before the focus (the row was republished) is dropped silently.
    pub async fn apply_pending_row_control_focus(&mut self, input: &mut InputState<ActionDescriptor>) -> Result<(), String> {
        let Some(pending) = self.input.pending_row_control_focus.take() else { return Ok(()) };
        let target = ui_render::AccessibilityTarget { window_id: pending.window_id, window_generation: pending.window_generation, node_id: pending.node_id, node_key: pending.node_key };
        self.input.accessibility_focused_control_id = None;
        self.handle_accessibility_event(&target, &ui_render::AccessibilityEvent::Focus, input).await?;
        Ok(())
    }

    /// ⌨️ `F2` on a focused tree row asks for the `focusRowControl` verb of that row; `None` while the key is not a bare `F2`, the keyboard is not on a row (a cell inside a row owns its own `F2`) or the row renames on `F2`.
    pub fn row_control_focus_request(&mut self, action: &semio_ui_wgpu_input::KeyAction, modifiers: &PointerModifiers) -> Option<(String, String)> {
        if !matches!(action, semio_ui_wgpu_input::KeyAction::Function(2)) || modifiers.ctrl || modifiers.alt || modifiers.shift || modifiers.meta {
            return None;
        }
        let (surface, node) = self.as_session().retained_keyboard_focus()?;
        if semio_renderer_wgpu_ui_engine::retained_ui_engine::retained_node_is_renamable(&surface, node) { return None; }
        semio_renderer_wgpu_ui_engine::retained_ui_engine::retained_focused_row_key(&surface, node).map(|row| (surface, row))
    }
}

/// ✏️ What a key is to an open row name field: every key belongs to the field, so no shell or app shortcut sees it, and a
/// typed character or space is text, not the row's typeahead.
pub fn rename_field_event(action: &semio_ui_wgpu_input::KeyAction, modifiers: &PointerModifiers) -> Option<semio_ui_wgpu_events::UiEvent> {
    match action {
        semio_ui_wgpu_input::KeyAction::Space(true) => Some(semio_ui_wgpu_events::UiEvent::TextInput { text: " ".into() }),
        _ => ui_event_from_key_action(action, modifiers, false),
    }
}

/// ⌨️ The chords of the node graph in the focused window: Shift+Escape cancels a running evaluation (`cancel` names its
/// action), Shift+L tidies the selection.
pub fn node_graph_chord_action(action: &semio_ui_wgpu_input::KeyAction, modifiers: &PointerModifiers, cancel: Option<&str>, controller_id: &str, surface_id: &str, window_id: &str) -> Option<ActionDescriptor> {
    if !modifiers.shift || modifiers.ctrl || modifiers.meta || modifiers.alt {
        return None;
    }
    match action {
        semio_ui_wgpu_input::KeyAction::Escape => cancel.map(|cancel| ActionDescriptor { controller_id: controller_id.to_string(), action: cancel.to_string(), args: Some(semio_framework::dsl_value!({ "surfaceId": surface_id })) }),
        semio_ui_wgpu_input::KeyAction::Char(key) if key.eq_ignore_ascii_case("l") => Some(ActionDescriptor { controller_id: controller_id.to_string(), action: semio_renderer_wgpu_shell_vocab::NODE_GRAPH_TIDY_ACTION_ID.into(), args: Some(semio_framework::dsl_value!({ "windowId": window_id })) }),
        _ => None,
    }
}

/// ☰ Whether a key press asks for the context menu of the focused element: the dedicated context-menu key or `Shift+F10`, the keyboard counterpart of a secondary click (WAI-ARIA authoring practices, menu button and context menu keys). Domain-neutral: the menu content is whatever the app's `context_menu` answers for the focused surface.
pub fn is_context_menu_chord(action: &semio_ui_wgpu_input::KeyAction, modifiers: &PointerModifiers) -> bool {
    match action {
        semio_ui_wgpu_input::KeyAction::ContextMenu => true,
        semio_ui_wgpu_input::KeyAction::Function(10) => modifiers.shift && !modifiers.ctrl && !modifiers.alt && !modifiers.meta,
        _ => false,
    }
}

/// ⌨️ A key press as the plugin shell hook sees it: the active window id as scope, the key name the DOM spells and the modifiers.
pub fn shell_key_event(scope: &str, action: &semio_ui_wgpu_input::KeyAction, modifiers: &PointerModifiers) -> semio_framework::ShellKeyEvent {
    use semio_ui_wgpu_input::KeyAction;
    let key = match action {
        KeyAction::Char(text) => text.clone(),
        KeyAction::Function(number) => format!("F{number}"),
        KeyAction::Space(_) => " ".to_string(),
        other => format!("{other:?}"),
    };
    semio_framework::ShellKeyEvent { scope: scope.to_string(), key, ctrl: modifiers.ctrl, alt: modifiers.alt, shift: modifiers.shift, meta: modifiers.meta }
}
