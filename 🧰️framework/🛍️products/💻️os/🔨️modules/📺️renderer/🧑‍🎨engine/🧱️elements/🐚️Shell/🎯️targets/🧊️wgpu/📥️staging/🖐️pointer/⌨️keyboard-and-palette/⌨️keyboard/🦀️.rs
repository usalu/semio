//! ⌨️ Keyboard handling: the synchronous and asynchronous keyboard handlers and the keyboard ring advance. See [`super`].

use super::*;
use semio_renderer_wgpu_shell_chrome_state::{keyboard_window_key, keyboard_window_stop, window_pane_owner};
use semio_renderer_wgpu_shell_dock::{KeyboardPlace, dock_window_order};

fn world_cancel_gate(handle: bool, terrain: bool, stroke: bool, owed: bool, dialog: bool, focused: bool) -> bool {
    handle || terrain && stroke || !dialog && focused && owed
}

fn world_camera_key_allowed(key: &str, idle: bool, ctrl: bool, meta: bool, alt: bool, bound: bool, live: bool) -> bool {
    idle && !ctrl && !meta && !bound && live && (matches!(key, "ArrowLeft" | "ArrowRight" | "ArrowUp" | "ArrowDown") || !alt && matches!(key, "+" | "=" | "-"))
}

fn world_camera_scene_owned(focused: Option<&str>, pane: &str, mounted: bool, world: bool, live: bool) -> bool {
    focused == Some(pane) && mounted && world && live
}

fn world_camera_host_matches(target_window: &str, registered_window: Option<&str>, target_surface: &str, state_surface: &str) -> bool {
    registered_window == Some(target_window) && target_surface == state_surface
}

fn world_nudge_delta(key: &str, shift: bool, step: f64) -> Option<[f64; 3]> {
    let distance = step * if shift { 10.0 } else { 1.0 };
    if !distance.is_finite() { return None; }
    match key { "ArrowLeft" => Some([-distance, 0.0, 0.0]), "ArrowRight" => Some([distance, 0.0, 0.0]), "ArrowUp" => Some([0.0, distance, 0.0]), "ArrowDown" => Some([0.0, -distance, 0.0]), _ => None }
}

#[cfg(test)]
mod world_camera_key_tests {
    use super::*;
    #[test]
    fn navigation_requires_a_live_viewport_and_an_unclaimed_chord() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️world-key-gate.json")).unwrap();
        for row in fixture["cases"].as_array().unwrap() {
            let flag = |name| row[name].as_bool().unwrap();
            assert_eq!(world_camera_key_allowed(row["key"].as_str().unwrap(), flag("idle"), flag("ctrl"), flag("meta"), flag("alt"), flag("bound"), flag("live")), flag("allowed"), "{row}");
        }
        for row in fixture["owners"].as_array().unwrap() {
            let flag = |name| row[name].as_bool().unwrap();
            assert_eq!(world_camera_scene_owned(row["focused"].as_str(), row["pane"].as_str().unwrap(), flag("mounted"), flag("world"), flag("live")), flag("allowed"), "{row}");
        }
        for row in fixture["nudges"].as_array().unwrap() {
            let expected = row["delta"].as_array().map(|values| [values[0].as_f64().unwrap(), values[1].as_f64().unwrap(), values[2].as_f64().unwrap()]);
            assert_eq!(world_nudge_delta(row["key"].as_str().unwrap(), row["shift"].as_bool().unwrap(), row["step"].as_f64().unwrap()), expected, "{row}");
        }
        for row in fixture["hosts"].as_array().unwrap() {
            assert_eq!(world_camera_host_matches(row["window"].as_str().unwrap(), row["registered"].as_str(), row["target"].as_str().unwrap(), row["state"].as_str().unwrap()), row["allowed"].as_bool().unwrap(), "{row}");
        }
    }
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
    /// 🎯️ The active canvas pane receives unmodified chords after controls and overlays have yielded.
    fn canvas_key_window(&mut self, input: &InputState<ActionDescriptor>) -> Option<String>;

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
    /// ⌨️ Tab/Shift+Tab walks the keyboard ring ([`Self::keyboard_stops`]): chrome controls, panel surfaces, then each
    /// window and its surfaces. Inside a surface Tab moves between its controls and leaves past either end; arrows stay
    /// with the focused group, Enter and Space operate, Escape steps back one level (field, group, panel tab, canvas). A
    /// focused canvas is offered every key first, keeps Tab and Escape only while it has something to cycle or cancel, and
    /// leaves every key it does not take to the app's shortcuts.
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
    async fn handle_touch_gesture(&mut self, window_id: &str, gesture: semio_framework::ShellTouchGesture, x: f32, y: f32) -> Result<(), String>;

    /// ⌨️ One Tab step: to the next control of the focused surface, else one stop along the ring — onto a chrome control
    /// (the accessibility focus the platform adapter and the mirror set, painted as the focus ring), a window's own stop,
    /// or the first (backwards: last) control of a panel, window body or tool-option surface.
    fn advance_keyboard_ring(&mut self, forward: bool, input: &mut InputState<ActionDescriptor>);

    /// ⌨️ The current ring, see [`ShellDockState::keyboard_ring`].
    fn keyboard_stops(&mut self) -> Vec<ShellKeyboardStop>;

    /// ⌨️ One focus motion inside a retained surface; `true` when it reached a target there.
    fn step_retained_focus(&mut self, surface: &str, motion: semio_ui_wgpu_events::FocusMotion, input: &mut InputState<ActionDescriptor>) -> bool;

    /// ⎋️ Puts keyboard focus on what contains `surface`: its panel tab, or its window's canvas.
    fn focus_keyboard_area(&mut self, surface: &str, input: &mut InputState<ActionDescriptor>);

    /// 🖼️ Puts keyboard focus on a window's canvas, or on the window's own stop when it has none.
    fn focus_keyboard_canvas(&mut self, window_id: &str, input: &mut InputState<ActionDescriptor>);

    /// ⎋️ One level back: field → group → panel tab → canvas. `false` when the key is not a step back — on the canvas,
    /// where `Escape` is the app's, or while the content still has something to close.
    fn escape_keyboard_level(&mut self, input: &mut InputState<ActionDescriptor>) -> bool;
}

