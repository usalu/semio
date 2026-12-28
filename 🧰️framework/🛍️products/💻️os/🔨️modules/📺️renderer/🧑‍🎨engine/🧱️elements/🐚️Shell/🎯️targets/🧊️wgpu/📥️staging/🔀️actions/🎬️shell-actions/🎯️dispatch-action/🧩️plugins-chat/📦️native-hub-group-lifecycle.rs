//! 📦️ Stages and publishes native Hub plugin groups under an exact Marketplace offer.

use super::*;
use semio_os_kernel::os_directory::schema::native_plugin_roster::{NativePluginPackageV1, SpaceNativePluginRosterV1};
use semio_renderer_wgpu_program_bridge::NativeRosterStagingStep;
use semio_renderer_wgpu_shell_plugins::{NativeHubGroupLoad, NativeHubGroupProgress, NativeHubPluginSource, ShellPluginInstall, ShellPluginInstallDetail, ShellPluginInstallDetailPhase, ShellPluginInstallPhase};
use std::collections::{BTreeMap, BTreeSet};

enum NativeHubGroupResult {
    Success,
    Partial,
    Failed,
}

fn native_hub_group_result(fulfilled: usize, refused: usize) -> NativeHubGroupResult {
    match (fulfilled, refused) {
        (_, 0) => NativeHubGroupResult::Success,
        (0, _) => NativeHubGroupResult::Failed,
        _ => NativeHubGroupResult::Partial,
    }
}

fn native_hub_group_refusal_message(is_de: bool, partial: bool, refused: &[String]) -> String {
    let label = match (is_de, partial) {
        (false, false) => "No Hub plugins could be changed",
        (false, true) => "Some Hub plugins could not be changed",
        (true, false) => "Kein Hub-Plugin konnte geändert werden",
        (true, true) => "Einige Hub-Plugins konnten nicht geändert werden",
    };
    format!("{label} ({})", refused.join(", "))
}

fn staging_percent(completed: u64, total: u64) -> Option<u8> {
    (total != 0).then(|| (u128::from(completed.min(total)) * 20 / u128::from(total)) as u8 * 5)
}

