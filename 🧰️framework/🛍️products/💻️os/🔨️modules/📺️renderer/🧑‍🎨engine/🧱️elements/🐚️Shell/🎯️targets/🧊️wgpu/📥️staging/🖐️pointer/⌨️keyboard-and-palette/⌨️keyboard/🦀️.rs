//! ⌨️ Keyboard handling: the synchronous and asynchronous keyboard handlers and the keyboard ring advance. See [`super`].

use super::*;

fn world_cancel_gate(handle: bool, terrain: bool, stroke: bool, owed: bool, dialog: bool, focused: bool) -> bool {
    handle || terrain && stroke || !dialog && focused && owed
}

#[cfg(test)]
mod world_cancel_gate_tests {
    use super::*;
    #[test]
    fn escape_respects_armed_owners_focus_and_modal() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️cancel-gate.json")).unwrap();
        for row in fixture["cases"].as_array().unwrap() {
            let flag = |name| row[name].as_u64().unwrap() != 0;
            assert_eq!(world_cancel_gate(flag("handle"), flag("terrain"), flag("stroke"), flag("owed"), flag("dialog"), flag("focused")), flag("abort"), "{row}");
        }
    }
}

//#region ShellInput
fn cancel_canvas_capture(input: &mut InputState<ActionDescriptor>) -> bool {
    if !semio_renderer_wgpu_scene_render::cancel_canvas_interactions(input) {
        return false;
    }
    if let Some((window_id, pointer_id)) = semio_renderer_wgpu_ui_engine::retained_ui_engine::retained_any_pointer_capture() {
        semio_renderer_wgpu_ui_engine::retained_ui_engine::dispatch_ui_pointer_event(&window_id, pointer_id, semio_ui_wgpu_events::UiEvent::PointerCancel, input);
    }
    true
}

/// ⌨️ The keyboard, touch gesture and focus ring use-cases of the Shell.
#[allow(async_fn_in_trait)]
pub trait PointerKeyboard {
    /// 🪟️ Escape closes exactly the topmost overlay first — matches ui_wgpu's overlay-manager
    /// precedence (`EventRouter::close_topmost_overlay`, report-w1d-events-overlay.md: "Escape
    /// closes only the topmost") even though these ad-hoc chrome overlays predate that stack and
    /// aren't routed through it yet. A Select dropdown is the most local/transient overlay, so it
    /// wins over the context menu; neither used to close on Escape at all before this fix.
    ///
    /// 🎓️ Tour keys take precedence over every other chord below (mirrors Escape closing the topmost
    /// overlay above) and — unlike every other chord in this function — fire even while a field has
    /// focus: React binds all three with `enableOnFormTags: true` (`UIIntroduction`), because a veil
    /// that owns every pointer must always be answerable from the keyboard. The sync-attach card
    /// still outranks them, since it is the one overlay painted above the tour.
    ///
    /// ⌨️ Hardcoded shell chords never fire while a text field (or the sync-attach draft buffer)
    /// has focus — matches `os-shell.tsx`'s `isEditableEventTarget`/`useActionHotkey` (backed by
    /// react-hotkeys-hook, which by default does not fire on form tags): "hotkeys never fire while
    /// the user is typing". Previously these six chords fired unconditionally, so e.g. Ctrl+B while
    /// typing in a focused Input would silently toggle the left panel instead of inserting "b".
    ///
    /// 🛡️ Every chord is now one row of `SHELL_SHORTCUT_ROWS` (the transcription of React's
    /// `SHELL_KEYBINDINGS`) rather than an open-coded `meta && Char("b")` ladder: the palette/find
    /// toggles, the three nav verbs, all eight panel anchors and the three window verbs resolve
    /// through the same table `is_reserved_shell_chord` reserves, so a chord can no longer be
    /// reserved-but-dead (which is exactly how the six missing panel anchors and the three window
    /// verbs read before this wave).
    ///
    /// ⌨️ An ARMED Keybindings row swallows the next key event and becomes that row's override —
    /// React's `chordFromKeyboardEvent` on the capture button, ahead of every other rung so a chord
    /// being remapped never also fires its own verb.
    ///
    /// ⌨️ Tab/Shift+Tab walks the keyboard ring ([`Self::keyboard_ring`]) whenever nothing else claims
    /// focus: every focusable chrome control, then every dock window. This renderer has no DOM, so
    /// before this the chrome had no keyboard order at all and Tab only cycled windows. Content-level
    /// Tab among a window's own widgets stays the retained content's (`EventRouter`), routed above.
    ///
    /// 📌️ ticket §C5 item 3 — same shell-owned keyboard-routed draft-field idiom as
    /// `sync_card_kind` above, for the check-in message-prompt card.
    fn handle_keyboard(&mut self, action: semio_ui_wgpu_input::KeyAction, modifiers: &PointerModifiers, input: &mut InputState<ActionDescriptor>);

