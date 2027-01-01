//! ♿️ Accessibility and routing: the accessibility event handler, the chrome press ownership, the pointer hit owner, the drag capture and the retained pointer routing. See [`super`].

use super::*;

//#region ShellInput
/// ⏳️ How long an unfolded Search pane may take to present its line before the pending focus is given up.
const ACTION_LINE_FOCUS_SETTLE_MS: f64 = 1000.0;

/// 📨️ `descriptor` carrying `text` as its `value` argument.
pub fn with_line_value(mut descriptor: ActionDescriptor, text: String) -> ActionDescriptor {
    let mut args = descriptor.args.as_ref().map(dsl_value_as_json).and_then(|value| value.as_object().cloned()).unwrap_or_default();
    args.insert("value".to_string(), serde_json::Value::String(text));
    descriptor.args = Some(DslValue::from(serde_json::Value::Object(args)));
    descriptor
}

/// 🪟️ Keeps a pane's guest action with its issuing program while leaving framework suggestions unchanged.
fn scope_engagement_action(action: &mut ActionDescriptor, window: &str, controller: &str, plugin: &str, instance: u32, window_local: bool) -> Result<Option<(String, u32)>, String> {
    if action.controller_id == controller {
        if window_local {
            if action.args.as_ref().is_some_and(|args| !matches!(args, DslValue::Object(_))) { return Err("engagement.window-owner".into()); }
            if let Some(value) = action.args.as_ref().and_then(|args| args.get("windowId")) {
                if value.as_str() != Some(window) { return Err("engagement.window-owner".into()); }
            } else {
                scope_action_to_window(action, window);
            }
        }
        return Ok(Some((plugin.to_string(), instance)));
    }
    if action.controller_id == "framework" || action.controller_id.starts_with("framework.") { return Ok(None); }
    Err("engagement.controller-owner".into())
}

/// ⌨️ A window's published action line: its accessible address, whether its retained node holds focus, and the text it shows.
pub struct ActionLine {
    pub target: ui_render::AccessibilityTarget,
    pub focused: bool,
    pub text: String,
}

impl<'ctx> PointerCtx<'ctx> {
    fn engagement_action_owner(&self, window: &str, action: &mut ActionDescriptor) -> Result<Option<(String, u32)>, String> {
        let (session, kind) = self.dock.mounted_window(self.docs, self.plugins, window).ok_or("engagement.window-owner")?;
        let window_local = session.app.window_kinds.iter().any(|kind| kind.actions.iter().any(|entry| entry.id == action.action));
        if action.controller_id == session.app.controller_id && window_local && !semio_framework::window_kind_actions(&session.app, kind).iter().any(|entry| entry.id == action.action) {
            return Err("engagement.window-owner".into());
        }
        scope_engagement_action(action, window, &session.app.controller_id, &session.plugin_id, session.instance_id, window_local)
    }

    /// 🔎️ The action line `window_id`'s visible Search pane publishes; `None` while the pane is folded or the line is disabled.
    pub fn action_line(&self, window_id: &str) -> Option<ActionLine> {
        let input = self.windows.window_engagements.get(window_id)?.input.as_ref().filter(|input| !input.disabled.unwrap_or(false))?;
        let key = format!("{}/{}", window_search_surface_id(window_id), window_search_line_control_id(input));
        let state = std::cell::RefCell::new((false, String::new()));
        let target = semio_renderer_wgpu_ui_engine_dump::chrome_ledger::visible_retained_accessibility_target(|nodes| {
            let index = nodes.iter().position(|node| node.key == key)?;
            *state.borrow_mut() = (nodes[index].focused, nodes[index].value_text.clone().unwrap_or_default());
            Some(index)
        })?;
        let (focused, text) = state.into_inner();
        Some(ActionLine { target, focused, text })
    }

    /// 🧹️ Queues the release of the draft the shell holds for `window_id`'s submitted action line, behind every draft change still
    /// queued, so a guest without `onChange` does not get the old text shown again.
    pub fn release_engagement_draft(&mut self, window_id: &str, input: &mut InputState<ActionDescriptor>) -> Result<(), String> {
        let bytes = ["framework", "releaseEngagementInput", "window", window_id].iter().map(|text| text.len()).sum();
        input
            .publish_action("framework", "releaseEngagementInput", bytes, |builder, _| {
                builder.begin_object(None)?;
                builder.string(Some("window"), window_id)?;
                builder.end_container()
            })
            .map_err(|fault| format!("engagement draft release refused: {fault:?}"))?;
        self.settle.owe_settle();
        Ok(())
    }

