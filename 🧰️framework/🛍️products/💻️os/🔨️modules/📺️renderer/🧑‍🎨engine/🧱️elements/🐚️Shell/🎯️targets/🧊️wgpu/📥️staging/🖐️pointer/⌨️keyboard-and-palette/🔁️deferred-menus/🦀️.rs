//! 🔁️ Deferred actions and menus: the deferred action flush, the ui chain settling, the settle pump steps, the owed refresh and the context menu. See [`super`].

use super::*;

fn world_nudge_delivery_allowed(interactive: bool, tool_owns: bool) -> bool {
    interactive && !tool_owns
}

#[cfg(test)]
mod world_nudge_delivery_tests {
    use super::*;
    #[test]
    fn current_tool_and_interactivity_can_cancel_a_pending_move() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️nudge-delivery.json")).unwrap();
        for row in fixture["cases"].as_array().unwrap() {
            assert_eq!(world_nudge_delivery_allowed(row["interactive"].as_bool().unwrap(), row["toolOwns"].as_bool().unwrap()), row["allowed"].as_bool().unwrap(), "{row}");
        }
    }
}

//#region ShellInput
/// 🔁️ The deferred action flush, the ui chain, the settle pump steps and the owed refresh of the Shell.
#[allow(async_fn_in_trait)]
pub trait PointerDeferred {
    /// 🔁️ Drains the deferred halves AND re-enters the window bodies until nothing new is armed.
    ///
    /// ⚖️ A guest's preview job is driven by its own window render, so a chain has THREE halves, not
    /// two: the actions an effect deferred, the extension calls those actions asked for, and the
    /// RENDER that turns a settled answer into the next `flowEvalTick`. Draining only the first two
    /// parks the chain the moment the work one render armed quiesces — `meshingFaces 6/8` on 6118.
    /// React converges because a mutation re-renders the shell; this is that, bounded
    /// (`SHELL_SETTLE_ROUNDS`) and reentrancy-guarded so a nested flush stays a plain drain.
    async fn flush_deferred_actions(&mut self) -> Result<(), String>;

    /// ♻️ One settle round = drain everything armed, then re-enter the window bodies ONCE. A round
    /// whose drain executed nothing is the fixed point: no render can arm what no work produced, so
    /// the loop stops without spending a refresh (which is also why a bare pointer move, whose flush
    /// executes nothing, never pays for one).
    ///
    /// 🐢️ The round's own pass asks for NOTHING of its own: every action it drained already
    /// declared what it dirtied (`owe_refresh`), and a round whose work dirtied nothing is a
    /// round that owes no render. This used to be an unconditional whole-shell refresh — the
    /// dominant half of the 116-of-137 `patched=0` renders per converging edit
    /// (ticket 26/09/09/PROCEDURAL-3D-END-TO-END, `📓️wgpu-edit-convergence-perf-2026-09-14.md` §7).
    async fn settle_ui_chain(&mut self) -> Result<(), String>;

    /// 🪟️ The one place every activation site converges, whoever wrote `active_window_id` — a dock
    /// tab select, a retained body press, a pane chip, a palette `window:` row or a keybinding's
    /// own owner activation. React reaches the same point through `Mode`'s single
    /// `onActiveWindowChange` callback; this renderer has no such callback, so the change is
    /// WITNESSED here rather than announced by each writer (see `arm_window_activation_note`).
    ///
    /// 🔁️ ONE convergence loop for the two halves of a guest chain: the actions an effect
    /// deferred, and the extension calls those actions asked for. An answer commonly arms the next
    /// hop (`flowEvalTick` → evaluate → `flowEvalResolve` → tessellate → `flowTessellateResolve`),
    /// so draining either half once leaves the chain parked — which is exactly what a single-pass
    /// flush plus a detached extension task did (ticket 26/09/09/PROCEDURAL-3D-END-TO-END).
    ///
    /// 🧯 One program action's failure is that action's failure, never the shell's: React's
    /// `applyHostEffects` logs a dropped dispatch and carries on, and this loop runs inside
    /// `settle_boot`, where a propagated error aborted the whole boot
    /// (ticket 26/09/09/PROCEDURAL-3D-END-TO-END).
    async fn drain_deferred_actions(&mut self) -> Result<usize, String>;

    /// 🚪️ Answers the host window's lifecycle notes. It publishes React's unload predicate to the host, holds a requested close the way React's `requestCloseDocument` does (wait up to ten seconds for the store to acknowledge, then ask before discarding, Cancel keeps the document), and turns every OS file dropped onto the window into the Open File action Open File's own picker would have answered.
    async fn drain_host_window_lifecycle(&mut self) -> usize;
    async fn begin_drop_pick(&mut self, owner: &(String, u32), controller_id: &str) -> Result<Option<String>, String>;
    async fn admit_pick(&mut self, owner: &(String, u32), controller_id: &str, sequence: &str) -> Result<(), String>;
    #[cfg(not(target_arch = "wasm32"))]
    async fn drain_guarded_file_opens(&mut self) -> usize;
    #[cfg(not(target_arch = "wasm32"))]
    fn submit_native_import_drop(
        &mut self, path: std::path::PathBuf, owner: (String, u32), controller_id: String,
        port: semio_framework::FileDropPort, guard: Option<(&str, semio_renderer_wgpu_shell_doc_open::NativePickWitness)>,
    );

    #[cfg(target_arch = "wasm32")]
    async fn drain_guarded_browser_picks(&mut self) -> usize;

    /// 🎯️ The controller and import command that take a dropped file: those of the app under the drop, or of the active window when the platform reports no point; `None` leaves the file to Open File.
    fn file_drop_target(&self, name: &str, mime: &str, at: Option<[f32; 2]>) -> Option<((String, u32), String, semio_framework::FileDropPort)>;

    /// 🚪️ React's `DocumentCloseDialog`: while it waits only Cancel is offered; once it asks, "Keep editing" (focused, Escape, veil click) and "Close and discard", with the typed save failure after the question.
    fn open_close_dialog(&mut self, saving: bool);

    /// 🫀️ Whether the frame loop owes this shell a settle step. Derived, never a latch alone: armed
    /// work, an owed refresh scope and a producer that reports `computing` each keep the pump running
    /// on their own, so a step that forgot to re-arm cannot silently park a live chain.
    ///
    /// ⚠️ A synchronous flush (`flush_deferred_actions`, still the door a native/winit host and the
    /// tests use) owns the chain while it runs; the pump stands aside rather than crossing into the
    /// same guest from two places.
    ///
    /// 🏁️ A producer the watchdog has stood down from is NOT "computing" as far as the frame loop
    /// is concerned: its witness is frozen, crossings were measured not to move it, and believing
    /// its own flag would pin the host at one settle step per frame forever — which the served
    /// generation3d preview does, publishing `computing:true` on every sample of a 140 s window in
    /// which nothing evaluated at all (`📓️wgpu-progress-visibility-2026-09-14.md` §3.1).
    fn settle_pump_pending(&self) -> bool;

    /// 🫀️ ONE settle step, and the whole of what the frame loop asks of this shell per frame.
    ///
    /// The order is the lane's own law: a topology refresh that publishes a new window body first,
    /// then armed work, and a crossing only when nothing is armed. Ordinary work still takes the
    /// refresh pass it owed and stops there — the next frame takes the next step, which is what lets
    /// the chrome, the GPU present and the status pill stay live through a convergence that used to
    /// run to a fixed point inside `boot_shell`.
    ///
    /// A step that found nothing armed is the interesting one: the guest is off computing, and on this
    /// renderer a background solve only advances on a host crossing, so the step spends exactly one —
    /// scoped to the window bodies whose producers report `computing`, never the whole shell. That is
    /// what pays for [`Self::refresh_ui`] honouring `UiDirtyScope` without withdrawing compute from a
    /// solve the UI has nothing to do with.
    ///
    /// 🩺️ One line per CLASS transition plus a heartbeat, never one per step: `Drained` and
    /// `Crossed` alternate every frame of a converging edit and a line apiece would bury the
    /// console the probes read.
    async fn settle_pump_step(&mut self) -> ShellSettleStep;