    /// 📋️⎋️ Dismissing the menu does NOT consume the chord. React's menu is a DOM popover: the
    /// same Escape keydown closes it AND reaches `handleAppKeydown`, so the app's own binding still
    /// fires — the reference journals `engagementAbort` for the `context-menu-dismiss` step
    /// (`🗑️generated/parity-run-2/steps.json`), where this target journalled nothing at all
    /// because `CloseMenu` returned here. `Consumed` is the menu's own navigation (arrows, Enter)
    /// and stays consumed, exactly as React's menu stops propagation for those.
    ///
    /// ⌨️ Enter/Space press the chrome control the keyboard ring focused — through the same accessibility
    /// activation a platform assistive technology and the browser mirror use, so all three press it alike.
    ///
    /// 🩸️ A CONTENT field's Enter/Escape commits it. The shell's own overlay query fields are not
    /// content: claiming Escape here swallowed the quick-search palette's own Escape arm, so the
    /// palette — already unable to close on its opening chord — had no keyboard route out at all.
    ///
    /// ⎋️ A dismissable layer closes on this very keydown and does NOT consume it — see
    /// [`Self::dismiss_dismissable_layers`]. Dismissing here, ahead of `idle`, is what lets the
    /// app's own Escape binding still fire under an open picker, as React's does.
    ///
    /// 👁️✏️🔁️ The `SHELL_SHORTCUT_ROWS` verbs that need the async funnel — the surface-role axis
    /// (`mod+alt+e`/`mod+alt+v`) and the mode-cycle axis (`mod+alt+→`/`mod+alt+←`). They are
    /// matched here, ahead of every app-declared chord, exactly as
    /// `is_reserved_shell_chord` reserves them. Every other row of the same table is a synchronous
    /// chrome-state transition answered by `handle_keyboard`'s own table dispatch below.
    ///
    /// 🎯️🕹️ Content-focus routing (w2-input-wiring): whenever the active window's retained
    /// content — not chrome — is the one holding focus, real keys belong there via
    /// `interpreter::dispatch_ui_event` (Escape/Tab/edit keys/clipboard chords/text), taking
    /// priority over the idle-Escape-deactivate-utility and app-keybinding dispatch below, both
    /// of which are chrome-level concerns. `content_has_focus` is this module's own best-effort
    /// tracker (see its doc comment for the one documented gap: pointer-click-driven focus
    /// changes, entirely inside the off-limits `interpreter` region, never reach it). `Tab`
    /// reaching `dispatch_event` here is ALSO the full Tab-traversal fix: `events::EventRouter::
    /// dispatch`'s own `KeyDown{key:"Tab"}` arm already calls `FocusState::focus_next`/
    /// `focus_prev` internally — nothing else to wire for that. When content does NOT have
    /// tracked focus, this is a no-operation and `handle_keyboard`'s keyboard ring
    /// (`advance_keyboard_ring`) takes Tab below.
    ///
    /// 🧰️🛠️ Escape deactivates the focused window's active utility (P5) — and, when no utility is
    /// active, the active MODE-LEVEL TOOL. Both rungs and their order are React's
    /// (`🏛️ShellHost/🟦️.tsx` `handleAppKeydown`: utility first, then `SET_ACTIVE_TOOL_ACTION_ID` with
    /// an empty id); the tool rung was missing here, so Escape left an armed tool armed.
    ///
    /// ⌨️ App-declared keybinding dispatch (Architecture Decision 8, P4) — NET-NEW for the wgpu
    /// shell, which previously only handled hardcoded shell chords. Reserved shell chords still
    /// win, now inside `match_app_keybinding` per CHORD exactly as React's own loop reserves them,
    /// so a binding whose second chord is the shell's still fires on its first.
    ///
    /// ⌨️ An app binding that ANSWERED ends the ladder; one whose verb no mounted window owns
    /// does NOT, because React's own keybinding loop `continue`s past an unresolved target and
    /// its `mod+z`/`mod+shift+z` tail still runs. Measured live: after the journey's
    /// `window-cap-close` steps the wgpu dock held zero windows, the app's own `undo`/`redo`/
    /// `escape` bindings all resolved, every one became the unowned-chord banner, and the
    /// framework tail below never ran — so `chord-escape`, `chord-undo` and `chord-redo`
    /// journalled NOTHING where React journals `engagementAbort`, `undo` and `redo`
    /// (ticket 26/09/17/WGPU-RENDERER-REACT-PARITY, `📓️w12c`,
    /// `🗑️generated/w12c-parity-run-17/wgpu/console.txt`'s `chord gate … docked=0`).
    ///
    /// 🖐️ A chord is a user gesture exactly as a click is: `mod+o` is the ONLY door the
    /// import picker has, and a browser grants user activation to the task that handled the
    /// key and to nothing after it (ticket 26/09/09/PROCEDURAL-3D-END-TO-END).
    ///
    /// 🗨️ An open chrome dialog owns the keyboard before every rung below: a focused chrome control, a retained
    /// content field, a shell chord or an app binding never takes a key from a modal — the finalize prompt of a
    /// history edit is operated by keyboard alone ([`Self::handle_chrome_dialog_key`]).
    ///
    /// ⏪️ Framework-universal undo/redo chords — LAST, after the app-keybinding loop, so an app that
    /// declares `mod+z` itself shadows them, exactly as React's `handleAppKeydown` orders its own
    /// `mod+z`/`mod+shift+z`/`mod+y` tail. Routed through the same `dispatch_action` funnel the
    /// History panel's Undo/Redo rows and the palette's `studio.undo`/`studio.redo` entries use, so
    /// the three doors to the verb cannot diverge. Before this wave the wgpu shell had NO undo chord
    /// at all: undo was reachable only by opening the palette and typing "undo".
    /// ⌨️ Offers one key to the active window's keyed tool: React's `routeEngagementKey`. With nothing focused
    /// the key belongs to the viewport, the emptied action line still takes keys, and a ring-focused chrome
    /// control keeps Enter and Backspace.
    async fn handle_engagement_key(&mut self, action: &semio_ui_wgpu_input::KeyAction, modifiers: &PointerModifiers, input: &mut InputState<ActionDescriptor>) -> Result<bool, String>;

    async fn handle_keyboard_async(&mut self, action: semio_ui_wgpu_input::KeyAction, modifiers: &PointerModifiers, input: &mut InputState<ActionDescriptor>) -> Result<(), String>;

    /// 🌪️ Asks for the hovered vortex marker's suggestions at `(x, y)` on a world surface, announcing the localized "no marker is focused" notice when none is — React's `openSuggestionsAt`. `false` when `(x, y)` is no world surface.
    async fn open_world3d_suggestions_at(&mut self, x: f32, y: f32) -> Result<bool, String>;

    /// 🖐️ A recognised touch gesture of a surface (a long press released in place, a double tap): offered to the plugin's touch hook and answered like a key, as an app action, an interaction selection or a framework verb.
    async fn handle_touch_gesture(&mut self, gesture: semio_framework::ShellTouchGesture, x: f32, y: f32) -> Result<(), String>;

    /// ⌨️ Moves keyboard focus one stop along the ring: onto a chrome control (the accessibility focus the
    /// platform adapter and the mirror set, painted as the focus ring) or onto a dock window (the active
    /// window, whose own content focus takes the keyboard again).
    fn advance_keyboard_ring(&mut self, forward: bool, input: &mut InputState<ActionDescriptor>);
}

