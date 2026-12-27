//! 🧩️ Plugin, extension and chat actions: install, reload and uninstall of plugins and extensions, chat drafts and tool call cancellation. See [`super`].

use super::*;

#[cfg(all(test, not(target_arch = "wasm32")))]
mod plugin_group_tests {
    use super::{validate_plugin_group, order_plugin_group};

    #[test]
    fn native_roster_plan_matches_portable_cases() {
        let cases: Vec<serde_json::Value> = serde_json::from_str(include_str!("🧪️native-roster-plan.json")).unwrap();
        for case in cases {
            let resident = serde_json::from_value(case["resident"].clone()).unwrap();
            let catalog = serde_json::from_value(case["catalog"].clone()).unwrap();
            let known = serde_json::from_value(case["known"].clone()).unwrap();
            let suppressed = serde_json::from_value(case["suppressed"].clone()).unwrap();
            let plan = super::plan_native_roster(&resident, &known, &catalog, &suppressed);
            assert_eq!(plan.replacements, serde_json::from_value::<Vec<String>>(case["replace"].clone()).unwrap(), "{}", case["name"]);
            assert_eq!(plan.removals, serde_json::from_value::<Vec<String>>(case["remove"].clone()).unwrap(), "{}", case["name"]);
            assert_eq!(plan.insertions, serde_json::from_value::<Vec<String>>(case["install"].clone()).unwrap(), "{}", case["name"]);
        }
    }

    #[test]
    fn detached_native_reload_rechecks_ownership_before_publication() {
        let cases: Vec<serde_json::Value> = serde_json::from_str(include_str!("🧪️native-reload-sequencing.json")).unwrap();
        for case in cases {
            assert_eq!(super::native_reload_can_publish(case["cancelled"].as_bool().unwrap(), case["residentsMatch"].as_bool().unwrap(), case["eligible"].as_bool().unwrap()), case["publish"].as_bool().unwrap(), "{}", case["name"]);
        }
    }

    #[test]
    fn active_session_blocks_destructive_group_operations() {
        let ids = vec!["alpha".to_string(), "beta".to_string()];
        assert!(validate_plugin_group(&ids, Some("beta")).is_err());
        assert!(validate_plugin_group(&ids, Some("other")).is_ok());
        assert!(validate_plugin_group(&ids, None).is_ok());
    }

    #[test]
    fn dependencies_load_first_and_cycles_are_refused() {
        let graph = vec![("app".to_string(), vec!["base".to_string()]), ("base".to_string(), vec![])];
        assert_eq!(order_plugin_group(&["app".into()], &graph).unwrap(), vec!["base", "app"]);
        assert!(order_plugin_group(&["missing".into()], &graph).is_err());
        let cycle = vec![("a".to_string(), vec!["b".to_string()]), ("b".to_string(), vec!["a".to_string()])];
        assert!(order_plugin_group(&["a".into()], &cycle).is_err());
    }

    #[test]
    fn browser_reload_validates_portable_candidate_closures() {
        let cases: Vec<serde_json::Value> = serde_json::from_str(include_str!("../../../../../../../../../🎯️targets/🧊️wgpu/🎞️frame-worker/plugin-reload.cases.json")).unwrap();
        for case in cases {
            let selected: Vec<String> = serde_json::from_value(case["selected"].clone()).unwrap();
            let installed: std::collections::BTreeSet<String> = serde_json::from_value(case["resident"].clone()).unwrap();
            let staged: std::collections::BTreeSet<String> = serde_json::from_value(case["expected"].clone()).unwrap();
            let graph: Vec<(String, Vec<String>)> = serde_json::from_value::<std::collections::BTreeMap<String, Vec<String>>>(case["dependencies"].clone()).unwrap().into_iter().collect();
            let result = super::validate_browser_reload_closure(&selected, &installed, &staged, &graph);
            if case["name"] == "cycle is bounded" { assert!(result.is_err()); } else {
                let closure = result.unwrap();
                if staged.contains("b") { assert!(closure.iter().position(|id| id == "b") < closure.iter().position(|id| id == "a")); }
                let mut extra = staged.clone();
                extra.insert("unrelated".into());
                assert!(super::validate_browser_reload_closure(&selected, &installed, &extra, &graph).is_err());
            }
        }
    }