    /// 🪟️ The first body of a newly created window is a prerequisite for its own journal note.
    /// Once a cohort refresh releases any ready peer, that peer dispatches before the next retry
    /// refresh; an unrelated refusing body cannot head-of-line block its acknowledged transfer.
    async fn settle_pump_step_inner(&mut self) -> ShellSettleStep;

    /// 🖼️ The settle lane's owed refresh without holding the shell across a guest turn: the first step
    /// hands every guest read the owed scope names — its bodies and its reserved sections — to one detached
    /// read ([`render_refresh_detached`]) and returns; a later step, once they answered, runs the refresh
    /// with those documents ([`Self::refresh_ui_rendered`]), which then only applies them. Before, the
    /// whole refresh ran inside one step: every read held the frame build — 3.5 s per full refresh of a
    /// block2d session in a debug build, then still ~0.75 s for the three section reads alone (ticket
    /// 26/09/23 slice WG8).
    async fn advance_owed_refresh(&mut self);
    fn focused_tool_measures_owed(&self) -> bool;

    /// 🎣️ One frame of the suggestion menus: opens the floating popup an owned non-submenu record asks for, releases a search or popup once its menu is gone, lists the candidates the guest has published since, and answers the hovered row with its preview.
    async fn sync_suggestion_submenu(&mut self);
}

impl<'ctx> PointerDeferred for PointerCtx<'ctx> {
    /// 🔁️ Drains the deferred halves AND re-enters the window bodies until nothing new is armed.
    ///
    /// ⚖️ A guest's preview job is driven by its own window render, so a chain has THREE halves, not
    /// two: the actions an effect deferred, the extension calls those actions asked for, and the
    /// RENDER that turns a settled answer into the next `flowEvalTick`. Draining only the first two
    /// parks the chain the moment the work one render armed quiesces — `meshingFaces 6/8` on 6118.
    /// React converges because a mutation re-renders the shell; this is that, bounded
    /// (`SHELL_SETTLE_ROUNDS`) and reentrancy-guarded so a nested flush stays a plain drain.
    async fn flush_deferred_actions(&mut self) -> Result<(), String> {
        if self.settle.settling {
            self.drain_deferred_actions().await?;
            return Ok(());
        }
        self.settle.settling = true;
        let result = self.settle_ui_chain().await;
        self.settle.settling = false;
        result
    }

    /// ♻️ One settle round = drain everything armed, then re-enter the window bodies ONCE. A round
    /// whose drain executed nothing is the fixed point: no render can arm what no work produced, so
    /// the loop stops without spending a refresh (which is also why a bare pointer move, whose flush
    /// executes nothing, never pays for one).
    ///
    /// 🐢️ The round's own pass asks for NOTHING of its own: every action it drained already
    /// declared what it dirtied (`owe_refresh`), and a round whose work dirtied nothing is a
    /// round that owes no render. This used to be an unconditional whole-shell refresh — the
    /// dominant half of the 116-of-137 `patched=0` renders per converging edit
    /// (ticket 26/09/09/PROCEDURAL-3D-END-TO-END, `📓️wgpu-edit-convergence-perf-2026-09-14.md` §7).
    async fn settle_ui_chain(&mut self) -> Result<(), String> {
        for round in 0..SHELL_SETTLE_ROUNDS {
            let worked = self.drain_deferred_actions().await?;
            if worked == 0 {
                if round > 0 {
                    debug_log(&format!("[TRACE] wgpu-shell ui chain settled after {round} round(s){}", resident_census()));
                }
                return Ok(());
            }
            if self.docs.session.is_none() {
                return Ok(());
            }
            self.as_window_actions().refresh_ui(UiDirtyScope::None).await?;
        }
        debug_log(&format!("[TRACE] wgpu-shell ui chain exhausted {SHELL_SETTLE_ROUNDS} settle round(s) with {} action(s) left", self.settle.deferred_actions.len()));
        self.drain_deferred_actions().await?;
        Ok(())
    }