impl<'ctx> PointerKeyboard for PointerCtx<'ctx> {
    /// 🪟️ Escape closes exactly the topmost overlay first — matches ui_wgpu's overlay-manager
    /// precedence (`EventRouter::close_topmost_overlay`, report-w1d-events-overlay.md: "Escape
    /// closes only the topmost") even though these ad-hoc chrome overlays predate that stack and
    /// aren't routed through it yet. A Select dropdown is the most local/transient overlay, so it
    /// wins over the context menu; neither used to close on Escape at all before this fix.
    ///
    /// 🎓️ Tour keys take precedence over every other chord below (mirrors Escape closing the topmost
    /// overlay above) and — unlike every other chord in this function — fire even while a field has
    /// focus: React binds all three with `enableOnFormTags: true` (`UIIntroduction`), because a veil
    /// that owns every pointer must always be answerable from the keyboard. The sync-attach card
    /// still outranks them, since it is the one overlay painted above the tour.
    ///
    /// ⌨️ Hardcoded shell chords never fire while a text field (or the sync-attach draft buffer)
    /// has focus — matches `os-shell.tsx`'s `isEditableEventTarget`/`useActionHotkey` (backed by
    /// react-hotkeys-hook, which by default does not fire on form tags): "hotkeys never fire while
    /// the user is typing". Previously these six chords fired unconditionally, so e.g. Ctrl+B while
    /// typing in a focused Input would silently toggle the left panel instead of inserting "b".
    ///
    /// 🛡️ Every chord is now one row of `SHELL_SHORTCUT_ROWS` (the transcription of React's
    /// `SHELL_KEYBINDINGS`) rather than an open-coded `meta && Char("b")` ladder: the palette/find
    /// toggles, the three nav verbs, all eight panel anchors and the three window verbs resolve
    /// through the same table `is_reserved_shell_chord` reserves, so a chord can no longer be
    /// reserved-but-dead (which is exactly how the six missing panel anchors and the three window
    /// verbs read before this wave).
    ///
    /// ⌨️ An ARMED Keybindings row swallows the next key event and becomes that row's override —
    /// React's `chordFromKeyboardEvent` on the capture button, ahead of every other rung so a chord
    /// being remapped never also fires its own verb.
    ///
    /// ⌨️ Tab/Shift+Tab walks the keyboard ring ([`Self::keyboard_ring`]) whenever nothing else claims
    /// focus: every focusable chrome control, then every dock window. This renderer has no DOM, so
    /// before this the chrome had no keyboard order at all and Tab only cycled windows. Content-level
    /// Tab among a window's own widgets stays the retained content's (`EventRouter`), routed above.
    ///
    /// 📌️ ticket §C5 item 3 — same shell-owned keyboard-routed draft-field idiom as
    /// `sync_card_kind` above, for the check-in message-prompt card.
    fn handle_keyboard(&mut self, action: semio_ui_wgpu_input::KeyAction, modifiers: &PointerModifiers, input: &mut InputState<ActionDescriptor>) {
        if self.chrome.chrome_build.dialog_open() && self.input.handle_chrome_dialog_key(&action, modifiers, &mut self.chrome, &mut self.settle) {
            return;
        }
        if action == semio_ui_wgpu_input::KeyAction::Escape {
            if cancel_canvas_capture(input) {
                return;
            }
            if semio_renderer_wgpu_scene_render::cancel_scene_list_transfer() {
                self.input.chrome_pointer_owner = None;
                return;
            }
            if self.dock.dock_drag.take().is_some() || self.dock.pending_dock_drag.take().is_some() {
                self.input.chrome_pointer_owner = None;
                self.input.pending_chrome_release = None;
                return;
            }
            if self.input.dismiss_dismissable_layers() {
                return;
            }
            if self.input.context_menu.is_some() {
                match self.input.context_menu_handle_key(semio_ui_wgpu_input::KeyAction::Escape) {
                    ContextMenuKeyOutcome::Activate(_) => return,
                    ContextMenuKeyOutcome::Ignored => {}
                    ContextMenuKeyOutcome::Consumed | ContextMenuKeyOutcome::CloseMenu => return,
                }
            }
        }
        if self.sync.sync_card_kind.is_none() {
            if let Some(step) = self.docs.chrome_tour_active_step(&self.chrome) {
                match action {
                    semio_ui_wgpu_input::KeyAction::Escape => {
                        if let Some(seen_key) = self.docs.chrome_tour_seen_key(&self.chrome) {
                            self.chrome.chrome_build.dismiss_introduction(&seen_key);
                        } else {
                            self.chrome.chrome_build.skip_introduction();
                        }
                        return;
                    }
                    semio_ui_wgpu_input::KeyAction::Enter | semio_ui_wgpu_input::KeyAction::ArrowRight => {
                        if step.interactions.is_empty() {
                            self.docs.chrome_tour_advance_current_step(&step, &mut self.chrome);
                            return;
                        }
                    }
                    semio_ui_wgpu_input::KeyAction::ArrowLeft => {
                        self.chrome.chrome_build.back_introduction();
                        return;
                    }
                    _ => {}
                }
            }
        }
        let editing = content_is_editing(input.focused_id.as_deref(), self.sync.sync_card_kind.is_some());
        let palette_open = matches!(self.input.overlay_state, OverlayState::Search | OverlayState::Find);
        if self.input.keybinding_capture_control_id.is_some() {
            if self.input.capture_keybinding_chord(&action, modifiers, &mut self.chrome) {
                return;
            }
        }
        if !editing {
            if let Some(shortcut) = shell_shortcut_for_in(&self.chrome.shortcut_table_for(self.docs.session.as_ref().map_or(&[][..], |session| session.app.keybindings.as_slice())), &action, modifiers) {
                if self.as_session().apply_sync_shell_shortcut(shortcut, palette_open, input) {
                    return;
                }
            }
        }
        if !editing && !palette_open && self.dock.dock_drag.is_none() && input.focused_id.is_none() && action == semio_ui_wgpu_input::KeyAction::Tab {
            if let Some((surface, node)) = self.as_session().retained_keyboard_focus() {
                if let Some(target) = semio_renderer_wgpu_ui_engine::retained_ui_engine::retained_scene_target(&surface, node) {
                    let locale = if format!("{:?}", self.prefs.active_locale()).eq_ignore_ascii_case("de") { "de" } else { "en" };
                    let pixel_key = semio_renderer_wgpu_engine_board::paint2d::PixelKeyInput { key: "Tab", space: false, shift: modifiers.shift, alt: modifiers.alt, ctrl: modifiers.ctrl, meta: modifiers.meta, repeat: modifiers.repeat };
                    if matches!(semio_renderer_wgpu_ui_engine::retained_ui_engine::retained_paint2d_key(&target, pixel_key, locale, input), Ok(true)) {
                        self.settle.owe_settle();
                        return;
                    }
                }
            }
        }
        if !editing && !palette_open && self.dock.dock_drag.is_none() && action == semio_ui_wgpu_input::KeyAction::Tab {
            self.advance_keyboard_ring(!modifiers.shift, input);
            return;
        }
        if self.sync.sync_card_kind.is_some() {
            match action {
                semio_ui_wgpu_input::KeyAction::Escape => {
                    self.sync.sync_card_kind = None;
                    return;
                }
                semio_ui_wgpu_input::KeyAction::Enter => {
                    self.settle.deferred_actions.push(ActionDescriptor {
                        controller_id: "framework.sync".into(),
                        action: "attach".into(),
                        args: semio_renderer_wgpu_host_base::action_args_json!({
                            "path": self.sync.sync_card_draft,
                            "kind": self.sync.sync_card_kind,
                        }),
                    });
                    return;
                }
                semio_ui_wgpu_input::KeyAction::Char(key) => {
                    self.sync.sync_card_draft.push_str(&key);
                    return;
                }
                semio_ui_wgpu_input::KeyAction::Backspace => {
                    self.sync.sync_card_draft.pop();
                    return;
                }
                _ => {}
            }
        }
        #[cfg(not(target_arch = "wasm32"))]
        if self.sync.checkin_dialog_draft.is_some() {
            match action {
                semio_ui_wgpu_input::KeyAction::Escape => {
                    self.sync.checkin_dialog_draft = None;
                    return;
                }
                semio_ui_wgpu_input::KeyAction::Enter => {
                    let message = self.sync.checkin_dialog_draft.clone().unwrap_or_default();
                    self.sync.checkin_dialog_draft = None;
                    self.settle.deferred_actions.push(ActionDescriptor { controller_id: "framework.checkin".into(), action: "submit".into(), args: semio_renderer_wgpu_host_base::action_args_json!({ "message": message }) });
                    return;
                }
                semio_ui_wgpu_input::KeyAction::Char(key) => {
                    if let Some(draft) = self.sync.checkin_dialog_draft.as_mut() {
                        draft.push_str(&key);
                    }
                    return;
                }
                semio_ui_wgpu_input::KeyAction::Backspace => {
                    if let Some(draft) = self.sync.checkin_dialog_draft.as_mut() {
                        draft.pop();
                    }
                    return;
                }
                _ => {}
            }
        }
        if palette_open {
            match action {
                semio_ui_wgpu_input::KeyAction::Escape => {
                    self.commands.close_command_palette(input, &mut self.input);
                }
                semio_ui_wgpu_input::KeyAction::ArrowDown => {
                    if self.input.overlay_state == OverlayState::Search {
                        let len = self.as_session().filtered_search_items().len();
                        if len > 0 {
                            self.commands.search_selected = (self.commands.search_selected + 1).min(len - 1);
                        }
                    } else {
                        let len = self.commands.filtered_find_items().len();
                        if len > 0 {
                            self.commands.find_selected = (self.commands.find_selected + 1).min(len - 1);
                        }
                    }
                }
                semio_ui_wgpu_input::KeyAction::ArrowUp => {
                    if self.input.overlay_state == OverlayState::Search {
                        self.commands.search_selected = self.commands.search_selected.saturating_sub(1);
                    } else {
                        self.commands.find_selected = self.commands.find_selected.saturating_sub(1);
                    }
                }
                semio_ui_wgpu_input::KeyAction::Enter => {
                    let runtime = ();
                    let _ = runtime;
                }
                semio_ui_wgpu_input::KeyAction::Char(key) => {
                    let kind = if self.input.overlay_state == OverlayState::Search { ShellPaletteKind::Search } else { ShellPaletteKind::Find };
                    let mut query = self.commands.palette_query(kind).to_string();
                    query.push_str(&key);
                    self.commands.set_palette_query(kind, query, input, &mut self.input);
                }
                semio_ui_wgpu_input::KeyAction::Backspace => {
                    let kind = if self.input.overlay_state == OverlayState::Search { ShellPaletteKind::Search } else { ShellPaletteKind::Find };
                    let mut query = self.commands.palette_query(kind).to_string();
                    query.pop();
                    self.commands.set_palette_query(kind, query, input, &mut self.input);
                }
                _ => {}
            }
            return;
        }
        if input.focused_id.is_some() {
            match action {
                semio_ui_wgpu_input::KeyAction::Char(key) => {
                    if let Some(ch) = key.chars().next() {
                        input.insert_char(ch);
                    }
                }
                semio_ui_wgpu_input::KeyAction::Backspace => input.backspace(),
                semio_ui_wgpu_input::KeyAction::Delete => input.delete_forward(),
                _ => {}
            }
        }
    }