    /// ✏️ What the shell owes retained `commands`: a submitted action line releases its draft, and a pressed engagement option puts
    /// the keyboard into its window's line, by [`engagement_option_focuses_line`]. A line that kept focus from an earlier press is blurred first, so it opens on the published value.
    pub async fn follow_engagement_commands(&mut self, commands: &[semio_ui_wgpu_events::UiCommand], input: &mut InputState<ActionDescriptor>) -> Result<(), String> {
        for command in commands {
            let semio_ui_wgpu_events::UiCommand::App { window_id: surface, intent } = command else { continue };
            let submitted = window_pane_owner(surface).filter(|owner| intent.trigger == ui_contract::Trigger::Submit && window_search_surface_id(owner) == *surface);
            if let Some(window_id) = submitted {
                self.release_engagement_draft(window_id, input)?;
            }
        }
        let pressed = commands.iter().find_map(|command| {
            let semio_ui_wgpu_events::UiCommand::App { window_id: surface, intent } = command else { return None };
            let window_id = window_pane_owner(surface).filter(|owner| window_actions_surface_id(owner) == *surface)?;
            let option_id = intent.address.node_key.strip_prefix(surface.as_str())?.strip_prefix('/')?;
            engagement_option_focuses_line(self.windows.window_engagements.get(window_id)?, option_id).then(|| window_id.to_string())
        });
        let Some(window_id) = pressed else { return Ok(()) };
        let interaction_input = self.windows.window_interaction_input(&window_id,
            self.dock.input_session(self.docs, Some(&window_id), &self.plugins).is_some_and(|owner| owner.app.scopes.window_catalogue));
        if (!interaction_input && self.windows.window_search_folded(&window_id)) || self.action_line(&window_id).is_none() {
            return self.reveal_action_line(&window_id, interaction_input);
        }
        let Some(line) = self.action_line(&window_id) else { return Ok(()) };
        self.commit_focused_input(input).await?;
        if line.focused {
            let target = &line.target;
            if let Some(commands) = semio_renderer_wgpu_ui_engine::retained_ui_engine::dispatch_accessibility_event(&target.window_id, target.window_generation, target.node_id, &target.node_key, semio_ui_wgpu_events::AccessibilityUiEvent::Blur, input) {
                self.chrome.chrome_build.note_content_focus_commands(&commands);
            }
        }
        let Some(line) = self.action_line(&window_id) else { return Ok(()) };
        if self.input.focus_retained_accessibility_target(&line.target, input, self.chrome) {
            self.chrome.chrome_build.clear_sibling_pane_focus(&line.target.window_id);
            self.dock.sync_window_focus(&window_id);
            self.windows.active_window_id = Some(window_id);
        }
        Ok(())
    }

    /// 🙋️ Unfolds `window_id`'s Search pane and leaves the focus pending until its line is presented.
    fn reveal_action_line(&mut self, window_id: &str, interaction_input: bool) -> Result<(), String> {
        let Some(input) = self.windows.window_engagements.get(window_id).and_then(|engagement| engagement.input.as_ref()) else { return Ok(()) };
        let key = format!("{}/{}", window_search_surface_id(window_id), window_search_line_control_id(input));
        if !interaction_input && self.windows.window_search_folded(window_id) {
            self.dock.toggle_window_pane_chip(window_id, WindowPaneChip::Search, self.surfaces, self.docs, self.windows, self.prefs.locale_id == "de")?;
            self.as_window_actions().republish_window_action_panes()?;
        }
        self.input.pending_action_line_focus = Some((key, chrome_now_ms() + ACTION_LINE_FOCUS_SETTLE_MS));
        self.settle.owe_settle();
        Ok(())
    }

    /// ✍️ Replaces the text of a published action line exactly as typing would, so the program hears it through `onChange`.
    pub fn set_action_line_text(&mut self, line: &ActionLine, text: String, input: &mut InputState<ActionDescriptor>) {
        let target = &line.target;
        if let Some(commands) = semio_renderer_wgpu_ui_engine::retained_ui_engine::dispatch_accessibility_event(&target.window_id, target.window_generation, target.node_id, &target.node_key, semio_ui_wgpu_events::AccessibilityUiEvent::Value(text), input) {
            self.chrome.chrome_build.note_content_focus_commands(&commands);
        }
        self.settle.owe_settle();
    }

    /// 💡️ A window's suggestions for `draft`: whether the list shows, which row is highlighted, and the matching rows.
    fn line_suggestions(&mut self, window_id: &str, draft: &str) -> (bool, Option<usize>, Vec<semio_ui_declaration::layout::WindowEngagementPossible>) {
        let (idle_catalogue, idle_commands) = self.as_window_actions().window_search_options(window_id);
        let Some(engagement) = self.windows.window_engagements.get(window_id) else { return (false, None, Vec::new()) };
        let possibles = semio_renderer_wgpu_shell_commands::window_input_possibles(engagement, idle_catalogue, idle_commands.as_deref());
        let matches: Vec<_> = filter_search_possibles(draft, possibles).into_iter().cloned().collect();
        let open = !possibles.is_empty() && self.commands.search_possibles_open.get(window_id).copied().unwrap_or(false);
        let highlighted = self.commands.search_highlight.get(window_id).and_then(|choice| choice.index(draft, matches.iter()));
        if highlighted.is_none() { self.commands.search_highlight.remove(window_id); }
        (open, highlighted, matches)
    }

    /// ✅️ Picks the highlighted suggestion and empties the line, as React's `selectPossible`.
    async fn activate_suggestion(&mut self, window_id: &str, line: &ActionLine, mut action: Option<ActionDescriptor>, input: &mut InputState<ActionDescriptor>) -> Result<(), String> {
        let owner = action.as_mut().map(|action| self.engagement_action_owner(window_id, action)).transpose()?.flatten();
        self.set_action_line_text(line, String::new(), input);
        self.release_engagement_draft(window_id, input)?;
        if let Some(action) = action {
            self.as_actions().dispatch_action_for_owner(action, owner).await?;
        }
        self.commands.search_possibles_open.remove(window_id);
        self.commands.search_highlight.remove(window_id);
        self.as_window_actions().republish_window_action_panes()
    }