impl<'ctx> ActionsCtx<'ctx> {
    /// 🛰️ Starts one group request and stages its dependency closure off the frame owner.
    pub(super) fn begin_native_hub_group(&mut self, offer: u64, tag: &str, unloading: bool, reloading: bool) -> Result<(), String> {
        if self.plugins.plugin_operation_running() { return Err("a plugin lifecycle operation is already in progress".into()); }
        let (current_offer, roster) = self.directory.native_hub_plugin_roster().ok_or("Hub plugin roster is unavailable")?;
        if current_offer != offer { return Err("Hub plugin group offer is no longer current".into()); }
        let roster = roster.clone();
        let client = self.directory.directory_client.clone().ok_or("Hub plugin session is unavailable")?;
        let source = NativeHubPluginSource { hub_origin: client.base_url().trim_end_matches('/').to_string(), space_id: roster.space_id.clone() };
        let members: Vec<_> = roster.roster.packages.iter().filter(|package| package.tags.iter().any(|known| known == tag)).map(|package| package.plugin_id.clone()).collect();
        if members.is_empty() { return Err("Hub plugin group has no members".into()); }
        let catalog: Vec<_> = roster.roster.packages.iter().map(|package| (package.plugin_id.clone(), package.dependencies.iter().map(|edge| edge.plugin_id.clone()).collect())).collect();
        let residents = self.plugins.plugins.clone();
        let owned: Vec<NativePluginPackageV1> = residents.iter().filter_map(|entry| self.plugins.native_hub_ownership.resident_package(&source, entry).cloned()).collect();
        let foreign: BTreeSet<_> = residents.iter().filter(|entry| !self.plugins.native_hub_ownership.owner_is(&source, entry)).map(|entry| entry.plugin_id.clone()).collect();
        let selected = if unloading {
            let eligible: Vec<_> = members.iter().filter(|id| !foreign.contains(*id)).cloned().collect();
            self.plan_group_unload(&eligible, &catalog)?
        } else if reloading {
            self.plan_group_reload(&members, catalog.clone())
        } else {
            members.clone()
        };
        let mut refused: BTreeSet<_> = members.into_iter().filter(|id| !selected.contains(id)).collect();
        let suppressed = self.plugins.native_hub_ownership.suppressed_ids(&source);
        let plan = (!unloading).then(|| plan_native_hub_group_acquisition(&roster.roster, &selected, &owned, &foreign, &suppressed, reloading));
        if let Some(plan) = &plan { refused.extend(plan.refused_roots.iter().cloned()); }
        let affected = plan.as_ref().map(|plan| plan.closure.iter().cloned().collect()).unwrap_or_else(|| selected.iter().cloned().collect());
        if selected.is_empty() || plan.as_ref().is_some_and(|plan| plan.qualified_roots.is_empty()) {
            let error = native_hub_group_refusal_message(self.prefs.locale_id == "de", false, &refused.into_iter().collect::<Vec<_>>());
            self.plugins.plugin_install = Some(ShellPluginInstall::new(
                tag.to_string(), ShellPluginInstallPhase::Failed(error), None, semio_framework_async::CancelToken::root_now(),
            ));
            self.settle.owe_refresh(UiDirtyScope::Full);
            return Ok(());
        }
        let context = self.directory.directory_ctx();
        let cancel = context.cancel.clone();
        let total = plan.as_ref().map_or(1, |plan| plan.stage.len() * 3 + 1);
        let observed = NativeHubGroupProgress { counts: (0, total), detail: None };
        let progress = std::sync::Arc::new(std::sync::Mutex::new(observed.clone()));
        let worker_progress = progress.clone();
        let worker_selected = selected.clone();
        let answer = ShellDetached::spawn_waking(async move {
            let report = |completed, detail| {
                let next = NativeHubGroupProgress { counts: (completed, total), detail };
                let mut current = worker_progress.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
                if *current == next { return; }
                *current = next;
                drop(current);
                semio_renderer_wgpu_host_base::wake_host();
            };
            let mut candidates = BTreeMap::new();
            let mut accepted = worker_selected.clone();
            if let Some(plan) = plan {
                let store = semio_os_kernel::os_directory::client::ExecutionTargetModuleStore::for_user();
                let mut failed = foreign;
                for (index, id) in plan.stage.iter().enumerate() {
                    if context.cancel.is_cancelled_now() { return Err("Hub plugin group was cancelled".into()); }
                    let offset = index * 3;
                    let owner: std::sync::Arc<str> = id.as_str().into();
                    let report_owner = |completed, phase, percent| report(completed, Some(ShellPluginInstallDetail { owner: Some(owner.clone()), phase, percent }));
                    let result = async {
                        report_owner(offset, ShellPluginInstallDetailPhase::Fetching, None);
                        let acquired = client.acquire_space_native_plugin_package(&context, &roster, id).await.map_err(|error| error.to_string())?;
                        let entry = semio_renderer_wgpu_program_bridge::stage_roster_native_program(&context, &store, &roster, &acquired, |step| {
                            use ShellPluginInstallDetailPhase as Phase;
                            match step {
                                NativeRosterStagingStep::Verifying => report_owner(offset + 1, Phase::Verifying, None),
                                NativeRosterStagingStep::VerifyingBytes { completed, total } => report_owner(offset + 1, Phase::Verifying, staging_percent(completed, total)),
                                NativeRosterStagingStep::Staging => report_owner(offset + 1, Phase::Writing, None),
                                NativeRosterStagingStep::CheckingCacheBytes { completed, total } => report_owner(offset + 1, Phase::Cache, staging_percent(completed, total)),
                                NativeRosterStagingStep::WritingBytes { completed, total } => report_owner(offset + 1, Phase::Writing, staging_percent(completed, total)),
                                NativeRosterStagingStep::Loading => report_owner(offset + 2, Phase::Loading, None),
                                NativeRosterStagingStep::Ready => {}
                            }
                        }).await?;
                        report_owner(offset + 2, ShellPluginInstallDetailPhase::Preflight, None);
                        entry.preflight_native_component(&context.cancel).await?;
                        Ok::<_, String>(entry)
                    }.await;
                    match result {
                        Ok(entry) => { candidates.insert(id.clone(), entry); }
                        Err(_) => { failed.insert(id.clone()); }
                    }
                    report(offset + 3, None);
                }
                let admitted = plan_native_hub_group_acquisition(&roster.roster, &worker_selected, &owned, &failed, &suppressed, reloading);
                refused.extend(admitted.refused_roots);
                accepted = admitted.qualified_roots;
                candidates.retain(|id, _| admitted.stage.contains(id));
            }
            if context.cancel.is_cancelled_now() { return Err("Hub plugin group was cancelled".into()); }
            report(total - 1, Some(ShellPluginInstallDetail { owner: None, phase: ShellPluginInstallDetailPhase::Roster, percent: None }));
            let current = client.space_native_plugin_roster(&context, &roster.space_id).await.map_err(|error| error.to_string())?;
            if current.roster.identity != roster.roster.identity { return Err("Hub plugin roster changed during staging".into()); }
            report(total, None);
            Ok((candidates.into_values().collect(), accepted, refused.into_iter().collect()))
        });
        let install = ShellPluginInstall::new(tag.to_string(), ShellPluginInstallPhase::Loading, Some((0, total)), cancel.clone());
        let operation_id = install.operation_id();
        self.plugins.plugin_install = Some(install);
        self.plugins.native_hub_group_load = Some(NativeHubGroupLoad {
            source, offer, operation_id, unloading, reloading, selected, residents, affected, catalog, cancel,
            progress, observed, answer,
        });
        self.settle.owe_refresh(UiDirtyScope::Full);
        Ok(())
    }