    #[test]
    fn group_load_order_matches_the_portable_plan() {
        let cases: Vec<serde_json::Value> = serde_json::from_str(include_str!("../../../../../../../../🏛️ShellHost/🚀️plugin-lifecycle/group-plan.cases.json")).unwrap();
        for case in cases {
            let graph: Vec<_> = case["entries"].as_array().unwrap().iter().map(|entry| {
                let dependencies = entry["dependencies"].as_array().into_iter().flatten()
                    .filter(|dependency| dependency["activation"].as_str() != Some("on-demand"))
                    .map(|dependency| dependency["pluginId"].as_str().unwrap().to_string()).collect();
                (entry["pluginId"].as_str().unwrap().to_string(), dependencies)
            }).collect();
            let selected: Vec<String> = serde_json::from_value(case["selected"].clone()).unwrap();
            let active: Vec<String> = serde_json::from_value(case["active"].clone()).unwrap();
            let expected: Vec<String> = serde_json::from_value(case["expected"]["load"].clone()).unwrap();
            let plan = order_plugin_group(&selected, &graph);
            assert_eq!(plan.is_err(), case["error"].as_bool().unwrap_or(false), "{}", case["name"]);
            if let Ok(mut ordered) = plan {
                let reload = case["reload"].as_bool().unwrap_or(false);
                ordered.retain(|id| !active.contains(id) || (reload && selected.contains(id)));
                assert_eq!(ordered, expected, "{}", case["name"]);
            }
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn native_reload_can_publish(cancelled: bool, residents_match: bool, eligible: bool) -> bool {
    !cancelled && residents_match && eligible
}

#[cfg(not(target_arch = "wasm32"))]
fn native_catalog_entry_matches(left: &ProgramBridgeEntry, right: &ProgramBridgeEntry) -> bool {
    left.plugin_id == right.plugin_id && left.package_id == right.package_id && left.component_sha256 == right.component_sha256
        && left.wasm_artifact_path() == right.wasm_artifact_path() && left.native_consumes() == right.native_consumes() && left.native_artifact_kinds() == right.native_artifact_kinds()
        && serde_json::to_value(&left.manifest).ok().zip(serde_json::to_value(&right.manifest).ok()).is_some_and(|(a, b)| a == b)
}

#[cfg(not(target_arch = "wasm32"))]
struct NativeRosterPlan { replacements: Vec<String>, removals: Vec<String>, insertions: Vec<String> }

#[cfg(not(target_arch = "wasm32"))]
fn plan_native_roster(resident: &std::collections::BTreeMap<String, serde_json::Value>, known: &std::collections::BTreeSet<String>, catalog: &std::collections::BTreeMap<String, serde_json::Value>, suppressed: &std::collections::BTreeSet<String>) -> NativeRosterPlan {
    let replacements = resident.iter().filter_map(|(id, old)| catalog.get(id).filter(|next| *next != old).map(|_| id.clone())).collect();
    let removals = resident.keys().filter(|id| !catalog.contains_key(*id)).cloned().collect();
    let insertions = catalog.keys().filter(|id| !known.contains(*id) && !resident.contains_key(*id) && !suppressed.contains(*id)).cloned().collect();
    NativeRosterPlan { replacements, removals, insertions }
}

#[cfg(not(target_arch = "wasm32"))]
fn native_roster_projection(entry: &ProgramBridgeEntry) -> Result<serde_json::Value, String> {
    Ok(serde_json::json!({ "package": entry.package_id.as_deref(), "component": entry.component_sha256.as_deref(), "manifest": serde_json::to_value(&entry.manifest).map_err(|error| error.to_string())?, "consumes": entry.native_consumes(), "activationKinds": entry.native_artifact_kinds() }))
}

fn validate_plugin_group(ids: &[String], active: Option<&str>) -> Result<(), String> {
    if active.is_some_and(|id| ids.iter().any(|candidate| candidate == id)) {
        return Err("cannot unload or reload the active session plugin".into());
    }
    Ok(())
}

fn order_plugin_group(ids: &[String], graph: &[(String, Vec<String>)]) -> Result<Vec<String>, String> {
    use std::collections::{HashMap, HashSet};

    let dependencies: HashMap<_, _> = graph.iter().map(|(id, dependencies)| (id.as_str(), dependencies)).collect();
    let mut visiting = HashSet::new();
    let mut visited = HashSet::new();
    let mut ordered = Vec::new();
    for root in ids {
        let mut pending = vec![(root.as_str(), false)];
        while let Some((id, complete)) = pending.pop() {
            if complete {
                visiting.remove(id);
                visited.insert(id);
                ordered.push(id.to_string());
                continue;
            }
            if visited.contains(id) { continue; }
            if !visiting.insert(id) { return Err(format!("plugin dependency cycle at {id}")); }
            let children = dependencies.get(id).ok_or_else(|| format!("plugin dependency {id} is unavailable"))?;
            pending.push((id, true));
            pending.extend(children.iter().rev().map(|child| (child.as_str(), false)));
        }
    }
    Ok(ordered)
}

fn validate_browser_reload_closure(
    selected: &[String], installed: &std::collections::BTreeSet<String>, staged: &std::collections::BTreeSet<String>, graph: &[(String, Vec<String>)],
) -> Result<Vec<String>, String> {
    if selected.iter().any(|id| !staged.contains(id)) || staged.iter().any(|id| installed.contains(id) && !selected.contains(id)) {
        return Err("browser reload returned an invalid candidate set".into());
    }
    let closure = order_plugin_group(selected, graph)?;
    let expected: std::collections::BTreeSet<_> = closure.iter().filter(|id| selected.contains(id) || !installed.contains(*id)).cloned().collect();
    if *staged != expected { return Err("browser reload returned an invalid dependency closure".into()); }
    Ok(closure)
}


impl<'ctx> ActionsCtx<'ctx> {
    /// 🛑️ Checks live document and dependency ownership before retiring plugins.
    fn preflight_plugin_retirement(&self, ids: &[String]) -> Result<(), String> {
        validate_plugin_group(ids, self.docs.session.as_ref().map(|session| session.plugin_id.as_str()))?;
        validate_plugin_group(ids, self.docs.spawned_session.as_ref().map(|session| session.plugin_id.as_str()))?;
        if self.opening.document_opening.as_ref().is_some_and(|opening| opening.running() && ids.contains(&opening.plugin_id)) || !self.opening.import_transfers.is_empty() {
            return Err("cannot retire plugins during a document operation".into());
        }
        #[cfg(not(target_arch = "wasm32"))]
        if self.opening.runtime_actors.as_ref().is_some_and(|actors| actors.iter().any(|actor| actor.resident && ids.contains(&actor.plugin_id))) {
            return Err("cannot retire plugins with resident actors".into());
        }
        for entry in &self.plugins.plugins {
            if !ids.contains(&entry.plugin_id) && entry.manifest.dependencies.iter().any(|dependency| ids.contains(&dependency.plugin_id)) {
                return Err(format!("plugin {} depends on a selected plugin", entry.plugin_id));
            }
        }
        Ok(())
    }

    /// 🌐️ Applies a lifecycle operation to an exact browser catalogue group.
    #[cfg(target_arch = "wasm32")]
    pub(super) async fn framework_plugin_group(&mut self, action: &ActionDescriptor) -> Result<(), String> {
        let tag = action.args.as_ref().and_then(|args| args.get("tag")).and_then(|value| value.as_str()).filter(|tag| !tag.is_empty()).ok_or("plugin group tag is required")?;
        let groups = self.plugins.plugin_group_metadata();
        let issued = action.args.as_ref().and_then(|args| args.get("hubGeneration")).and_then(|value| value.as_str()).map(ToOwned::to_owned);
        let mut ids: Vec<_> = if let Some(generation) = &issued {
            let snapshot = self.plugins.browser_hub_snapshot.as_ref().ok_or("Hub discovery snapshot is unavailable")?;
            if &snapshot.generation_id != generation { return Err("Hub discovery snapshot was withdrawn".into()); }
            snapshot.plugins.iter().filter(|row| row.tags.iter().any(|value| value == tag)).map(|row| row.plugin_id.clone()).collect()
        } else {
            groups.iter().filter(|(_, metadata)| metadata.tags.iter().any(|value| value == tag)).map(|(id, _)| id.clone()).collect()
        };
        ids.sort_unstable();
        if ids.is_empty() { return Err(format!("no plugins have tag {tag}")); }
        let destructive = action.action == "unloadPluginGroup";
        let reloading = action.action == "reloadPluginGroup";
        let staged_load = !destructive && !reloading && (issued.is_some() || semio_renderer_wgpu_program_bridge::can_reload_js_plugin_group());
        if staged_load || (destructive && issued.is_some()) {
            ids.retain(|id| self.plugins.plugins.iter().any(|entry| &entry.plugin_id == id) == destructive);
            if ids.is_empty() { return Ok(()); }
        }
        if reloading || staged_load {
            return self.reload_browser_plugins(tag, &ids, issued).await;
        }
        if destructive { self.preflight_plugin_retirement(&ids)?; }
        let graph: Vec<_> = groups.into_iter()
            .map(|(id, metadata)| {
                let mut deps = metadata.dependencies;
                if destructive { deps.retain(|dep| ids.binary_search(dep).is_ok()); }
                (id, deps)
            }).collect();
        let mut ordered = order_plugin_group(&ids, &graph)?;
        if destructive {
            ordered.retain(|id| ids.contains(id) && self.plugins.plugins.iter().any(|entry| entry.plugin_id == *id));
            ordered.reverse();
            if ordered.is_empty() { return Ok(()); }
            let (retired, failure) = semio_renderer_wgpu_program_bridge::retire_js_plugin_group(&ordered).await?;
            for id in &retired {
                self.docs.uninstall_plugin(id, &mut self.plugins, &mut self.directory);
            }
            if retired.is_empty() { return failure.map_or(Ok(()), Err); }
            self.settle.owe_refresh(UiDirtyScope::Full);
            let mut recorded = Ok(());
            for id in &retired {
                recorded = recorded.and(self.note_shell_setting_command("os.uninstallPlugin", Some(id)).await);
            }
            let projected = self.as_window_actions().push_contributions().await;
            return failure.map_or(Ok(()), Err).and(recorded).and(projected);
        }
        let mut changed = false;
        let operation = async {
            for id in ordered {
                if self.plugins.plugins.iter().any(|entry| entry.plugin_id == id) { continue; }
                self.plugins.install_plugin(&id).await?;
                changed = true;
                self.settle.owe_refresh(UiDirtyScope::Full);
                self.note_shell_setting_command("os.installPlugin", Some(&id)).await?;
            }
            Ok(())
        }.await;
        if changed {
            let projected = self.as_window_actions().push_contributions().await;
            operation.and(projected)
        } else {
            operation
        }
    }

    /// 📇️ Refreshes the separately authorised Hub marketplace snapshot.
    #[cfg(target_arch = "wasm32")]
    pub(super) fn refresh_browser_hub_plugins(&mut self) -> Result<(), String> {
        use semio_renderer_wgpu_shell_plugins::{BrowserHubRefresh, ShellPluginInstall, ShellPluginInstallPhase};
        if !semio_renderer_wgpu_program_bridge::can_discover_js_hub_plugins() { return Err("Hub discovery is unavailable".into()); }
        if self.plugins.plugin_install.as_ref().is_some_and(|install| matches!(install.phase, ShellPluginInstallPhase::Failed(_) | ShellPluginInstallPhase::Cancelled)) { self.plugins.plugin_install = None; }
        if self.plugins.plugin_install.is_some() { return Err("a plugin lifecycle operation is already in progress".into()); }
        self.plugins.browser_hub_snapshot = None;
        let cancel = semio_framework_async::CancelToken::root_now();
        let requested = cancel.clone();
        let answer = ShellDetached::spawn_waking(async move {
            if requested.is_cancelled_now() { return Err("Hub discovery was cancelled".to_string()); }
            let snapshot = semio_renderer_wgpu_program_bridge::discover_js_hub_plugins("hub discovery").await?;
            if requested.is_cancelled_now() { return Err("Hub discovery was cancelled".to_string()); }
            Ok(snapshot)
        });
        self.plugins.plugin_install = Some(ShellPluginInstall::new(semio_renderer_wgpu_shell_plugins::HUB_DISCOVERY_INSTALL_TARGET.into(), ShellPluginInstallPhase::Resolving, None, cancel.clone()));
        self.plugins.browser_hub_refresh = Some(BrowserHubRefresh { cancel, answer });
        self.settle.owe_refresh(UiDirtyScope::Full);
        Ok(())
    }

    /// 📬️ Publishes a completed Hub snapshot on a fresh shell turn.
    #[cfg(target_arch = "wasm32")]
    pub fn poll_browser_hub_plugins(&mut self) -> bool {
        use semio_renderer_wgpu_shell_plugins::ShellPluginInstallPhase;
        let Some(task) = self.plugins.browser_hub_refresh.as_ref() else { return false; };
        let Some(result) = task.answer.take() else { return false; };
        let cancelled = task.cancel.is_cancelled_now();
        self.plugins.browser_hub_refresh.take();
        match result {
            Ok(snapshot) if !cancelled => { self.plugins.browser_hub_snapshot = Some(snapshot); self.plugins.plugin_install = None; }
            outcome => { if let Some(install) = self.plugins.plugin_install.as_mut() { install.phase = if cancelled { ShellPluginInstallPhase::Cancelled } else { ShellPluginInstallPhase::Failed(outcome.err().unwrap_or_else(|| "Hub discovery was cancelled".into())) }; } }
        }
        self.settle.owe_refresh(UiDirtyScope::Full);
        true
    }

    /// 🔁️ Admits every browser replacement and its exact prerequisite versions before group publication.
    #[cfg(target_arch = "wasm32")]
    async fn reload_browser_plugins(&mut self, operation: &str, selected: &[String], issued: Option<String>) -> Result<(), String> {
        use semio_renderer_wgpu_shell_plugins::{ShellPluginInstall, ShellPluginInstallPhase};

        if !semio_renderer_wgpu_program_bridge::can_reload_js_plugin_group() { return Err("browser group reload is unavailable".into()); }
        if self.plugins.plugin_install.is_some() { return Err("a plugin lifecycle operation is already in progress".into()); }
        self.preflight_plugin_retirement(selected)?;
        let installed: std::collections::BTreeSet<_> = self.plugins.plugins.iter().map(|entry| entry.plugin_id.clone()).collect();
        let scoped = issued.is_some() || selected.iter().any(|id| !self.plugins.plugin_group_metadata().contains_key(id));
        let resident: Vec<_> = installed.iter().cloned().collect();
        let cancel = semio_framework_async::CancelToken::root_now();
        let requested = selected.to_vec();
        let operation = operation.to_string();
        let task_operation = operation.clone();
        let task_selected = requested.clone();
        let hub_generation = issued.clone();
        let worker_cancel = cancel.clone();
        let answer = ShellDetached::spawn_waking(async move {
            if worker_cancel.is_cancelled_now() { Err("plugin group reload was cancelled".to_string()) }
            else if scoped { semio_renderer_wgpu_program_bridge::prepare_js_scoped_plugin_reload(&task_operation, &task_selected, &resident, issued.as_deref()).await }
            else { semio_renderer_wgpu_program_bridge::prepare_js_plugin_reload(&task_operation, &task_selected, &resident).await }
        });
        self.plugins.plugin_install = Some(ShellPluginInstall::new(operation.clone(), ShellPluginInstallPhase::Loading, None, cancel.clone()));
        self.plugins.browser_reload = Some(semio_renderer_wgpu_shell_plugins::BrowserPluginReload { operation, selected: requested, residents: self.plugins.plugins.clone(), granting: false, hub_generation, cancel, answer });
        self.settle.owe_refresh(UiDirtyScope::Full);
        Ok(())
    }

    /// 📬️ Admits a prepared browser generation under a fresh interaction checkout.
    #[cfg(target_arch = "wasm32")]
    pub async fn poll_browser_plugin_reload(&mut self) -> bool {
        use semio_renderer_wgpu_shell_plugins::ShellPluginInstallPhase;
        let Some(task) = self.plugins.browser_reload.as_ref() else { return false; };
        let Some(result) = task.answer.take() else { return false; };
        let selected = task.selected.clone();
        let residents = task.residents.clone();
        let cancel = task.cancel.clone();
        let granting = task.granting;
        let hub_generation = task.hub_generation.clone();
        let installed: std::collections::BTreeSet<_> = self.plugins.plugins.iter().map(|entry| entry.plugin_id.clone()).collect();
        let validated = (|| {
            if cancel.is_cancelled_now() { return Err("plugin group reload was cancelled".to_string()); }
            if residents.len() != self.plugins.plugins.len() || residents.iter().zip(&self.plugins.plugins).any(|(old, current)| !old.same_browser_identity(current) || old.plugin_id != current.plugin_id || old.manifest != current.manifest || old.package_id != current.package_id || old.component_sha256 != current.component_sha256) { return Err("browser plugin residents changed during reload".to_string()); }
            self.preflight_plugin_retirement(&selected)?;
            let prepared = result?;
            if cancel.is_cancelled_now() { return Err("plugin group reload was cancelled".into()); }
            let staged: std::collections::BTreeSet<_> = prepared.entries().iter().map(|entry| entry.plugin_id.clone()).collect();
            let planned: std::collections::BTreeMap<_, _> = self.plugins.plugins.iter().chain(prepared.entries()).map(|entry| (entry.plugin_id.as_str(), entry)).collect();
            let graph: Vec<_> = planned.values().map(|entry| (entry.plugin_id.clone(), entry.manifest.dependencies.iter().map(|dependency| dependency.plugin_id.clone()).collect())).collect();
            let closure = validate_browser_reload_closure(&selected, &installed, &staged, &graph)?;
            let manifests: Vec<_> = closure.iter().map(|id| planned[id.as_str()].manifest.clone()).collect();
            drop(planned);
            semio_framework::manifest::resolve_load_order(&manifests).map_err(|error| format!("plugin dependency graph: {error:?}"))?;
            if cancel.is_cancelled_now() { return Err("plugin group reload was cancelled".into()); }
            let ids: Vec<_> = closure.into_iter().filter(|id| staged.contains(id)).collect();
            Ok((prepared, ids))
        })();
        let (prepared, ids) = match validated {
            Ok(value) => value,
            Err(error) => {
                let cancelled = cancel.is_cancelled_now();
                if hub_generation.as_ref().is_some_and(|generation| self.plugins.browser_hub_snapshot.as_ref().is_some_and(|snapshot| &snapshot.generation_id == generation)) { self.plugins.browser_hub_snapshot = None; }
                self.plugins.browser_reload.take();
                if let Some(install) = self.plugins.plugin_install.as_mut() { install.phase = if cancelled { ShellPluginInstallPhase::Cancelled } else { ShellPluginInstallPhase::Failed(error) }; }
                self.settle.owe_refresh(UiDirtyScope::Full);
                return true;
            }
        };
        if prepared.is_scoped() && !granting {
            let grant_cancel = cancel.clone();
            let answer = ShellDetached::spawn_waking(async move {
                if grant_cancel.is_cancelled_now() { return Err("plugin group reload was cancelled".to_string()); }
                prepared.grant().await?;
                if grant_cancel.is_cancelled_now() { return Err("plugin group reload was cancelled".to_string()); }
                Ok(prepared)
            });
            let task = self.plugins.browser_reload.as_mut().expect("reload task remains present");
            task.granting = true;
            task.answer = answer;
            self.settle.owe_refresh(UiDirtyScope::Full);
            return true;
        }
        let replacement = prepared.commit(&ids);
        let cancelled = cancel.is_cancelled_now();
        self.plugins.browser_reload.take();
        let entries = match replacement {
            Ok(entries) => entries,
            Err(error) => {
                if hub_generation.as_ref().is_some_and(|generation| self.plugins.browser_hub_snapshot.as_ref().is_some_and(|snapshot| &snapshot.generation_id == generation)) { self.plugins.browser_hub_snapshot = None; }
                if let Some(install) = self.plugins.plugin_install.as_mut() { install.phase = if cancelled { ShellPluginInstallPhase::Cancelled } else { ShellPluginInstallPhase::Failed(error) }; }
                self.settle.owe_refresh(UiDirtyScope::Full);
                return true;
            }
        };
        self.plugins.plugin_install = None;
        for entry in &entries {
            self.plugins.retained_plugin_groups.insert(entry.plugin_id.clone(), semio_renderer_wgpu_shell_plugins::PluginGroupMetadata::from_manifest(&entry.manifest));
        }
        self.plugins.plugins.retain(|entry| !ids.contains(&entry.plugin_id));
        self.plugins.plugins.extend(entries);
        self.settle.owe_refresh(UiDirtyScope::Full);
        let recorded = async {
            for id in &ids {
                let command = if installed.contains(id) { "os.reloadPlugin" } else { "os.installPlugin" };
                self.note_shell_setting_command(command, Some(id)).await?;
            }
            Ok(())
        }.await;
        let projected = self.as_window_actions().push_contributions().await;
        if let Err(error) = recorded.and(projected) { self.chrome.show_transient_notice(error, semio_framework::Severity::Error, Some("shell.plugin-reload.failed")); }
        true
    }

    /// 🚧️ Identifies current owners and unchanged dependents which prevent retirement.
    #[cfg(not(target_arch = "wasm32"))]
    fn native_reload_blocked_owners(&self, selected: &std::collections::BTreeSet<String>) -> std::collections::BTreeSet<String> {
        let mut blocked: std::collections::BTreeSet<_> = self.plugins.plugins.iter().filter(|entry| !selected.contains(&entry.plugin_id)).map(|entry| entry.plugin_id.clone()).collect();
        blocked.extend(self.docs.session.iter().chain(self.docs.spawned_session.iter()).map(|session| session.plugin_id.clone()));
        if let Some(opening) = self.opening.document_opening.as_ref().filter(|opening| opening.running()) { blocked.insert(opening.plugin_id.clone()); }
        if let Some(actors) = self.opening.runtime_actors.as_ref() { blocked.extend(actors.iter().filter(|actor| actor.resident).map(|actor| actor.plugin_id.clone())); }
        if !self.opening.import_transfers.is_empty() { blocked.extend(selected.iter().cloned()); }
        blocked
    }

    /// 🗂️ Reads the accepted leased catalogue, or the boot catalogue without a live broker.
    #[cfg(not(target_arch = "wasm32"))]
    async fn native_plugin_catalog(&self) -> Result<Vec<ProgramBridgeEntry>, String> {
        if semio_renderer_wgpu_host_base::native_generation_channel::enabled() {
            if !semio_renderer_wgpu_host_base::native_generation_channel::healthy() { return Err("native generation authority is unavailable".into()); }
            return self.plugins.native_catalog.clone().ok_or_else(|| "native generation catalogue is not ready".to_string());
        }
        let root = self.plugins.plugin_modules_root.as_ref().ok_or("plugin modules root is unavailable")?;
        semio_renderer_wgpu_program_bridge::load_wasm_plugins(&self.plugins.plugin_filter, root).await
    }

    /// 👁️ Replaces changed local resident plugins after the same admission used by an explicit reload.
    #[cfg(not(target_arch = "wasm32"))]
    pub async fn reload_changed_native_plugins(&mut self, entries: Vec<ProgramBridgeEntry>) -> Result<(), String> {
        self.reload_changed_native_plugins_with_cancel(entries, None).await
    }

    #[cfg(not(target_arch = "wasm32"))]
    async fn reload_changed_native_plugins_with_cancel(&mut self, entries: Vec<ProgramBridgeEntry>, cancel: Option<semio_framework_async::CancelToken>) -> Result<(), String> {
        if entries.iter().any(|entry| entry.component_sha256.is_none()) { return Err("native catalogue contains an unpinned component".into()); }
        let continuing = cancel.is_some() && self.plugins.plugin_install.as_ref().is_some_and(|install| matches!(install.phase, semio_renderer_wgpu_shell_plugins::ShellPluginInstallPhase::Resolving) && install.plugin_id == semio_renderer_wgpu_shell_plugins::NATIVE_GENERATION_INSTALL_TARGET);
        if self.plugins.native_reload.is_some() || (self.plugins.plugin_install.is_some() && !continuing) { self.plugins.pending_native_reload = Some(entries); self.plugins.native_deferred_gate = None; return Ok(()); }
        let mut known = self.plugins.native_known_plugins.clone();
        let root = self.plugins.plugin_modules_root.as_deref();
        let local = |entry: &&ProgramBridgeEntry| entry.has_native_generation_lease() || root.is_some_and(|root| entry.wasm_artifact_path().is_some_and(|path| path.starts_with(root)));
        let resident: std::collections::BTreeMap<_, _> = self.plugins.plugins.iter().filter(local).map(|entry| Ok((entry.plugin_id.clone(), native_roster_projection(entry)?))).collect::<Result<_, String>>()?;
        known.extend(resident.keys().cloned());
        let catalog: std::collections::BTreeMap<_, _> = entries.iter().map(|entry| Ok((entry.plugin_id.clone(), native_roster_projection(entry)?))).collect::<Result<_, String>>()?;
        let plan = plan_native_roster(&resident, &known, &catalog, &self.plugins.suppressed_native_plugins);
        let removed: std::collections::BTreeSet<_> = plan.removals.iter().cloned().collect();
        let mut ids = plan.replacements; ids.extend(plan.removals); ids.extend(plan.insertions); ids.sort(); ids.dedup();
        let selected: std::collections::BTreeSet<_> = ids.iter().cloned().collect();
        let blocked = self.native_reload_blocked_owners(&selected);
        let mut edges = std::collections::BTreeMap::<String, std::collections::BTreeSet<String>>::new();
        for entry in self.plugins.plugins.iter().chain(entries.iter()) {
            edges.entry(entry.plugin_id.clone()).or_default().extend(entry.manifest.dependencies.iter().map(|dependency| dependency.plugin_id.clone()));
        }
        let graph: Vec<_> = edges.into_iter().map(|(id, dependencies)| (id, dependencies.into_iter().collect())).collect();
        let (safe, deferred) = semio_renderer_wgpu_shell_plugins::partition_native_reload(&selected, &graph, &blocked);
        semio_renderer_wgpu_host_base::native_generation_channel::set_deferred_poll(!deferred.is_empty());
        if !deferred.is_empty() {
            self.plugins.pending_native_reload = Some(entries.clone());
            self.plugins.native_deferred_gate = Some(semio_renderer_wgpu_shell_plugins::NativeReloadGate { selected, blocked, residents: self.plugins.plugins.clone() });
        }
        ids = safe.into_iter().collect();
        let removed = removed.into_iter().filter(|id| ids.binary_search(id).is_ok()).collect();
        let catalog_already_held = self.plugins.native_catalog.as_ref().is_some_and(|catalog| catalog.len() == entries.len() && catalog.iter().zip(&entries).all(|(old, current)| old.same_native_identity(current)));
        if ids.is_empty() && !deferred.is_empty() && catalog_already_held { return Ok(()); }
        if ids.is_empty() && !entries.iter().any(|entry| entry.has_native_generation_lease()) {
            self.plugins.retained_plugin_groups = entries.iter().map(|entry| (entry.plugin_id.clone(), semio_renderer_wgpu_shell_plugins::PluginGroupMetadata::from_manifest(&entry.manifest))).collect();
            return Ok(());
        }
        self.apply_native_plugin_selection(semio_renderer_wgpu_shell_plugins::NATIVE_GENERATION_INSTALL_TARGET, ids, entries, false, true, removed, true, cancel).await
    }

    /// 🧩️ Applies one lifecycle operation to the native catalogue's exact tag group.
    #[cfg(not(target_arch = "wasm32"))]
    pub(super) async fn framework_plugin_group(&mut self, action: &ActionDescriptor) -> Result<(), String> {
        let tag = action.args.as_ref().and_then(|args| args.get("tag")).and_then(|value| value.as_str()).filter(|tag| !tag.is_empty()).ok_or("plugin group tag is required")?;
        let unloading = action.action == "unloadPluginGroup";
        let entries = if unloading {
            Vec::new()
        } else {
            self.native_plugin_catalog().await?
        };
        let source = if unloading { &self.plugins.plugins } else { &entries };
        let source_ids: std::collections::BTreeSet<_> = source.iter().map(|entry| entry.plugin_id.as_str()).collect();
        let catalog = source.iter().map(|entry| (entry.plugin_id.clone(), semio_renderer_wgpu_shell_plugins::PluginGroupMetadata::from_manifest(&entry.manifest)));
        let resident = self.plugins.plugins.iter().filter(|entry| source_ids.contains(entry.plugin_id.as_str()))
            .map(|entry| (entry.plugin_id.clone(), semio_renderer_wgpu_shell_plugins::PluginGroupMetadata::from_manifest(&entry.manifest)));
        let groups = semio_renderer_wgpu_shell_plugins::effective_plugin_groups(catalog, std::iter::empty(), resident);
        let ids: Vec<_> = groups.into_iter().filter(|(_, metadata)| metadata.tags.iter().any(|value| value == tag)).map(|(id, _)| id).collect();
        if ids.is_empty() {
            if unloading && self.plugins.plugin_group_metadata().values().any(|metadata| metadata.tags.iter().any(|known| known == tag)) { return Ok(()); }
            return Err(format!("no plugins have tag {tag}"));
        }
        self.apply_native_plugin_selection(tag, ids, entries, unloading, action.action == "reloadPluginGroup", Default::default(), false, None).await
    }

    /// 📦️ Publishes the selected native programs after admitting their exact dependency closure.
    #[cfg(not(target_arch = "wasm32"))]
    async fn apply_native_plugin_selection(&mut self, operation: &str, ids: Vec<String>, entries: Vec<ProgramBridgeEntry>, unloading: bool, reloading: bool, removed: std::collections::BTreeSet<String>, automatic: bool, cancellation: Option<semio_framework_async::CancelToken>) -> Result<(), String> {
        let destructive = unloading || reloading;
        if destructive && !ids.is_empty() { self.preflight_plugin_retirement(&ids)?; }
        let ordered = {
            let source = if unloading { &self.plugins.plugins } else { &entries };
            let mut planned: std::collections::BTreeMap<_, _> = source.iter().map(|entry| (entry.plugin_id.as_str(), entry)).collect();
            if !unloading {
                for entry in &self.plugins.plugins {
                    if !reloading || ids.binary_search(&entry.plugin_id).is_err() {
                        planned.insert(entry.plugin_id.as_str(), entry);
                    }
                }
            }
            let graph: Vec<_> = planned.values().map(|entry| (entry.plugin_id.clone(), entry.manifest.dependencies.iter().filter(|dependency| !unloading || ids.binary_search(&dependency.plugin_id).is_ok()).map(|dependency| dependency.plugin_id.clone()).collect())).collect();
            let load_ids: Vec<_> = ids.iter().filter(|id| !removed.contains(*id)).cloned().collect();
            let closure = order_plugin_group(if unloading { &ids } else { &load_ids }, &graph)?;
            if unloading {
                closure
            } else {
                let selected_manifests: Vec<_> = closure.iter().map(|id| planned[id.as_str()].manifest.clone()).collect();
                semio_framework::manifest::resolve_load_order(&selected_manifests).map_err(|error| format!("plugin dependency graph: {error:?}"))?
            }
        };
        let fresh_groups = (!unloading).then(|| entries.iter().map(|entry| (
            entry.plugin_id.clone(), semio_renderer_wgpu_shell_plugins::PluginGroupMetadata::from_manifest(&entry.manifest),
        )).collect());
        let installed: std::collections::BTreeSet<_> = self.plugins.plugins.iter().map(|entry| entry.plugin_id.clone()).collect();
        let retiring: std::collections::BTreeSet<_> = ids.iter().filter(|id| destructive && installed.contains(*id)).cloned().collect();
        let retirement_graph: Vec<_> = self.plugins.plugins.iter().filter(|entry| retiring.contains(&entry.plugin_id)).map(|entry| (entry.plugin_id.clone(), entry.manifest.dependencies.iter().filter(|dependency| retiring.contains(&dependency.plugin_id)).map(|dependency| dependency.plugin_id.clone()).collect())).collect();
        let retirement_order = order_plugin_group(&retiring.iter().cloned().collect::<Vec<_>>(), &retirement_graph)?;
        let lease_guard = entries.iter().find(|entry| entry.has_native_generation_lease()).cloned();
        let leased_catalog = lease_guard.as_ref().map(|_| entries.clone());
        let offer_entries = entries.clone();
        let mut available: std::collections::BTreeMap<_, _> = entries.into_iter().map(|entry| (entry.plugin_id.clone(), entry)).collect();
        let mut mounting = Vec::new();
        if !unloading {
            for id in ordered.iter().filter(|id| !installed.contains(*id) || retiring.contains(*id)) {
                mounting.push(available.remove(id).ok_or_else(|| format!("catalogue missing plugin {id}"))?);
            }
        }
        if automatic && mounting.iter().any(|entry| self.plugins.suppressed_native_plugins.contains(&entry.plugin_id)) { return Err("a required native plugin is explicitly unloaded".into()); }
        if reloading || (!unloading && !mounting.is_empty()) {
            use semio_renderer_wgpu_shell_plugins::{NativePluginReload, ShellPluginInstall, ShellPluginInstallPhase};
            let continuing = cancellation.is_some() && self.plugins.plugin_install.as_ref().is_some_and(|install| matches!(install.phase, ShellPluginInstallPhase::Resolving) && install.plugin_id == semio_renderer_wgpu_shell_plugins::NATIVE_GENERATION_INSTALL_TARGET);
            if self.plugins.native_reload.is_some() || (self.plugins.plugin_install.is_some() && !continuing) { return Err("a plugin lifecycle operation is already in progress".into()); }
            let root = self.plugins.plugin_modules_root.clone().ok_or("plugin modules root is unavailable")?;
            let filter = self.plugins.plugin_filter.clone();
            let cancel = cancellation.unwrap_or_else(semio_framework_async::CancelToken::root_now);
            let worker_cancel = cancel.clone();
            let completed = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
            let worker_completed = completed.clone();
            let candidates = mounting.clone();
            let worker_guard = lease_guard.clone();
            let total = mounting.len();
            let answer = ShellDetached::spawn_waking(async move {
                let result = async {
                for entry in &candidates {
                    if worker_cancel.is_cancelled_now() { return Err("plugin reload was cancelled".to_string()); }
                    entry.preflight_native_component(&worker_cancel).await?;
                    worker_completed.fetch_add(1, std::sync::atomic::Ordering::Release);
                    semio_renderer_wgpu_host_base::wake_host();
                }
                if worker_cancel.is_cancelled_now() { return Err("plugin reload was cancelled".to_string()); }
                if candidates.iter().any(|candidate| !candidate.has_native_generation_lease()) {
                    let current = semio_renderer_wgpu_program_bridge::load_wasm_plugins(&filter, &root).await?;
                    for candidate in candidates.iter().filter(|candidate| !candidate.has_native_generation_lease()) {
                        if !current.iter().any(|entry| native_catalog_entry_matches(candidate, entry)) { return Err(format!("native plugin catalogue changed: {}", candidate.plugin_id)); }
                    }
                }
                if worker_cancel.is_cancelled_now() { return Err("plugin reload was cancelled".to_string()); }
                for candidate in &candidates { candidate.accept_native_generation(&worker_cancel).await?; }
                if let Some(guard) = worker_guard { guard.accept_native_generation(&worker_cancel).await?; }
                if worker_cancel.is_cancelled_now() { return Err("plugin reload was cancelled".to_string()); }
                Ok(())
                }.await;
                result
            });
            if continuing {
                let install = self.plugins.plugin_install.as_mut().expect("generation resolving state remains present");
                install.phase = ShellPluginInstallPhase::Loading;
                install.progress = Some((0, total));
            } else {
                self.plugins.plugin_install = Some(ShellPluginInstall::new(operation.to_string(), ShellPluginInstallPhase::Loading, Some((0, total)), cancel.clone()));
            }
            self.plugins.native_reload = Some(NativePluginReload { residents: self.plugins.plugins.clone(), ids, ordered, retirement_order, lease_guard, catalog: leased_catalog, offer_entries, previous_pending: None, previous_gate: None, automatic, destructive, retiring, mounting, groups: fresh_groups.unwrap_or_default(), cancel, completed, observed: 0, answer });
            self.settle.owe_refresh(UiDirtyScope::Full);
            return Ok(());
        }
        if unloading { self.plugins.suppressed_native_plugins.extend(ids.iter().cloned()); }
        else { self.plugins.native_known_plugins.extend(ids.iter().cloned()); }
        if !unloading && !automatic { for id in ids.iter().chain(mounting.iter().map(|entry| &entry.plugin_id)) { self.plugins.suppressed_native_plugins.remove(id); } }
        self.publish_native_plugin_selection(ordered, retirement_order, retiring, mounting, fresh_groups, unloading).await
    }

    /// 📥️ Starts cancellable receipt and descriptor loading for a producer offer.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn begin_native_generation(&mut self, held: semio_renderer_wgpu_host_base::native_generation_channel::HeldNativeOffer) {
        use semio_renderer_wgpu_shell_plugins::{NativeGenerationLoad, ShellPluginInstall, ShellPluginInstallPhase};
        if self.plugins.native_generation_load.is_some() || self.plugins.native_reload.is_some() || self.plugins.plugin_install.as_ref().is_some_and(|install| matches!(install.phase, ShellPluginInstallPhase::Resolving | ShellPluginInstallPhase::Loading)) {
            self.plugins.pending_native_offer = Some(held);
            return;
        }
        let cancel = semio_framework_async::CancelToken::root_now();
        let worker_cancel = cancel.clone();
        let total = held.offer.modules.len();
        let completed = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let worker_completed = completed.clone();
        let answer = ShellDetached::spawn_waking(async move {
            let result = async {
                let mut entries = Vec::with_capacity(total);
                for module in &held.offer.modules {
                    if worker_cancel.is_cancelled_now() { return Err("plugin reload was cancelled".to_string()); }
                    let load = semio_renderer_wgpu_program_bridge::load_leased_native_program(&module.plugin_id, &module.package_id, &module.wasm_sha256, &module.semantic_descriptor_sha256, std::path::Path::new(&module.root), &held.offer.profile, module.consumes.clone(), held.lease.clone());
                    let entry = match semio_framework_async::select2(worker_cancel.cancelled(), load).await {
                        semio_framework_async::Either::Left(()) => return Err("plugin reload was cancelled".to_string()),
                        semio_framework_async::Either::Right(result) => result?,
                    };
                    entries.push(entry);
                    worker_completed.fetch_add(1, std::sync::atomic::Ordering::Release);
                    semio_renderer_wgpu_host_base::wake_host();
                }
                if worker_cancel.is_cancelled_now() { return Err("plugin reload was cancelled".to_string()); }
                Ok(entries)
            }.await;
            result
        });
        self.plugins.plugin_install = Some(ShellPluginInstall::new(semio_renderer_wgpu_shell_plugins::NATIVE_GENERATION_INSTALL_TARGET.into(), ShellPluginInstallPhase::Resolving, Some((0, total)), cancel.clone()));
        self.plugins.native_generation_load = Some(NativeGenerationLoad { cancel: Some(cancel), completed, observed: 0, total, answer });
        self.settle.owe_refresh(UiDirtyScope::Full);
    }

    /// 📬️ Takes descriptor progress and hands its same cancellation owner to admission.
    #[cfg(not(target_arch = "wasm32"))]
    async fn poll_native_generation_load(&mut self) -> bool {
        use semio_renderer_wgpu_shell_plugins::{ShellPluginInstall, ShellPluginInstallPhase};
        let Some(task) = self.plugins.native_generation_load.as_mut() else { return false; };
        let completed = task.completed.load(std::sync::atomic::Ordering::Acquire);
        let changed = completed != task.observed;
        task.observed = completed;
        if changed {
            if let Some(install) = self.plugins.plugin_install.as_mut() { install.progress = Some((completed, task.total)); }
            self.settle.owe_refresh(UiDirtyScope::Full);
        }
        let Some(result) = task.answer.take() else { return changed; };
        let mut task = self.plugins.native_generation_load.take().expect("generation load remains present");
        let cancel = task.cancel.take().expect("generation load retains cancellation");
        let outcome = match result {
            Ok(entries) if !cancel.is_cancelled_now() => {
                let previous_pending = self.plugins.pending_native_reload.take();
                let previous_gate = self.plugins.native_deferred_gate.take();
                let outcome = self.reload_changed_native_plugins_with_cancel(entries, Some(cancel.clone())).await;
                if let Some(admission) = self.plugins.native_reload.as_mut() {
                    admission.previous_pending = previous_pending;
                    admission.previous_gate = previous_gate;
                } else if outcome.is_err() {
                    self.plugins.pending_native_reload = previous_pending;
                    self.plugins.native_deferred_gate = previous_gate;
                    semio_renderer_wgpu_host_base::native_generation_channel::set_deferred_poll(self.plugins.native_deferred_gate.is_some());
                }
                if outcome.is_ok() && self.plugins.native_reload.is_none() { self.plugins.plugin_install = None; }
                outcome
            }
            Ok(_) => Err("plugin reload was cancelled".to_string()),
            Err(error) => Err(error),
        };
        if let Err(error) = outcome {
            let phase = if cancel.is_cancelled_now() { ShellPluginInstallPhase::Cancelled } else { ShellPluginInstallPhase::Failed(error) };
            if let Some(install) = self.plugins.plugin_install.as_mut() { install.phase = phase; install.progress = None; }
            else { self.plugins.plugin_install = Some(ShellPluginInstall::new(semio_renderer_wgpu_shell_plugins::NATIVE_GENERATION_INSTALL_TARGET.into(), phase, None, cancel)); }
            self.settle.owe_refresh(UiDirtyScope::Full);
        }
        true
    }

    /// 📬️ Settles one detached admission under a fresh interaction checkout.
    #[cfg(not(target_arch = "wasm32"))]
    pub async fn poll_native_plugin_reload(&mut self) -> bool {
        use semio_renderer_wgpu_shell_plugins::ShellPluginInstallPhase;
        let mut authority_changed = false;
        if semio_renderer_wgpu_host_base::native_generation_channel::enabled() && !semio_renderer_wgpu_host_base::native_generation_channel::healthy() && !self.plugins.native_channel_loss_reported {
            self.plugins.native_channel_loss_reported = true;
            authority_changed = true;
            if let Some(install) = self.plugins.plugin_install.as_ref() { install.cancel.cancel_now(); }
            self.plugins.pending_native_offer = None;
            self.plugins.pending_native_reload = None;
            self.plugins.native_deferred_gate = None;
            self.plugins.native_catalog = None;
            semio_renderer_wgpu_host_base::native_generation_channel::set_deferred_poll(false);
            let message = if self.prefs.locale_id == "de" { "Die native Komponentenquelle ist nicht erreichbar." } else { "The native component source is unavailable." };
            self.chrome.show_transient_notice(message.to_string(), semio_framework::Severity::Error, Some("shell.native-generation.unavailable"));
            self.settle.owe_refresh(UiDirtyScope::Full);
        }
        if self.plugins.native_generation_load.is_some() { return self.poll_native_generation_load().await || authority_changed; }
        if self.plugins.native_reload.is_none() && !self.plugins.plugin_install.as_ref().is_some_and(|install| matches!(install.phase, ShellPluginInstallPhase::Resolving | ShellPluginInstallPhase::Loading)) {
            if let Some(offer) = self.plugins.pending_native_offer.take() { self.begin_native_generation(offer); return true; }
        }
        if self.plugins.native_reload.is_none() {
            let terminal = self.plugins.plugin_install.as_ref().is_some_and(|install| matches!(install.phase, ShellPluginInstallPhase::Failed(_) | ShellPluginInstallPhase::Cancelled));
            if self.plugins.plugin_install.is_some() && !terminal { return false; }
            if self.plugins.pending_native_reload.is_none() { return authority_changed; }
            if let Some(gate) = self.plugins.native_deferred_gate.as_ref() {
                let unchanged = gate.residents.len() == self.plugins.plugins.len() && gate.residents.iter().zip(&self.plugins.plugins).all(|(old, current)| old.same_native_identity(current) && native_catalog_entry_matches(old, current));
                if unchanged && self.native_reload_blocked_owners(&gate.selected) == gate.blocked { return false; }
            }
            self.plugins.native_deferred_gate = None;
            if terminal { self.plugins.plugin_install = None; }
            let Some(entries) = self.plugins.pending_native_reload.take() else { return false; };
            if let Err(error) = self.reload_changed_native_plugins(entries).await {
                self.chrome.show_transient_notice(error, semio_framework::Severity::Error, Some("shell.plugin-reload.failed"));
            }
            return true;
        }
        let task = self.plugins.native_reload.as_mut().expect("reload task remains present");
        let completed = task.completed.load(std::sync::atomic::Ordering::Acquire);
        let changed = completed != task.observed;
        task.observed = completed;
        if changed {
            if let Some(install) = self.plugins.plugin_install.as_mut() { install.progress = Some((completed, task.mounting.len())); }
            self.settle.owe_refresh(UiDirtyScope::Full);
        }
        let Some(result) = task.answer.take() else { return changed; };
        let mut task = self.plugins.native_reload.take().expect("reload task remains present");
        let residents_match = task.residents.len() == self.plugins.plugins.len() && task.residents.iter().zip(&self.plugins.plugins).all(|(old, current)| old.same_native_identity(current) && native_catalog_entry_matches(old, current));
        let eligible = if task.destructive && !task.ids.is_empty() { self.preflight_plugin_retirement(&task.ids) } else { Ok(()) };
        let authority = task.lease_guard.as_ref().is_none_or(|entry| entry.native_generation_is_active());
        let cancelled = task.cancel.is_cancelled_now();
        let admitted = result.and_then(|()| {
            if native_reload_can_publish(cancelled, residents_match, eligible.is_ok() && authority) { Ok(()) }
            else if !authority { Err("native generation authority is unavailable".to_string()) }
            else if cancelled { Err("plugin reload was cancelled".to_string()) }
            else if !residents_match { Err("native plugin residents changed during reload".to_string()) }
            else { eligible }
        });
        if let Err(error) = admitted {
            let same_pending = self.plugins.pending_native_reload.as_ref().is_some_and(|pending| pending.len() == task.offer_entries.len() && pending.iter().zip(&task.offer_entries).all(|(left, right)| left.same_native_identity(right)));
            if same_pending { self.plugins.pending_native_reload = None; self.plugins.native_deferred_gate = None; semio_renderer_wgpu_host_base::native_generation_channel::set_deferred_poll(false); }
            if task.previous_pending.is_some() {
                self.plugins.pending_native_reload = task.previous_pending.take();
                self.plugins.native_deferred_gate = task.previous_gate.take();
                semio_renderer_wgpu_host_base::native_generation_channel::set_deferred_poll(self.plugins.native_deferred_gate.is_some());
            }
            if let Some(install) = self.plugins.plugin_install.as_mut() {
                install.phase = if cancelled { ShellPluginInstallPhase::Cancelled } else { ShellPluginInstallPhase::Failed(error) };
            }
            self.settle.owe_refresh(UiDirtyScope::Full);
            return true;
        }
        self.plugins.plugin_install = None;
        if self.opening.plugin_recovery.as_ref().is_some_and(|(id, _)| task.ids.contains(id)) { self.opening.plugin_recovery = None; }
        self.plugins.native_known_plugins.retain(|id| task.groups.contains_key(id));
        self.plugins.native_known_plugins.extend(task.ids.iter().filter(|id| task.groups.contains_key(*id)).cloned());
        if let Some(catalog) = task.catalog.take() { self.plugins.native_catalog = Some(catalog); }
        if !task.automatic { for id in task.ids.iter().chain(task.mounting.iter().map(|entry| &entry.plugin_id)) { self.plugins.suppressed_native_plugins.remove(id); } }
        let outcome = self.publish_native_plugin_selection(std::mem::take(&mut task.ordered), std::mem::take(&mut task.retirement_order), std::mem::take(&mut task.retiring), std::mem::take(&mut task.mounting), Some(std::mem::take(&mut task.groups)), false).await;
        if let Err(error) = outcome {
            self.chrome.show_transient_notice(error, semio_framework::Severity::Error, Some("shell.plugin-reload.failed"));
        }
        true
    }

    /// 📦️ Publishes a validated selection and records the resulting operations.
    #[cfg(not(target_arch = "wasm32"))]
    async fn publish_native_plugin_selection(&mut self, _ordered: Vec<String>, retirement_order: Vec<String>, retiring: std::collections::BTreeSet<String>, mounting: Vec<ProgramBridgeEntry>, fresh_groups: Option<std::collections::BTreeMap<String, semio_renderer_wgpu_shell_plugins::PluginGroupMetadata>>, unloading: bool) -> Result<(), String> {
        let mut changes = Vec::new();
        for id in retirement_order.iter().rev().filter(|id| retiring.contains(*id)) {
            self.docs.uninstall_plugin(id, &mut self.plugins, &mut self.directory);
            if unloading { self.plugins.suppressed_native_plugins.insert(id.clone()); }
            if !mounting.iter().any(|entry| &entry.plugin_id == id) { changes.push(("os.uninstallPlugin", id.clone())); }
        }
        for entry in mounting {
            let command = if retiring.contains(&entry.plugin_id) { "os.reloadPlugin" } else { "os.installPlugin" };
            changes.push((command, entry.plugin_id.clone()));
            self.plugins.plugins.push(entry);
        }
        if let Some(groups) = fresh_groups {
            self.plugins.retained_plugin_groups = groups;
        }
        self.settle.owe_refresh(UiDirtyScope::Full);
        let recorded = async {
            for (command, id) in changes {
                self.note_shell_setting_command(command, Some(&id)).await?;
            }
            Ok(())
        }.await;
        let projected = self.as_window_actions().push_contributions().await;
        recorded.and(projected)
    }
    /// 🔌 Installs, updates or restarts a plugin.
    pub(super) async fn framework_install_or_reload_plugin(&mut self, action: &ActionDescriptor) -> Result<(), String> {
        if let Some(plugin_id) = action.args.as_ref().and_then(|args| args.get("pluginId")).and_then(|v| v.as_str()).map(ToOwned::to_owned) {
            if action.action == "reloadPlugin" {
                #[cfg(target_arch = "wasm32")]
                {
                    let issued = action.args.as_ref().and_then(|args| args.get("hubGeneration")).and_then(|value| value.as_str()).map(ToOwned::to_owned);
                    if let Some(generation) = &issued {
                        let snapshot = self.plugins.browser_hub_snapshot.as_ref().ok_or("Hub discovery snapshot is unavailable")?;
                        if &snapshot.generation_id != generation || !snapshot.plugins.iter().any(|row| row.plugin_id == plugin_id) { return Err("Hub discovery snapshot was withdrawn".into()); }
                    }
                    return self.reload_browser_plugins(&plugin_id, std::slice::from_ref(&plugin_id), issued).await;
                }
                #[cfg(not(target_arch = "wasm32"))]
                {
                    let entries = self.native_plugin_catalog().await?;
                    return self.apply_native_plugin_selection(&plugin_id, vec![plugin_id.clone()], entries, false, true, Default::default(), false, None).await;
                }
            }
            #[cfg(not(target_arch = "wasm32"))]
            if action.action == "installPlugin" {
                if self.plugins.plugins.iter().any(|entry| entry.plugin_id == plugin_id) { return Ok(()); }
                let entries = self.native_plugin_catalog().await?;
                return self.apply_native_plugin_selection(&plugin_id, vec![plugin_id.clone()], entries, false, true, Default::default(), false, None).await;
            }
            let restarting = action.action == "restartPlugin";
            #[cfg(not(target_arch = "wasm32"))]
            if restarting {
                if !self.opening.plugin_recovery.as_ref().is_some_and(|(owner, _)| owner == &plugin_id) { return Err("plugin has no pending recovery".into()); }
                let entries = self.native_plugin_catalog().await?;
                return self.apply_native_plugin_selection(&plugin_id, vec![plugin_id.clone()], entries, false, true, Default::default(), false, None).await;
            }
            if restarting {
                if !self.opening.plugin_recovery.as_ref().is_some_and(|(owner, _)| owner == &plugin_id) {
                    return Err("plugin has no pending recovery".into());
                }
                self.docs.uninstall_plugin(&plugin_id, &mut self.plugins, &mut self.directory);
            }
            let installed = self.plugins.install_plugin(&plugin_id).await;
            if restarting {
                self.opening.plugin_recovery = installed.is_err().then(|| (plugin_id.clone(), false));
                self.settle.owe_settle();
            }
            installed?;
            #[cfg(not(target_arch = "wasm32"))]
            self.plugins.suppressed_native_plugins.remove(&plugin_id);
            self.note_shell_setting_command(if restarting { "os.reloadPlugin" } else { "os.installPlugin" }, Some(&plugin_id)).await?;
        }
        Ok(())
    }

    /// ⏳️ Answers a guest's typed activation request (`os.on-demand.request`, queued by the host-effect funnel): every deferred owner the frame Worker's activator resolves for it is installed through [`PluginState::install_plugin`], so the install band shows the progress and its cancel stops the load, then the contributions push moves the flow registry generation and the parked document resumes. An owner that cannot load tells the person in their language and leaves the rest of the document working; a cancelled install is silent.
    #[cfg(target_arch = "wasm32")]
    pub(super) async fn framework_activate_on_demand(&mut self, action: &ActionDescriptor) -> Result<(), String> {
        let Some(request) = action.args.as_ref().and_then(|args| args.get("request")).and_then(|value| value.as_str()).map(ToOwned::to_owned) else { return Ok(()) };
        let owners = match semio_renderer_wgpu_program_bridge::resolve_on_demand_owners(&request) {
            Ok(owners) => owners,
            Err(error) => {
                debug_log(&format!("[TRACE] wgpu shell on-demand activation request failed: {error}"));
                return Ok(());
            }
        };
        let mut installed = false;
        for plugin_id in owners {
            match self.plugins.install_plugin_background(&plugin_id).await {
                Ok(()) => installed = true,
                Err(error) => {
                    debug_log(&format!("[TRACE] wgpu shell on-demand install of {plugin_id} failed: {error}"));
                    if let Some((text, alert)) = semio_renderer_wgpu_program_bridge::on_demand_status_notice(&plugin_id, &self.prefs.locale_id) {
                        self.chrome.show_transient_notice(text, if alert { semio_framework::Severity::Error } else { semio_framework::Severity::Info }, Some(&format!("on-demand.{plugin_id}")));
                    }
                }
            }
        }
        if installed {
            self.as_window_actions().push_contributions().await?;
            self.settle.owe_refresh(UiDirtyScope::Full);
        }
        Ok(())
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub(super) async fn framework_activate_on_demand(&mut self, _action: &ActionDescriptor) -> Result<(), String> {
        Ok(())
    }

    /// 🩺️ React's `recovery.disablePlugin`: the plugin is quarantined, and dropped unless it is the session's own program.
    pub(super) async fn framework_quarantine_plugin(&mut self, action: &ActionDescriptor) -> Result<(), String> {
        if let Some(plugin_id) = action.args.as_ref().and_then(|args| args.get("pluginId")).and_then(|v| v.as_str()).map(ToOwned::to_owned) {
            self.docs.uninstall_plugin(&plugin_id, &mut self.plugins, &mut self.directory);
            #[cfg(not(target_arch = "wasm32"))]
            self.plugins.suppressed_native_plugins.insert(plugin_id.clone());
            self.opening.plugin_recovery = Some((plugin_id, true));
            self.settle.owe_settle();
        }
        Ok(())
    }

    /// 🔧 Uninstalls a plugin.
    pub(super) async fn framework_uninstall_plugin(&mut self, action: &ActionDescriptor) -> Result<(), String> {
        if let Some(plugin_id) = action.args.as_ref().and_then(|args| args.get("pluginId")).and_then(|v| v.as_str()).map(ToOwned::to_owned) {
            if !self.plugins.plugins.iter().any(|entry| entry.plugin_id == plugin_id) { return Ok(()); }
            self.preflight_plugin_retirement(std::slice::from_ref(&plugin_id))?;
            #[cfg(target_arch = "wasm32")]
            semio_renderer_wgpu_program_bridge::retire_js_plugin(&plugin_id).await?;
            if self.docs.uninstall_plugin(&plugin_id, &mut self.plugins, &mut self.directory) {
                #[cfg(not(target_arch = "wasm32"))]
                self.plugins.suppressed_native_plugins.insert(plugin_id.clone());
                self.settle.owe_refresh(UiDirtyScope::Full);
                self.note_shell_setting_command("os.uninstallPlugin", Some(&plugin_id)).await?;
                self.as_window_actions().push_contributions().await?;
            }
        }
        Ok(())
    }

    /// 🌍 Installs an extension from a url.
    pub(super) async fn framework_install_extension_url(&mut self, action: &ActionDescriptor) -> Result<(), String> {
        let url = action.args.as_ref().and_then(|args| args.get("url")).and_then(|value| value.as_str()).filter(|url| !url.is_empty()).map(ToOwned::to_owned);
        let mut request = serde_json::json!({
            "op": "extension-store-install-url",
            "prompt": shell_chrome_string("plugins.extension.urlPrompt", self.prefs.locale_id == "de")
        });
        if let Some(url) = url.as_deref() {
            request["url"] = serde_json::Value::String(url.to_string());
        }
        if self.install_extension_from_store(request).await? {
            self.note_shell_setting_command("os.installExtensionUrl", url.as_deref()).await?;
        }
        Ok(())
    }

    /// 📦 Installs an extension from a file.
    pub(super) async fn framework_install_extension_file(&mut self, action: &ActionDescriptor) -> Result<(), String> {
        let mut request = serde_json::json!({ "op": "extension-store-install-file" });
        if let Some(path) = action.args.as_ref().and_then(|args| args.get("path")).and_then(|value| value.as_str()).filter(|path| !path.is_empty()) {
            request["path"] = serde_json::Value::String(path.to_string());
        }
        if self.install_extension_from_store(request).await? {
            self.note_shell_setting_command("os.installExtensionFile", None).await?;
        }
        Ok(())
    }

    /// 🔛 Enables or disables an extension.
    pub(super) async fn framework_set_extension_enabled(&mut self, action: &ActionDescriptor) -> Result<(), String> {
        let extension_id = action.args.as_ref().and_then(|args| args.get("extensionId")).and_then(|value| value.as_str()).map(ToOwned::to_owned);
        let enabled = action.args.as_ref().and_then(|args| args.get("enabled")).and_then(semio_framework_value::DslValue::as_bool).unwrap_or(true);
        if let Some(extension_id) = extension_id {
            if self.set_extension_enabled(&extension_id, enabled).await? {
                self.note_shell_setting_command(if enabled { "os.enableExtension" } else { "os.disableExtension" }, Some(&extension_id)).await?;
            }
        }
        Ok(())
    }

    /// 🚮 Uninstalls an extension.
    pub(super) async fn framework_uninstall_extension(&mut self, action: &ActionDescriptor) -> Result<(), String> {
        if let Some(extension_id) = action.args.as_ref().and_then(|args| args.get("extensionId")).and_then(|value| value.as_str()).map(ToOwned::to_owned) {
            if self.uninstall_extension(&extension_id).await? {
                self.note_shell_setting_command("os.uninstallExtension", Some(&extension_id)).await?;
            }
        }
        Ok(())
    }

    /// 💬 Stores the chat draft.
    pub(super) async fn framework_set_chat_draft(&mut self, action: &ActionDescriptor) -> Result<(), String> {
        if let Some(value) = action.args.as_ref().and_then(|args| args.get("value")).and_then(|v| v.as_str()) {
            self.directory.agent_chat_draft = value.to_string();
        }
        Ok(())
    }

    /// 📨 Sends the chat draft.
    pub(super) async fn framework_send_chat_draft(&mut self) -> Result<(), String> {
        self.directory.send_agent_chat_draft(&mut self.chrome);
        Ok(())
    }

    /// 🛑 Cancels a running tool call.
    pub(super) async fn framework_cancel_tool_call(&mut self, action: &ActionDescriptor) -> Result<(), String> {
        if let Some(invocation_id) = action.args.as_ref().and_then(|args| args.get("invocationId")).and_then(|value| value.as_str()).map(ToOwned::to_owned) {
            self.chrome.cancel_agent_tool_call(&invocation_id);
        }
        Ok(())
    }
}