    /// ⌨️ One key of the focused action line, in React's `Search` `onKeyDown` order: Escape closes the list and then clears the
    /// text, Tab completes, the arrows move the highlighted suggestion, Enter picks it, and every other key is the field's own.
    pub async fn handle_action_line_key(&mut self, window_id: &str, line: &ActionLine, draft: &str, action: &semio_ui_wgpu_input::KeyAction, modifiers: &PointerModifiers, input: &mut InputState<ActionDescriptor>) -> Result<bool, String> {
        use semio_ui_wgpu_input::KeyAction;
        let (open, chosen, matches) = self.line_suggestions(window_id, draft);
        let highlighted = chosen.unwrap_or(0);
        match action {
            KeyAction::Escape if open => {
                self.commands.search_possibles_open.remove(window_id);
                self.as_window_actions().republish_window_action_panes()?;
                return Ok(true);
            }
            KeyAction::Escape if !draft.is_empty() => {
                self.set_action_line_text(line, String::new(), input);
                return Ok(true);
            }
            KeyAction::Tab if !open => {
                if let Some(completed) = search_inline_completion(draft, &matches.iter().collect::<Vec<_>>(), highlighted) {
                    self.set_action_line_text(line, completed, input);
                    return Ok(true);
                }
            }
            KeyAction::ArrowUp | KeyAction::ArrowDown if modifiers.alt && (open || !matches.is_empty()) => {
                self.commands.search_possibles_open.insert(window_id.to_string(), *action == KeyAction::ArrowDown);
                self.as_window_actions().republish_window_action_panes()?;
                return Ok(true);
            }
            KeyAction::ArrowUp | KeyAction::ArrowDown if !matches.is_empty() => {
                let step = if *action == KeyAction::ArrowUp { matches.len() - 1 } else { 1 };
                let next = &matches[(highlighted + step) % matches.len()];
                self.commands.search_highlight.insert(window_id.to_string(), semio_renderer_wgpu_shell_commands::SearchChoice::new(draft, &next.id));
                if open {
                    self.as_window_actions().republish_window_action_panes()?;
                }
                self.settle.owe_settle();
                return Ok(true);
            }
            KeyAction::Enter if search_activates_possible(draft, open, matches.len()) => {
                if let Some(index) = semio_renderer_wgpu_shell_commands::search_confirmed_index(draft, &matches, chosen, false) {
                    self.activate_suggestion(window_id, line, matches[index].action.clone(), input).await?;
                    return Ok(true);
                }
            }
            _ => {}
        }
        let Some(event) = ui_event_from_key_action(action, modifiers, false) else { return Ok(false) };
        let commands = semio_renderer_wgpu_ui_engine::retained_ui_engine::dispatch_ui_event(&window_search_surface_id(window_id), event, input);
        self.chrome.chrome_build.note_content_focus_commands(&commands);
        self.follow_engagement_commands(&commands, input).await?;
        self.settle.owe_settle();
        Ok(true)
    }