    /// 📬 Settles a Hub request on a fresh frame under the still-current roster offer.
    pub(super) async fn poll_native_hub_group(&mut self) -> bool {
        let Some(task) = self.plugins.native_hub_group_load.as_mut() else { return false; };
        let active = self.plugins.plugin_install.as_ref().is_some_and(|install| install.operation_id() == task.operation_id);
        let offer = self.directory.native_hub_plugin_roster().map(|(offer, _)| offer);
        if !active || offer != Some(task.offer) { task.cancel.cancel_now(); }
        let progress = task.progress.lock().unwrap_or_else(std::sync::PoisonError::into_inner).clone();
        let changed = progress != task.observed;
        if changed {
            if let Some(install) = self.plugins.plugin_install.as_mut().filter(|install| install.operation_id() == task.operation_id) {
                install.progress = Some(progress.counts);
                install.detail = progress.detail.clone();
            }
            task.observed = progress;
            self.settle.owe_refresh(UiDirtyScope::Full);
        }
        let result = if task.cancel.is_cancelled_now() {
            Err("Hub plugin group was cancelled".into())
        } else {
            let Some(answer) = task.answer.take() else { return changed; };
            answer
        };
        let task = self.plugins.native_hub_group_load.take().expect("Hub group load remains present");
        let (offer, roster) = self.directory.native_hub_plugin_roster().map_or((0, None), |(offer, roster)| (offer, Some(roster.clone())));
        let result = result.and_then(|payload| {
            let residents_match = affected_residents_match(&task.residents, &self.plugins.plugins, &task.affected, |entry| &entry.plugin_id, |old, current| old.same_native_identity(current) && native_catalog_entry_matches(old, current));
            if !native_group_catalog_can_resume(task.cancel.is_cancelled_now(), residents_match, offer == task.offer, active) {
                if offer != task.offer || !active { return Err("Hub plugin group offer changed during staging".into()); }
                return Err("Hub plugin residents changed during staging".into());
            }
            Ok(payload)
        });
        match result {
            Ok((entries, accepted, refused)) => {
                let outcome = self.publish_native_hub_group(&task, roster.as_ref().expect("matching Hub offer"), entries, accepted, refused).await;
                if let Err(error) = outcome { self.finish_native_hub_group_refusal(&task, error); }
            }
            Err(error) => self.finish_native_hub_group_refusal(&task, error),
        }
        true
    }