    /// 🪟️ The one place every activation site converges, whoever wrote `active_window_id` — a dock
    /// tab select, a retained body press, a pane chip, a palette `window:` row or a keybinding's
    /// own owner activation. React reaches the same point through `Mode`'s single
    /// `onActiveWindowChange` callback; this renderer has no such callback, so the change is
    /// WITNESSED here rather than announced by each writer (see `arm_window_activation_note`).
    ///
    /// 🔁️ ONE convergence loop for the two halves of a guest chain: the actions an effect
    /// deferred, and the extension calls those actions asked for. An answer commonly arms the next
    /// hop (`flowEvalTick` → evaluate → `flowEvalResolve` → tessellate → `flowTessellateResolve`),
    /// so draining either half once leaves the chain parked — which is exactly what a single-pass
    /// flush plus a detached extension task did (ticket 26/09/09/PROCEDURAL-3D-END-TO-END).
    ///
    /// 🧯 One program action's failure is that action's failure, never the shell's: React's
    /// `applyHostEffects` logs a dropped dispatch and carries on, and this loop runs inside
    /// `settle_boot`, where a propagated error aborted the whole boot
    /// (ticket 26/09/09/PROCEDURAL-3D-END-TO-END).
    async fn drain_deferred_actions(&mut self) -> Result<usize, String> {
        #[cfg(target_arch = "wasm32")]
        let picker_started = self.opening.submit_pending_file_opens(&mut self.settle);
        #[cfg(not(target_arch = "wasm32"))]
        let picker_started = 0;
        self.sync_suggestion_submenu().await;
        self.as_window_actions().arm_window_activation_note();
        self.as_session().arm_window_blur_host_event();
        if self.as_window_actions().arm_host_window_blur() {
            semio_renderer_wgpu_scene_state::set_canvas_space_held(false);
            semio_renderer_wgpu_scene_state::request_all_canvas_pointer_gesture_cancels();
        }
        #[cfg(not(target_arch = "wasm32"))]
        let guarded = self.drain_guarded_file_opens().await;
        let answered = usize::from(self.as_session().poll_shell_io());
        #[cfg(target_arch = "wasm32")]
        let guarded = self.drain_guarded_browser_picks().await;
        let answered = answered.saturating_add(guarded).saturating_add(picker_started);
        let mut worked = answered.saturating_add(self.drain_host_window_lifecycle().await).saturating_add(self.step_import_transfers().await);
        if let Some(close) = self.settle.deferred_window_closes.pop_front() {
            worked += 1;
            if self.as_actions().dispatch_dock_window_retirement(&close).await {
                self.as_session().commit_dock_window_close(&close.window_id, &close.control_id);
            }
        }
        let store_changed = semio_renderer_wgpu_shell_window_actions::take_host_extension_store_change();
        #[cfg(not(target_arch = "wasm32"))]
        {
            let mut protected = std::collections::BTreeSet::new();
            if let Some(session) = self.docs.session.as_ref() { protected.insert(session.plugin_id.clone()); }
            if let Some(session) = self.docs.spawned_session.as_ref() { protected.insert(session.plugin_id.clone()); }
            if let Some(opening) = self.opening.document_opening.as_ref().filter(|opening| opening.running()) { protected.insert(opening.plugin_id.clone()); }
            if let Some(actors) = self.opening.runtime_actors.as_ref() { protected.extend(actors.iter().filter(|actor| actor.resident).map(|actor| actor.plugin_id.clone())); }
            if !self.opening.import_transfers.is_empty() { protected.extend(self.plugins.plugins.iter().map(|entry| entry.plugin_id.clone())); }
            protected.extend(self.plugins.pending_extension_invocations.iter().map(|invocation| invocation.extension_id.clone()));
            protected.extend(self.plugins.draining_native_extension_invocations.iter().cloned());
            for entry in &self.plugins.plugins { protected.extend(entry.manifest.dependencies.iter().map(|dependency| dependency.plugin_id.clone())); }
            let group_active = self.plugins.native_reload.is_some() || self.plugins.native_group_catalog_load.is_some();
            if group_active {
                if self.plugins.native_store_refresh.take().is_some() { self.plugins.deferred_native_store_refresh = true; }
                self.plugins.deferred_native_store_refresh |= store_changed;
            } else if self.plugins.native_store_refresh.is_some() {
                self.plugins.deferred_native_store_refresh |= store_changed;
            } else {
                let gate_matches = if !store_changed && self.plugins.deferred_native_store_refresh && self.plugins.native_store_refresh_gate.as_ref() == Some(&protected) {
                    self.plugins.native_store_refresh_gate_residents.len() == self.plugins.plugins.len() && self.plugins.native_store_refresh_gate_residents.iter().zip(&self.plugins.plugins).all(|(old, current)| semio_renderer_wgpu_shell_plugins::native_store_resident_fingerprint_matches(old, &current.plugin_id, current.package_id.as_deref(), current.component_sha256.as_deref(), &current.manifest))
                } else { false };
                if semio_renderer_wgpu_shell_plugins::native_store_refresh_should_run(store_changed, self.plugins.deferred_native_store_refresh, gate_matches) {
                    self.plugins.deferred_native_store_refresh = false;
                    self.plugins.native_store_refresh_gate = None;
                    self.plugins.native_store_refresh_gate_residents.clear();
                    worked = worked.saturating_add(1);
                    if let Err(error) = self.plugins.begin_native_store_refresh() { debug_log(&format!("[TRACE] extension Store refresh refused: {error}")); }
                }
            }
            if !group_active {
                match self.plugins.poll_native_store_refresh(self.prefs.active_terminology(), self.prefs.active_locale(), &protected) {
                    Ok(Some(changed)) => {
                        worked = worked.saturating_add(1);
                        if changed {
                            self.as_session().sync_dock_tabs();
                            self.settle.owe_refresh(UiDirtyScope::Full);
                            self.as_window_actions().push_contributions().await?;
                        }
                    }
                    Ok(None) => {}
                    Err(error) => { worked = worked.saturating_add(1); debug_log(&format!("[TRACE] extension Store refresh refused: {error}")); }
                }
            }
        }
        #[cfg(target_arch = "wasm32")]
        {
            let mut protected = match semio_renderer_wgpu_program_bridge::js_active_store_owners() {
                Ok(owners) => owners,
                Err(_) => self.plugins.extensions.iter().filter(|entry| entry.program.is_some()).map(|entry| entry.record.extension_id.clone()).collect(),
            };
            if let Some(session) = self.docs.session.as_ref() { protected.insert(session.plugin_id.clone()); }
            if let Some(session) = self.docs.spawned_session.as_ref() { protected.insert(session.plugin_id.clone()); }
            if let Some(opening) = self.opening.document_opening.as_ref().filter(|opening| opening.running()) { protected.insert(opening.plugin_id.clone()); }
            if !self.opening.import_transfers.is_empty() { protected.extend(self.plugins.plugins.iter().map(|entry| entry.plugin_id.clone())); }
            protected.extend(self.plugins.pending_extension_invocations.iter().map(|invocation| invocation.extension_id.clone()));
            let group_active = self.plugins.browser_reload.is_some() || self.plugins.plugin_install.as_ref().is_some_and(|install| matches!(install.phase, semio_renderer_wgpu_shell_plugins::ShellPluginInstallPhase::Resolving | semio_renderer_wgpu_shell_plugins::ShellPluginInstallPhase::Loading));
            if group_active {
                if self.plugins.browser_store_refresh.take().is_some() { self.plugins.deferred_browser_store_refresh = true; }
                if store_changed {
                    self.plugins.deferred_browser_store_refresh = true;
                    self.plugins.browser_store_refresh_gate = None;
                    worked = worked.saturating_add(1);
                    let _ = semio_renderer_wgpu_shell_surfaces::ShellDetached::spawn_waking(async {
                        let result = async {
                            let roster = semio_renderer_wgpu_program_bridge::read_js_extension_store_roster().await?;
                            semio_renderer_wgpu_shell_plugins::PluginState::sync_browser_extension_authority(&roster).map(|_| ())
                        }.await;
                        if let Err(error) = result { debug_log(&format!("[TRACE] extension Store authority refresh refused: {error}")); }
                    });
                }
            } else {
                if store_changed && self.plugins.browser_store_refresh.take().is_some() { self.plugins.deferred_browser_store_refresh = true; }
                let gate_matches = self.plugins.browser_store_refresh_gate.as_ref() == Some(&protected)
                    && self.plugins.browser_store_refresh_gate_residents.len() == self.plugins.plugins.len()
                    && self.plugins.browser_store_refresh_gate_residents.iter().zip(&self.plugins.plugins).all(|(old, current)| old.0 == current.plugin_id && old.1 == current.manifest);
                if self.plugins.browser_store_refresh.is_none() && semio_renderer_wgpu_shell_plugins::browser_store_refresh_should_run(store_changed, self.plugins.deferred_browser_store_refresh, gate_matches) {
                    self.plugins.deferred_browser_store_refresh = false;
                    self.plugins.browser_store_refresh_gate = None;
                    self.plugins.browser_store_refresh_gate_residents.clear();
                    worked = worked.saturating_add(1);
                    self.plugins.begin_browser_store_refresh();
                }
                match self.plugins.poll_browser_store_refresh(self.prefs.active_terminology(), self.prefs.active_locale(), &protected) {
                    Ok(Some((changed, failures, deferred))) => {
                        worked = worked.saturating_add(1);
                        self.plugins.deferred_browser_store_refresh = deferred;
                        if deferred && !changed && !failures.iter().any(|failure| failure.contains("extension-store.owner-active") || failure.contains("extension-store.roster-changed")) {
                            self.plugins.browser_store_refresh_gate = Some(protected);
                            self.plugins.browser_store_refresh_gate_residents = self.plugins.plugins.iter().map(|entry| (entry.plugin_id.clone(), entry.manifest.clone())).collect();
                        }
                        for failure in failures { debug_log(&format!("[TRACE] extension Store reconciliation: {failure}")); }
                        if changed {
                            self.as_session().sync_dock_tabs();
                            self.settle.owe_refresh(UiDirtyScope::Full);
                            self.as_window_actions().push_contributions().await?;
                        }
                    }
                    Ok(None) => {}
                    Err(error) => { worked = worked.saturating_add(1); debug_log(&format!("[TRACE] extension Store refresh refused: {error}")); }
                }
            }
        }
        for (gesture, x, y) in std::mem::take(&mut self.settle.touch_gestures) {
            worked = worked.saturating_add(1);
            if let Err(error) = self.handle_touch_gesture(gesture, x, y).await {
                debug_log(&format!("[TRACE] wgpu-shell touch gesture failed: {error}"));
            }
        }
        for (x, y) in std::mem::take(&mut self.settle.context_holds) {
            worked = worked.saturating_add(1);
            self.open_context_menu(x, y, None).await;
        }
        for (x, y) in std::mem::take(&mut self.settle.suggestion_holds) {
            worked = worked.saturating_add(1);
            if let Err(error) = self.open_world3d_suggestions_at(x, y).await {
                debug_log(&format!("[TRACE] wgpu-shell vortex suggestions failed: {error}"));
            }
        }
        self.settle.deferred_actions.promote_due(semio_renderer_wgpu_shell_async::chrome_now_ms());
        for _ in 0..SHELL_DEFERRED_CHAIN_ROUNDS {
            let actions = self.settle.deferred_actions.take_ready();
            let invocations = std::mem::take(&mut self.plugins.pending_extension_invocations);
            #[cfg(not(target_arch = "wasm32"))]
            { self.plugins.draining_native_extension_invocations = invocations.iter().map(|invocation| invocation.extension_id.clone()).collect(); }
            #[cfg(target_arch = "wasm32")]
            let file_opens = self.opening.submit_pending_file_opens(&mut self.settle);
            #[cfg(not(target_arch = "wasm32"))]
            let file_opens = 0;
            if actions.is_empty() && invocations.is_empty() && file_opens == 0 {
                if self.as_window_actions().poll_deferred_document_effects() {
                    worked = worked.saturating_add(1);
                    continue;
                }
                break;
            }
            worked = worked.saturating_add(actions.len()).saturating_add(invocations.len()).saturating_add(file_opens);
            for mut entry in actions {
                if let Some(origin) = &entry.dialog_origin {
                    if !self.as_window_actions().kept_artifact_action_is_current(origin, &entry.action) { continue; }
                    let Some(owner) = self.docs.dialog_origin_session(origin) else { continue };
                    if let Some(window) = &origin.window {
                        let mounted = self.dock.mounted_window(self.docs, self.plugins, &window.id).is_some_and(|(session, _)| std::ptr::eq(session, owner));
                        if !mounted || !self.windows.window_control_mounts.accepts(&window.id, window.mount.as_deref()) { continue; }
                        semio_renderer_wgpu_shell_window_actions::scope_action_to_window(&mut entry.action, &window.id);
                    }
                    if self.as_window_actions().handle_kept_artifact_navigation(origin, &entry.action) { continue; }
                }
                if let Some(witness) = &entry.window_blur {
                    if !self.as_session().window_blur_witness_is_live(witness) { continue; }
                }
                if let Some(witness) = &entry.world_nudge {
                    let mounted = self.dock.mounted_window(self.docs, self.plugins, &witness.window_id).is_some_and(|(session, _)| entry.owner.as_ref().is_some_and(|(plugin, instance)| plugin == &session.plugin_id && *instance == session.instance_id));
                    let scene = &witness.scene;
                    let current = semio_renderer_wgpu_ui_engine::retained_ui_engine::scene_pointer_target_is_live(scene)
                        && self.windows.window_control_mounts.accepts(&witness.window_id, Some(&witness.mount))
                        && self.surfaces.world3d_window_ids.get(&scene.host_id) == Some(&scene.window_id)
                        && self.surfaces.world3d_states.get(&scene.host_id).is_some_and(|state| state.session.surface_id == scene.surface_id && state.session.window_instance_id.as_deref() == Some(witness.window_id.as_str()) && world_nudge_delivery_allowed(state.selection.selection_interactive, state.selection.engaged_everywhere()))
                        && self.dock.window_declares_action(self.docs, self.plugins, &witness.window_id, "translateSelection");
                    if !mounted || !current { continue; }
                }
                let id = entry.action.action.clone();
                let owned = entry.owner.is_some();
                let previous = self.chrome.chrome_build.agent.replacement_guard.enter(entry.cause);
                let dispatched = self.as_actions().dispatch_action_for_owner(entry.action, entry.owner).await;
                self.chrome.chrome_build.agent.replacement_guard.enter(previous);
                if let Err(error) = dispatched {
                    if owned { self.prefs.note_dispatch_fault(&error, self.chrome); }
                    debug_log(&format!("[TRACE] wgpu-shell deferred action {id} failed: {error}"));
                }
            }
            for invocation in invocations {
                let cause = self.chrome.chrome_build.agent.replacement_guard.take_request(invocation.req);
                let previous = self.chrome.chrome_build.agent.replacement_guard.enter(cause);
                self.run_extension_invocation(invocation).await;
                self.chrome.chrome_build.agent.replacement_guard.enter(previous);
                if let Some(cause) = cause { self.chrome.chrome_build.agent.replacement_guard.close_work(cause); }
            }
            #[cfg(not(target_arch = "wasm32"))]
            self.plugins.draining_native_extension_invocations.clear();
        }
        if !self.settle.deferred_actions.is_empty() {
            debug_log(&format!("[TRACE] wgpu-shell deferred chain exhausted {SHELL_DEFERRED_CHAIN_ROUNDS} rounds with {} action(s) left", self.settle.deferred_actions.len()));
        }
        if self.opening.pending_shell_uri_apply {
            self.opening.pending_shell_uri_apply = false;
            self.apply_pending_shell_uri().await?;
            worked = worked.saturating_add(1);
        }
        Ok(worked)
    }