    /// ␣️ Offers a pressed Space to the keyboard focus before it becomes the canvas pan hold. `true` when a text field took it;
    /// with the viewport or window chrome focused the active window's action line confirms (React's `routeWindowSearchSpace`:
    /// repeat-last when idle, submit otherwise) and Space stays held.
    pub async fn handle_space_press(&mut self, modifiers: &PointerModifiers, input: &mut InputState<ActionDescriptor>) -> Result<bool, String> {
        use semio_renderer_wgpu_ui_engine::retained_ui_engine::{RetainedNodeFocusKind, retained_node_focus_identity, retained_node_is_renaming, retained_node_is_tree_row};
        if modifiers.ctrl || modifiers.meta || modifiers.alt || input.focused_id.is_some() || self.input.overlay_state != OverlayState::None || self.input.context_menu.is_some() || self.sync.sync_card_kind.is_some() || self.dock.dock_drag.is_some() || self.chrome.chrome_build.dialog_open() {
            return Ok(false);
        }
        let active = self.windows.active_window_id.clone();
        if let Some((surface, node)) = self.as_session().retained_keyboard_focus() {
            if retained_node_is_renaming(&surface, node) || retained_node_focus_identity(&surface, node).is_some_and(|(_, kind)| kind == RetainedNodeFocusKind::Input) {
                let mut event = semio_ui_wgpu_events::UiEvent::TextInput { text: " ".into() };
                if let Some(window_id) = active.as_deref().filter(|window_id| window_search_surface_id(window_id) == surface) {
                    if let Some(line) = self.action_line(window_id).filter(|line| line.focused) {
                        let engagement = self.windows.window_engagements.get(window_id);
                        let session = engagement.is_some_and(|engagement| engagement.session_active.unwrap_or(false));
                        let keyed = session && engagement.is_some_and(|engagement| semio_ui_declaration::layout::engagement_keys::engagement_is_keyed(engagement.possible_engagements.as_deref().unwrap_or(&[])));
                        let (open, chosen, matches) = self.line_suggestions(window_id, &line.text);
                        if (!keyed || open) && search_activates_possible(&line.text, open, matches.len()) {
                            if let Some(index) = semio_renderer_wgpu_shell_commands::search_confirmed_index(&line.text, &matches, chosen, !open) {
                                self.activate_suggestion(window_id, &line, matches[index].action.clone(), input).await?;
                                return Ok(true);
                            }
                        }
                        if !line.text.trim().is_empty() && search_space_confirms_line(&line.text, session, keyed) {
                            event = semio_ui_wgpu_events::UiEvent::KeyDown { key: "Enter".into(), modifiers: Default::default() };
                        }
                    }
                }
                let commands = semio_renderer_wgpu_ui_engine::retained_ui_engine::dispatch_ui_event(&surface, event, input);
                self.chrome.chrome_build.note_content_focus_commands(&commands);
                self.follow_engagement_commands(&commands, input).await?;
                self.settle.owe_settle();
                return Ok(true);
            }
            if retained_node_is_tree_row(&surface, node) {
                return Ok(false);
            }
        }
        if modifiers.repeat {
            return Ok(false);
        }
        let Some(window_id) = active else { return Ok(false) };
        let Some(engagement) = self.windows.window_engagements.get(&window_id) else { return Ok(false) };
        let Some(line) = engagement.input.as_ref().filter(|line| !line.disabled.unwrap_or(false)) else { return Ok(false) };
        let draft = self.windows.engagement_inputs.get(&window_id).cloned().or_else(|| line.value.clone()).unwrap_or_default();
        let session_active = engagement.session_active == Some(true);
        let idle_catalogue = !session_active && self.dock.input_session(self.docs, Some(&window_id), &self.plugins).is_some_and(|owner| owner.app.scopes.window_catalogue);
        let descriptor = if draft.trim().is_empty() && !session_active { line.on_repeat_last.clone() }
            else if idle_catalogue { None }
            else { line.on_submit.clone().map(|descriptor| with_line_value(descriptor, draft.trim().to_string())) };
        if let Some(mut descriptor) = descriptor {
            let owner = self.engagement_action_owner(&window_id, &mut descriptor)?;
            self.as_actions().dispatch_action_for_owner(descriptor, owner).await?;
            self.release_engagement_draft(&window_id, input)?;
            self.settle.owe_settle();
        }
        Ok(false)
    }

    pub fn canvas_edit_allowed(&self, window_id: &str) -> bool {
        let Some(session) = self.docs.session.as_ref() else { return false };
        let Some(kind_id) = self.dock.live_window_kind_id(session, window_id) else { return false };
        let Some(kind) = session.app.window_kinds.iter().find(|kind| kind.id == kind_id) else { return false };
        semio_framework::resolve_window_actions(&session.app, kind).iter().any(|action| action.id == "canvasPointerDown")
    }

    pub fn canvas_edit_allowed_at(&self, x: f32, y: f32, input: &InputState<ActionDescriptor>) -> bool {
        input.hit_at(x, y).and_then(|hit| self.input.retained_canvas2d_hit_window(hit, x, y)).is_some_and(|(window_id, _)| self.canvas_edit_allowed(&window_id))
    }

