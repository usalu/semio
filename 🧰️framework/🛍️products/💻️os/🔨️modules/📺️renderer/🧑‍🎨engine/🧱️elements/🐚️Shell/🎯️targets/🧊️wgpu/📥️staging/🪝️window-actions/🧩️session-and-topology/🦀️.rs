//! 🪝️ `shell-window-actions` staging of `session-and-topology`: RENDERER-WP4 steps S0 and T1, the part of the former chunk that plan Appendix B and C (re-homed by the call graph) assign to this crate.
//!
//! Members of tier-1 crates are methods of their component struct with the lower components as parameters; use-case members stay `impl ShellState` and address the components as `self.<component>.<field>`; a private item that crossed a module boundary was widened to `pub(super)`.

use super::*;

fn verified_roster_component(body: &str, authored_body: Option<&str>, produced: Option<[u8; 32]>, current: Option<[u8; 32]>, allowed: bool) -> Option<[u8; 32]> {
    produced.filter(|pin| allowed && authored_body == Some(body) && current == Some(*pin))
}

#[cfg(test)]
mod roster_provenance_tests {
    use super::*;
    #[test]
    fn body_and_component_remain_bound_to_current_authority() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️roster-provenance.json")).unwrap();
        for row in fixture["cases"].as_array().unwrap() {
            let pin = |value: &serde_json::Value| value.as_str().map(|text| [text.as_bytes()[0]; 32]);
            let result = verified_roster_component(row["body"].as_str().unwrap(), row["authoredBody"].as_str(), pin(&row["produced"]), pin(&row["current"]), row["allowed"].as_bool().unwrap());
            assert_eq!(result.is_some(), row["trusted"].as_bool().unwrap(), "{row}");
        }
    }
}

//#region ShellLifecycle
impl<'ctx> WindowActionsCtx<'ctx> {
    /// 🧩️ The guest answers `setContributions` with the effects it could not arm before
    /// its extension registry moved — a `flowEvalTick` per attached preview window. React's
    /// `ShellHost` dispatches exactly these through `applyHostEffects`; this target dropped
    /// the whole answer on the floor, so the guest's latch stayed armed and no preview ever
    /// evaluated (ticket 26/09/09/PROCEDURAL-3D-END-TO-END).
    pub async fn push_contributions(&mut self) -> Result<(), String> {
        let Some(session) = self.docs.session.clone() else {
            return Ok(());
        };
        if !app_owns_command(&session.app, "setContributions") {
            debug_log(&format!("[TRACE] contributions push {}", serde_json::json!({ "plugin": session.plugin_id, "app": session.app.id, "skipped": "app-owns-no-setContributions", "encoding": "pack", "crossings": 0 })));
            return Ok(());
        }
        declare_boot_subphase("shell-boot:contributions-push", "enter", 0.0);
        let started = instant_now_ms();
        #[cfg(target_arch = "wasm32")]
        {
            let view_json = serde_json::to_string(&self.as_session().live_view_state(&session)).unwrap_or_else(|_| "{}".into());
            if let Some(plugin) = self.plugins.plugins.iter().find(|entry| entry.plugin_id == session.plugin_id).cloned() {
                debug_log(&format!("[TRACE] contributions push {}", serde_json::json!({ "plugin": plugin.plugin_id, "app": session.app.id, "active": true, "encoding": "pack", "crossings": 1 })));
                match plugin.push_scoped_contributions(session.instance_id, &session.app.id, &view_json).await {
                    Ok(result) => {
                        debug_log(&format!("[TRACE] setContributions deferred effects {}", serde_json::json!({ "plugin": plugin.plugin_id, "app": session.app.id, "effects": result.requested_effects.len() })));
                        self.queue_session_effects(&session, result.requested_effects);
                    }
                    Err(error) => debug_log(&format!("[TRACE] setContributions command failed {} {error}", plugin.plugin_id)),
                }
            }
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            if let Some(plugin) = self.plugins.plugins.iter().find(|entry| entry.plugin_id == session.plugin_id).cloned() {
                if let Some((command, providers)) = self.plugins.native_contribution_command(&plugin, &session.app) {
                    let mut view = self.as_session().live_view_state(&session);
                    view.panel_json = None;
                    match plugin.handle_command_invocation(session.instance_id, &command, &view).await {
                        Ok(result) => {
                            debug_log(&format!("[TRACE] setContributions native settled {}", serde_json::json!({ "plugin": plugin.plugin_id, "app": session.app.id, "instanceId": session.instance_id, "providers": providers, "encoding": "pack", "effects": result.requested_effects.len() })));
                            self.queue_session_effects(&session, result.requested_effects);
                        }
                        Err(error) => debug_log(&format!("[TRACE] setContributions command failed {} {error}", plugin.plugin_id)),
                    }
                }
            }
        }
        declare_boot_subphase("shell-boot:contributions-push", "leave", (instant_now_ms() - started).max(0.0));
        Ok(())
    }