    /// 🚪️ Answers the host window's lifecycle notes. It publishes React's unload predicate to the host, holds a requested close the way React's `requestCloseDocument` does (wait up to ten seconds for the store to acknowledge, then ask before discarding, Cancel keeps the document), and turns every OS file dropped onto the window into the Open File action Open File's own picker would have answered.
    async fn begin_drop_pick(&mut self, owner: &(String, u32), controller_id: &str) -> Result<Option<String>, String> {
        let action = ActionDescriptor { controller_id: controller_id.to_string(), action: semio_framework::kernel::BEGIN_IMPORT_PICK_ACTION_ID.into(), args: None };
        let enabled = self.docs.action_session_for_owner(&action, self.plugins, Some((&owner.0, owner.1)))
            .is_some_and(|session| session.app.actions.iter().any(|entry| entry.id == semio_framework::kernel::BEGIN_IMPORT_PICK_ACTION_ID));
        if !enabled { return Ok(None); }
        let sequence = self.opening.pick_schedule.allocate(owner, true).ok_or("pick.sequence-exhausted")?;
        Ok(Some(sequence))
    }

    async fn admit_pick(&mut self, owner: &(String, u32), controller_id: &str, sequence: &str) -> Result<(), String> {
        if !self.opening.pick_schedule.current(owner, sequence) { return Err("pick.superseded".into()); }
        let action = ActionDescriptor { controller_id: controller_id.to_string(), action: semio_framework::kernel::BEGIN_IMPORT_PICK_ACTION_ID.into(), args: Some(semio_renderer_wgpu_shell_doc_open::pick_sequence_args(None, sequence)) };
        let receipt = self.as_actions().dispatch_action_for_owner_receipt(action, Some(owner.clone())).await;
        let (operation, generation) = match receipt {
            Ok(Some(receipt)) => receipt,
            Ok(None) => { self.opening.pick_schedule.quarantine(owner); return Err("pick.begin-terminal-unavailable".into()); }
            Err(error) => { self.opening.pick_schedule.quarantine(owner); return Err(error); }
        };
        if !self.opening.pick_schedule.track(owner, operation, generation, sequence, semio_renderer_wgpu_shell_doc_open::PickOperationStage::Begin) {
            self.opening.pick_schedule.quarantine(owner);
            return Err("pick.begin-receipt-conflict".into());
        }
        Ok(())
    }