    pub async fn handle_accessibility_event(&mut self, target: &ui_render::AccessibilityTarget, event: &ui_render::AccessibilityEvent, input: &mut InputState<ActionDescriptor>) -> Result<bool, String> {
        if target.window_id != semio_renderer_wgpu_ui_engine_dump::chrome_ledger::SHELL_CHROME_ACCESSIBILITY_WINDOW_ID {
            let event = match event {
                ui_render::AccessibilityEvent::Focus => semio_ui_wgpu_events::AccessibilityUiEvent::Focus,
                ui_render::AccessibilityEvent::Blur => semio_ui_wgpu_events::AccessibilityUiEvent::Blur,
                ui_render::AccessibilityEvent::Activate => semio_ui_wgpu_events::AccessibilityUiEvent::Activate,
                ui_render::AccessibilityEvent::Value(value) => semio_ui_wgpu_events::AccessibilityUiEvent::Value(value.clone()),
            };
            let focused = matches!(event, semio_ui_wgpu_events::AccessibilityUiEvent::Focus);
            let Some(commands) = semio_renderer_wgpu_ui_engine::retained_ui_engine::dispatch_accessibility_event(&target.window_id, target.window_generation, target.node_id, &target.node_key, event, input) else { return Ok(false) };
            self.chrome.chrome_build.note_content_focus_commands(&commands);
            if focused && !self.as_session().retained_surface_is_panel(&target.window_id) {
                let owner = window_pane_owner(&target.window_id).unwrap_or(&target.window_id).to_string();
                self.chrome.chrome_build.clear_sibling_pane_focus(&target.window_id);
                self.dock.sync_window_focus(&owner);
                self.windows.active_window_id = Some(owner);
            }
            self.follow_engagement_commands(&commands, input).await?;
            return Ok(true);
        }
        if target.window_generation != self.chrome.presented_chrome_accessibility_generation {
            return Ok(false);
        }
        if !self.chrome.presented_chrome_accessibility.iter().any(|node| node.node_id == target.node_id && node.key == target.node_key) {
            return Ok(false);
        }
        if self.input.handle_chrome_dialog_accessibility_event(&target.node_key, event, self.docs.dialog_interaction_selection(self.chrome.chrome_build.dialog_stack.last()), &mut self.chrome, &mut self.settle) {
            return Ok(true);
        }
        if target.node_key == CONTROL_ID {
            match event {
                ui_render::AccessibilityEvent::Activate => {
                    self.opening.cancel_icon_export();
                    self.opening.cancel_video_render();
                }
                ui_render::AccessibilityEvent::Focus => {
                    input.blur_input();
                    self.input.accessibility_focused_control_id = Some(target.node_key.clone());
                }
                ui_render::AccessibilityEvent::Blur => self.input.accessibility_focused_control_id = None,
                ui_render::AccessibilityEvent::Value(_) => return Ok(false),
            }
            return Ok(true);
        }
        let palette_kind = match self.input.overlay_state {
            OverlayState::Search => Some(ShellPaletteKind::Search),
            OverlayState::Find => Some(ShellPaletteKind::Find),
            _ => None,
        };
        if let Some(kind) = palette_kind {
            match event {
                ui_render::AccessibilityEvent::Focus if target.node_key == kind.input_id() => {
                    let query = self.commands.palette_query(kind).to_string();
                    self.commands.set_palette_query(kind, query, input, &mut self.input);
                }
                ui_render::AccessibilityEvent::Focus if target.node_key == kind.close_id() => {
                    input.blur_input();
                    self.input.accessibility_focused_control_id = Some(target.node_key.clone());
                }
                ui_render::AccessibilityEvent::Focus => {}
                ui_render::AccessibilityEvent::Blur if target.node_key == kind.input_id() => {
                    input.blur_input();
                    self.input.accessibility_focused_control_id = None;
                }
                ui_render::AccessibilityEvent::Blur => {}
                ui_render::AccessibilityEvent::Activate if target.node_key == kind.close_id() => {
                    self.commands.close_command_palette(input, &mut self.input);
                }
                ui_render::AccessibilityEvent::Activate if target.node_key == kind.input_id() => {
                    let query = self.commands.palette_query(kind).to_string();
                    self.commands.set_palette_query(kind, query, input, &mut self.input);
                }
                ui_render::AccessibilityEvent::Activate => {
                    let index = match kind {
                        ShellPaletteKind::Search => self.as_session().filtered_search_items().iter().position(|item| item.id == target.node_key),
                        ShellPaletteKind::Find => self.commands.filtered_find_items().iter().position(|item| item.id == target.node_key),
                    };
                    if let Some(index) = index {
                        match kind {
                            ShellPaletteKind::Search => self.activate_search_item(index).await?,
                            ShellPaletteKind::Find => self.activate_find_item(index).await?,
                        }
                        input.blur_input();
                        self.input.accessibility_focused_control_id = None;
                    }
                }
                ui_render::AccessibilityEvent::Value(value) if target.node_key == kind.input_id() => {
                    self.commands.set_palette_query(kind, value.clone(), input, &mut self.input);
                }
                ui_render::AccessibilityEvent::Value(_) => {}
            }
            return Ok(true);
        }
        if let Some(anchor) = self.dock.panel_tab_anchor(&target.node_key) {
            match event {
                ui_render::AccessibilityEvent::Focus => {
                    input.blur_input();
                    self.input.accessibility_focused_control_id = Some(target.node_key.clone());
                    self.input.reveal_panel_tab_row(anchor, &target.node_key, &self.dock);
                }
                ui_render::AccessibilityEvent::Blur => {
                    if self.input.accessibility_focused_control_id.as_deref() == Some(target.node_key.as_str()) {
                        self.input.accessibility_focused_control_id = None;
                    }
                }
                ui_render::AccessibilityEvent::Activate => {
                    input.blur_input();
                    self.input.accessibility_focused_control_id = Some(target.node_key.clone());
                    self.input.reveal_panel_tab_row(anchor, &target.node_key, &self.dock);
                    self.select_panel_tab(anchor, &target.node_key, false).await?;
                }
                ui_render::AccessibilityEvent::Value(_) => return Ok(false),
            }
            return Ok(true);
        }
        if let Some(window_id) = dock_tab_select_window_id(&target.node_key).map(str::to_string) {
            match event {
                ui_render::AccessibilityEvent::Focus => {
                    input.blur_input();
                    self.input.accessibility_focused_control_id = Some(target.node_key.clone());
                }
                ui_render::AccessibilityEvent::Blur => {
                    if self.input.accessibility_focused_control_id.as_deref() == Some(target.node_key.as_str()) {
                        self.input.accessibility_focused_control_id = None;
                    }
                }
                ui_render::AccessibilityEvent::Activate => {
                    input.blur_input();
                    self.input.accessibility_focused_control_id = Some(target.node_key.clone());
                    if self.dock.dock.activate_window(&window_id) {
                        self.windows.active_window_id = Some(window_id);
                    }
                }
                ui_render::AccessibilityEvent::Value(_) => return Ok(false),
            }
            return Ok(true);
        }
        let Some(hit) = input.hits().iter().find(|hit| hit.control_id.as_deref() == Some(target.node_key.as_str())).cloned() else { return Ok(false) };
        if input.focused_id.as_deref().is_some_and(|id| id != target.node_key) {
            self.commit_focused_input(input).await?;
        }
        if hit.kind != HitKind::Input {
            input.blur_input();
        }
        self.input.accessibility_focused_control_id = Some(target.node_key.clone());
        match event {
            ui_render::AccessibilityEvent::Focus => {
                if hit.kind == HitKind::Input {
                    let seed = ShellPaletteKind::from_input_id(&target.node_key).map(|kind| self.commands.palette_query(kind).to_string()).or_else(|| self.input.widget_maps.input_metas.get(&target.node_key).map(|meta| meta.value.clone())).unwrap_or_default();
                    input.focus_input_owned(target.node_key.clone(), seed);
                }
            }
            ui_render::AccessibilityEvent::Blur => {
                if input.focused_id.as_deref() == Some(target.node_key.as_str()) {
                    self.commit_focused_input(input).await?;
                }
                if self.input.accessibility_focused_control_id.as_deref() == Some(target.node_key.as_str()) {
                    self.input.accessibility_focused_control_id = None;
                }
            }
            ui_render::AccessibilityEvent::Activate => {
                if self.handle_shell_hit(&hit, input).await? {
                    if matches!(target.node_key.as_str(), "ui.search.toggle" | "ui.find.toggle") {
                        if let Some(kind) = match self.input.overlay_state {
                            OverlayState::Search => Some(ShellPaletteKind::Search),
                            OverlayState::Find => Some(ShellPaletteKind::Find),
                            _ => None,
                        } {
                            self.commands.set_palette_query(kind, self.commands.palette_query(kind).to_string(), input, &mut self.input);
                        }
                    } else if ShellPaletteKind::row_index(&target.node_key).is_some() {
                        input.blur_input();
                        self.input.accessibility_focused_control_id = None;
                    }
                } else {
                    if let Some(action) = hit.event {
                        self.as_actions().dispatch_action(action).await?;
                    }
                }
            }
            ui_render::AccessibilityEvent::Value(value) => {
                if let Some(kind) = ShellPaletteKind::from_input_id(&target.node_key) {
                    self.commands.set_palette_query(kind, value.clone(), input, &mut self.input);
                    return Ok(true);
                }
                if target.node_key.ends_with(".input") {
                    let base = target.node_key.trim_end_matches(".input");
                    if let Some(meta) = self.input.widget_maps.stepper_metas.get(base).cloned() {
                        if let Ok(value) = value.parse::<f64>() {
                            self.as_actions().dispatch_action(ActionDescriptor { controller_id: meta.on_absolute.controller_id, action: meta.on_absolute.action, args: semio_renderer_wgpu_host_base::action_args_json!({ "value": value }) }).await?;
                        }
                        return Ok(true);
                    }
                }
                if let Some(meta) = self.input.widget_maps.input_metas.get(&target.node_key).cloned() {
                    if let Some(value) = meta.commit_value(value) {
                        let args = merge_committed_args(meta.on_change.args.as_ref(), value);
                        self.as_actions().dispatch_action(ActionDescriptor { controller_id: meta.on_change.controller_id, action: meta.on_change.action, args }).await?;
                    }
                }
            }
        }
        Ok(true)
    }

}