    /// 🐢️ One refresh pass. `ask` is the [`UiDirtyScope`] the dispatch that caused it declared,
    /// unioned with everything owed since the last pass ([`Self::owe_refresh`]).
    ///
    /// **The scope is honoured**: a window body, a panel body, the engagements section and the
    /// measures section are re-rendered exactly when the union names them, over the same kernel
    /// predicates ([`UiDirtyScope::wants_window_body`] and siblings) whose TypeScript twins React's
    /// `🛠️ShellHelpers/🟦️.tsx` runs against the same fixture — one selection law per language, never
    /// one per renderer.
    ///
    /// ⚖️ Narrowing was measured as a product STALL before the settle pump existed, and the reason is
    /// worth keeping: a window body's render is also the guest CROSSING that funds the guest's own
    /// background evaluation (`render_with_document` submits a turn, and that turn is what pumps the
    /// guest's worker pool), so a refresh that skips every surface withdraws compute from a brep solve
    /// the UI has nothing to do with — 14 of 16 battery examples froze mid-solve, `box-fillet-preview`
    /// never converging in 180 s at 36 renders against 21.13 s at 96 with the scope forced to `Full`
    /// (ticket 26/09/09/PROCEDURAL-3D-END-TO-END, `📓️wgpu-dirty-scope-refresh-2026-09-14.md` §4).
    ///
    /// That funding is no longer this function's job. [`ShellSettlePump`] owns it: the frame loop
    /// takes one settle step per frame and, whenever nothing is armed and a producer still reports
    /// `computing`, spends exactly one crossing on that producer's own window body. The refresh is
    /// therefore free to render only what a settle actually dirtied, which on a converging edit is
    /// nothing at all for all seven `flowEvalTick` hops and the whole shell only for `toolRunStart`.
    ///
    /// ⚠️ A surface's retirement (`window_ui` remove → `retire_one_surface_document`) stays INSIDE the
    /// per-surface loop, never ahead of it, so a skipped surface keeps the exact document it already
    /// owns instead of being retired and never re-minted.
    pub async fn refresh_ui(&mut self, ask: UiDirtyScope) -> Result<(), String> {
        let pending = self.settle.settle_pump.rendering.as_mut().map_or(UiDirtyScope::None, |(scope, _)| core::mem::replace(scope, UiDirtyScope::None));
        let scope = self.settle.take_owed_refresh().merged_with(ask).merged_with(pending);
        self.refresh_ui_rendered(scope, None).await
    }