    /// 📋️⎋️ Dismissing the menu does NOT consume the chord. React's menu is a DOM popover: the
    /// same Escape keydown closes it AND reaches `handleAppKeydown`, so the app's own binding still
    /// fires — the reference journals `engagementAbort` for the `context-menu-dismiss` step
    /// (`🗑️generated/parity-run-2/steps.json`), where this target journalled nothing at all
    /// because `CloseMenu` returned here. `Consumed` is the menu's own navigation (arrows, Enter)
    /// and stays consumed, exactly as React's menu stops propagation for those.
    ///
    /// ⌨️ Enter/Space press the chrome control the keyboard ring focused — through the same accessibility
    /// activation a platform assistive technology and the browser mirror use, so all three press it alike.
    ///
    /// 🩸️ A CONTENT field's Enter/Escape commits it. The shell's own overlay query fields are not
    /// content: claiming Escape here swallowed the quick-search palette's own Escape arm, so the
    /// palette — already unable to close on its opening chord — had no keyboard route out at all.
    ///
    /// ⎋️ A dismissable layer closes on this very keydown and does NOT consume it — see
    /// [`Self::dismiss_dismissable_layers`]. Dismissing here, ahead of `idle`, is what lets the
    /// app's own Escape binding still fire under an open picker, as React's does.
    ///
    /// 👁️✏️🔁️ The `SHELL_SHORTCUT_ROWS` verbs that need the async funnel — the surface-role axis
    /// (`mod+alt+e`/`mod+alt+v`) and the mode-cycle axis (`mod+alt+→`/`mod+alt+←`). They are
    /// matched here, ahead of every app-declared chord, exactly as
    /// `is_reserved_shell_chord` reserves them. Every other row of the same table is a synchronous
    /// chrome-state transition answered by `handle_keyboard`'s own table dispatch below.
    ///
    /// 🎯️🕹️ Content-focus routing (w2-input-wiring): whenever the active window's retained
    /// content — not chrome — is the one holding focus, real keys belong there via
    /// `interpreter::dispatch_ui_event` (Escape/Tab/edit keys/clipboard chords/text), taking
    /// priority over the idle-Escape-deactivate-utility and app-keybinding dispatch below, both
    /// of which are chrome-level concerns. `content_has_focus` is this module's own best-effort
    /// tracker (see its doc comment for the one documented gap: pointer-click-driven focus
    /// changes, entirely inside the off-limits `interpreter` region, never reach it). `Tab`
    /// reaching `dispatch_event` here is ALSO the full Tab-traversal fix: `events::EventRouter::
    /// dispatch`'s own `KeyDown{key:"Tab"}` arm already calls `FocusState::focus_next`/
    /// `focus_prev` internally — nothing else to wire for that. When content does NOT have
    /// tracked focus, this is a no-operation and `handle_keyboard`'s keyboard ring
    /// (`advance_keyboard_ring`) takes Tab below.
    ///
    /// 🧰️🛠️ Escape deactivates the focused window's active utility (P5) — and, when no utility is
    /// active, the active MODE-LEVEL TOOL. Both rungs and their order are React's
    /// (`🏛️ShellHost/🟦️.tsx` `handleAppKeydown`: utility first, then `SET_ACTIVE_TOOL_ACTION_ID` with
    /// an empty id); the tool rung was missing here, so Escape left an armed tool armed.
    ///
    /// ⌨️ App-declared keybinding dispatch (Architecture Decision 8, P4) — NET-NEW for the wgpu
    /// shell, which previously only handled hardcoded shell chords. Reserved shell chords still
    /// win, now inside `match_app_keybinding` per CHORD exactly as React's own loop reserves them,
    /// so a binding whose second chord is the shell's still fires on its first.
    ///
    /// ⌨️ An app binding that ANSWERED ends the ladder; one whose verb no mounted window owns
    /// does NOT, because React's own keybinding loop `continue`s past an unresolved target and
    /// its `mod+z`/`mod+shift+z` tail still runs. Measured live: after the journey's
    /// `window-cap-close` steps the wgpu dock held zero windows, the app's own `undo`/`redo`/
    /// `escape` bindings all resolved, every one became the unowned-chord banner, and the
    /// framework tail below never ran — so `chord-escape`, `chord-undo` and `chord-redo`
    /// journalled NOTHING where React journals `engagementAbort`, `undo` and `redo`
    /// (ticket 26/09/17/WGPU-RENDERER-REACT-PARITY, `📓️w12c`,
    /// `🗑️generated/w12c-parity-run-17/wgpu/console.txt`'s `chord gate … docked=0`).
    ///
    /// 🖐️ A chord is a user gesture exactly as a click is: `mod+o` is the ONLY door the
    /// import picker has, and a browser grants user activation to the task that handled the
    /// key and to nothing after it (ticket 26/09/09/PROCEDURAL-3D-END-TO-END).
    ///
    /// 🗨️ An open chrome dialog owns the keyboard before every rung below: a focused chrome control, a retained
    /// content field, a shell chord or an app binding never takes a key from a modal — the finalize prompt of a
    /// history edit is operated by keyboard alone ([`Self::handle_chrome_dialog_key`]).
    ///
    /// ⏪️ Framework-universal undo/redo chords — LAST, after the app-keybinding loop, so an app that
    /// declares `mod+z` itself shadows them, exactly as React's `handleAppKeydown` orders its own
    /// `mod+z`/`mod+shift+z`/`mod+y` tail. Routed through the same `dispatch_action` funnel the
    /// History panel's Undo/Redo rows and the palette's `studio.undo`/`studio.redo` entries use, so
    /// the three doors to the verb cannot diverge. Before this wave the wgpu shell had NO undo chord
    /// at all: undo was reachable only by opening the palette and typing "undo".
    /// ⌨️ Offers one key to the active window's keyed tool: React's `routeEngagementKey`. With nothing focused
    /// the key belongs to the viewport, the emptied action line still takes keys, and a ring-focused chrome
    /// control keeps Enter and Backspace.
    async fn handle_engagement_key(&mut self, action: &semio_ui_wgpu_input::KeyAction, modifiers: &PointerModifiers, input: &mut InputState<ActionDescriptor>) -> Result<bool, String> {
        use semio_ui_declaration::layout::engagement_keys::{engagement_key_command, engagement_number, EngagementKeyCommand, EngagementKeyEvent, EngagementKeySurface};
        use semio_ui_wgpu_input::KeyAction;
        if self.input.overlay_state != OverlayState::None || self.sync.sync_card_kind.is_some() || self.dock.dock_drag.is_some() || self.input.context_menu.is_some() {
            return Ok(false);
        }
        let key = match action {
            KeyAction::Char(text) => text.as_str(),
            KeyAction::Space(_) => " ",
            KeyAction::Enter => "Enter",
            KeyAction::Backspace => "Backspace",
            KeyAction::Escape => "Escape",
            KeyAction::Tab => "Tab",
            KeyAction::ArrowUp => "ArrowUp",
            KeyAction::ArrowDown => "ArrowDown",
            _ => return Ok(false),
        };
        let chrome_focused = self.input.keyboard_focused_chrome_target(input, &self.chrome).is_some();
        let retained = self.as_session().retained_keyboard_focus().map(|(surface, _)| surface).filter(|_| !chrome_focused && input.focused_id.is_none());
        let Some(window_id) = self.windows.active_window_id.clone() else {
            return Ok(false);
        };
        let search_surface = window_search_surface_id(&window_id);
        let field = self.action_line(&window_id).filter(|line| line.focused && retained.as_deref() == Some(search_surface.as_str()));
        let option_focused = retained.as_deref() == Some(window_actions_surface_id(&window_id).as_str());
        let Some(engagement) = self.windows.window_engagements.get(&window_id) else {
            return Ok(false);
        };
        let Some(line) = engagement.input.as_ref().filter(|line| !line.disabled.unwrap_or(false)) else {
            return Ok(false);
        };
        let draft = field.as_ref().map(|field| field.text.clone()).or_else(|| self.windows.engagement_inputs.get(&window_id).cloned()).or_else(|| line.value.clone()).unwrap_or_default();
        let line_focused = field.is_some() || input.focused_id.as_deref().is_some_and(|focused| line.id.as_deref() == Some(focused));
        let surface = match input.focused_id {
            _ if line_focused && (draft.is_empty() || (key.starts_with("Arrow") && engagement_number(&draft).is_some())) => EngagementKeySurface::Window,
            _ if line_focused => EngagementKeySurface::Typing,
            Some(_) => EngagementKeySurface::Typing,
            None if chrome_focused || option_focused => EngagementKeySurface::Control,
            None => EngagementKeySurface::Viewport,
        };
        let options = engagement.possible_engagements.as_deref().unwrap_or(&[]);
        let event = EngagementKeyEvent { key, ctrl: modifiers.ctrl, meta: modifiers.meta, alt: modifiers.alt, shift: modifiers.shift };
        let command = engagement_key_command(engagement.session_active.unwrap_or(false), &draft, options, surface, &self.chrome.chrome_build.preferences.keybinding_overrides, event);
        if let Some(field) = field.filter(|_| !(modifiers.ctrl || modifiers.meta || modifiers.alt)) {
            if key == "Escape" || matches!(command, None | Some(EngagementKeyCommand::Draft(_))) {
                return self.handle_action_line_key(&window_id, &field, &draft, action, modifiers, input).await;
            }
        }
        let Some(command) = command else {
            return Ok(false);
        };
        let submits = matches!(command, EngagementKeyCommand::Submit(_));
        let descriptor = match command {
            EngagementKeyCommand::Ignore => None,
            EngagementKeyCommand::Select(id) => options.iter().find(|option| option.id == id).and_then(|option| option.action.clone()),
            EngagementKeyCommand::Draft(text) => line.on_change.clone().map(|descriptor| with_line_value(descriptor, text)),
            EngagementKeyCommand::Submit(text) => line.on_submit.clone().map(|descriptor| with_line_value(descriptor, text.trim().to_string())),
        };
        if let Some(descriptor) = descriptor {
            self.as_actions().dispatch_action(descriptor).await?;
        }
        if submits {
            self.release_engagement_draft(&window_id, input)?;
        }
        self.settle.owe_settle();
        Ok(true)
    }