/// 🛑️🖱️ Whether a PRESS at this hit belongs to the shell's own chrome rather than to the engine
/// surface underneath it.
///
/// 🩸️ The World3d overlay row — the compute-status pill and the cancel control
/// ([`surface_overlay_controls_for`]) — is painted INSIDE the surface's own rect, and the
/// renderer's press path claimed a point for a World3d surface on `bounds.contains` alone and
/// returned before the shell ever saw it (`🧊️renderer/🦀️.rs`, the `world_consumed` guard). The
/// RELEASE path calls the shell first, but `handle_shell_hit` deliberately fires on the press —
/// so the only pointer phase that reached the shell over a World3d surface was the one it
/// ignores. Measured on 6118: the cancel control paints, hit-tests as
/// `NavbarItem("shell.world3d.cancel::procedural-preview")`, and a click on it dispatched
/// NOTHING, every time (ticket 26/09/09/PROCEDURAL-3D-END-TO-END,
/// `📓️wgpu-progress-visibility-2026-09-14.md`). A cancel that cannot be pressed is not a cancel.
///
/// ⚖️ Chrome kinds, plus the two NAMESPACES the shell alone mints. It is still never a list of
/// control ids — `shell.` and `ui.introduction.` are prefixes no engine surface can produce,
/// because every surface-minted target is keyed by its own `surface_id`
/// (`🎞️Scenes/🎯️targets/🧊️wgpu/🦀️.rs`'s `scroll_key(&scene.surface_id, …)` and siblings).
///
/// 🩸️ Kinds ALONE were not enough, and the gap swallowed a whole control family. A pane's
/// overlay chips — `Actions`, `Search`, `Window Options`, `Utilities` and `Projection` — are
/// `HitKind::Toggle` painted at React's `Pane` anchors INSIDE a world pane's rect
/// ([`Self::window_pane_chips`]), so a press on any of them resolved to a chrome target, failed
/// this predicate, and was handed to `enqueue_world3d_event` instead: `handle_shell_hit` never
/// ran, the fold never flipped, and the unfolded body therefore never painted. Measured live at
/// 1440×900 (`🗑️generated/w9b-projection-live/console.txt`): the press on
/// `shell.projection.fold.puzzle3d-main-perspective` produced exactly ONE
/// `wgpu-shell pointer button` line, `down=false` — the release the shell ignores — and the hit
/// ledger stayed at 43 rows through ten 1.5 s retries.
///
/// 🧯️ React has no such gap to close: a `Pane` chip is a DOM button in a layer ABOVE the
/// `<canvas>` (`🖱️ui/🎯️targets/⚛️react/🟦️.tsx`'s `Pane`), so the canvas never sees the press at
/// all. The `ui.introduction.` namespace is that same rule for the tour's veil and its three
/// card controls, which own EVERY pointer in the app while they block
/// (`📓️w5b-interaction-parity-probe.md` §4.3).
/// 🩸️ The dock's own STRUCTURE was the second family the kind list missed. A split gutter is
/// registered at the seam between two panes, and a pane's rect starts ON that seam
/// (`puzzle3d-main-perspective@1063x914+534,54` against `dock.split..0@20x936+524,32`), so the
/// press on the gutter resolved to `HitKind::DockSplit`, failed this predicate, and was enqueued
/// into the world surface instead — `begin_drag` never ran, the split never moved and the
/// release journalled no `shell.windowResize` where React journals one
/// (ticket 26/09/17/WGPU-RENDERER-REACT-PARITY, `📓️w9c-behaviour-parity-run-2.md` step 15).
/// `PanelResize`, `PanelTab` and the join corner share the geometry and therefore the rule; the
/// `dock.` namespace is the dock's twin of `shell.`, minted by [`crate::dock`] alone.
pub fn pointer_press_belongs_to_shell_chrome(hit: Option<&HitTarget<ActionDescriptor>>) -> bool {
    pointer_hit_owner(hit) == PointerHitOwner::Chrome
}