    /// 🖼️ [`Self::refresh_ui`] with the guest bodies and reserved sections some of whose reads already
    /// happened off the shell: a surface or section found in `rendered` takes that document, every other
    /// wanted one is read here. An answer for a retired instance returns its documents through
    /// their own `Drop`. Dirt published during the detached read remains owed to the next pass.
    ///
    /// 🧾️ The SHELL-owned leaves (the Command dock, the five Settings leaves, the Marketplace leaf,
    /// every `tool.<id>` leaf and the chat transcript) are not guest-published: they are retained
    /// beside the guest's own panel surfaces so `retire_documents_outside` never sweeps them.
    ///
    /// 🧰️ The utility bar is derived from the app's declared `AppDefinition.utilities` (scoped to the active
    /// window kind) via `ui_wgpu::wgpu::derive_utility_nodes` — the old per-call `plugin.utilities()` fetch and the
    /// `find_active_utility_id` "first pressed toggle" heuristic are gone (Architecture Decision 5).
    /// 🩸️ The `framework.sync.{file,folder,remote}` toggles used to be appended here and painted in
    /// the footer. React builds the same three leaves but hands them to the bottom-left `s-sync-status`
    /// tab's `SyncAttachCard` (`🏛️ShellHost/🟦️.tsx:9076`) — its footer never carries them.
    ///
    /// 🛍️ Deliberately unscoped: the GUEST fetch inside is already claimed to once per app
    /// instance, and what remains is the local republish onto every live node-graph engine host —
    /// the moment a surface minted by THIS pass gets its palette. Skipping that on a partial scope
    /// is how a spotlight silently opens empty.
    ///
    /// 🎬️ Deliberately UNSCOPED, like the shell-owned panel leaves above: these two bodies are the
    /// shell's own projection of state the user moves without any guest round trip (the expanded
    /// action, its staged buffer, the possibles chevron), so a scope that skipped them would leave
    /// a pressed row painting its previous frame forever. The ingress is revision-keyed, so an
    /// unchanged body still pays nothing.
    ///
    /// 🛠️ The TOOL half of the same reader — React's `toolMeasuresByToolId` ref, refreshed on the
    /// scope that names tools so a slider tick inside an armed tool's options repaints its leaf.
    pub async fn refresh_ui_rendered(&mut self, scope: UiDirtyScope, rendered: Option<ShellRenderedRefresh>) -> Result<(), String> {
        let mut latency = semio_renderer_wgpu_host_base::frame_latency::FrameLatencyTimer::start(semio_renderer_wgpu_host_base::frame_latency::latest_frame_authority(), semio_renderer_wgpu_host_base::frame_latency::FrameLatencyStage::ShellRefresh, 1);
        let Some(session) = self.docs.session.clone() else {
            return Ok(());
        };
        if rendered.as_ref().is_some_and(|rendered| rendered.instance_id != session.instance_id) {
            return Ok(());
        }
        let mut read_ahead = rendered.unwrap_or_else(|| ShellRenderedRefresh::empty(session.instance_id));
        self.docs.drain_retained_document_arenas();
        self.as_session().sync_dock();
        let view_state = semio_renderer_wgpu_shell_session::LiveViewState(self.as_session().live_view_state(&session));
        let live_windows = self.dock.dock.window_instances();
        let mut previous_spawned_session = self.docs.spawned_session.clone();
        if live_windows.iter().any(|(id, _)| previous_spawned_session.as_ref().is_some_and(|previous| previous.view_state.window_instances.iter().any(|window| window.id == *id))) {
            return Err("shell: hosted and primary window IDs collide".to_string());
        }
        latency.set_work_items(live_windows.len());
        let measure_windows: Vec<String> = live_windows.iter().map(|(window_id, _)| window_id.clone()).collect();
        let primary_window_ids = measure_windows.clone();
        let mut refresh_effects = Vec::new();
        let mut faults: Vec<(String, String, semio_renderer_wgpu_program_bridge::ProgramFault)> = Vec::new();
        let mut rendered = 0usize;
        let mut visited: Vec<String> = Vec::new();
        {
            let program = self.plugins.plugins.iter().find(|p| p.plugin_id == session.plugin_id).cloned().ok_or("session program missing")?;
            let mut retained: Vec<String> = live_windows.iter().map(|(window_id, _)| window_id.clone()).collect();
            if let Some(previous) = previous_spawned_session.as_ref() {
                retained.extend(previous.view_state.window_instances.iter().map(|window| window.id.clone()));
            }
            self.docs.retire_documents_outside(&retained, true, &mut self.chrome)?;
            for (window_id, window_kind_id) in live_windows {
                let kind = session.app.window_kinds.iter().find(|kind| kind.id == window_kind_id).ok_or_else(|| format!("window kind '{}' is absent from the app", window_kind_id))?;
                if !scope.wants_window_body(&kind.body_key) {
                    continue;
                }
                if kind.surface_kind == semio_ui_declaration::ui::SurfaceKind::Canvas2d {
                    self.plugins.admit_verified_draw_roster_instance(&program, &session.plugin_id, session.instance_id, &session.app, &kind.id, &kind.body_key);
                }
                let authored = kind.surface_kind == semio_ui_declaration::ui::SurfaceKind::Canvas2d && self.plugins.permits_draw_authored_raster_render(&program, &session.plugin_id, session.instance_id, &session.app, &kind.id, &kind.body_key);
                let mut window_view = semio_renderer_wgpu_shell_session::LiveViewState(view_state.for_window_instance(&window_id).ok_or_else(|| format!("window '{}' is absent from the live view", window_id))?);
                self.dock.tree_windows.project_window_viewport(&mut window_view, &kind.body_key, &window_id);
                #[cfg(not(target_arch = "wasm32"))]
                semio_renderer_wgpu_shell_dock::advertise_native_scene_resources(&mut window_view, &window_id, &kind.body_key, kind.surface_kind, authored);
                let previous = self.docs.replace_window_body(window_id.clone(), None);
                self.docs.retire_one_surface_document(previous)?;
                rendered += 1;
                visited.push(window_id.clone());
                debug_log(&format!("[TRACE] wgpu-shell render begin surface={window_id} body={}", kind.body_key));
                let render_started = instant_now_ms();
                declare_boot_subphase(&format!("shell-boot:render:{window_id}"), "enter", 0.0);
                let (document, authored_body, produced_pin) = match read_ahead.surfaces.remove(&window_id) {
                    Some((document, mut effects, authored_body)) => {
                        if authored_body.as_deref().is_some_and(|body| body != kind.body_key.as_str()) { return Err("authored raster roster body changed during detached rendering".into()); }
                        refresh_effects.append(&mut effects);
                        (document, authored_body, read_ahead.authored_roster_component)
                    }
                    None => {
                        let produced_pin = authored.then(|| program.verified_instance_component(session.instance_id)).flatten();
                        let document = program.render_with_document(session.instance_id, &window_id, &kind.body_key, &window_view, None, Some(&mut refresh_effects)).await;
                        (document, authored.then(|| kind.body_key.clone()), produced_pin)
                    }
                };
                match document {
                    Ok(document) => {
                        let current = self.plugins.trusted_draw_roster_digest(session.instance_id).filter(|pin| program.verified_instance_component(session.instance_id) == Some(*pin));
                        let allowed = kind.surface_kind == semio_ui_declaration::ui::SurfaceKind::Canvas2d && self.plugins.permits_draw_authored_raster_render(&program, &session.plugin_id, session.instance_id, &session.app, &kind.id, &kind.body_key);
                        let component = verified_roster_component(&kind.body_key, authored_body.as_deref(), produced_pin, current, allowed);
                        self.docs.record_draw_roster_document(&document, &window_id, session.instance_id, component);
                        let _ = self.docs.replace_window_body(window_id.clone(), Some(document));
                    }
                    Err(error) => faults.push((window_id.clone(), kind.body_key.clone(), error.into())),
                }
                let elapsed = (instant_now_ms() - render_started).max(0.0);
                declare_boot_subphase(&format!("shell-boot:render:{window_id}"), "leave", elapsed);
                debug_log(&format!("[TRACE] wgpu-shell render leave surface={window_id} {elapsed:.0} ms{}", resident_census()));
            }
        }
        let program = self.plugins.plugins.iter().find(|p| p.plugin_id == session.plugin_id).cloned().ok_or("session program missing")?;
        if let Err(error) = self.as_session().refresh_app_document_identity(&program, session.instance_id).await {
            faults.push(("document-identity".into(), "document-identity".into(), error.into()));
        }
        let panel_view = semio_renderer_wgpu_shell_session::LiveViewState(view_state.for_panel());
        let panel_leaves: Vec<(String, String)> = flatten_panel_tab_leaves(&session.app.panel_tabs).into_iter().filter_map(|tab| tab.body_key.as_deref().map(|body_key| (tab.id().to_string(), body_key.to_string()))).collect();
        let panel = if self.plugins.space_mode { panel_state_from_view(&session.view_state)? } else { None };
        let target = panel.and_then(|panel| {
            let active = panel.active_spawned_id?;
            let spawned = panel.spawned_apps.into_iter().find(|app| app.id == active)?;
            let plugin = self.plugins.plugins.iter().find(|program| program.plugin_id == spawned.plugin_id)?.clone();
            let app = plugin.manifest.apps.iter().find(|app| app.id == spawned.app_id)?.clone();
            Some((spawned, plugin, app))
        });
        if primary_window_ids.iter().any(|id| target.as_ref().is_some_and(|(spawned, _, app)| spawned.id == *id && self.dock.hosted_workspace.as_ref().is_none_or(|workspace| workspace.owner != (spawned.plugin_id.clone(), spawned.instance_id, app.id.clone()) || workspace.dock.window_kind_id(&spawned.id).is_some()))) {
            return Err("shell: hosted and primary window IDs collide".to_string());
        }
        let mut committed_cohort = false;
        if let Some((spawned, plugin, app)) = target.as_ref() {
            let owner = (spawned.plugin_id.clone(), spawned.instance_id, app.id.clone());
            let staged = self.dock.hosted_workspace.as_ref().filter(|workspace| workspace.owner == owner).and_then(|workspace| workspace.pending.clone().map(|candidate| (candidate, workspace.pending_mode.clone())));
            if let Some((candidate, mode)) = staged {
                let Some(prior) = previous_spawned_session.as_ref().filter(|prior| prior.plugin_id == spawned.plugin_id && prior.instance_id == spawned.instance_id && prior.app.id == app.id) else {
                    if let Some(workspace) = self.dock.hosted_workspace.as_mut() { workspace.pending = None; workspace.pending_mode = None; workspace.pending_authored_ids = None; }
                    return Err("hosted window owner retired".into());
                };
                let roster = candidate.window_instances();
                let mut unique = std::collections::BTreeSet::new();
                if roster.is_empty() || roster.iter().any(|(id, kind)| !unique.insert(id.clone()) || primary_window_ids.contains(id) || !app.window_kinds.iter().any(|entry| entry.id == *kind) || prior.view_state.window_instances.iter().any(|window| window.id == *id && window.window_kind_id != *kind)) {
                    if let Some(workspace) = self.dock.hosted_workspace.as_mut() { workspace.pending = None; workspace.pending_mode = None; workspace.pending_authored_ids = None; }
                    return Err("shell: hosted window candidate has invalid ownership".into());
                }
                let old: Vec<String> = prior.view_state.window_instances.iter().map(|window| window.id.clone()).collect();
                let added: Vec<_> = roster.iter().filter(|(id, _)| !old.contains(id)).cloned().collect();
                if added.iter().any(|(id, _)| self.docs.window_ui.contains_key(id)) {
                    if let Some(workspace) = self.dock.hosted_workspace.as_mut() { workspace.pending = None; workspace.pending_mode = None; workspace.pending_authored_ids = None; }
                    return Err("shell: hosted window ID is already retained".into());
                }
                let removed: Vec<String> = old.iter().filter(|id| !unique.contains(*id)).cloned().collect();
                let mut next = prior.clone();
                self.windows.project_window_utilities(&mut next.view_state);
                next.view_state.locale = self.prefs.active_locale();
                next.view_state.terminology = self.prefs.active_terminology();
                next.view_state.session_identity = self.directory.session_identity_view();
                let mode_transition = mode.is_some();
                if let Some(mode) = mode { next.view_state.active_mode_id = Some(mode); }
                next.view_state.window_instances = roster.iter().map(|(id, kind)| semio_framework::ViewWindowInstance { id: id.clone(), window_kind_id: kind.clone() }).collect();
                next.view_state.active_utility_by_window_id.retain(|id, _| unique.contains(id));
                for (id, kind_id) in &added {
                    let kind = app.window_kinds.iter().find(|kind| kind.id == *kind_id).ok_or("hosted window kind retired")?;
                    next.view_state.active_utility_by_window_id.insert(id.clone(), WindowState::initial_utility(id, kind));
                }
                let focus = candidate.active_window_id.clone().filter(|id| unique.contains(id)).or_else(|| roster.first().map(|(id, _)| id.clone())).ok_or("hosted layout has no focus")?;
                next.view_state.window_id = Some(focus.clone());
                next.view_state.focused_window_id = Some(focus.clone());
                next.view_state.active_window_kind_id = roster.iter().find(|(id, _)| id == &focus).map(|(_, kind)| kind.clone());
                next.view_state.active_utility_id = next.view_state.active_utility_by_window_id.get(&focus).cloned().flatten();
                next.view_state.tree_windows = self.dock.tree_windows.view_state_fields_for(|id| next.view_state.window_instances.iter().any(|entry| entry.id == id), |_| false);
                let to_render = if mode_transition { &roster } else { &added };
                let mut admitted = Vec::new();
                for (id, kind_id) in to_render {
                    let kind = app.window_kinds.iter().find(|kind| kind.id == *kind_id).ok_or("hosted window kind retired")?;
                    let Some(mut window_view) = next.view_state.for_window_instance(id) else {
                        drop(admitted);
                        if let Some(workspace) = self.dock.hosted_workspace.as_mut() { workspace.pending = None; workspace.pending_mode = None; workspace.pending_authored_ids = None; }
                        return Err("hosted window view retired".into());
                    };
                    self.dock.tree_windows.project_window_viewport(&mut window_view, &kind.body_key, id);
                    match plugin.render(spawned.instance_id, id, &kind.body_key, &window_view).await {
                        Ok(document) => admitted.push((id.clone(), document)),
                        Err(_) => {
                            drop(admitted);
                            self.docs.drain_retained_document_arenas();
                            if let Some(workspace) = self.dock.hosted_workspace.as_mut() { workspace.pending = None; workspace.pending_mode = None; workspace.pending_authored_ids = None; }
                            if !mode_transition {
                                let name = kind.label.resolve(self.prefs.active_terminology(), self.prefs.active_locale());
                                self.chrome.show_window_focus_notice(shell_chrome_string("window.focus.refused", self.prefs.locale_id == "de").replace("{name}", name.as_ref()), false);
                            }
                            return Err("shell: hosted window body failed to render".into());
                        }
                    }
                }
                for (id, document) in admitted {
                    if let Some(previous) = self.docs.replace_window_body(id.clone(), Some(document)) {
                        if let Err(previous) = self.docs.retain_document_for_close(previous) { drop(previous); }
                        self.docs.drain_retained_document_arenas();
                    }
                    visited.push(id);
                }
                committed_cohort = mode_transition;
                let _ = self.docs.replace_spawned_session(Some(next.clone()));
                previous_spawned_session = Some(next);
                if let Some(workspace) = self.dock.hosted_workspace.as_mut() { workspace.dock = candidate; workspace.pending = None; workspace.pending_mode = None; if let Some(authored) = workspace.pending_authored_ids.take() { workspace.authored_ids = authored; } workspace.revision += 1; }
                if !mode_transition {
                    if let Some((_, kind_id)) = roster.iter().find(|(id, _)| id == &focus) {
                        if let Some(kind) = app.window_kinds.iter().find(|kind| &kind.id == kind_id) {
                            let name = kind.label.resolve(self.prefs.active_terminology(), self.prefs.active_locale());
                            self.chrome.show_window_focus_notice(shell_chrome_string("window.focus.opened", self.prefs.locale_id == "de").replace("{name}", name.as_ref()), true);
                        }
                    }
                    self.input.accessibility_focused_control_id = None;
                }
                self.windows.active_window_id = Some(focus);
                let mut retirement_pending = false;
                for id in removed {
                    self.docs.revoke_native_window_scope(&id);
                    self.chrome.chrome_build.agent.retire_window_reads(&id);
                    self.as_session().retire_window_controls(&id);
                    if semio_renderer_wgpu_ui_engine::retained_ui_engine::request_ui_document_close(&id) {
                        if let Some(document) = self.docs.replace_window_body(id.clone(), None) {
                            if let Err(document) = self.docs.retain_document_for_close(document) {
                                let _ = self.docs.replace_window_body(id, Some(document));
                                retirement_pending = true;
                            }
                        }
                    } else { retirement_pending = true; }
                }
                if retirement_pending { self.windows.owe_window_topology_refresh(&mut self.settle); }
            }
        }
        let preserve_hosted_peers = previous_spawned_session.as_ref().zip(target.as_ref()).is_some_and(|(previous, (spawned, _, app))| {
            previous.plugin_id == spawned.plugin_id && previous.instance_id == spawned.instance_id && previous.app.id == app.id
                && (previous.view_state.focused_window_id.as_deref() == Some(spawned.id.as_str()) || previous.view_state.window_instances.iter().any(|window| window.id == spawned.id) || self.dock.hosted_workspace.as_ref().is_some_and(|workspace| workspace.owner == (spawned.plugin_id.clone(), spawned.instance_id, app.id.clone()) && workspace.base_window_id == spawned.id))
        });
        if let Some(previous) = previous_spawned_session.as_ref().filter(|_| !committed_cohort) {
            let continuing_window = target.as_ref().and_then(|(spawned, _, _)| preserve_hosted_peers.then(|| previous.view_state.window_instances.iter().find(|window| window.id == spawned.id).or_else(|| previous.view_state.window_instances.first()).map(|window| window.id.as_str())).flatten());
            for window in &previous.view_state.window_instances {
                if continuing_window.is_some_and(|id| id != window.id) { continue; }
                if let Some(document) = self.docs.replace_window_body(window.id.clone(), None) {
                    if let Err(document) = self.docs.retain_document_for_close(document) {
                        let _ = self.docs.replace_window_body(window.id.clone(), Some(document));
                        return Err("shell: spawned document retirement registry refused the exact prior owner".to_string());
                    }
                }
            }
        }
        let mut next_spawned_session = None;
        if committed_cohort {
            next_spawned_session = previous_spawned_session.clone();
        } else if let Some((spawned, plugin, app)) = target {
            let prior = previous_spawned_session.as_ref().filter(|owner| {
                owner.plugin_id == spawned.plugin_id && owner.instance_id == spawned.instance_id && owner.app.id == app.id
            });
            let retry_base = prior.is_some_and(|owner| owner.view_state.focused_window_id.as_deref() == Some(spawned.id.as_str())) || self.dock.hosted_workspace.as_ref().is_some_and(|workspace| workspace.base_window_id == spawned.id && workspace.dock.window_kind_id(&spawned.id).is_some());
            let selected = prior.filter(|_| preserve_hosted_peers).and_then(|owner| owner.view_state.window_instances.iter().find(|window| window.id == spawned.id).or_else(|| (!retry_base).then(|| owner.view_state.window_instances.first()).flatten()));
            let render_id = selected.map(|window| window.id.clone()).unwrap_or_else(|| spawned.id.clone());
            let kind = match selected {
                Some(window) => app.window_kinds.iter().find(|kind| kind.id == window.window_kind_id).ok_or("hosted window kind retired")?,
                None => app.window_kinds.first(),
            };
            let continuing = prior.filter(|owner| {
                owner.view_state.window_instances.iter().any(|window| window.id == render_id && window.window_kind_id == kind.id)
            });
            match (prior, continuing) {
                (None, _) => { let _ = self.docs.replace_spawned_session(None); }
                (Some(owner), None) => {
                    for window in &owner.view_state.window_instances {
                        if !preserve_hosted_peers || window.id == render_id { self.docs.revoke_native_window_scope(&window.id); }
                    }
                }
                _ => {}
            }
            if let Err(error) = self.as_session().refresh_app_document_identity(&plugin, spawned.instance_id).await {
                faults.push((render_id.clone(), "document-identity".into(), error.into()));
            }
            let mut view_state = continuing.map(|owner| owner.view_state.clone()).unwrap_or_else(|| {
                let initial = WindowState::initial_utility(&render_id, kind);
                ViewModel {
                    active_mode_id: prior.and_then(|owner| owner.view_state.active_mode_id.clone()).or_else(|| Some(app.default_mode_id.clone())),
                    active_window_kind_id: Some(kind.id.clone()),
                    active_utility_id: initial.clone(),
                    session_identity: self.directory.session_identity_view(),
                    locale: self.prefs.active_locale(),
                    terminology: self.prefs.active_terminology(),
                    window_id: Some(render_id.clone()),
                    focused_window_id: Some(render_id.clone()),
                    window_instances: vec![semio_framework::ViewWindowInstance { id: render_id.clone(), window_kind_id: kind.id.clone() }],
                    active_tool_id: prior.and_then(|owner| owner.view_state.active_tool_id.clone()),
                    active_utility_by_window_id: [(render_id.clone(), initial)].into(),
                    ..ViewModel::new(self.prefs.active_locale(), self.prefs.active_terminology())
                }
            });
            if continuing.is_none() && preserve_hosted_peers {
                if let Some(owner) = prior {
                    for window in &owner.view_state.window_instances {
                        if window.id != render_id { view_state.window_instances.push(window.clone()); }
                    }
                    for (window, utility) in &owner.view_state.active_utility_by_window_id {
                        if window != &render_id { view_state.active_utility_by_window_id.insert(window.clone(), utility.clone()); }
                    }
                }
            }
            view_state.locale = self.prefs.active_locale();
            view_state.terminology = self.prefs.active_terminology();
            view_state.session_identity = self.directory.session_identity_view();
            if continuing.is_some() {
                self.windows.project_window_utilities(&mut view_state);
            }
            visited.push(render_id.clone());
            view_state.tree_windows = self.dock.tree_windows.view_state_fields_for(|id| view_state.window_instances.iter().any(|entry| entry.id == id), |_| false);
            let mut window_view = view_state.for_window_instance(&render_id).ok_or("hosted window view retired")?;
            self.dock.tree_windows.project_window_viewport(&mut window_view, &kind.body_key, &render_id);
            match plugin.render(spawned.instance_id, &render_id, &kind.body_key, &window_view).await {
                Ok(document) => {
                    let _ = self.docs.replace_window_body(render_id.clone(), Some(document));
                    if let Some(workspace) = self.dock.hosted_workspace.as_ref().filter(|workspace| workspace.owner == (spawned.plugin_id.clone(), spawned.instance_id, app.id.clone())) {
                        for (id, kind_id) in workspace.dock.window_instances() {
                            if !view_state.window_instances.iter().any(|window| window.id == id) {
                                if let Some(kind) = app.window_kinds.iter().find(|kind| kind.id == kind_id) {
                                    let initial = WindowState::initial_utility(&id, kind);
                                    view_state.active_utility_by_window_id.insert(id.clone(), initial);
                                    view_state.window_instances.push(semio_framework::ViewWindowInstance { id, window_kind_id: kind_id });
                                }
                            }
                        }
                    }
                    let siblings = view_state.window_instances.clone();
                    for window in siblings.into_iter().filter(|window| window.id != render_id) {
                        let Some(kind) = app.window_kinds.iter().find(|kind| kind.id == window.window_kind_id) else { continue };
                        if visited.contains(&window.id) || !scope.wants_window_body(&kind.body_key) { continue; }
                        let prior_body = self.docs.replace_window_body(window.id.clone(), None);
                        self.docs.retire_one_surface_document(prior_body)?;
                        let mut sibling_view = view_state.for_window_instance(&window.id).ok_or("hosted window view retired")?;
                        self.dock.tree_windows.project_window_viewport(&mut sibling_view, &kind.body_key, &window.id);
                        visited.push(window.id.clone());
                        match plugin.render(spawned.instance_id, &window.id, &kind.body_key, &sibling_view).await {
                            Ok(document) => { let _ = self.docs.replace_window_body(window.id.clone(), Some(document)); }
                            Err(error) => {
                                faults.push((window.id.clone(), kind.body_key.clone(), error.into()));
                                view_state.window_instances.retain(|entry| entry.id != window.id);
                                view_state.active_utility_by_window_id.remove(&window.id);
                                if self.windows.active_window_id.as_deref() == Some(window.id.as_str()) {
                                    self.windows.active_window_id = Some(render_id.clone());
                                    view_state.window_id = Some(render_id.clone());
                                    view_state.focused_window_id = Some(render_id.clone());
                                    if let Some(workspace) = self.dock.hosted_workspace.as_mut() { workspace.dock.sync_active_window(&render_id); }
                                }
                            }
                        }
                    }
                    next_spawned_session = Some(ActiveSession { plugin_id: spawned.plugin_id, instance_id: spawned.instance_id, app, view_state });
                }
                Err(error) => {
                    faults.push((render_id.clone(), kind.body_key.clone(), error.into()));
                    if prior.is_some() {
                        view_state.window_instances.retain(|window| window.id != render_id);
                        view_state.active_utility_by_window_id.remove(&render_id);
                        view_state.window_id = None;
                        view_state.active_window_kind_id = None;
                        view_state.active_utility_id = None;
                        next_spawned_session = Some(ActiveSession { plugin_id: spawned.plugin_id, instance_id: spawned.instance_id, app, view_state });
                    }
                }
            }
        }
        let _ = self.docs.replace_spawned_session(next_spawned_session);
        if self.dock.hosted_workspace.as_ref().is_some_and(|workspace| self.docs.spawned_session.as_ref().is_none_or(|session| workspace.owner != (session.plugin_id.clone(), session.instance_id, session.app.id.clone()))) {
            self.dock.hosted_workspace = None;
        }
        if let Some(previous) = previous_spawned_session.as_ref() {
            for window in &previous.view_state.window_instances {
                let survives = self.docs.spawned_session.as_ref().is_some_and(|current| {
                    current.plugin_id == previous.plugin_id && current.instance_id == previous.instance_id && current.app.id == previous.app.id
                        && current.view_state.window_instances.iter().any(|next| next.id == window.id && next.window_kind_id == window.window_kind_id)
                });
                if !survives {
                    self.chrome.chrome_build.agent.retire_window_reads(&window.id);
                    self.docs.revoke_native_window_scope(&window.id);
                    self.as_session().retire_window_controls(&window.id);
                }
            }
        }
        if let Some(spawned) = self.docs.spawned_session.as_ref() {
            for window in &spawned.view_state.window_instances {
                self.windows.window_control_mounts.admit(&window.id);
                let initial = spawned.view_state.active_utility_by_window_id.get(&window.id).and_then(Option::as_deref);
                self.windows.admit_window_utility(&window.id, || initial.map(str::to_owned));
            }
        }
        self.as_session().sync_command_drafts();
        let owner = self.docs.input_session(self.windows.active_window_id.as_deref(), &self.plugins);
        let key = owner.map(|owner| (owner.plugin_id.clone(), owner.instance_id));
        let changed = self.windows.tool_measures_owner != key || self.windows.tool_measures_window_id != self.windows.active_window_id;
        if changed {
            self.windows.tool_measures.clear();
            self.windows.tool_measures_owner = key;
        }
        if (changed || scope.wants_section(UiDirtySection::Tools)) && !self.docs.tool_panel_tabs(self.windows.active_window_id.as_deref(), &self.plugins, &self.prefs).is_empty() {
            if let Some(owner) = owner {
                let primary = owner.plugin_id == session.plugin_id && owner.instance_id == session.instance_id;
                let tool_view = if primary { view_state.for_focused_window() } else { owner.view_state.for_focused_window() };
                if primary && read_ahead.tools.as_ref().is_some_and(|(focus, _)| focus != &tool_view.focused_window_id) {
                    self.settle.owe_refresh(UiDirtyScope::tool_measures_only());
                } else {
                    let tool_program = self.plugins.plugins.iter().find(|entry| entry.plugin_id == owner.plugin_id).cloned().ok_or("tool program missing")?;
                    let tools = if primary { read_ahead.tools.take().map(|(_, section)| section) } else { None };
                    let instance_id = owner.instance_id;
                    visited.push(semio_framework::UiRefreshSection::Tools.body_key().to_string());
                    self.windows.refresh_tool_measures(&tool_program, instance_id, &tool_view, tools, &mut faults, &mut self.docs).await?;
                    self.windows.tool_measures_window_id.clone_from(&self.windows.active_window_id);
                }
            }
        } else {
            self.windows.tool_measures_window_id.clone_from(&self.windows.active_window_id);
        }
        if let Some((_, Ok(unused))) = read_ahead.tools.take() {
            self.docs.retire_one_surface_document(Some(unused))?;
        }
        let shell_leaves: Vec<String> = self.docs.shell_owned_panel_leaves(self.windows.active_window_id.as_deref(), &self.chrome, &self.plugins, &self.prefs);
        let retained: Vec<String> = panel_leaves.iter().map(|(id, _)| id.clone()).chain(shell_leaves.iter().cloned()).collect();
        self.docs.retire_documents_outside(&retained, false, &mut self.chrome)?;
        for tab_id in shell_leaves {
            match self.as_session().publish_shell_panel_document(&tab_id) {
                Ok(Some(document)) => {
                    let previous = self.docs.panel_documents.insert(tab_id.clone(), document);
                    self.docs.retire_one_surface_document(previous)?;
                }
                Ok(None) => {}
                Err(error) => faults.push((tab_id.clone(), tab_id.clone(), error.into())),
            }
        }
        for (tab_id, body_key) in panel_leaves {
            if !scope.wants_panel_body(&body_key) {
                continue;
            }
            let previous = self.docs.panel_documents.remove(&tab_id);
            self.docs.retire_one_surface_document(previous)?;
            rendered += 1;
            visited.push(tab_id.clone());
            debug_log(&format!("[TRACE] wgpu-shell render begin surface={tab_id} body={body_key}"));
            let render_started = instant_now_ms();
            declare_boot_subphase(&format!("shell-boot:render:{tab_id}"), "enter", 0.0);
            let document = match read_ahead.surfaces.remove(&tab_id) {
                Some((document, mut effects, authored_body)) => {
                    if authored_body.is_some() { return Err("panel document unexpectedly claimed an authored raster roster".into()); }
                    refresh_effects.append(&mut effects);
                    document
                }
                None => program.render_with_document(session.instance_id, &tab_id, &body_key, &panel_view, None, Some(&mut refresh_effects)).await,
            };
            match document {
                Ok(document) => {
                    self.docs.record_draw_roster_document(&document, &tab_id, session.instance_id, None);
                    let reveal = tab_id == FRAMEWORK_PANEL_TAB_TOOL_RUN_ID && tool_run_panel_reveals(&mut self.plugins.tool_run_panel_runs, &document)?;
                    if tab_id == FRAMEWORK_PANEL_TAB_TOOL_RUN_ID && self.opening.set_tool_runs(&session.plugin_id, tool_run_panel_tasks(&document)?) {
                        self.settle.owe_refresh(UiDirtyScope::Full);
                    }
                    self.docs.panel_documents.insert(tab_id.clone(), document);
                    if reveal {
                        self.dock.chrome_tour_reveal_panel_tab(&session, &tab_id, &mut self.settle, &self.plugins);
                    }
                }
                Err(error) => faults.push((tab_id.clone(), body_key.clone(), error.into())),
            }
            let elapsed = (instant_now_ms() - render_started).max(0.0);
            declare_boot_subphase(&format!("shell-boot:render:{tab_id}"), "leave", elapsed);
            debug_log(&format!("[TRACE] wgpu-shell render leave surface={tab_id} {elapsed:.0} ms{}", resident_census()));
        }
        self.as_session().refresh_app_catalogue(&program, session.instance_id, &panel_view, read_ahead.catalogue.take()).await;
        let refresh_engagements = scope.wants_section(UiDirtySection::Engagements);
        if refresh_engagements {
            visited.push(semio_framework::UiRefreshSection::Engagements.body_key().to_string());
            if self.windows.refresh_window_engagements(&program, session.instance_id, &view_state, read_ahead.engagements.take(), &mut faults, &mut self.docs).await? {
                let scope = self.dock.apply_requested_utilities(&mut self.windows, &self.plugins, &mut self.chrome, &mut self.docs, &session, &view_state);
                self.settle.owe_refresh(scope);
            }
        }
        if let Some(spawned) = self.docs.spawned_session.clone().filter(|owner| {
            (refresh_engagements || previous_spawned_session.as_ref().is_none_or(|previous| !same_session(previous, owner)))
                && owner.view_state.window_instances.iter().all(|window| self.dock.dock.window_kind_id(&window.id).is_none())
        }) {
            let program = self.plugins.plugins.iter().find(|entry| entry.plugin_id == spawned.plugin_id).cloned().ok_or("spawned engagement program missing")?;
            let view = semio_renderer_wgpu_shell_session::LiveViewState(self.as_session().live_view_state(&spawned));
            if self.windows.refresh_window_engagements(&program, spawned.instance_id, &view, None, &mut faults, &mut self.docs).await? {
                let scope = self.dock.apply_requested_utilities(&mut self.windows, &self.plugins, &mut self.chrome, &mut self.docs, &spawned, &view);
                self.settle.owe_refresh(scope);
            }
        }
        let action_windows = self.dock.mounted_window_ids(&self.docs, &self.plugins);
        visited.extend(action_windows.iter().map(|window_id| window_actions_surface_id(window_id)));
        visited.extend(action_windows.iter().map(|window_id| window_search_surface_id(window_id)));
        self.refresh_window_action_panes(&action_windows, &mut faults)?;
        if scope.wants_section(UiDirtySection::Measures) {
            visited.push(semio_framework::UiRefreshSection::Measures.body_key().to_string());
            visited.extend(measure_windows.iter().map(|window_id| window_measures_surface_id(window_id)));
            self.windows.refresh_window_measures(&program, session.instance_id, &view_state, read_ahead.measures.take(), &measure_windows, &mut faults, &mut self.docs).await?;
        }
        self.windows.active_utilities = self.docs.input_session(self.windows.active_window_id.as_deref(), &self.plugins).map(|owner| self.dock.derive_utility_nodes(owner, &self.prefs, &self.windows)).unwrap_or_default();
        let earned = self.docs.host_effect_earned_scope(&refresh_effects);
        self.queue_session_effects(&session, refresh_effects);
        self.settle.owe_refresh(earned);
        self.prefs.settle_surface_faults(faults, &visited, &mut self.chrome, &mut self.plugins);
        if self.windows.window_topology_refresh_owed {
            self.as_session().complete_window_topology_refresh();
        }
        debug_log(&format!("[TRACE] wgpu-shell refresh scope={} rendered={rendered}", refresh_scope_label(&scope)));
        Ok(())
    }
}

//#endregion ShellLifecycle