    #[cfg(not(target_arch = "wasm32"))]
    async fn drain_guarded_file_opens(&mut self) -> usize {
        let requests = std::mem::take(&mut self.opening.pending_guarded_file_opens);
        let mut count = 0;
        for (request, sequence) in requests {
            if !self.opening.pick_schedule.current(&request.owner, &sequence) { continue; }
            if !self.opening.pick_schedule.accepts(&request.owner, &sequence) {
                if !self.opening.pick_schedule.busy(&request.owner) {
                    if let Err(error) = self.admit_pick(&request.owner, &request.controller_id, &sequence).await { self.prefs.note_dispatch_fault(&error, &mut self.chrome); continue; }
                    count += 1;
                }
                self.opening.pending_guarded_file_opens.push((request, sequence));
                continue;
            }
            if !self.settle.can_submit_shell_io() { self.opening.pending_guarded_file_opens.push((request, sequence)); continue; }
            let Some(witness) = self.opening.pick_schedule.capture_native_witness(&request.owner, &sequence) else { continue; };
            let schema = semio_renderer_wgpu_shell_doc_open::native_catalog_schema_for(self.docs, self.plugins, &request.owner, &request.controller_id, &request.import_action);
            if schema.is_some() && !self.opening.can_start_native_catalog_read() {
                self.opening.pending_guarded_file_opens.push((request, sequence));
                continue;
            }
            count += 1;
            let destination = schema.as_ref().and_then(|_| self.sync.sync_channel.as_ref()?.native_catalog_picker_destination(&request.owner));
            if schema.is_some() {
                let owner = request.owner.clone();
                let document = self.sync.sync_channel.as_ref().and_then(|channel| channel.native_catalog_document_for(&owner));
                self.opening.start_native_catalog_read(owner, Some(witness.clone()), document, move |progress| async move {
                    semio_renderer_wgpu_shell_doc_open::request_native_action_import(request, schema, Some(witness), destination, Some(progress)).await
                });
            } else {
                self.settle.submit_shell_io_future(async move {
                    ShellIoCompletion::Import(semio_renderer_wgpu_shell_doc_open::request_native_action_import(request, schema, Some(witness), destination, None).await)
                });
            }
        }
        let drops = std::mem::take(&mut self.opening.pending_guarded_drops);
        for (path, owner, controller_id, port, sequence) in drops {
            if !self.opening.pick_schedule.current(&owner, &sequence) { continue; }
            if !self.opening.pick_schedule.accepts(&owner, &sequence) {
                if !self.opening.pick_schedule.busy(&owner) {
                    if let Err(error) = self.admit_pick(&owner, &controller_id, &sequence).await { self.prefs.note_dispatch_fault(&error, &mut self.chrome); continue; }
                    count += 1;
                }
                self.opening.pending_guarded_drops.push((path, owner, controller_id, port, sequence));
                continue;
            }
            if !self.settle.can_submit_shell_io() || !self.opening.can_start_native_catalog_read() {
                self.opening.pending_guarded_drops.push((path, owner, controller_id, port, sequence));
                continue;
            }
            let Some(witness) = self.opening.pick_schedule.capture_native_witness(&owner, &sequence) else { continue; };
            count += 1;
            self.submit_native_import_drop(path, owner, controller_id, port, Some((&sequence, witness)));
        }
        count
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn submit_native_import_drop(
        &mut self, path: std::path::PathBuf, owner: (String, u32), controller_id: String,
        port: semio_framework::FileDropPort, guard: Option<(&str, semio_renderer_wgpu_shell_doc_open::NativePickWitness)>,
    ) {
        let schema = semio_renderer_wgpu_shell_doc_open::native_catalog_schema_for(self.docs, self.plugins, &owner, &controller_id, &port.action);
        let (args, witness) = match guard {
            Some((sequence, witness)) => (Some(semio_renderer_wgpu_shell_doc_open::pick_sequence_args(None, sequence)), Some(witness)),
            None => (None, None),
        };
        let request = semio_renderer_wgpu_shell_doc_open::PendingFileOpen {
            owner, controller_id, accept: String::new(), read_as: Some(port.read_as.into()), import_action: port.action,
            pick_guarded: args.is_some(), args, multiple: false, max_file_bytes: Some(port.maximum_bytes), vector_picture_maximum_pixels: None,
        };
        let destination = witness.as_ref().zip(schema.as_ref())
            .and_then(|_| self.sync.sync_channel.as_ref()?.native_catalog_picker_destination(&request.owner));
        if schema.is_some() && self.opening.can_start_native_catalog_read() {
            let owner = request.owner.clone();
            let document = self.sync.sync_channel.as_ref().and_then(|channel| channel.native_catalog_document_for(&owner));
            self.opening.start_native_catalog_read(owner, witness.clone(), document, move |progress| async move {
                semio_renderer_wgpu_shell_doc_open::read_native_action_import(vec![path], None, request, schema.as_deref(), witness.as_ref(), destination, Some(&progress))
            });
        } else {
            self.settle.submit_shell_io_future(async move {
                ShellIoCompletion::Import(semio_renderer_wgpu_shell_doc_open::read_native_action_import(vec![path], None, request, schema.as_deref(), witness.as_ref(), None, None))
            });
        }
    }

    #[cfg(target_arch = "wasm32")]
    async fn drain_guarded_browser_picks(&mut self) -> usize {
        let begins = std::mem::take(&mut self.opening.pending_pick_begins);
        let mut count = 0;
        for (owner, controller, sequence) in begins {
            if !self.opening.pick_schedule.current(&owner, &sequence) { continue; }
            if self.opening.pick_schedule.busy(&owner) {
                self.opening.pending_pick_begins.push((owner, controller, sequence));
                continue;
            }
            if let Err(error) = self.admit_pick(&owner, &controller, &sequence).await { self.prefs.note_dispatch_fault(&error, &mut self.chrome); } else { count += 1; }
        }
        let selections = std::mem::take(&mut self.opening.pending_pick_selections);
        for selection in selections {
            let sequence = selection.args.as_ref().and_then(|args| args.get(semio_framework::kernel::IMPORT_ARGUMENT_PICK_SEQUENCE)).and_then(semio_framework::DslValue::as_str).map(str::to_string);
            let Some(sequence) = sequence else { continue };
            if !self.opening.pick_schedule.current(&selection.owner, &sequence) {
                for (token, _) in selection.files { semio_renderer_wgpu_shell_doc_open::release_browser_picked_file(token).await; }
                continue;
            }
            if !self.opening.pick_schedule.accepts(&selection.owner, &sequence) {
                self.opening.pending_pick_selections.push(selection);
                continue;
            }
            if !self.settle.can_submit_shell_io() { self.opening.pending_pick_selections.push(selection); continue; }
            count += 1;
            self.settle.submit_shell_io_future(async move {
                let semio_renderer_wgpu_shell_surfaces::HeldPickSelection { owner, accept, controller_id, import_action, args, multiple, read_as, max_file_bytes, vector_picture_maximum_pixels, mut refusal, files } = selection;
                let mut opened = Vec::new();
                for (token, name) in files {
                    if refusal.is_some() { semio_renderer_wgpu_shell_doc_open::release_browser_picked_file(token).await; continue; }
                    let answer = semio_renderer_wgpu_shell_doc_open::read_dropped_file_answer(token, &name, &accept, read_as.as_deref().unwrap_or("text"), max_file_bytes.unwrap_or(u32::MAX), vector_picture_maximum_pixels).await;
                    opened.extend(answer.opened);
                    refusal = answer.refusal;
                }
                if refusal.is_some() { opened.clear(); }
                ShellIoCompletion::Import(PickedImport { owner, controller_id, import_action, opened, args, multiple, refusal, #[cfg(not(target_arch = "wasm32"))] native_catalog: None })
            });
        }
        count
    }

    async fn drain_host_window_lifecycle(&mut self) -> usize {
        use semio_renderer_wgpu_shell_window_actions as host;
        let schema = self.docs.session.as_ref().is_some_and(|session| !session.app.io.artifact_schema.is_empty());
        host::publish_host_unsaved(schema && (self.sync.sync_channel.is_none() || self.sync.saved_state() != ShellSavedState::Saved));
        let mut worked = 0;
        let now = semio_renderer_wgpu_shell_async::chrome_now_ms();
        if host::take_host_close_request() {
            worked += 1;
            if self.sync.close_guard.is_none() {
                let saving = self.sync.sync_channel.is_some();
                self.sync.close_guard = Some(if saving { ShellCloseGuard::Saving { since_ms: now } } else { ShellCloseGuard::Confirm });
                self.open_close_dialog(saving);
            }
        }
        if let Some(guard) = self.sync.close_guard {
            worked += 1;
            if !self.chrome.chrome_build.dialog_stack.iter().any(|dialog| dialog.id == host::CLOSE_GUARD_DIALOG_ID) {
                self.sync.close_guard = None;
            } else if !schema || (self.sync.sync_channel.is_some() && self.sync.saved_state() == ShellSavedState::Saved) {
                self.chrome.chrome_build.dialog_stack.retain(|dialog| dialog.id != host::CLOSE_GUARD_DIALOG_ID);
                self.sync.close_guard = None;
                host::approve_host_close();
            } else if matches!(guard, ShellCloseGuard::Saving { since_ms } if now - since_ms >= SHELL_CLOSE_FLUSH_TIMEOUT_MS) {
                self.chrome.chrome_build.dialog_stack.retain(|dialog| dialog.id != host::CLOSE_GUARD_DIALOG_ID);
                self.sync.close_guard = Some(ShellCloseGuard::Confirm);
                self.open_close_dialog(false);
            }
        }
        #[cfg(not(target_arch = "wasm32"))]
        for path in host::take_host_file_drops() {
            worked += 1;
            let name = path.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default();
            if let Some((owner, controller_id, port)) = self.file_drop_target(&name, "", None) {
                if port.pick {
                    if !self.opening.arm_native_drop(owner.clone(), port.action.clone(), path) {
                        let message = match self.prefs.active_locale() {
                            semio_ui_locale::Locale::En => "Too many file drops are retained. Reopen the document to continue.",
                            semio_ui_locale::Locale::De => "Zu viele Dateiablagen werden vorgehalten. Öffnen Sie das Dokument erneut, um fortzufahren.",
                        };
                        self.chrome.show_transient_notice(message, semio_framework::Severity::Warning, Some("file-drop.capacity"));
                        continue;
                    }
                    let action = ActionDescriptor { controller_id: controller_id.clone(), action: port.action, args: None };
                    let result = self.as_actions().dispatch_action_for_owner_receipt(action, Some(owner.clone())).await;
                    let unbound = self.opening.native_drop_arm.take().is_some();
                    if unbound || !matches!(&result, Ok(Some(_))) {
                        self.opening.cancel_native_drop(&owner);
                        let error = result.err().unwrap_or_else(|| "file-drop.picker-operation-unavailable".into());
                        self.prefs.note_dispatch_fault(&error, &mut self.chrome);
                    }
                    continue;
                }
                let sequence = match self.begin_drop_pick(&owner, &controller_id).await { Ok(sequence) => sequence, Err(error) => { self.prefs.note_dispatch_fault(&error, &mut self.chrome); continue; } };
                if let Some(sequence) = sequence {
                    self.opening.pending_guarded_drops.push((path, owner, controller_id, port, sequence));
                    continue;
                }
                self.submit_native_import_drop(path, owner, controller_id, port, None);
                continue;
            }
            if let Some(session) = self.docs.session.as_ref() {
                self.opening.dropped_sources.push_back((path, (session.plugin_id.clone(), session.instance_id), session.app.controller_id.clone()));
            }
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let busy = self.opening.document_opening.as_ref().is_some_and(semio_renderer_wgpu_shell_doc_open::ShellDocumentOpening::running)
                || self.opening.native_media_save.is_some();
            if let Some((path, owner, controller_id)) = self.opening.take_native_drop(busy) {
                worked += 1;
                let action = ActionDescriptor { controller_id, action: semio_framework::OPEN_ARTIFACT_FILE_ACTION_ID.into(), args: None };
                if let Err(error) = self.as_actions().start_native_open(&action, Some((&owner.0, owner.1)), Some(path)) {
                    self.prefs.note_dispatch_fault(&error, &mut self.chrome);
                }
            }
        }
        if let Some(json) = host::take_host_local_catalog() {
            worked += 1;
            self.history.set_local_files_from_json(&json);
        }
        #[cfg(target_arch = "wasm32")]
        {
            for host::HostDroppedFile { token, name, size, mime, at } in host::take_host_dropped_files() {
                worked += 1;
                if let Some((owner, controller_id, port)) = self.file_drop_target(&name, &mime, at) {
                    if port.pick {
                        semio_renderer_wgpu_shell_doc_open::release_browser_picked_file(token).await;
                        self.prefs.note_dispatch_fault("file-drop.picker-unavailable", &mut self.chrome);
                        continue;
                    }
                    let sequence = match self.begin_drop_pick(&owner, &controller_id).await { Ok(sequence) => sequence, Err(error) => { self.prefs.note_dispatch_fault(&error, &mut self.chrome); semio_renderer_wgpu_shell_doc_open::release_browser_picked_file(token).await; continue; } };
                    let args = at.and_then(|[x, y]| self.input.canvas_drop_position((x, y)));
                    let accept = port.accept.join(",");
                    if let Some(sequence) = sequence {
                        let args = Some(semio_renderer_wgpu_shell_doc_open::pick_sequence_args(args, &sequence));
                        self.opening.pending_pick_begins.push((owner.clone(), controller_id.clone(), sequence));
                        self.opening.pending_pick_selections.push(semio_renderer_wgpu_shell_surfaces::HeldPickSelection { owner, accept, controller_id, import_action: port.action, args, multiple: false, read_as: Some(port.read_as.to_string()), max_file_bytes: Some(port.maximum_bytes), vector_picture_maximum_pixels: port.vector_picture_maximum_pixels, refusal: None, files: vec![(token, name)] });
                        continue;
                    }
                    self.settle.submit_shell_io_future(async move {
                        let FileOpenAnswer { opened, refusal } = read_dropped_file_answer(token, &name, &accept, port.read_as, port.maximum_bytes, port.vector_picture_maximum_pixels).await;
                        ShellIoCompletion::Import(PickedImport { owner, controller_id, import_action: port.action, opened, args, multiple: false, refusal, #[cfg(not(target_arch = "wasm32"))] native_catalog: None })
                    });
                    continue;
                }
                self.opening.dropped_files.push_back(semio_renderer_wgpu_shell_doc_open::BrowserPickedFile { token, name, size, mime });
            }
            let armed = self.settle.deferred_actions.iter().any(|action| action.action == semio_framework::OPEN_ARTIFACT_FILE_ACTION_ID);
            let running = self.opening.document_opening.as_ref().is_some_and(semio_renderer_wgpu_shell_doc_open::ShellDocumentOpening::running);
            if !self.opening.dropped_files.is_empty() && !armed && !running {
                worked += 1;
                match self.docs.session.as_ref().map(|session| session.app.controller_id.clone()) {
                    Some(controller_id) => self.settle.deferred_actions.push(ActionDescriptor { controller_id, action: semio_framework::OPEN_ARTIFACT_FILE_ACTION_ID.into(), args: None }),
                    None => self.opening.dropped_files.clear(),
                }
            }
        }
        worked
    }

    /// 🎯️ The controller and import command that take a dropped file: those of the app under the drop, or of the active window when the platform reports no point; `None` leaves the file to Open File.
    fn file_drop_target(&self, name: &str, mime: &str, at: Option<[f32; 2]>) -> Option<((String, u32), String, semio_framework::FileDropPort)> {
        let window_id = match at {
            Some([x, y]) => self.input.window_under_pointer(x, y)?,
            None => self.windows.active_window_id.as_deref()?,
        };
        let session = self.docs.window_document_session(window_id, self.plugins)?;
        Some(((session.plugin_id.clone(), session.instance_id), session.app.controller_id.clone(), session.app.file_drop_port(name, mime)?))
    }

    /// 🚪️ React's `DocumentCloseDialog`: while it waits only Cancel is offered; once it asks, "Keep editing" (focused, Escape, veil click) and "Close and discard", with the typed save failure after the question.
    fn open_close_dialog(&mut self, saving: bool) {
        use semio_renderer_wgpu_shell_window_actions as host;
        let is_de = self.prefs.locale_id == "de";
        let text = |key: &'static str| semio_renderer_wgpu_shell_vocab::shell_chrome_string(key, is_de).to_string();
        let name = self.sync.active_sync_owner().map(|owner| owner.document_key).or_else(|| self.docs.session.as_ref().map(|session| session.app.id.clone())).unwrap_or_default();
        let body = if saving {
            semio_renderer_wgpu_shell_vocab::shell_chrome_format("closeGuard.saving", is_de, &[("name", &name)])
        } else {
            let question = semio_renderer_wgpu_shell_vocab::shell_chrome_format("closeGuard.body", is_de, &[("name", &name)]);
            match self.sync.saved_state() {
                ShellSavedState::Unsaved { failure: Some((code, message)), .. } => format!("{question} {}", semio_renderer_wgpu_shell_vocab::shell_save_failure_text(&code, message.as_deref(), is_de)),
                _ => question,
            }
        };
        let (cancel, confirm, action) = if saving { (text("closeGuard.cancel"), String::new(), "") } else { (text("closeGuard.keep"), text("closeGuard.discard"), host::CLOSE_DISCARD_ACTION_ID) };
        self.chrome.chrome_build.open_dialog(semio_renderer_wgpu_shell_chrome_state::ChromeDialogRequest::confirmation(host::CLOSE_GUARD_DIALOG_ID, "framework", text("closeGuard.title"), body, cancel, confirm, action, self.prefs.active_terminology(), self.prefs.active_locale()));
    }

    /// 🫀️ Whether the frame loop owes this shell a settle step. Derived, never a latch alone: armed
    /// work, an owed refresh scope and a producer that reports `computing` each keep the pump running
    /// on their own, so a step that forgot to re-arm cannot silently park a live chain.
    ///
    /// ⚠️ A synchronous flush (`flush_deferred_actions`, still the door a native/winit host and the
    /// tests use) owns the chain while it runs; the pump stands aside rather than crossing into the
    /// same guest from two places.
    ///
    /// 🏁️ A producer the watchdog has stood down from is NOT "computing" as far as the frame loop
    /// is concerned: its witness is frozen, crossings were measured not to move it, and believing
    /// its own flag would pin the host at one settle step per frame forever — which the served
    /// generation3d preview does, publishing `computing:true` on every sample of a 140 s window in
    /// which nothing evaluated at all (`📓️wgpu-progress-visibility-2026-09-14.md` §3.1).
    fn settle_pump_pending(&self) -> bool {
        #[cfg(target_arch = "wasm32")]
        let parked = !self.plugins.pending_extension_invocations.is_empty() || !self.opening.pending_file_opens.is_empty() || !self.opening.pending_pick_begins.is_empty() || !self.opening.pending_pick_selections.is_empty() || !self.opening.dropped_files.is_empty();
        #[cfg(not(target_arch = "wasm32"))]
        let parked = !self.plugins.pending_extension_invocations.is_empty() || !self.opening.pending_guarded_file_opens.is_empty() || !self.opening.pending_guarded_drops.is_empty()
            || self.opening.native_catalog_read_owes_frame()
            || (!self.opening.dropped_sources.is_empty() && self.opening.native_media_save.is_none()
                && !self.opening.document_opening.as_ref().is_some_and(semio_renderer_wgpu_shell_doc_open::ShellDocumentOpening::running));
        let armed_work = self.focused_tool_measures_owed() || !self.settle.deferred_window_closes.is_empty() || self.settle.shell_io_answered() || !self.settle.deferred_actions.is_empty() || self.settle.deferred_actions.next_due_ms().is_some_and(|due| due <= semio_renderer_wgpu_shell_async::chrome_now_ms()) || !self.settle.touch_gestures.is_empty() || !self.settle.context_holds.is_empty() || !self.settle.suggestion_holds.is_empty() || self.opening.pending_shell_uri_apply || parked || host_window_blur_pending() || semio_renderer_wgpu_shell_window_actions::host_window_lifecycle_pending() || self.sync.close_guard.is_some() || !self.opening.import_transfers.is_empty()
            || self.input.suggestion_search.is_some() || self.settle.deferred_document_load.is_some() || self.settle.held_host_continuation.is_some() || !self.settle.held_host_effects.is_empty() || self.settle.settle_pump.rendering.is_some();
        let computing = self.surfaces.live_compute_surfaces().any(|(surface_id, _)| !self.settle.settle_pump.watches.get(&surface_id).is_some_and(|watch| watch.standing));
        self.opening.icon_export.as_ref().is_some_and(|batch|batch.running()) || self.opening.video_render_running() || semio_renderer_wgpu_ui_engine::retained_ui_engine::ui_document_close_pending() || settle_pump_owes(self.settle.settling, self.docs.session.is_some(), armed_work, &self.settle.owed_refresh_scope, self.settle.settle_pump.owed, computing)
    }

    /// 🫀️ ONE settle step, and the whole of what the frame loop asks of this shell per frame.
    ///
    /// The order is the lane's own law: a topology refresh that publishes a new window body first,
    /// then armed work, and a crossing only when nothing is armed. Ordinary work still takes the
    /// refresh pass it owed and stops there — the next frame takes the next step, which is what lets
    /// the chrome, the GPU present and the status pill stay live through a convergence that used to
    /// run to a fixed point inside `boot_shell`.
    ///
    /// A step that found nothing armed is the interesting one: the guest is off computing, and on this
    /// renderer a background solve only advances on a host crossing, so the step spends exactly one —
    /// scoped to the window bodies whose producers report `computing`, never the whole shell. That is
    /// what pays for [`Self::refresh_ui`] honouring `UiDirtyScope` without withdrawing compute from a
    /// solve the UI has nothing to do with.
    ///
    /// 🩺️ One line per CLASS transition plus a heartbeat, never one per step: `Drained` and
    /// `Crossed` alternate every frame of a converging edit and a line apiece would bury the
    /// console the probes read.
    async fn settle_pump_step(&mut self) -> ShellSettleStep {
        self.as_session().pump_tree_windows();
        let step = self.settle_pump_step_inner().await;
        let entering = matches!(step, ShellSettleStep::Wedged | ShellSettleStep::Quiescent) || matches!(self.settle.settle_pump.traced, None | Some(ShellSettleStep::Quiescent));
        if (entering && self.settle.settle_pump.traced != Some(step)) || self.settle.settle_pump.steps % SHELL_SETTLE_HEARTBEAT_STEPS == 0 {
            self.settle.settle_pump.traced = Some(step);
            debug_log(&format!("[TRACE] wgpu-shell settle pump {}", serde_json::json!({ "step": format!("{step:?}"), "steps": self.settle.settle_pump.steps, "crossings": self.settle.settle_pump.crossings, "watching": self.settle.settle_pump.watches.len() })));
        }
        step
    }

    fn focused_tool_measures_owed(&self) -> bool {
        let focused = self.windows.active_window_id.as_deref();
        self.windows.tool_measures_window_id.as_deref() != focused
            && self.dock.input_session(self.docs, focused, &self.plugins).is_some_and(|session| !session.app.tools.is_empty())
    }

    /// 🪟️ The first body of a newly created window is a prerequisite for its own journal note.
    /// Once a cohort refresh releases any ready peer, that peer dispatches before the next retry
    /// refresh; an unrelated refusing body cannot head-of-line block its acknowledged transfer.
    async fn settle_pump_step_inner(&mut self) -> ShellSettleStep {
        self.settle.settle_pump.steps = self.settle.settle_pump.steps.saturating_add(1);
        if self.docs.session.is_none() {
            self.settle.settle_pump.owed = false;
            return ShellSettleStep::Quiescent;
        }
        if self.windows.window_topology_refresh_owed && !self.windows.window_topology_journal_dispatch_owed {
            if let Err(error) = self.as_window_actions().refresh_ui(UiDirtyScope::None).await {
                self.settle.owe_refresh(UiDirtyScope::Full);
                debug_log(&format!("[TRACE] wgpu-shell window topology refresh failed: {error}"));
            }
            self.settle.settle_pump.owed = true;
            return ShellSettleStep::Drained;
        }
        let worked = match self.drain_deferred_actions().await {
            Ok(worked) => worked,
            Err(error) => {
                debug_log(&format!("[TRACE] wgpu-shell settle pump drain failed: {error}"));
                0
            }
        };
        self.windows.window_topology_journal_dispatch_owed = false;
        if self.settle.settle_pump.rendering.is_none() && self.focused_tool_measures_owed() {
            self.settle.owe_refresh(UiDirtyScope::tool_measures_only());
        }
        if worked > 0 || !self.settle.owed_refresh_scope.asks_for_nothing() || self.settle.settle_pump.rendering.is_some() {
            if !self.settle.owed_refresh_scope.asks_for_nothing() || self.settle.settle_pump.rendering.is_some() {
                self.advance_owed_refresh().await;
            }
            self.settle.settle_pump.owed = true;
            return ShellSettleStep::Drained;
        }
        self.settle_pump_cross().await
    }

    /// 🖼️ The settle lane's owed refresh without holding the shell across a guest turn: the first step
    /// hands every guest read the owed scope names — its bodies and its reserved sections — to one detached
    /// read ([`render_refresh_detached`]) and returns; a later step, once they answered, runs the refresh
    /// with those documents ([`Self::refresh_ui_rendered`]), which then only applies them. Before, the
    /// whole refresh ran inside one step: every read held the frame build — 3.5 s per full refresh of a
    /// block2d session in a debug build, then still ~0.75 s for the three section reads alone (ticket
    /// 26/09/23 slice WG8).
    async fn advance_owed_refresh(&mut self) {
        if let Some((scope, rendering)) = self.settle.settle_pump.rendering.take() {
            let Some(rendered) = rendering.take() else {
                self.settle.settle_pump.rendering = Some((scope, rendering));
                return;
            };
            if semio_framework_job::runtime_diagnostics_enabled() {
                semio_renderer_wgpu_host_base::log_debug_diagnostic(&format!(
                    "[TRACE] wgpu-shell refresh ready instance={} surfaces={} successor_owed={}",
                    rendered.instance_id, rendered.surfaces.len(), !self.settle.owed_refresh_scope.asks_for_nothing()
                ));
            }
            if let Err(error) = self.as_window_actions().refresh_ui_rendered(scope, Some(rendered)).await {
                debug_log(&format!("[TRACE] wgpu-shell settle pump refresh failed: {error}"));
            }
            if self.settle.owed_refresh_scope.asks_for_nothing() {
                return;
            }
        }
        let Some(session) = self.docs.session.clone() else {
            if let Err(error) = self.as_window_actions().refresh_ui(UiDirtyScope::None).await {
                debug_log(&format!("[TRACE] wgpu-shell settle pump refresh failed: {error}"));
            }
            return;
        };
        let Some(program) = self.plugins.plugins.iter().find(|entry| entry.plugin_id == session.plugin_id).cloned() else { return };
        self.docs.drain_retained_document_arenas();
        self.as_session().sync_dock();
        let scope = self.settle.take_owed_refresh();
        let view_state = semio_renderer_wgpu_shell_session::LiveViewState(self.as_session().live_view_state(&session));
        for kind in session.app.window_kinds.iter().filter(|kind| kind.surface_kind == semio_ui_declaration::ui::SurfaceKind::Canvas2d) {
            self.plugins.admit_verified_draw_roster_instance(&program, &session.plugin_id, session.instance_id, &session.app, &kind.id, &kind.body_key);
        }
        let mut jobs = Vec::new();
        for (window_id, window_kind_id) in self.dock.dock.window_instances() {
            let Some(kind) = session.app.window_kinds.iter().find(|kind| kind.id == window_kind_id) else { continue };
            if !scope.wants_window_body(&kind.body_key) {
                continue;
            }
            if let Some(window_view) = view_state.for_window_instance(&window_id) {
                let mut window_view = semio_renderer_wgpu_shell_session::LiveViewState(window_view);
                self.dock.tree_windows.project_window_viewport(&mut window_view, &kind.body_key, &window_id);
                #[cfg(not(target_arch = "wasm32"))]
                semio_renderer_wgpu_shell_dock::advertise_native_scene_resources(&mut window_view, &window_id, &kind.body_key, kind.surface_kind, self.plugins.permits_draw_authored_raster_render(&program,&session.plugin_id,session.instance_id,&session.app,&kind.id,&kind.body_key));
                let authored = kind.surface_kind == semio_ui_declaration::ui::SurfaceKind::Canvas2d && self.plugins.permits_draw_authored_raster_render(&program, &session.plugin_id, session.instance_id, &session.app, &kind.id, &kind.body_key);
                jobs.push((window_id, kind.body_key.clone(), window_view, authored));
            }
        }
        let panel_view = semio_renderer_wgpu_shell_session::LiveViewState(view_state.for_panel());
        for tab in flatten_panel_tab_leaves(&session.app.panel_tabs) {
            if let Some(body_key) = tab.body_key.as_deref().filter(|body_key| scope.wants_panel_body(body_key)) {
                jobs.push((tab.id().to_string(), body_key.to_string(), panel_view.clone(), false));
            }
        }
        let sections = ShellRefreshSections {
            catalogue: claim_app_catalogue_fetch(&mut self.plugins.app_catalogue_instance, session.instance_id),
            engagements: scope.wants_section(UiDirtySection::Engagements),
            measures: scope.wants_section(UiDirtySection::Measures),
            tools: scope.wants_section(UiDirtySection::Tools)
                && self.dock.input_session(self.docs, self.windows.active_window_id.as_deref(), &self.plugins).is_some_and(|owner| owner.plugin_id == session.plugin_id && owner.instance_id == session.instance_id)
                && !self.docs.tool_panel_tabs(self.windows.active_window_id.as_deref(), &self.plugins, &self.prefs).is_empty(),
        };
        if semio_framework_job::runtime_diagnostics_enabled() {
            semio_renderer_wgpu_host_base::log_debug_diagnostic(&format!(
                "[TRACE] wgpu-shell refresh start instance={} surfaces={} full={}",
                session.instance_id, jobs.len(), matches!(&scope, UiDirtyScope::Full)
            ));
        }
        let authored_roster_component = session.app.window_kinds.iter().find(|kind| kind.surface_kind == semio_ui_declaration::ui::SurfaceKind::Canvas2d && self.plugins.permits_draw_authored_raster_render(&program, &session.plugin_id, session.instance_id, &session.app, &kind.id, &kind.body_key)).and_then(|_| self.plugins.trusted_draw_roster_digest(session.instance_id));
        self.settle.settle_pump.rendering = Some((scope, ShellDetached::spawn(render_refresh_detached(program, session.instance_id, authored_roster_component, jobs, sections, panel_view, view_state))));
    }

    /// 🎣️ One frame of the suggestion menus: opens the floating popup an owned non-submenu record asks for, releases a search or popup once its menu is gone, lists the candidates the guest has published since, and answers the hovered row with its preview.
    async fn sync_suggestion_submenu(&mut self) {
        if self.input.suggestion_search.is_none() {
            let request = self.input.suggestion_popup_request(&self.surfaces);
            if request.is_none() {
                self.input.suggestion_popup_suppressed = false;
            }
            let (Some((window_id, source, x, y)), false) = (request, self.input.suggestion_popup_suppressed) else { return };
            if self.input.context_menu.is_some() {
                return;
            }
            let rows = suggestion_rows(source.menu.as_ref(), &window_id, &source, self.prefs.locale_id == "de");
            let mut items: Vec<ContextMenuItem> = rows.iter().map(|row| row.item.clone()).collect();
            scope_context_menu_items(&mut items, &window_id, None);
            items.insert(0, suggestion_popup_title(self.prefs.locale_id == "de"));
            let hovers = rows.into_iter().filter_map(|row| row.hover).collect();
            self.input.suggestion_search = Some(SuggestionSearch { target: String::new(), controller_id: source.controller_id.clone(), window_id, row_id: String::new(), kind: source.kind, popup: true, hovers, hovered: None });
            self.input.context_menu = Some(ContextMenuState { x, y, items, active: Vec::new(), submenu_collapsed_at: None, scroll_offset: 0.0 });
            self.input.overlay_state = OverlayState::None;
            return;
        }
        let Some(search) = self.input.suggestion_search.clone() else { return };
        if self.input.context_menu.is_none() {
            return self.release_suggestion_search().await;
        }
        let Some(source) = self.input.suggestion_source(&self.surfaces, &search.window_id) else { return };
        let rows = suggestion_rows(source.menu.as_ref(), &search.window_id, &source, self.prefs.locale_id == "de");
        let mut children: Vec<ContextMenuItem> = rows.iter().map(|row| row.item.clone()).collect();
        scope_context_menu_items(&mut children, &search.window_id, None);
        let hovers: Vec<SuggestionHover> = rows.into_iter().filter_map(|row| row.hover).collect();
        if search.popup {
            if !source.menu.as_ref().is_some_and(|menu| suggestion_popup_owns_window(menu, &search.window_id)) {
                self.input.context_menu = None;
                return self.release_suggestion_search().await;
            }
            children.insert(0, suggestion_popup_title(self.prefs.locale_id == "de"));
        }
        let Some(open) = self.input.context_menu.as_mut() else { return };
        if search.popup {
            if open.items.len() != children.len() || open.items.iter().zip(&children).any(|(a, b)| (&a.id, &a.label, a.checked, a.disabled) != (&b.id, &b.label, b.checked, b.disabled)) {
                open.items = children;
            }
        } else {
            set_submenu_children(&mut open.items, &search.row_id, &children);
        }
        let hovered = semio_renderer_wgpu_shell_input::context_menu_item_at_path(&open.items, &open.active).map(|item| item.id.clone()).filter(|id| hovers.iter().any(|hover| hover.row_id == *id));
        if hovered == search.hovered {
            if let Some(live) = self.input.suggestion_search.as_mut() {
                live.hovers = hovers;
            }
            return;
        }
        let hover = hovered.as_ref().and_then(|id| hovers.iter().find(|hover| hover.row_id == *id)).cloned();
        if let Some(live) = self.input.suggestion_search.as_mut() {
            live.hovers = hovers;
            live.hovered = hovered;
        }
        self.focus_suggestion_trace(&search, hover.as_ref().and_then(|hover| hover.focus));
        if let Some(hover) = hover {
            if let Err(error) = self.as_actions().dispatch_action(hover.action).await {
                debug_log(&format!("[TRACE] wgpu-shell suggestion hover failed: {error}"));
            }
        }
        self.settle.owe_settle();
    }
}
//#endregion ShellInput