    fn finish_native_hub_group_refusal(&mut self, task: &NativeHubGroupLoad, error: String) {
        if let Some(install) = self.plugins.plugin_install.as_mut().filter(|install| install.operation_id() == task.operation_id) {
            install.phase = if task.cancel.is_cancelled_now() { ShellPluginInstallPhase::Cancelled } else { ShellPluginInstallPhase::Failed(error) };
            install.progress = None;
            install.detail = None;
            self.settle.owe_refresh(UiDirtyScope::Full);
        }
    }

    async fn publish_native_hub_group(&mut self, task: &NativeHubGroupLoad, roster: &SpaceNativePluginRosterV1, entries: Vec<ProgramBridgeEntry>, accepted: Vec<String>, mut refused: Vec<String>) -> Result<(), String> {
        let mounted: BTreeSet<_> = self.plugins.plugins.iter().map(|entry| entry.plugin_id.clone()).collect();
        let ids = if task.unloading {
            self.plan_group_unload(&accepted, &task.catalog)?
        } else if task.reloading {
            self.plan_group_reload(&accepted, task.catalog.clone())
        } else {
            accepted.clone()
        };
        refused.extend(accepted.into_iter().filter(|id| !ids.contains(id)));
        let mut mounting = Vec::new();
        let mut fulfilled = ids.clone();
        let mut retiring = ids.iter().filter(|id| task.unloading && mounted.contains(*id)).cloned().collect::<BTreeSet<_>>();
        let mut ordered = Vec::new();
        if !task.unloading {
            let candidates: BTreeMap<_, _> = entries.into_iter().filter(|entry| !mounted.contains(&entry.plugin_id) || ids.contains(&entry.plugin_id)).map(|entry| (entry.plugin_id.clone(), entry)).collect();
            let roots: Vec<_> = ids.iter().filter(|id| candidates.contains_key(*id)).cloned().collect();
            let active: Vec<_> = self.plugins.plugins.iter().map(|entry| &entry.manifest).collect();
            let staged: Vec<_> = candidates.values().map(|entry| &entry.manifest).collect();
            let (admitted, _, declined) = plan_browser_group_publication(&roots, &active, &staged, refused.iter().cloned().collect())?;
            refused.extend(declined);
            ordered = admitted;
            retiring.extend(ordered.iter().filter(|id| mounted.contains(*id)).cloned());
            mounting.extend(ordered.iter().map(|id| candidates[id].clone()));
            fulfilled.retain(|id| !refused.contains(id) && (mounted.contains(id) || ordered.contains(id)));
        }
        refused.sort();
        refused.dedup();
        let partial_notice = match native_hub_group_result(fulfilled.len(), refused.len()) {
            NativeHubGroupResult::Success => None,
            NativeHubGroupResult::Partial => Some(native_hub_group_refusal_message(self.prefs.locale_id == "de", true, &refused)),
            NativeHubGroupResult::Failed => return Err(native_hub_group_refusal_message(self.prefs.locale_id == "de", false, &refused)),
        };
        if !retiring.is_empty() { self.preflight_plugin_retirement(&retiring.iter().cloned().collect::<Vec<_>>())?; }
        let retirement_graph: Vec<_> = self.plugins.plugins.iter().filter(|entry| retiring.contains(&entry.plugin_id)).map(|entry| (
            entry.plugin_id.clone(),
            entry.manifest.dependencies.iter().filter(|edge| retiring.contains(&edge.plugin_id)).map(|edge| edge.plugin_id.clone()).collect(),
        )).collect();
        let retirement_order = order_plugin_group(&retiring.iter().cloned().collect::<Vec<_>>(), &retirement_graph)?;
        let mut ownership = self.plugins.native_hub_ownership.clone();
        let future_residents: Vec<_> = self.plugins.plugins.iter().filter(|entry| !retiring.contains(&entry.plugin_id)).chain(&mounting).cloned().collect();
        ownership.prune(&future_residents);
        for entry in &mounting {
            let package = roster.roster.packages.iter().find(|row| row.plugin_id == entry.plugin_id).ok_or("Hub plugin package is absent from the roster")?;
            if !ownership.record_mount(task.source.clone(), package.clone(), entry.clone()) {
                return Err("Hub plugin resident does not match the offered package".into());
            }
        }
        let previously_suppressed = ownership.suppressed_ids(&task.source);
        let changed = !retiring.is_empty() || !mounting.is_empty()
            || task.unloading && fulfilled.iter().any(|id| !previously_suppressed.contains(id));
        for id in fulfilled {
            if task.unloading { ownership.suppress(&task.source, &id); }
            else { ownership.restore(&task.source, &id); }
        }
        let announce_success = changed && partial_notice.is_none();
        let recorded = self.publish_native_plugin_selection(ordered, retirement_order, retiring, mounting, None, None, None, Vec::new(), Vec::new(), None, Some(ids), Vec::new(), Some((ownership, announce_success))).await?;
        if let Some(message) = partial_notice {
            self.chrome.show_transient_notice(message, semio_framework::Severity::Info, Some("shell.plugin-group.partial"));
            self.settle.owe_refresh(UiDirtyScope::Full);
        }
        if let Err(error) = recorded {
            debug_log(&format!("[TRACE] Hub plugin group was published but its follow-up receipt failed: {error}"));
        }
        Ok(())
    }
}