/// 🎯️ WHO owns a pointer at this hit — the whole DOM stacking rule in one answer, and the single
/// routing predicate the renderer's press, move, release and wheel ingress all ask.
///
/// ⚖️ The topmost hit is the owner: chrome painted over an engine surface takes the pointer from
/// it, exactly as a DOM element above the `<canvas>` does, and a point that hits nothing is the
/// surface's. [`Self::pointer_press_belongs_to_shell_chrome`] is this answer read as a bool. A retained pane body's rows are
/// keyed `<surface>/<id>` (`PanelProjection::key`), so it is their surface-local id that names them chrome.
pub fn pointer_hit_owner(hit: Option<&HitTarget<ActionDescriptor>>) -> PointerHitOwner {
    let chrome = hit.is_some_and(|hit| {
        matches!(hit.kind, HitKind::NavbarItem | HitKind::DropdownItem | HitKind::ContextMenu | HitKind::Select | HitKind::DockSplit | HitKind::DockJoinCorner | HitKind::PanelResize | HitKind::PanelTab | HitKind::ScrollThumb)
            || hit.control_id.as_deref().is_some_and(|id| {
                id.starts_with("shell.")
                    || id.starts_with("ui.introduction.")
                    || id.starts_with("dock.")
                    || id.starts_with("panel.resize.")
                    || id.starts_with(WINDOW_PANE_CHIP_PARENT)
                    || id.starts_with(WORLD_PROJECTION_PANE_PARENT)
                    || id.split_once('/').is_some_and(|(_, local)| local.starts_with(WORLD_PROJECTION_PANE_PARENT))
                    || id.starts_with(WINDOW_UTILITY_RAIL_PARENT)
            })
    });
    if chrome {
        PointerHitOwner::Chrome
    } else {
        PointerHitOwner::Surface
    }
}

/// 🖱️ Whether a LIVE drag has captured the pointer for the shell's own chrome — the MOVE twin of
/// [`Self::pointer_press_belongs_to_shell_chrome`], and React's `setPointerCapture` on a resize
/// handle. The dock's structural drags travel across whatever the pointer sweeps over, so the
/// engine surfaces under it must not also receive those moves.
pub fn drag_captures_pointer(drag: &semio_ui_wgpu_input::DragState) -> bool {
    drag.active && matches!(drag.kind, Some(HitKind::DockSplit | HitKind::DockJoinCorner | HitKind::PanelResize | HitKind::PanelTab | HitKind::ScrollThumb))
}
//#endregion ShellInput