    async fn handle_keyboard_async(&mut self, action: semio_ui_wgpu_input::KeyAction, modifiers: &PointerModifiers, input: &mut InputState<ActionDescriptor>) -> Result<(), String> {
        let focused_window = self.windows.active_window_id.clone();
        let dialog_open = self.chrome.chrome_build.dialog_open();
        let can_abort_world_gesture = |state: &infinite_world::world::World3dState| {
            world_cancel_gate(
                state.authority.handle_drag_armed(),
                state.terrain.terrain_pointer_utility_active(),
                state.authority.terrain_stroke_armed(),
                infinite_world::world::world3d_cancel_owed(&state.selection, &state.authority),
                dialog_open,
                focused_window.is_some() && state.session.window_instance_id.as_deref() == focused_window.as_deref(),
            )
        };
        let drag_key = match &action {
            semio_ui_wgpu_input::KeyAction::Char(text) => Some(text.as_str()),
            semio_ui_wgpu_input::KeyAction::Backspace => Some("Backspace"),
            semio_ui_wgpu_input::KeyAction::Enter => Some("Enter"),
            semio_ui_wgpu_input::KeyAction::Escape => Some("Escape"),
            _ => None,
        };
        if let Some(key) = drag_key.filter(|_| !dialog_open && !modifiers.ctrl && !modifiers.meta && !modifiers.alt) {
            if self.surfaces.world3d_states.values_mut().filter(|state| focused_window.is_some() && state.session.window_instance_id.as_deref() == focused_window.as_deref()).any(|state| infinite_world::world::world3d_gumball_key(&mut state.authority, key, modifiers.shift)) {
                self.settle.owe_settle();
                return Ok(());
            }
        }
        if action == semio_ui_wgpu_input::KeyAction::Escape && self.surfaces.world3d_states.values().any(can_abort_world_gesture) {
            for state in self.surfaces.world3d_states.values_mut().filter(|state| can_abort_world_gesture(state)) {
                if infinite_world::world::enqueue_world3d_events(&mut state.authority, [infinite_world::world::WorldInteractionIntent::cancel(infinite_world::world::WorldCancelReason::Blur)]).is_err() {
                    return Err("world3d gesture cancel refused: the intent queue is full".into());
                }
            }
            return Ok(());
        }
        if action == semio_ui_wgpu_input::KeyAction::Escape && !dialog_open && input.focused_id.is_none() {
            let escaped = self.surfaces.world3d_states.values().find(|state| {
                focused_window.is_some() && state.session.window_instance_id.as_deref() == focused_window.as_deref() && infinite_world::world::world3d_escape_cancels_gesture(&state.session, &state.selection)
            });
            if let Some(state) = escaped {
                self.settle.deferred_actions.push(ActionDescriptor { controller_id: state.session.controller_id.clone(), action: infinite_world::world::CANVAS_ESCAPE_ACTION_ID.into(), args: None });
                self.settle.owe_settle();
                return Ok(());
            }
        }
        if self.chrome.chrome_build.dialog_open() {
            self.handle_keyboard(action, modifiers, input);
            self.settle.owe_settle();
            return Ok(());
        }
        if let Some((surface, node)) = self.as_session().retained_keyboard_focus() {
            if semio_renderer_wgpu_ui_engine::retained_ui_engine::retained_node_is_renaming(&surface, node) {
                if let Some(event) = rename_field_event(&action, modifiers) {
                    let commands = semio_renderer_wgpu_ui_engine::retained_ui_engine::dispatch_ui_event(&surface, event, input);
                    self.chrome.chrome_build.note_content_focus_commands(&commands);
                    self.settle.owe_settle();
                }
                return Ok(());
            }
        }
        if action == semio_ui_wgpu_input::KeyAction::Escape && cancel_canvas_capture(input) {
            self.as_actions().drain_gesture_bound_work().await;
            self.settle.owe_settle();
            return Ok(());
        }
        if self.menu_bar_key(&action, modifiers, input).await {
            return Ok(());
        }
        if self.input.context_menu.is_some() {
            match self.input.context_menu_handle_key(action.clone()) {
                ContextMenuKeyOutcome::Ignored | ContextMenuKeyOutcome::CloseMenu => {}
                ContextMenuKeyOutcome::Consumed => return Ok(()),
                ContextMenuKeyOutcome::Activate(descriptor) => {
                    if !self.input.claim_text_selection_action(&descriptor) && !self.input.claim_canvas_view_action(&descriptor) {
                        if descriptor.controller_id == SHELL_MENU_CONTROLLER_ID {
                            self.activate_palette_action(&descriptor.action).await?;
                        } else {
                            self.as_actions().dispatch_action(descriptor).await?;
                        }
                    }
                    return Ok(());
                }
            }
        }
        if matches!(action, semio_ui_wgpu_input::KeyAction::Enter | semio_ui_wgpu_input::KeyAction::Space(true)) {
            if let Some(target) = self.input.keyboard_focused_chrome_target(input, &self.chrome) {
                self.handle_accessibility_event(&target, &ui_render::AccessibilityEvent::Activate, input).await?;
                return Ok(());
            }
        }
        if matches!(self.input.overlay_state, OverlayState::Search) && action == semio_ui_wgpu_input::KeyAction::Enter {
            self.activate_search_item(self.commands.search_selected).await?;
            input.blur_input();
            self.input.accessibility_focused_control_id = None;
            return Ok(());
        }
        if matches!(self.input.overlay_state, OverlayState::Find) && action == semio_ui_wgpu_input::KeyAction::Enter {
            self.activate_find_item(self.commands.find_selected).await?;
            input.blur_input();
            self.input.accessibility_focused_control_id = None;
            return Ok(());
        }
        if self.handle_engagement_key(&action, modifiers, input).await? {
            return Ok(());
        }
        if content_is_editing(input.focused_id.as_deref(), false) {
            match action {
                semio_ui_wgpu_input::KeyAction::Enter | semio_ui_wgpu_input::KeyAction::Escape => {
                    self.commit_focused_input(input).await?;
                    return Ok(());
                }
                _ => {}
            }
        }
        if action == semio_ui_wgpu_input::KeyAction::Escape {
            self.input.dismiss_dismissable_layers();
            if self.input.overlay_state==OverlayState::None&&self.sync.sync_card_kind.is_none()&&self.dock.dock_drag.is_none(){
                if let Some((surface,node))=self.as_session().retained_keyboard_focus(){
                    if let Some(target)=semio_renderer_wgpu_ui_engine::retained_ui_engine::retained_scene_target(&surface,node){
                        if target.kind==semio_ui_declaration::ui::SurfaceKind::Paint2d&&semio_renderer_wgpu_ui_engine::retained_ui_engine::scene_pointer_target_is_live(&target)&&semio_renderer_wgpu_engine_board::paint2d::cancel_paint2d_pixel_selection(&target.host_id){
                            self.settle.owe_settle();return Ok(());
                        }
                        if target.kind==semio_ui_declaration::ui::SurfaceKind::Paint2d{
                            let cancellation=self.docs.session.as_ref().and_then(|session|semio_renderer_wgpu_ui_engine::retained_ui_engine::retained_selection_cancellation(&target,&self.directory.current_shell_actor(session.instance_id),session.instance_id));
                            if let Some(cancellation)=cancellation{self.as_actions().dispatch_action(cancellation).await?;self.settle.owe_settle();return Ok(());}
                        }
                    }
                }
            }
        }
        if is_context_menu_chord(&action, modifiers) && !content_is_editing(input.focused_id.as_deref(), self.sync.sync_card_kind.is_some()) && self.dock.dock_drag.is_none() {
            let (x, y) = self.keyboard_context_menu_anchor(input);
            if self.open_world3d_suggestions_at(x, y).await? {
                return Ok(());
            }
            let hit = input.hit_at(x, y).cloned();
            self.input.context_menu_unpointed = true;
            self.open_context_menu(x, y, hit).await;
            self.settle.owe_settle();
            return Ok(());
        }
        if self.input.overlay_state == OverlayState::None && self.sync.sync_card_kind.is_none() && !content_is_editing(input.focused_id.as_deref(), false) {
            let fit = [("shift+1", false), ("shift+2", true)].into_iter().find(|(chord, _)| semio_renderer_wgpu_shell_docs::key_event_matches_chord(&action, modifiers, chord));
            if let Some((_, selection_only)) = fit {
                if self.input.fit_canvas_under((input.pointer_x, input.pointer_y), selection_only) || self.input.fit_canvas_under(self.keyboard_context_menu_anchor(input), selection_only) {
                    self.settle.owe_settle();
                    return Ok(());
                }
            }
        }
        if input.focused_id.is_none() && self.input.overlay_state == OverlayState::None && self.sync.sync_card_kind.is_none() && self.dock.dock_drag.is_none() && !(modifiers.ctrl || modifiers.meta) {
            let points = [(input.pointer_x, input.pointer_y), self.keyboard_context_menu_anchor(input)];
            if points.into_iter().any(|point| self.input.canvas_keyboard_under(point, &action, modifiers, input)) {
                self.settle.owe_settle();
                return Ok(());
            }
        }
        let idle = input.focused_id.is_none() && self.input.overlay_state == OverlayState::None && self.sync.sync_card_kind.is_none() && self.dock.dock_drag.is_none();
        debug_log(&format!(
            "[TRACE] wgpu-shell chord gate action={action:?} idle={idle} focused={:?} overlay={:?} syncCard={} dockDrag={} menu={} window={:?} session={:?} editVerb={:?} appBinding={:?} reserved={} docked={}",
            input.focused_id,
            self.input.overlay_state,
            self.sync.sync_card_kind.is_some(),
            self.dock.dock_drag.is_some(),
            self.input.context_menu.is_some(),
            self.windows.active_window_id,
            self.docs.session.as_ref().map(|session| session.app.controller_id.clone()),
            shell_edit_verb_for(&action, modifiers).map(ShellEditVerb::action_id),
            self.docs.match_app_keybinding(&action, modifiers, &self.chrome).map(|descriptor| descriptor.action),
            is_reserved_shell_chord_in(&self.chrome.shortcut_table_for(self.docs.session.as_ref().map_or(&[][..], |session| session.app.keybindings.as_slice())), &action, modifiers),
            self.dock.dock.window_instances().len()
        ));
        if idle {
            if let Some(row_id) = self.row_control_focus_request(&action, modifiers) {
                let controller_id = self.docs.session.as_ref().map(|session| session.app.controller_id.clone()).unwrap_or_default();
                let args = semio_renderer_wgpu_host_base::action_args_json!({ "rowId": row_id });
                let dispatched = self.as_actions().dispatch_action(ActionDescriptor { controller_id, action: semio_framework::FOCUS_ROW_CONTROL_ACTION_ID.into(), args }).await;
                self.apply_pending_row_control_focus(input).await?;
                self.settle.owe_settle();
                return dispatched;
            }
        }
        if idle {
            if let Some(session) = self.docs.session.as_ref() {
                let (plugin_id, controller_id) = (session.plugin_id.clone(), session.app.controller_id.clone());
                let event = shell_key_event(self.windows.active_window_id.as_deref().unwrap_or_default(), &action, modifiers);
                match self.dock.shell_hooks.handle_key(&plugin_id, &event) {
                    semio_framework::ShellKeyOutcome::Consumed => {
                        self.settle.owe_settle();
                        return Ok(());
                    }
                    semio_framework::ShellKeyOutcome::Action { action } => {
                        if self.dispatch_app_keybinding(ActionDescriptor { controller_id, action, args: None }).await? {
                            self.as_actions().drain_gesture_bound_work().await;
                            self.settle.owe_settle();
                            return Ok(());
                        }
                    }
                    semio_framework::ShellKeyOutcome::Select { domain_id, targets, merge } => {
                        let targets = serde_json::to_string(&targets).unwrap_or_else(|_| "[]".to_owned());
                        let args = semio_renderer_wgpu_host_base::action_args_json!({ "domainId": domain_id, "targets": targets, "merge": merge, "method": "pick" });
                        self.as_actions().dispatch_action(ActionDescriptor { controller_id, action: "interactionSelect".into(), args }).await?;
                        self.settle.owe_settle();
                        return Ok(());
                    }
                    semio_framework::ShellKeyOutcome::Verb { action, args } => {
                        let args = serde_json::to_value(&args).ok().map(semio_framework::DslValue::from);
                        self.as_actions().dispatch_action(ActionDescriptor { controller_id, action, args }).await?;
                        self.apply_pending_row_control_focus(input).await?;
                        self.settle.owe_settle();
                        return Ok(());
                    }
                    semio_framework::ShellKeyOutcome::Ignored => {}
                }
            }
        }
        if idle {
            if let Some(shortcut) = shell_shortcut_for_in(&self.chrome.shortcut_table_for(self.docs.session.as_ref().map_or(&[][..], |session| session.app.keybindings.as_slice())), &action, modifiers) {
                if shortcut.is_async() && !(shortcut.yields_to_app() && self.docs.match_app_keybinding(&action, modifiers, &self.chrome).is_some()) && self.apply_async_shell_shortcut(shortcut).await? {
                    return Ok(());
                }
            }
        }
        if idle && !is_reserved_shell_chord_in(&self.chrome.shortcut_table_for(self.docs.session.as_ref().map_or(&[][..], |session| session.app.keybindings.as_slice())), &action, modifiers) {
            let platform = command_host_platform();
            let command = self.docs
                .resolved_commands(&self.chrome, &self.plugins)
                .into_iter()
                .rev()
                .find(|entry| entry.definition.in_palette && semio_renderer_wgpu_shell_chrome_state::command_active_chords(&entry.definition, platform, &self.chrome.chrome_build.preferences.keybinding_overrides).iter().any(|chord| key_event_matches_chord(&action, modifiers, chord)));
            if let Some(entry) = command {
                if !semio_framework::args_require_staged_form(&entry.definition.args) {
                    if matches!(entry.address.owner, semio_framework::manifest::CommandOwnerAddress::Os) {
                        self.as_actions().apply_os_command(&entry.definition.id, None).await?;
                    } else {
                        let invocation = semio_framework::manifest::CommandInvocation { address: entry.address, arguments: BTreeMap::new() };
                        self.as_actions().dispatch_command(invocation).await?;
                    }
                } else {
                    self.input.overlay_state = OverlayState::Search;
                    self.commands.search_query = entry.definition.label.resolve(self.prefs.active_terminology(), self.prefs.active_locale()).to_string();
                    self.commands.search_selected = 0;
                }
                return Ok(());
            }
        }
        if idle {
            if let Some((surface, node)) = self.as_session().retained_keyboard_focus() {
                if let Some(target) = semio_renderer_wgpu_ui_engine::retained_ui_engine::retained_scene_target(&surface, node) {
                    let (key, space) = match &action {
                        semio_ui_wgpu_input::KeyAction::Char(text) => (text.as_str(), false),
                        semio_ui_wgpu_input::KeyAction::Space(true) => (" ", true),
                        semio_ui_wgpu_input::KeyAction::Enter => ("Enter", false),
                        semio_ui_wgpu_input::KeyAction::ArrowLeft => ("ArrowLeft", false),
                        semio_ui_wgpu_input::KeyAction::ArrowRight => ("ArrowRight", false),
                        semio_ui_wgpu_input::KeyAction::ArrowUp => ("ArrowUp", false),
                        semio_ui_wgpu_input::KeyAction::ArrowDown => ("ArrowDown", false),
                        semio_ui_wgpu_input::KeyAction::Escape => ("Escape", false),
                        semio_ui_wgpu_input::KeyAction::Tab => ("Tab", false),
                        _ => ("", false),
                    };
                    if semio_renderer_wgpu_ui_engine::retained_ui_engine::retained_map_retry_key(&target, key) {
                        self.settle.owe_settle();
                        return Ok(());
                    }
                    let locale = if format!("{:?}", self.prefs.active_locale()).eq_ignore_ascii_case("de") { "de" } else { "en" };
                    let pixel_key = semio_renderer_wgpu_engine_board::paint2d::PixelKeyInput { key, space, shift: modifiers.shift, alt: modifiers.alt, ctrl: modifiers.ctrl, meta: modifiers.meta, repeat: modifiers.repeat };
                    if !key.is_empty() && semio_renderer_wgpu_ui_engine::retained_ui_engine::retained_paint2d_key(&target, pixel_key, locale, input).map_err(|fault| format!("paint2d key refused: {fault:?}"))? {
                        self.settle.owe_settle();
                        return Ok(());
                    }
                }
            }
        }
        if idle && self.as_session().retained_keyboard_focus().is_none() {
            let german = self.prefs.locale_id == "de";
            let notes = self.surfaces.node_graph_states.iter().find(|(_, surface)| Some(surface.window_id.as_str()) == self.windows.active_window_id.as_deref()).map(|(host_id, surface)| semio_renderer_wgpu_engine_graph::node_graph::node_graph_annotation_key(host_id, &surface.controller_id, &action, modifiers, german)).unwrap_or_default();
            if !notes.is_empty() {
                for descriptor in notes {
                    self.as_actions().dispatch_action(descriptor).await?;
                }
                self.settle.owe_settle();
                return Ok(());
            }
        }
        if idle {
            let graph = self.surfaces.node_graph_states.iter().find(|(_, surface)| Some(surface.window_id.as_str()) == self.windows.active_window_id.as_deref());
            let chord = graph.and_then(|(host_id, surface)| {
                let evaluation = semio_renderer_wgpu_engine_graph::node_graph::node_graph_evaluation(host_id);
                let cancel = evaluation.as_ref().filter(|evaluation| evaluation.phase == semio_renderer_wgpu_engine_graph::node_graph::GraphEvaluationPhase::Running).map(|evaluation| evaluation.cancel.as_str());
                node_graph_chord_action(&action, modifiers, cancel, &surface.controller_id, &surface.surface_id, &surface.window_id)
            });
            if let Some(descriptor) = chord {
                self.as_actions().dispatch_action(descriptor).await?;
                self.settle.owe_settle();
                return Ok(());
            }
        }
        if idle {
            if let Some((surface, node)) = self.as_session().retained_keyboard_focus() {
                debug_log(&format!("[TRACE] wgpu-shell key routing surface={surface} node={node:?} action={action:?}"));
                let focused_select = semio_renderer_wgpu_ui_engine::retained_ui_engine::retained_node_is_select(&surface, node) || semio_renderer_wgpu_ui_engine::retained_ui_engine::retained_node_is_tree_row(&surface, node);
                if let Some(event) = ui_event_from_key_action(&action, modifiers, focused_select) {
                    let commands = semio_renderer_wgpu_ui_engine::retained_ui_engine::dispatch_ui_event(&surface, event, input);
                    self.chrome.chrome_build.note_content_focus_commands(&commands);
                    self.follow_engagement_commands(&commands, input).await?;
                    return Ok(());
                }
            }
        }
        let navigation_key = match &action {
            semio_ui_wgpu_input::KeyAction::Char(text) => Some(text.as_str()),
            semio_ui_wgpu_input::KeyAction::ArrowLeft => Some("ArrowLeft"),
            semio_ui_wgpu_input::KeyAction::ArrowRight => Some("ArrowRight"),
            semio_ui_wgpu_input::KeyAction::ArrowUp => Some("ArrowUp"),
            semio_ui_wgpu_input::KeyAction::ArrowDown => Some("ArrowDown"),
            _ => None,
        };
        if let Some(key) = navigation_key.filter(|_| idle && !modifiers.ctrl && !modifiers.meta && !modifiers.alt && self.docs.match_app_keybinding(&action, modifiers, &self.chrome).is_none()) {
            let focused = self.windows.active_window_id.as_deref();
            if let Some(state) = self.surfaces.world3d_states.values_mut().find(|state| focused.is_some() && state.session.window_instance_id.as_deref() == focused) {
                let bounds = state.session.bounds;
                if let Some(intent) = infinite_world::world::world3d_keyboard_navigation(key, modifiers.shift, bounds.x + bounds.w * 0.5, bounds.y + bounds.h * 0.5) {
                    if infinite_world::world::enqueue_world3d_events(&mut state.authority, [intent]).is_ok() {
                        self.settle.owe_settle();
                        return Ok(());
                    }
                }
            }
        }
        if idle && action == semio_ui_wgpu_input::KeyAction::Escape {
            if let Some(window_id) = self.windows.active_window_id.clone() {
                if self.windows.active_utility_by_window.remove(&window_id).is_some() {
                    self.as_window_actions().refresh_ui(UiDirtyScope::Full).await?;
                    return Ok(());
                }
            }
            let armed_tool = self.docs.session.as_ref().and_then(|session| session.view_state.active_tool_id.clone()).is_some_and(|tool_id| !tool_id.is_empty());
            if armed_tool {
                let controller_id = self.docs.session.as_ref().map(|session| session.app.controller_id.clone()).unwrap_or_default();
                self.as_actions().dispatch_action(ActionDescriptor { controller_id, action: "setActiveTool".into(), args: semio_renderer_wgpu_host_base::action_args_json!({ "toolId": "" }) }).await?;
                return Ok(());
            }
        }
        if idle {
            let shortcut = self.docs.session.as_ref().and_then(|session| {
                let mode_id = session.view_state.active_mode_id.as_deref().unwrap_or(&session.app.default_mode_id);
                let tools = semio_framework::resolve_mode_tools(&session.app, mode_id);
                resolve_tool_shortcut_id_v1(tools.iter().map(|tool| (tool.id.as_str(), semio_renderer_wgpu_shell_docs::tool_shortcut_keys(&self.chrome.chrome_build.preferences.keybinding_overrides, &tool.id, tool.keys.as_deref()))), &action, modifiers, false).map(|tool_id| (session.app.controller_id.clone(), tool_id.to_owned()))
            });
            if let Some((controller_id, tool_id)) = shortcut {
                self.as_actions().dispatch_action(ActionDescriptor { controller_id, action: semio_framework::SET_ACTIVE_TOOL_ACTION_ID.into(), args: semio_renderer_wgpu_host_base::action_args_json!({ "toolId": tool_id }) }).await?;
                self.as_actions().drain_gesture_bound_work().await;
                self.settle.owe_settle();
                return Ok(());
            }
        }
        if idle {
            if let Some(descriptor) = self.docs.match_app_keybinding(&action, modifiers, &self.chrome) {
                if self.dispatch_app_keybinding(descriptor).await? {
                    self.as_actions().drain_gesture_bound_work().await;
                    self.settle.owe_settle();
                    return Ok(());
                }
            }
        }
        if idle {
            if let Some(verb) = shell_edit_verb_for(&action, modifiers) {
                let controller_id = self.docs.session.as_ref().map(|session| session.app.controller_id.clone());
                if let Some(controller_id) = controller_id {
                    debug_log(&format!("[TRACE] wgpu-shell edit chord verb={} controller={controller_id}", verb.action_id()));
                    self.as_actions().dispatch_action(ActionDescriptor { controller_id, action: verb.action_id().into(), args: None }).await?;
                    self.settle.owe_settle();
                    return Ok(());
                }
            }
        }
        self.handle_keyboard(action, modifiers, input);
        self.as_actions().drain_gesture_bound_work().await;
        self.settle.owe_settle();
        Ok(())
    }

