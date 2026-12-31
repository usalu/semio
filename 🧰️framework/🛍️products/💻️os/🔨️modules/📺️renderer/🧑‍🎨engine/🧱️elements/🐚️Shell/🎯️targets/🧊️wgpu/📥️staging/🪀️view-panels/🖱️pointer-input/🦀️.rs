//! 🪀️ `shell-view-panels` staging of `pointer-input`: RENDERER-WP4 steps S0 and T1, the part of the former chunk that plan Appendix B and C (re-homed by the call graph) assign to this crate.
//!
//! Members of tier-1 crates are methods of their component struct with the lower components as parameters; use-case members stay `impl ShellState` and address the components as `self.<component>.<field>`; a private item that crossed a module boundary was widened to `pub(super)`.

use super::*;

/// 🔎️ A panel Find request remains valid only while its owner and selected dock leaf remain current.
fn panel_find_current_v1(owner: bool, generation: bool, tab: bool, before_deadline: bool) -> bool {
    owner && generation && tab && before_deadline
}

//#region ShellInput
impl<'ctx> PanelsViewCtx<'ctx> {
    //#region 🎯️RetainedPointerRouting
    /// 🏁️ Promotes one GPU-accepted frame's complete input authority in one runtime lock. The chrome's
    /// accessibility publication is replaced (and its generation advanced) only when its projection
    /// changed, so the mirror's addresses stay valid across frames that present the same chrome.
    ///
    /// ♿️ The chrome's accessible names ride the SAME promotion as its hit registry (packet W15d)
    /// — a production path, not a diagnostics one, so an assistive technology reads the chrome
    /// whether or not `SEMIO_RUNTIME_DIAGNOSTICS` is armed.
    pub fn acknowledge_presented_input(&mut self, input: &mut InputState<ActionDescriptor>, witness: PresentedInputCandidateWitness) -> bool {
        if !self.input.presented_input_candidate_matches(witness) {
            return false;
        }
        if !semio_renderer_wgpu_ui_engine_dump::chrome_ledger::acknowledge_presented_input(witness.0) {
            return false;
        }
        semio_renderer_wgpu_scene_feeds::acknowledge_host_temporal_candidates(witness.0);
        semio_renderer_wgpu_scene_feeds::acknowledge_table_stepper_accessibility_candidates(witness.0);
        semio_renderer_wgpu_scene_feeds::acknowledge_table_editable_text_accessibility_candidates(witness.0);
        semio_renderer_wgpu_scene_feeds::acknowledge_table_button_accessibility_candidates(witness.0);
        semio_renderer_wgpu_scene_feeds::acknowledge_vfs_accessibility_candidates(witness.0);
        semio_renderer_wgpu_scene_feeds::acknowledge_block_list_accessibility_candidates(witness.0);
        semio_renderer_wgpu_scene_feeds::acknowledge_event_feed_accessibility_candidates(witness.0);
        semio_renderer_wgpu_scene_feeds::acknowledge_world3d_accessibility_candidates(witness.0);
        semio_renderer_wgpu_scene_feeds::acknowledge_graph_timeline_accessibility_candidates(witness.0);
        std::mem::swap(&mut self.input.retained_hit_windows, &mut self.input.retained_hit_windows_staging);
        std::mem::swap(&mut self.input.retained_scene_hits, &mut self.input.retained_scene_hits_staging);
        std::mem::swap(&mut self.input.widget_maps, &mut self.input.widget_maps_staging);
        std::mem::swap(&mut self.input.presented_input_geometry, &mut self.input.presented_input_geometry_staging);
        input.publish_hits();
        self.input.presented_input_epoch = witness.0;
        self.input.presented_input_candidate = None;
        semio_renderer_wgpu_ui_engine_dump::chrome_ledger::publish_accessibility_visible_documents();
        self.input.resolve_time_travel_focus(input, &mut self.chrome, &mut self.history);
        if let Some(mut pending) = self.input.pending_app_find_focus.take() {
            let owner = (pending.plugin_id.clone(), pending.instance_id);
            let focused = self.windows.active_window_id.as_deref();
            let session = self.docs.input_session(focused, &self.plugins);
            let window = if focused == Some("spawned") { session.and_then(|session| session.view_state.window_id.as_deref()) } else { focused };
            let current = window == Some(pending.window_id.as_str())
                && self.windows.window_control_mounts.accepts(&pending.window_id, Some(&pending.window_mount))
                && session.is_some_and(|session| session.plugin_id == pending.plugin_id && session.app.id == pending.app_id && session.instance_id == pending.instance_id && session.view_state.active_tool_id.as_deref() == Some(pending.tool_id.as_str()))
                && self.docs.app_document_identities.generation(&owner) == pending.document_generation
                && chrome_now_ms() <= pending.deadline;
            let input_id = self.windows.window_engagements.get(&pending.window_id).and_then(|engagement| engagement.input.as_ref())
                .filter(|input| !input.disabled.unwrap_or(false))
                .and_then(|input| input.id.as_deref())
                .filter(|id| id.starts_with(&pending.input_prefix))
                .map(str::to_owned);
            let same_input = pending.input_id.as_ref().is_none_or(|id| input_id.as_ref() == Some(id));
            let same_request = pending.key.as_ref().is_none_or(|key| self.input.pending_action_line_focus.as_ref().is_some_and(|(active, _)| active == key));
            if current && same_input && same_request {
                if pending.key.is_none() {
                    if let Some(input_id) = input_id {
                        if self.windows.window_search_folded(&pending.window_id) {
                            let opened = self.dock.toggle_window_pane_chip(&pending.window_id, WindowPaneChip::Search, self.surfaces, self.docs, self.windows, self.prefs.locale_id == "de");
                            if opened.is_ok() { let _ = self.as_window_actions().republish_window_action_panes(); }
                        }
                        if !self.windows.window_search_folded(&pending.window_id) {
                            let key = format!("{}/{}", window_search_surface_id(&pending.window_id), input_id);
                            self.input.pending_action_line_focus = Some((key.clone(), pending.deadline));
                            pending.key = Some(key);
                            pending.input_id = Some(input_id);
                        }
                    }
                }
                self.input.pending_app_find_focus = Some(pending);
                self.settle.owe_settle();
            } else if pending.key.as_ref().is_some_and(|key| self.input.pending_action_line_focus.as_ref().is_some_and(|(active, _)| active == key)) {
                self.input.pending_action_line_focus = None;
            }
        }
        if let Some(pending) = self.input.pending_panel_find_focus.take() {
            let owner = (pending.plugin_id.clone(), pending.instance_id);
            let current = panel_find_current_v1(
                self.docs.input_session(self.windows.active_window_id.as_deref(), &self.plugins)
                    .is_some_and(|session| session.plugin_id == pending.plugin_id && session.app.id == pending.app_id && session.instance_id == pending.instance_id),
                self.docs.app_document_identities.generation(&owner) == pending.document_generation,
                self.dock.dock_tabs.locate(&pending.tab_id).is_some_and(|(anchor, _)| {
                    let state = self.dock.anchor_state(anchor);
                    anchor.as_str() == pending.anchor && self.dock.anchor_open(anchor) && state.active_tab() == Some(pending.tab_id.as_str())
                }),
                chrome_now_ms() <= pending.deadline,
            );
            if current {
                let target = semio_renderer_wgpu_ui_engine_dump::chrome_ledger::visible_retained_accessibility_target_in_window(&pending.tab_id, &pending.field_key);
                if !target.is_some_and(|target| self.input.focus_retained_accessibility_target(&target, input, &mut self.chrome)) {
                    self.input.pending_panel_find_focus = Some(pending);
                    self.settle.owe_settle();
                }
            }
        }
        self.input.resolve_action_line_focus(input, &mut self.chrome);
        if self.input.pending_action_line_focus.is_none() && self.input.pending_app_find_focus.as_ref().is_some_and(|pending| pending.key.is_some()) {
            self.input.pending_app_find_focus = None;
        }
        let chrome_accessibility = self.chrome_accessibility_nodes(input.hits());
        let focus_changed = self.chrome.presented_chrome_accessibility.iter_mut().zip(&chrome_accessibility).fold(false, |changed, (previous, current)| {
            let focus_changed = previous.focused != current.focused;
            previous.focused = current.focused;
            changed || focus_changed
        });
        let authority_changed = self.chrome.presented_chrome_accessibility_generation == 0 || chrome_accessibility != self.chrome.presented_chrome_accessibility;
        if authority_changed {
            self.chrome.presented_chrome_accessibility = chrome_accessibility;
            self.chrome.presented_chrome_accessibility_generation = witness.0;
        }
        if authority_changed || focus_changed {
            semio_renderer_wgpu_ui_engine_dump::chrome_ledger::note_chrome_accessibility(self.chrome.presented_chrome_accessibility_generation, self.chrome.presented_chrome_accessibility.clone());
        }
        semio_renderer_wgpu_ui_engine_dump::chrome_ledger::note_chrome_hit_registry(input.hits(), &self.input.retained_hit_windows);
        semio_renderer_wgpu_ui_engine_dump::chrome_ledger::note_chrome_surfaces(&self.input.chrome_surface_census(&self.chrome, &self.dock));
        #[cfg(not(target_arch = "wasm32"))]
        semio_renderer_wgpu_native_platform::native_accessibility::publish_native_accessibility(semio_renderer_wgpu_native_platform::native_accessibility::NativeAccessibilityPublication { title: semio_renderer_wgpu_host_base::boot_window_title(), windows: semio_renderer_wgpu_ui_engine_dump::chrome_ledger::native_accessibility_windows() });
        true
    }

    #[cfg(any(test, feature = "testkit"))]
    pub fn publish_retained_hit_registry(&mut self, input: &mut InputState<ActionDescriptor>) {
        self.publish_retained_input_for_test(input, &Theme::default());
    }

    #[cfg(any(test, feature = "testkit"))]
    pub fn publish_retained_input_for_test(&mut self, input: &mut InputState<ActionDescriptor>, theme: &Theme) {
        let witness = self.as_chrome_view().seal_presented_input_candidate(theme).expect("test input candidate witness");
        assert!(self.acknowledge_presented_input(input, witness));
    }
    //#endregion 🎯️RetainedPointerRouting
}

//#endregion ShellInput