#[cfg(test)]
#[test]
fn native_hub_group_branch_outcomes_match_portable_cases() {
    #[derive(serde::Deserialize)]
    struct Case {
        fulfilled: usize,
        refused: usize,
        outcome: String,
    }
    let cases: Vec<Case> = serde_json::from_str(include_str!("🧪️native-hub-group-outcome.json")).unwrap();
    for case in cases {
        let outcome = match native_hub_group_result(case.fulfilled, case.refused) {
            NativeHubGroupResult::Success => "success",
            NativeHubGroupResult::Partial => "partial",
            NativeHubGroupResult::Failed => "failed",
        };
        assert_eq!(outcome, case.outcome);
    }
}

#[cfg(test)]
#[test]
fn native_hub_staging_progress_matches_portable_cases() {
    #[derive(serde::Deserialize)]
    struct Case {
        phase: String,
        completed: u64,
        total: u64,
        percent: Option<u8>,
    }
    let cases: Vec<Case> = serde_json::from_str(include_str!("🧪️native-hub-stage-progress.json")).unwrap();
    for case in cases {
        assert_eq!(staging_percent(case.completed, case.total), case.percent, "{}", case.phase);
    }
    assert_eq!(staging_percent(u64::MAX - 1, u64::MAX), Some(95));
}

#[cfg(test)]
#[test]
fn native_hub_group_offer_rejects_stale_publication() {
    let rows: Vec<serde_json::Value> = serde_json::from_str(include_str!("🧪️native-hub-group-settlement.json")).unwrap();
    for row in rows {
        let publish = native_group_catalog_can_resume(row["cancelled"].as_bool().unwrap(), row["residents"].as_bool().unwrap(), row["checked"] == row["active"], row["operation"] == row["pending"]);
        assert_eq!(publish, row["publish"].as_bool().unwrap(), "{}", row["name"]);
    }
}