    /// 🌪️ Asks for the hovered vortex marker's suggestions at `(x, y)` on a world surface, announcing the localized "no marker is focused" notice when none is — React's `openSuggestionsAt`. `false` when `(x, y)` is no world surface.
    async fn open_world3d_suggestions_at(&mut self, x: f32, y: f32) -> Result<bool, String> {
        let Some(suggestions) = self.input.world3d_suggestions_request(x, y, &self.surfaces, true) else { return Ok(false) };
        match suggestions {
            Some(action) => self.as_actions().dispatch_action(action).await?,
            None => {
                let is_de = self.prefs.locale_id == "de";
                self.chrome.show_transient_notice(shell_chrome_string("world3d.suggestions.noTarget", is_de).to_string(), semio_framework::Severity::Info, Some("shell.world3d-suggestions.no-target"));
            }
        }
        self.settle.owe_settle();
        Ok(true)
    }

    /// 🖐️ A recognised touch gesture of a surface (a long press released in place, a double tap): offered to the plugin's touch hook and answered like a key, as an app action, an interaction selection or a framework verb.
    async fn handle_touch_gesture(&mut self, gesture: semio_framework::ShellTouchGesture, x: f32, y: f32) -> Result<(), String> {
        let Some(session) = self.docs.session.as_ref() else { return Ok(()) };
        let (plugin_id, controller_id) = (session.plugin_id.clone(), session.app.controller_id.clone());
        let scope = self.windows.active_window_id.clone().unwrap_or_default();
        match self.dock.shell_hooks.handle_touch(&plugin_id, &scope, gesture, f64::from(x), f64::from(y)) {
            semio_framework::ShellKeyOutcome::Consumed => {
                self.settle.owe_settle();
            }
            semio_framework::ShellKeyOutcome::Action { action } => {
                if self.dispatch_app_keybinding(ActionDescriptor { controller_id, action, args: None }).await? {
                    self.as_actions().drain_gesture_bound_work().await;
                    self.settle.owe_settle();
                }
            }
            semio_framework::ShellKeyOutcome::Select { domain_id, targets, merge } => {
                let targets = serde_json::to_string(&targets).unwrap_or_else(|_| "[]".to_owned());
                let args = semio_renderer_wgpu_host_base::action_args_json!({ "domainId": domain_id, "targets": targets, "merge": merge, "method": "pick" });
                self.as_actions().dispatch_action(ActionDescriptor { controller_id, action: "interactionSelect".into(), args }).await?;
                self.settle.owe_settle();
            }
            semio_framework::ShellKeyOutcome::Verb { action, args } => {
                let args = serde_json::to_value(&args).ok().map(semio_framework::DslValue::from);
                self.as_actions().dispatch_action(ActionDescriptor { controller_id, action, args }).await?;
                self.settle.owe_settle();
            }
            semio_framework::ShellKeyOutcome::Ignored => {}
        }
        Ok(())
    }