impl<'ctx> PointerKeyboard for PointerCtx<'ctx> {
    fn canvas_key_window(&mut self, input: &InputState<ActionDescriptor>) -> Option<String> {
        if input.focused_id.is_some()
            || self.input.overlay_state != OverlayState::None
            || self.input.context_menu.is_some()
            || self.input.keybinding_capture_control_id.is_some()
            || self.sync.sync_card_kind.is_some()
            || self.sync.checkin_dialog_draft.is_some()
            || self.dock.dock_drag.is_some()
            || self.chrome.chrome_build.dialog_open()
            || self.docs.chrome_tour_active_step(&self.chrome).is_some()
            || self.input.keyboard_focused_chrome_target(input, &self.chrome).is_some()
            || self.as_session().retained_keyboard_focus().is_some()
        {
            return None;
        }
        self.windows.active_window_id.as_ref().filter(|id| self.dock.mounted_window(self.docs, self.plugins, id).is_some()).cloned()
    }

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
    /// ⌨️ Tab/Shift+Tab walks the keyboard ring ([`Self::keyboard_stops`]): chrome controls, panel surfaces, then each
    /// window and its surfaces. Inside a surface Tab moves between its controls and leaves past either end; arrows stay
    /// with the focused group, Enter and Space operate, Escape steps back one level (field, group, panel tab, canvas). A
    /// focused canvas is offered every key first, keeps Tab and Escape only while it has something to cycle or cancel, and
    /// leaves every key it does not take to the app's shortcuts.
    ///
    /// 📌️ ticket §C5 item 3 — same shell-owned keyboard-routed draft-field idiom as
    /// `sync_card_kind` above, for the check-in message-prompt card.
    fn handle_keyboard(&mut self, action: semio_ui_wgpu_input::KeyAction, modifiers: &PointerModifiers, input: &mut InputState<ActionDescriptor>) {
        if self.chrome.chrome_build.dialog_open() && self.input.handle_chrome_dialog_key(&action, modifiers, self.docs.dialog_interaction_selection(self.chrome.chrome_build.dialog_stack.last()), &mut self.chrome, &mut self.settle) {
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
            if self.dock.hosted_gesture.is_some() {
                self.dock.cancel_hosted_gesture();
                self.dock.dock_drag = None;
                self.dock.pending_dock_drag = None;
                self.input.chrome_pointer_owner = None;
                input.end_drag();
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
            if let Some(shortcut) = shell_shortcut_for_in(&self.chrome.shortcut_table_for(self.dock.input_session(self.docs, self.windows.active_window_id.as_deref(), &self.plugins).map_or(&[][..], |session| session.app.keybindings.as_slice())), &action, modifiers) {
                if self.as_session().apply_sync_shell_shortcut(shortcut, palette_open, input) {
                    return;
                }
            }
        }
        if !editing && !palette_open && self.dock.dock_drag.is_none() && input.focused_id.is_none() && action == semio_ui_wgpu_input::KeyAction::Tab {
            if let Some((surface, node)) = self.as_session().retained_keyboard_focus() {
                if let Some(target) = semio_renderer_wgpu_ui_engine::retained_ui_engine::retained_scene_target(&surface, node) {
                    let locale = if format!("{:?}", self.prefs.active_locale()).eq_ignore_ascii_case("de") { "de" } else { "en" };
                    let pixel_key = semio_renderer_wgpu_engine_board::paint2d::PixelKeyInput { key: "Tab", space: false, shift: modifiers.shift, alt: modifiers.alt, ctrl: modifiers.ctrl, meta: modifiers.meta, repeat: modifiers.repeat, line: false };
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
        let session_active = engagement.session_active == Some(true);
        let idle_catalogue = !session_active && self.dock.input_session(self.docs, Some(&window_id), &self.plugins).is_some_and(|owner| owner.app.scopes.window_catalogue);
        let options = if idle_catalogue { &[][..] } else { engagement.possible_engagements.as_deref().unwrap_or(&[]) };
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
        if !matches!(action, semio_ui_wgpu_input::KeyAction::ArrowLeft | semio_ui_wgpu_input::KeyAction::ArrowRight | semio_ui_wgpu_input::KeyAction::ArrowUp | semio_ui_wgpu_input::KeyAction::ArrowDown) || modifiers.ctrl || modifiers.meta || modifiers.alt {
            if self.settle.deferred_actions.flush_world_nudge() { self.drain_deferred_actions().await?; }
        }
        let focused_window = self.windows.active_window_id.as_ref().filter(|id| self.dock.mounted_window(self.docs, self.plugins, id).is_some()).cloned();
        let dialog_open = self.chrome.chrome_build.dialog_open();
        let had_context_menu = self.input.context_menu.is_some();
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
                        self.activate_menu_descriptor(descriptor).await?;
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
        let mut dismissed_layer = false;
        if action == semio_ui_wgpu_input::KeyAction::Escape {
            dismissed_layer = self.input.dismiss_dismissable_layers();
            if self.input.overlay_state==OverlayState::None&&self.sync.sync_card_kind.is_none()&&self.dock.dock_drag.is_none(){
                if let Some((surface,node))=self.as_session().retained_keyboard_focus(){
                    if let Some(target)=semio_renderer_wgpu_ui_engine::retained_ui_engine::retained_scene_target(&surface,node){
                        if target.kind==semio_ui_declaration::ui::SurfaceKind::Paint2d&&semio_renderer_wgpu_ui_engine::retained_ui_engine::scene_pointer_target_is_live(&target)&&semio_renderer_wgpu_engine_board::paint2d::cancel_paint2d_pixel_selection(&target.host_id){
                            self.settle.owe_settle();return Ok(());
                        }
                        if target.kind==semio_ui_declaration::ui::SurfaceKind::Paint2d{
                            let cancellation=self.dock.input_session(self.docs, self.windows.active_window_id.as_deref(), &self.plugins).and_then(|session|semio_renderer_wgpu_ui_engine::retained_ui_engine::retained_selection_cancellation(&target,&self.directory.current_shell_actor(session.instance_id),session.instance_id));
                            if let Some(cancellation)=cancellation{self.as_actions().dispatch_action(cancellation).await?;self.settle.owe_settle();return Ok(());}
                        }
                    }
                }
            }
        }
        if action == semio_ui_wgpu_input::KeyAction::Escape
            && !dismissed_layer
            && !(modifiers.ctrl || modifiers.meta || modifiers.alt || modifiers.shift)
            && input.focused_id.is_none()
            && self.input.overlay_state == OverlayState::None
            && self.sync.sync_card_kind.is_none()
            && self.dock.dock_drag.is_none()
            && self.escape_keyboard_level(input)
        {
            self.settle.owe_settle();
            return Ok(());
        }
        if action == semio_ui_wgpu_input::KeyAction::Escape && !dismissed_layer && !had_context_menu
            && input.focused_id.is_none() && self.input.overlay_state == OverlayState::None
            && self.sync.sync_card_kind.is_none() && self.dock.dock_drag.is_none()
            && self.input.keyboard_focused_chrome_target(input, &self.chrome).is_none()
        {
            if let Some((surface, node)) = self.as_session().retained_keyboard_focus() {
                if let Some(target) = semio_renderer_wgpu_ui_engine::retained_ui_engine::retained_scene_target(&surface, node)
                    .filter(|target| target.kind == semio_ui_declaration::ui::SurfaceKind::World3d
                        && semio_renderer_wgpu_ui_engine::retained_ui_engine::scene_pointer_target_is_live(target))
                {
                    if let Some(mut action) = self.surfaces.world3d_states.get(&target.host_id)
                        .filter(|state| focused_window.is_some() && state.session.window_instance_id.as_deref() == focused_window.as_deref())
                        .and_then(|state| world_selection_escape(state, modifiers))
                    {
                        if let Some(window_id) = &focused_window { semio_renderer_wgpu_shell_window_actions::scope_action_to_window(&mut action, window_id); }
                        self.as_actions().dispatch_action(action).await?;
                        self.settle.owe_settle();
                        return Ok(());
                    }
                }
            }
        }
        if matches!(action, semio_ui_wgpu_input::KeyAction::Char(_))
            && !(modifiers.ctrl || modifiers.meta || modifiers.alt)
            && self.input.overlay_state == OverlayState::None
            && self.sync.sync_card_kind.is_none()
            && self.input.keyboard_focused_chrome_target(input, &self.chrome).is_some()
        {
            return Ok(());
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
        if input.focused_id.is_none() && self.input.overlay_state == OverlayState::None && self.sync.sync_card_kind.is_none() && self.dock.dock_drag.is_none() && !(modifiers.ctrl || modifiers.meta) && self.as_session().retained_keyboard_focus().is_none() {
            let points = [(input.pointer_x, input.pointer_y), self.keyboard_context_menu_anchor(input)];
            if points.into_iter().any(|point| self.input.canvas_keyboard_under(point, &action, modifiers, input)) {
                self.settle.owe_settle();
                return Ok(());
            }
        }
        let idle = input.focused_id.is_none() && self.input.overlay_state == OverlayState::None && self.sync.sync_card_kind.is_none() && self.dock.dock_drag.is_none();
        let focused = self.windows.active_window_id.as_deref();
        let mounted = focused.and_then(|id| self.dock.mounted_window(self.docs, self.plugins, id));
        let kind = mounted.as_ref().map(|(_, kind)| kind.id.clone());
        let app_binding = if focused.is_none() || mounted.is_some() { self.docs.match_app_keybinding(focused, kind.as_deref(), &self.plugins, &action, modifiers, &self.chrome) } else { None };
        if app_binding.is_some() && self.settle.deferred_actions.flush_world_nudge() { self.drain_deferred_actions().await?; }
        debug_log(&format!(
            "[TRACE] wgpu-shell chord gate action={action:?} idle={idle} focused={:?} overlay={:?} syncCard={} dockDrag={} menu={} window={:?} session={:?} editVerb={:?} appBinding={:?} reserved={} docked={}",
            input.focused_id,
            self.input.overlay_state,
            self.sync.sync_card_kind.is_some(),
            self.dock.dock_drag.is_some(),
            self.input.context_menu.is_some(),
            self.windows.active_window_id,
            self.dock.input_session(self.docs, self.windows.active_window_id.as_deref(), &self.plugins).map(|session| session.app.controller_id.clone()),
            shell_edit_verb_for(&action, modifiers).map(ShellEditVerb::action_id),
            app_binding.as_ref().map(|descriptor| &descriptor.action),
            is_reserved_shell_chord_in(&self.chrome.shortcut_table_for(self.dock.input_session(self.docs, self.windows.active_window_id.as_deref(), &self.plugins).map_or(&[][..], |session| session.app.keybindings.as_slice())), &action, modifiers),
            self.dock.dock.window_instances().len()
        ));
        if idle {
            if let Some((surface_id, row_id)) = self.row_control_focus_request(&action, modifiers) {
                let window_id = window_pane_owner(&surface_id).unwrap_or(&surface_id).to_string();
                let Some((session, _)) = self.dock.mounted_window(self.docs, self.plugins, &window_id) else { return Ok(()) };
                let controller_id = session.app.controller_id.clone();
                let owner = (session.plugin_id.clone(), session.instance_id);
                let args = semio_renderer_wgpu_host_base::action_args_json!({ "rowId": row_id, "windowId": window_id, "surfaceId": surface_id });
                let dispatched = self.as_actions().dispatch_action_for_owner(ActionDescriptor { controller_id, action: semio_framework::FOCUS_ROW_CONTROL_ACTION_ID.into(), args }, Some(owner)).await;
                self.apply_pending_row_control_focus(input).await?;
                self.settle.owe_settle();
                return dispatched;
            }
        }
        if idle {
            let session = match self.windows.active_window_id.as_deref() { Some(id) => self.dock.mounted_window(self.docs, self.plugins, id).map(|(session, _)| session), None => self.docs.session.as_ref() };
            if let Some(session) = session {
                let (plugin_id, controller_id) = (session.plugin_id.clone(), session.app.controller_id.clone());
                let owner = (session.plugin_id.clone(), session.instance_id);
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
                        self.as_actions().dispatch_action_for_owner(ActionDescriptor { controller_id, action: "interactionSelect".into(), args }, Some(owner)).await?;
                        self.settle.owe_settle();
                        return Ok(());
                    }
                    semio_framework::ShellKeyOutcome::Verb { action, args } => {
                        let args = serde_json::to_value(&args).ok().map(semio_framework::DslValue::from);
                        self.as_actions().dispatch_action_for_owner(ActionDescriptor { controller_id, action, args }, Some(owner)).await?;
                        self.apply_pending_row_control_focus(input).await?;
                        self.settle.owe_settle();
                        return Ok(());
                    }
                    semio_framework::ShellKeyOutcome::Ignored => {}
                }
            }
        }
        if idle {
            if let Some(shortcut) = shell_shortcut_for_in(&self.chrome.shortcut_table_for(self.dock.input_session(self.docs, self.windows.active_window_id.as_deref(), &self.plugins).map_or(&[][..], |session| session.app.keybindings.as_slice())), &action, modifiers) {
                if shortcut.is_async() && !(shortcut.yields_to_app() && app_binding.is_some()) && self.apply_async_shell_shortcut(shortcut).await? {
                    return Ok(());
                }
            }
        }
        if idle && !is_reserved_shell_chord_in(&self.chrome.shortcut_table_for(self.dock.input_session(self.docs, self.windows.active_window_id.as_deref(), &self.plugins).map_or(&[][..], |session| session.app.keybindings.as_slice())), &action, modifiers) {
            let platform = command_host_platform();
            let app_scope_live = self.dock.input_session(self.docs, self.windows.active_window_id.as_deref(), &self.plugins).is_some();
            let command = self.docs
                .resolved_commands(self.windows.active_window_id.as_deref(), &self.chrome, &self.plugins)
                .into_iter()
                .rev()
                .find(|entry| (app_scope_live || matches!(entry.address.owner, semio_framework::manifest::CommandOwnerAddress::Os)) && entry.definition.in_palette && semio_renderer_wgpu_shell_chrome_state::command_active_chords(&entry.definition, platform, &self.chrome.chrome_build.preferences.keybinding_overrides).iter().any(|chord| key_event_matches_chord(&action, modifiers, chord)));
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
                    let pixel_key = semio_renderer_wgpu_engine_board::paint2d::PixelKeyInput { key, space, shift: modifiers.shift, alt: modifiers.alt, ctrl: modifiers.ctrl, meta: modifiers.meta, repeat: modifiers.repeat, line: semio_renderer_wgpu_shell_chrome_state::paint_straight_line_keys(&self.chrome.chrome_build.preferences.keybinding_overrides).split(',').any(|chord| key_event_matches_chord(&action, modifiers, chord.trim())) };
                    if !key.is_empty() && semio_renderer_wgpu_ui_engine::retained_ui_engine::retained_paint2d_key(&target, pixel_key, locale, input).map_err(|fault| format!("paint2d key refused: {fault:?}"))? {
                        self.settle.owe_settle();
                        return Ok(());
                    }
                }
            }
        }
        let graph = if idle {
            let focus = self.windows.active_window_id.as_deref();
            let graph = self.surfaces.node_graph_states.iter().find(|(_, surface)| Some(surface.window_id.as_str()) == focus);
            if let Some((host_id, surface)) = graph {
                let owner = self.dock.live_window_ids(self.docs).contains(&surface.window_id)
                    .then(|| self.dock.mounted_window_action_owner(self.docs, self.plugins, &surface.window_id, &surface.controller_id)).flatten();
                let Some(owner) = owner else { return Ok(()) };
                Some((host_id.clone(), surface.controller_id.clone(), surface.surface_id.clone(), surface.window_id.clone(), owner))
            } else { None }
        } else { None };
        if idle && self.as_session().retained_keyboard_focus().is_none() {
            if let Some((host_id, controller_id, _, window_id, owner)) = &graph {
                let german = self.prefs.locale_id == "de";
                let notes = semio_renderer_wgpu_engine_graph::node_graph::node_graph_annotation_key(host_id, controller_id, &action, modifiers, german);
                if !notes.is_empty() {
                    for mut descriptor in notes {
                        semio_renderer_wgpu_shell_window_actions::scope_action_to_window(&mut descriptor, window_id);
                        self.as_actions().dispatch_action_for_owner(descriptor, Some(owner.clone())).await?;
                    }
                    self.settle.owe_settle();
                    return Ok(());
                }
            }
        }
        if let Some((host_id, controller_id, surface_id, window_id, owner)) = graph {
            let evaluation = semio_renderer_wgpu_engine_graph::node_graph::node_graph_evaluation(&host_id);
            let cancel = evaluation.as_ref().filter(|evaluation| evaluation.phase == semio_renderer_wgpu_engine_graph::node_graph::GraphEvaluationPhase::Running).map(|evaluation| evaluation.cancel.as_str());
            if let Some(mut descriptor) = node_graph_chord_action(&action, modifiers, cancel, &controller_id, &surface_id, &window_id) {
                semio_renderer_wgpu_shell_window_actions::scope_action_to_window(&mut descriptor, &window_id);
                self.as_actions().dispatch_action_for_owner(descriptor, Some(owner)).await?;
                self.settle.owe_settle();
                return Ok(());
            }
        }
        if idle && action == semio_ui_wgpu_input::KeyAction::Tab && !(modifiers.ctrl || modifiers.meta || modifiers.alt) && self.as_session().retained_keyboard_focus().is_some() {
            self.advance_keyboard_ring(!modifiers.shift, input);
            self.settle.owe_settle();
            return Ok(());
        }
        if idle && self.input.context_menu.is_none() {
            if let (Some(descriptor), Some((surface, node))) = (app_binding.clone(), self.as_session().retained_keyboard_focus()) {
                let focused = self.windows.active_window_id.as_deref();
                let scoped_find = self.dock.input_session(self.docs, focused, &self.plugins).is_some_and(|session| {
                    if semio_framework::resolve_declared_command_address(&session.plugin_id, &session.app, session.view_state.active_mode_id.as_deref().or(Some(session.app.default_mode_id.as_str())), &descriptor.action).is_some() {
                        return false;
                    }
                    let Some(semio_framework::manifest::shortcuts::AppFind::Tool { window_kind_id, input_id_prefix, .. }) =
                        semio_framework::manifest::shortcuts::app_find(&descriptor.action, descriptor.args.as_ref()) else { return false; };
                    let Some(window) = focused else { return false; };
                    let query = surface == window_search_surface_id(window)
                        && self.windows.window_engagements.get(window).and_then(|engagement| engagement.input.as_ref()).and_then(|input| input.id.as_deref())
                            .is_some_and(|id| id.starts_with(&input_id_prefix));
                    (query || window_pane_owner(&surface).unwrap_or(&surface) == window || focused == Some(surface.as_str()))
                        && self.dock.mounted_window(self.docs, self.plugins, window).is_some_and(|(_, kind)| kind.id == window_kind_id)
                        && semio_renderer_wgpu_ui_engine::retained_ui_engine::retained_focus_yields_tool_find(&surface, node, query)
                });
                if scoped_find && self.dispatch_app_keybinding(descriptor).await? {
                    self.as_actions().drain_gesture_bound_work().await;
                    self.settle.owe_settle();
                    return Ok(());
                }
            }
        }
        if idle {
            if let Some((surface, node)) = self.as_session().retained_keyboard_focus() {
                debug_log(&format!("[TRACE] wgpu-shell key routing surface={surface} node={node:?} action={action:?}"));
                let focused_select = semio_renderer_wgpu_ui_engine::retained_ui_engine::retained_node_is_select(&surface, node) || semio_renderer_wgpu_ui_engine::retained_ui_engine::retained_node_is_tree_row(&surface, node);
                let chord = modifiers.ctrl || modifiers.meta || modifiers.alt;
                let app_key = semio_renderer_wgpu_ui_engine::retained_ui_engine::retained_scene_target(&surface, node).is_some() || chord && !semio_renderer_wgpu_ui_engine::retained_ui_engine::retained_node_keeps_chords(&surface, node);
                let space = action == semio_ui_wgpu_input::KeyAction::Space(true) && semio_renderer_wgpu_ui_engine::retained_ui_engine::retained_node_presses_on_space(&surface, node);
                if let Some(event) = ui_event_from_key_action(&action, modifiers, focused_select || space).filter(|_| !app_key) {
                    let commands = semio_renderer_wgpu_ui_engine::retained_ui_engine::dispatch_ui_event(&surface, event, input);
                    self.chrome.chrome_build.note_content_focus_commands(&commands);
                    if self.as_session().retained_keyboard_focus().is_none() {
                        match action {
                            semio_ui_wgpu_input::KeyAction::Escape => self.focus_keyboard_area(&surface, input),
                            semio_ui_wgpu_input::KeyAction::Enter => {
                                self.step_retained_focus(&surface, semio_ui_wgpu_events::FocusMotion::At(node), input);
                            }
                            _ => {}
                        }
                    }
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
        let viewport = self.as_session().retained_keyboard_focus().and_then(|(surface, node)| {
            let target = semio_renderer_wgpu_ui_engine::retained_ui_engine::retained_scene_target(&surface, node)?;
            let owner = window_pane_owner(&target.window_id).unwrap_or(&target.window_id);
            world_camera_scene_owned(self.windows.active_window_id.as_deref(), owner,
                self.dock.mounted_window(self.docs, self.plugins, owner).is_some(),
                target.kind == semio_ui_declaration::ui::SurfaceKind::World3d,
                semio_renderer_wgpu_ui_engine::retained_ui_engine::scene_pointer_target_is_live(&target)).then_some(target)
        });
        if let Some(key) = navigation_key.filter(|key| idle && !modifiers.ctrl && !modifiers.meta && !modifiers.alt && app_binding.is_none() && matches!(*key, "ArrowLeft" | "ArrowRight" | "ArrowUp" | "ArrowDown")) {
            if let Some(target) = viewport.as_ref() {
                let window = window_pane_owner(&target.window_id).unwrap_or(&target.window_id);
                let registered = self.surfaces.world3d_window_ids.get(&target.host_id).map(String::as_str);
                if let Some(state) = self.surfaces.world3d_states.get(&target.host_id).filter(|state| world_camera_host_matches(&target.window_id, registered, &target.surface_id, &state.session.surface_id) && state.session.window_instance_id.as_deref() == Some(window)) {
                    let selection = &state.selection;
                    if selection.selection_interactive && !selection.engaged_everywhere() && !selection.selected_ids.is_empty() && selection.component_ids.is_empty() && !selection.nudge_component_vertices && self.dock.window_declares_action(self.docs, self.plugins, window, "translateSelection") {
                        let ids = selection.nudge_target_ids.clone().unwrap_or_else(|| selection.selected_ids.clone());
                        if ids.is_empty() { return Ok(()); }
                        let Some((session, _)) = self.dock.mounted_window(self.docs, self.plugins, window) else { return Ok(()); };
                        let Some(mount) = self.windows.window_control_mounts.get(window) else { return Ok(()); };
                        let Some(delta) = world_nudge_delta(key, modifiers.shift, selection.nudge_step.unwrap_or(1.0)) else { return Ok(()); };
                        let burst = semio_renderer_wgpu_shell_surfaces::WorldNudgeBurst {
                            witness: semio_renderer_wgpu_shell_surfaces::WorldNudgeWitness { scene: target.clone(), window_id: window.to_owned(), mount: mount.to_owned() },
                            owner: (session.plugin_id.clone(), session.instance_id), controller: session.app.controller_id.clone(),
                            mode: selection.nudge_selection_mode.clone().unwrap_or_else(|| selection.granularity.clone()), ids, delta,
                            due_ms: semio_renderer_wgpu_shell_async::chrome_now_ms() + semio_renderer_wgpu_shell_surfaces::WORLD_NUDGE_BURST_MS,
                        };
                        if self.settle.deferred_actions.push_world_nudge(burst) { self.drain_deferred_actions().await?; }
                        self.settle.owe_settle();
                        return Ok(());
                    }
                }
            }
        }
        if self.settle.deferred_actions.flush_world_nudge() { self.drain_deferred_actions().await?; }
        if let Some(key) = navigation_key.filter(|key| world_camera_key_allowed(key, idle, modifiers.ctrl, modifiers.meta, modifiers.alt, app_binding.is_some(), viewport.is_some())) {
            if let Some(target) = viewport {
                let registered = self.surfaces.world3d_window_ids.get(&target.host_id).map(String::as_str);
                if let Some(state) = self.surfaces.world3d_states.get_mut(&target.host_id).filter(|state| world_camera_host_matches(&target.window_id, registered, &target.surface_id, &state.session.surface_id) && state.session.window_instance_id.as_deref() == self.windows.active_window_id.as_deref()) {
                    let bounds = state.session.bounds;
                    if let Some(intent) = infinite_world::world::world3d_keyboard_navigation(key, modifiers.shift, bounds.x + bounds.w * 0.5, bounds.y + bounds.h * 0.5) {
                        if infinite_world::world::enqueue_world3d_events(&mut state.authority, [intent]).is_ok() {
                            self.settle.owe_settle();
                            return Ok(());
                        }
                    }
                }
            }
        }
        if idle && action == semio_ui_wgpu_input::KeyAction::Escape {
            if let Some(window_id) = self.windows.active_window_id.clone().filter(|id| self.windows.active_utility_for_window(id).is_some()) {
                if let Some((session, _)) = self.dock.utility_owner(&self.docs, &self.plugins, &window_id, None) {
                    let Some(mount) = self.windows.window_control_mounts.get(&window_id) else { return Ok(()); };
                    let owner = (session.plugin_id.clone(), session.instance_id);
                    let descriptor = ActionDescriptor {
                        controller_id: session.app.controller_id.clone(),
                        action: semio_framework::SET_ACTIVE_UTILITY_ACTION_ID.into(),
                        args: semio_renderer_wgpu_host_base::action_args_json!({ "expectedGeneration": self.windows.utility_generation(&window_id), "utilityId": "", "windowId": window_id, "windowMount": mount }),
                    };
                    self.as_actions().dispatch_action_for_owner(descriptor, Some(owner)).await?;
                    return Ok(());
                }
            }
            if let Some(session) = self.dock.input_session(self.docs, self.windows.active_window_id.as_deref(), &self.plugins).filter(|session| session.view_state.active_tool_id.as_deref().is_some_and(|id| !id.is_empty())) {
                let owner = (session.plugin_id.clone(), session.instance_id);
                let descriptor = self.docs.tool_press(session, "");
                self.as_actions().dispatch_action_for_owner(descriptor, Some(owner)).await?;
                return Ok(());
            }
        }
        if idle {
            let shortcut = self.dock.input_session(self.docs, self.windows.active_window_id.as_deref(), &self.plugins).and_then(|session| {
                let mode_id = session.view_state.active_mode_id.as_deref().unwrap_or(&session.app.default_mode_id);
                let tools = semio_framework::resolve_mode_tools(&session.app, mode_id);
                resolve_tool_shortcut_id_v1(tools.iter().map(|tool| (tool.id.as_str(), semio_renderer_wgpu_shell_docs::tool_shortcut_keys(&self.chrome.chrome_build.preferences.keybinding_overrides, &tool.id, tool.keys.as_deref()))), &action, modifiers, false).map(|tool_id| (self.docs.tool_press(session, tool_id), (session.plugin_id.clone(), session.instance_id)))
            });
            if let Some((descriptor, owner)) = shortcut {
                self.as_actions().dispatch_action_for_owner(descriptor, Some(owner)).await?;
                self.as_actions().drain_gesture_bound_work().await;
                self.settle.owe_settle();
                return Ok(());
            }
        }
        if idle {
            if let Some(descriptor) = app_binding {
                if self.dispatch_app_keybinding(descriptor).await? {
                    self.as_actions().drain_gesture_bound_work().await;
                    self.settle.owe_settle();
                    return Ok(());
                }
            }
        }
        if idle {
            if let Some(verb) = shell_edit_verb_for(&action, modifiers) {
                if let Some(session) = self.dock.input_session(self.docs, self.windows.active_window_id.as_deref(), &self.plugins) {
                    let controller_id = session.app.controller_id.clone();
                    let owner = (session.plugin_id.clone(), session.instance_id);
                    debug_log(&format!("[TRACE] wgpu-shell edit chord verb={} controller={controller_id}", verb.action_id()));
                    self.as_actions().dispatch_action_for_owner(ActionDescriptor { controller_id, action: verb.action_id().into(), args: None }, Some(owner)).await?;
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
        let Some((id, _)) = self.input.retained_context_menu_window(x, y) else { return Ok(false) };
        if !self.dock.window_declares_action(&self.docs, &self.plugins, &id, "openVortexSuggestions") { return Ok(false) }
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
    async fn handle_touch_gesture(&mut self, window_id: &str, gesture: semio_framework::ShellTouchGesture, x: f32, y: f32) -> Result<(), String> {
        let Some(session) = self.dock.input_session(self.docs, Some(window_id), &self.plugins) else { return Ok(()) };
        let (plugin_id, controller_id) = (session.plugin_id.clone(), session.app.controller_id.clone());
        let owner = (session.plugin_id.clone(), session.instance_id);
        match self.dock.shell_hooks.handle_touch(&plugin_id, window_id, gesture, f64::from(x), f64::from(y)) {
            semio_framework::ShellKeyOutcome::Consumed => {
                self.settle.owe_settle();
            }
            semio_framework::ShellKeyOutcome::Action { action } => {
                if self.dispatch_app_keybinding_for_window(ActionDescriptor { controller_id, action, args: None }, Some(window_id.to_owned())).await? {
                    self.as_actions().drain_gesture_bound_work().await;
                    self.settle.owe_settle();
                }
            }
            semio_framework::ShellKeyOutcome::Select { domain_id, targets, merge } => {
                let targets = serde_json::to_string(&targets).unwrap_or_else(|_| "[]".to_owned());
                let args = semio_renderer_wgpu_host_base::action_args_json!({ "domainId": domain_id, "targets": targets, "merge": merge, "method": "pick" });
                let mut descriptor = ActionDescriptor { controller_id, action: "interactionSelect".into(), args };
                scope_action_to_window(&mut descriptor, window_id);
                self.as_actions().dispatch_action_for_owner(descriptor, Some(owner)).await?;
                self.settle.owe_settle();
            }
            semio_framework::ShellKeyOutcome::Verb { action, args } => {
                let args = serde_json::to_value(&args).ok().map(semio_framework::DslValue::from);
                let mut descriptor = ActionDescriptor { controller_id, action, args };
                if self.dock.window_declares_action(&self.docs, &self.plugins, window_id, &descriptor.action) {
                    scope_action_to_window(&mut descriptor, window_id);
                }
                self.as_actions().dispatch_action_for_owner(descriptor, Some(owner)).await?;
                self.settle.owe_settle();
            }
            semio_framework::ShellKeyOutcome::Ignored => {}
        }
        Ok(())
    }

    /// ⌨️ One Tab step: to the next control of the focused surface, else one stop along the ring — onto a chrome control
    /// (the accessibility focus the platform adapter and the mirror set, painted as the focus ring), a window's own stop,
    /// or the first (backwards: last) control of a panel, window body or tool-option surface.
    fn advance_keyboard_ring(&mut self, forward: bool, input: &mut InputState<ActionDescriptor>) {
        let inside = self.as_session().retained_keyboard_focus().map(|(surface, _)| surface);
        let motion = if forward { semio_ui_wgpu_events::FocusMotion::Next } else { semio_ui_wgpu_events::FocusMotion::Previous };
        if inside.as_deref().is_some_and(|surface| self.step_retained_focus(surface, motion, input)) {
            return;
        }
        let ring = self.keyboard_stops();
        if ring.is_empty() {
            return;
        }
        let window_stop = |window: &str| ring.iter().position(|stop| matches!(stop, ShellKeyboardStop::Window(_, id) if id == window));
        let current = match (inside.as_deref(), self.input.accessibility_focused_control_id.as_deref()) {
            (Some(surface), _) => ring.iter().position(|stop| matches!(stop, ShellKeyboardStop::Surface(id) if id == surface)),
            (None, Some(key)) => match keyboard_window_stop(key) {
                Some(window) => window_stop(window),
                None => ring.iter().position(|stop| matches!(stop, ShellKeyboardStop::Chrome(control) if control == key)),
            },
            (None, None) => self.windows.active_window_id.as_deref().and_then(window_stop),
        };
        let next = match current {
            Some(index) if forward => (index + 1) % ring.len(),
            Some(index) => (index + ring.len() - 1) % ring.len(),
            None if forward => 0,
            None => ring.len() - 1,
        };
        let owner = match &ring[next] {
            ShellKeyboardStop::Chrome(_) => None,
            ShellKeyboardStop::Window(_, window_id) => Some(window_id.as_str()),
            ShellKeyboardStop::Surface(surface) => Some(window_pane_owner(surface).unwrap_or(surface)),
        };
        if let Some((path, window_id)) = owner.and_then(|owner| ring.iter().find_map(|stop| match stop {
            ShellKeyboardStop::Window(path, id) if id == owner => Some((path, id)),
            _ => None,
        })) {
            self.dock.dock.set_stack_active(path, window_id);
            self.dock.sync_window_focus(window_id);
            self.windows.active_window_id = Some(window_id.clone());
        }
        input.blur_input();
        match &ring[next] {
            ShellKeyboardStop::Chrome(key) => {
                self.chrome.chrome_build.focused_retained_surface = None;
                self.input.accessibility_focused_control_id = Some(key.clone());
            }
            ShellKeyboardStop::Window(_, window_id) => {
                self.chrome.chrome_build.focused_retained_surface = None;
                self.input.accessibility_focused_control_id = Some(keyboard_window_key(window_id));
            }
            ShellKeyboardStop::Surface(surface) => {
                self.input.accessibility_focused_control_id = None;
                self.step_retained_focus(surface, semio_ui_wgpu_events::FocusMotion::Leave, input);
                self.step_retained_focus(surface, motion, input);
            }
        }
    }

    fn keyboard_stops(&mut self) -> Vec<ShellKeyboardStop> {
        let mut panels = self.dock.open_anchors().into_iter().filter_map(|anchor| self.dock.anchor_state(anchor).active_tab().map(|tab| (Some(anchor), tab.to_string()))).collect::<Vec<_>>();
        for leaf in self.docs.shell_owned_panel_leaves(self.windows.active_window_id.as_deref(), &self.chrome, &self.plugins, &self.prefs) {
            if !panels.iter().any(|(_, surface)| *surface == leaf) {
                panels.push((None, leaf));
            }
        }
        let place = |key: &str, rect: Option<[f32; 4]>| {
            if let Some(anchor) = self.dock.panel_tab_anchor(key) {
                return KeyboardPlace::Panel(anchor);
            }
            if let Some(window_id) = dock_tab_select_window_id(key).map(str::to_string).or_else(|| self.dock.window_pane_chip_target(key, &self.docs).map(|(window_id, _)| window_id)) {
                return KeyboardPlace::Window(window_id);
            }
            let Some([x, y, w, h]) = rect else { return KeyboardPlace::Navbar };
            let (x, y) = (x + w * 0.5, y + h * 0.5);
            let canvas = self.dock.dock_canvas_bounds;
            if canvas.h > 0.0 && y >= canvas.y + canvas.h {
                return KeyboardPlace::Footer;
            }
            let body = self.dock.dock_drop_bodies.iter().find(|(path, body, _)| body.contains(x, y) || self.dock.dock_drop_tab_bars.iter().any(|(bar_path, _, bar, _)| bar_path == path && bar.contains(x, y)));
            body.map_or(KeyboardPlace::Navbar, |(_, _, window_id)| KeyboardPlace::Window(window_id.clone()))
        };
        self.dock.keyboard_ring(&self.chrome, place, &panels, semio_renderer_wgpu_ui_engine::retained_ui_engine::retained_surface_has_tab_stop)
    }

    fn step_retained_focus(&mut self, surface: &str, motion: semio_ui_wgpu_events::FocusMotion, input: &mut InputState<ActionDescriptor>) -> bool {
        let (inside, commands) = semio_renderer_wgpu_ui_engine::retained_ui_engine::retained_focus_step(surface, motion, input);
        self.chrome.chrome_build.note_content_focus_commands(&commands);
        inside
    }

    fn focus_keyboard_area(&mut self, surface: &str, input: &mut InputState<ActionDescriptor>) {
        if self.as_session().retained_surface_is_panel(surface) {
            self.chrome.chrome_build.focused_retained_surface = None;
            self.input.accessibility_focused_control_id = Some(surface.to_string());
            return;
        }
        let owner = window_pane_owner(surface).unwrap_or(surface).to_string();
        self.focus_keyboard_canvas(&owner, input);
    }

    fn focus_keyboard_canvas(&mut self, window_id: &str, input: &mut InputState<ActionDescriptor>) {
        let mut order = Vec::new();
        dock_window_order(&self.dock.dock.root, &mut Vec::new(), &mut order);
        let Some((path, _)) = order.into_iter().find(|(_, id)| id == window_id) else { return };
        self.dock.dock.set_stack_active(&path, window_id);
        self.dock.sync_window_focus(window_id);
        self.windows.active_window_id = Some(window_id.to_string());
        input.blur_input();
        self.chrome.chrome_build.focused_retained_surface = None;
        self.input.accessibility_focused_control_id = None;
        if !self.step_retained_focus(window_id, semio_ui_wgpu_events::FocusMotion::Scene, input) {
            self.input.accessibility_focused_control_id = Some(keyboard_window_key(window_id));
        }
    }

    fn escape_keyboard_level(&mut self, input: &mut InputState<ActionDescriptor>) -> bool {
        let focused = self.as_session().retained_keyboard_focus();
        let Some((surface, node)) = focused else {
            let on_panel_tab = self.input.accessibility_focused_control_id.as_deref().is_some_and(|key| self.dock.panel_tab_anchor(key).is_some());
            let Some(window_id) = self.windows.active_window_id.clone().filter(|_| on_panel_tab) else { return false };
            self.focus_keyboard_canvas(&window_id, input);
            return true;
        };
        if semio_renderer_wgpu_ui_engine::retained_ui_engine::retained_scene_target(&surface, node).is_some() || semio_renderer_wgpu_ui_engine::retained_ui_engine::retained_escape_holds(&surface) {
            return false;
        }
        let commands = semio_renderer_wgpu_ui_engine::retained_ui_engine::dispatch_ui_event(&surface, semio_ui_wgpu_events::UiEvent::KeyDown { key: "Escape".into(), modifiers: Default::default() }, input);
        self.chrome.chrome_build.note_content_focus_commands(&commands);
        if !self.step_retained_focus(&surface, semio_ui_wgpu_events::FocusMotion::Back(node), input) {
            self.step_retained_focus(&surface, semio_ui_wgpu_events::FocusMotion::Leave, input);
            self.focus_keyboard_area(&surface, input);
        }
        true
    }
}

//#endregion ShellInput

/// 🎯️ The focused native viewport may clear its retained selection only while idle.
fn world_selection_escape(state: &infinite_world::world::World3dState, modifiers: &PointerModifiers) -> Option<ActionDescriptor> {
    let selection = &state.selection;
    let utility = &state.session.active_utility;
    if modifiers.ctrl || modifiers.meta || modifiers.alt || modifiers.shift
        || !selection.selection_interactive || selection.engagement_session_active
        || selection.engagement_gesture || selection.engagement_cycle
        || (!utility.is_empty() && !utility.starts_with("select"))
        || (selection.selected_ids.is_empty() && selection.component_ids.is_empty())
    {
        return None;
    }
    let (action, args) = if state.session.bound_domain_id.is_some() {
        ("clearSelection", None)
    } else {
        ("worldPick", semio_renderer_wgpu_host_base::action_args_json!({ "granularity": selection.granularity.as_str(), "id": null, "merge": "replace" }))
    };
    Some(ActionDescriptor { controller_id: state.session.controller_id.clone(), action: action.to_owned(), args })
}

#[cfg(test)]
#[test]
fn idle_world_selection_escape_matches_the_renderer_fixture() {
    let fixtures: Vec<Value> = serde_json::from_str(include_str!("../../../../../../../🌐️World3dHost/🧪️tests/🧫️fixtures/selection-escape.json")).unwrap();
    for row in fixtures {
        let mut state = infinite_world::world::World3dState::new("world".into(), "controller".into());
        state.session.bound_domain_id = row["domainId"].as_str().map(str::to_owned);
        state.session.active_utility = "select".into();
        state.selection.granularity = "object".into();
        if row["selected"] == true { state.selection.selected_ids.push("object".into()); }
        if row["components"] == true { state.selection.component_ids.push("face".into()); }
        state.selection.engagement_gesture = row["running"] == true;
        state.selection.engagement_cycle = row["cycle"] == true;
        state.selection.selection_interactive = row["passive"] != true;
        let modifiers = PointerModifiers { ctrl: row["modified"] == true, ..Default::default() };
        let result = world_selection_escape(&state, &modifiers);
        assert_eq!(result.as_ref().map(|descriptor| descriptor.action.as_str()), row["expected"].as_str(), "{}", row["name"]);
        if let Some(args) = result.and_then(|descriptor| descriptor.args) {
            assert_eq!(args.get("merge").and_then(|value| value.as_str()), Some("replace"));
            assert!(matches!(args.get("id"), Some(DslValue::Null)));
        }
    }
}