//#region ShellInput
//#region 🎯️RetainedPointerRouting
impl<'ctx> PointerCtx<'ctx> {
    /// 👆️ A press on a retained body target. A control the retained router itself owns (a text
    /// `Input`'s focus, a `Select`'s popup and options, a tree row's selection or drag handle) is routed there;
    /// everything else dispatches the action the node's own spec declared through the
    /// same `dispatch_action` funnel every chrome hit uses, so a document row and a chrome row are
    /// one dispatch path.
    ///
    /// 🎛️ EVERY retained interactive control routes into the retained router, which is the ONE
    /// authority that turns a press on one into its own guest action (`events`' 🔖️Commit region)
    /// and retires any overlay the gesture owned. Select options are synthesized retained Stacks
    /// published as `HitKind::Button`; dispatching that hit directly fired `setAppearance` while
    /// bypassing `OverlayClosed`, leaving the listbox painted over the updated Settings panel.
    /// Restricting this to `Input`/`Select` left a `Toggle`/`Slider`/`NumberStepper`/`Ring`/
    /// `IconSelect` press falling into the `action`-dispatch branch below with `action: None` —
    /// i.e. dispatching nothing at all (ticket 26/09/09/PROCEDURAL-3D-END-TO-END,
    /// `📓️audit-wgpu-parity-2026-09-13.md` gaps #1/#6).
    ///
    /// 🪟️ Pressing a window's BODY activates that window, on the press, exactly as pressing its
    /// chrome does. The keyboard follows `active_window_id`
    /// (`handle_keyboard_async`'s content-focus routing reads `content_has_focus(active)`), and a
    /// retained body press was the one way into a window that never set it: focus landed on the
    /// pressed `Input` — `content focus window=generation3d-generations node=Some(..)` — while
    /// every keystroke was still routed at `procedural-main`, the app's first window kind, whose
    /// content had no focus. So an inline rename editor could be opened and never typed into, on
    /// any window but the first (ticket 26/09/09/PROCEDURAL-3D-END-TO-END,
    /// `📓️wgpu-generation-publication-2026-09-13.md`).
    ///
    /// 🪟️ React's `activateWindow` is `setActiveWindowInLayout(prev, windowId)` plus
    /// `onActiveWindowChange` (`🧱️elements/🎨️Canvas/🟦️.tsx:1446-1452`) — the DOCK's notion of the
    /// active stack moves with the shell's active window, which is what paints the stack accent.
    /// Setting `active_window_id` alone left `dock.active_stack` on the previously focused
    /// stack, so a body press focused a window whose stack never lit up.
    ///
    /// 👆️ A click is press AND release, and the action fires on the RELEASE — the same rule
    /// `events::EventRouter` already applies to a `Button` (`PointerUp` inside the pressed
    /// node), and the same rule a browser applies.
    ///
    /// 🩸️ This used to fire on the press instead, and on 6118 that meant it never fired at
    /// all: `InputState`'s pointer registry is drained one entry per frame-build boundary
    /// step (`FrameBuildPhase::InputFrame`), so a `PointerDown` arriving inside that window
    /// resolves an EMPTY registry. Browser-measured, 2026-09-13: every `PointerDown` reported
    /// `targets=0 hit=None` while the matching `PointerUp` reported `targets=36` and the
    /// correct row — so `Add Generation` resolved perfectly and dispatched nothing
    /// (ticket 26/09/09/PROCEDURAL-3D-END-TO-END, `📓️wgpu-retained-controls-wires-2026-09-13.md` §7).
    ///
    /// 🪟️ The row belongs to THIS window instance, so its dispatch must be addressed to it
    /// rather than to whatever window happens to be focused.
    pub async fn route_retained_pointer_press(
        &mut self,
        window_id: &str,
        body: Rect,
        x: f32,
        y: f32,
        down: bool,
        button: i16,
        kind: HitKind,
        action: Option<ActionDescriptor>,
        pointer_id: ui_render::PointerId,
        input: &mut InputState<ActionDescriptor>,
    ) -> Result<(), String> {
        let denied_canvas_edit = down && input.hit_at(x, y).is_some_and(|hit| self.input.retained_canvas2d_hit_window(hit, x, y).is_some_and(|(owner, _)| owner == window_id))
            && !self.canvas_edit_allowed(window_id)
            && button != 1
            && !(button == 0 && semio_renderer_wgpu_ui_engine::retained_ui_engine::retained_canvas_pan_utility_at(window_id, x - body.x, y - body.y));
        debug_log(&format!("[TRACE] wgpu-shell retained press window={window_id} kind={kind:?} down={down} action={:?}", action.as_ref().map(|descriptor| descriptor.action.clone())));
        if let Some((local_x, local_y)) = self.input.pending_row_menu.take() {
            self.open_context_menu(body.x + local_x, body.y + local_y, None).await;
        }
        if down && !self.as_session().retained_surface_is_panel(window_id) {
            let owner = window_pane_owner(window_id).unwrap_or(window_id).to_string();
            self.chrome.chrome_build.clear_sibling_pane_focus(window_id);
            self.dock.sync_window_focus(&owner);
            self.windows.active_window_id = Some(owner);
        }
        if retained_router_owns_pointer(kind) && !denied_canvas_edit {
            let event = if down {
                semio_ui_wgpu_events::UiEvent::PointerDown { x: x - body.x, y: y - body.y, button: retained_pointer_button(button), modifiers: retained_event_modifiers(input) }
            } else {
                semio_ui_wgpu_events::UiEvent::PointerUp { x: x - body.x, y: y - body.y, button: retained_pointer_button(button), modifiers: retained_event_modifiers(input) }
            };
            let commands = semio_renderer_wgpu_ui_engine::retained_ui_engine::dispatch_presented_ui_pointer_event(window_id, pointer_id, event, input);
            self.chrome.chrome_build.note_content_focus_commands(&commands);
            self.follow_engagement_commands(&commands, input).await?;
        } else if !down {
            if let Some(mut action) = action {
                scope_action_to_window(&mut action, window_id);
                self.as_actions().dispatch_action(action).await?;
            }
        }
        self.as_actions().drain_gesture_bound_work().await;
        self.settle.owe_settle();
        Ok(())
    }
}
//#endregion 🎯️RetainedPointerRouting
//#endregion ShellInput