    /// ⌨️ Moves keyboard focus one stop along the ring: onto a chrome control (the accessibility focus the
    /// platform adapter and the mirror set, painted as the focus ring) or onto a dock window (the active
    /// window, whose own content focus takes the keyboard again).
    fn advance_keyboard_ring(&mut self, forward: bool, input: &mut InputState<ActionDescriptor>) {
        let ring = self.dock.keyboard_ring(&self.chrome);
        if ring.is_empty() {
            return;
        }
        let current = match self.input.accessibility_focused_control_id.as_deref() {
            Some(key) => ring.iter().position(|stop| matches!(stop, ShellKeyboardStop::Chrome(control) if control == key)),
            None => self.windows.active_window_id.as_deref().and_then(|active| ring.iter().position(|stop| matches!(stop, ShellKeyboardStop::Window(_, window) if window == active))),
        };
        let next = match current {
            Some(index) if forward => (index + 1) % ring.len(),
            Some(index) => (index + ring.len() - 1) % ring.len(),
            None if forward => 0,
            None => ring.len() - 1,
        };
        match ring[next].clone() {
            ShellKeyboardStop::Chrome(key) => {
                input.blur_input();
                self.chrome.chrome_build.focused_retained_surface = None;
                self.input.accessibility_focused_control_id = Some(key);
            }
            ShellKeyboardStop::Window(path, window_id) => {
                self.input.accessibility_focused_control_id = None;
                self.dock.dock.set_stack_active(&path, &window_id);
                self.dock.dock.sync_active_window(&window_id);
                self.windows.active_window_id = Some(window_id);
            }
        }
    }
}

//#endregion ShellInput
