//! 🧲️ `shell-plugins` staging of `command-dispatch`: RENDERER-WP4 steps S0 and T1, the part of the former chunk that plan Appendix B and C (re-homed by the call graph) assign to this crate.
//!
//! Members of tier-1 crates are methods of their component struct with the lower components as parameters; use-case members stay `impl ShellState` and address the components as `self.<component>.<field>`; a private item that crossed a module boundary was widened to `pub(super)`.

use super::*;

/// 📦️ A prevalidated set of browser Store group projections.
#[cfg(target_arch = "wasm32")]
pub struct BrowserGroupStoreProjection {
    entries: Vec<(ShellExtensionStoreRecord, ProgramBridgeEntry, bool)>,
}

#[cfg(not(target_arch = "wasm32"))]
struct AdmittedExtensionProgram {
    program: ProgramBridgeEntry,
    registration: semio_renderer_wgpu_program_bridge::NativeExtensionRegistration,
}

#[cfg(all(test, not(target_arch = "wasm32")))]
#[path = "🧪️tests/🦀️.rs"]
mod native_contribution_tests;

#[cfg(not(target_arch = "wasm32"))]
/// 🪪️ Compares the exact resident and accepted descriptor identity.
pub fn native_open_identity_matches<T: PartialEq>(left: (&str, Option<&str>, Option<&str>, &T, &[String], &[String]), right: (&str, Option<&str>, Option<&str>, &T, &[String], &[String])) -> bool {
    left.2.is_some() && left == right
}

#[cfg(not(target_arch = "wasm32"))]
fn native_store_refresh_blocked(affected: &std::collections::BTreeSet<String>, protected: &std::collections::BTreeSet<String>) -> bool {
    affected.iter().any(|id| protected.contains(id))
}

#[cfg(not(target_arch = "wasm32"))]
fn collect_native_store_candidate<T>(id: &str, result: Result<Option<T>, String>, prepared: &mut Vec<T>, failures: &mut Vec<(String, String)>) {
    match result {
        Ok(Some(candidate)) => prepared.push(candidate),
        Ok(None) => {},
        Err(error) => failures.push((id.to_string(), error)),
    }
}

/// 🔔️ Retries a Store refresh after a fresh publication or changed owner gate.
#[cfg(not(target_arch = "wasm32"))]
pub fn native_store_refresh_should_run(event: bool, deferred: bool, gate_matches: bool) -> bool {
    event || deferred && !gate_matches
}

/// 🧾️ Compares the resident dependency descriptor without retaining its runtime.
#[cfg(not(target_arch = "wasm32"))]
pub fn native_store_resident_fingerprint_matches<T: PartialEq>(old: &(String, Option<String>, Option<String>, T), id: &str, package: Option<&str>, component: Option<&str>, manifest: &T) -> bool {
    old.0 == id && old.1.as_deref() == package && old.2.as_deref() == component && &old.3 == manifest
}

#[cfg(not(target_arch = "wasm32"))]
#[derive(Debug, PartialEq, Eq)]
enum NativeActorSource { Resident, Accepted, Refuse }

#[cfg(not(target_arch = "wasm32"))]
fn native_actor_source(broker: bool, healthy: bool, leased: bool, active: bool, matching: bool) -> NativeActorSource {
    if !broker { NativeActorSource::Resident }
    else if healthy && leased && active && matching { NativeActorSource::Accepted }
    else { NativeActorSource::Refuse }
}

#[cfg(not(target_arch = "wasm32"))]
fn scoped_contribution_command<'a>(
    receiver: &str,
    app_id: &str,
    consumed: &[String],
    owner_consumes: Option<&[String]>,
    enabled: impl Iterator<Item = (&'a str, &'a [semio_framework::manifest::TopicContribution])>,
) -> Option<(semio_framework::manifest::CommandInvocation, Vec<String>)> {
    use semio_framework::manifest::{CommandAddress, CommandInvocation, CommandOwnerAddress};
    use semio_framework_value::DslValue;

    let mut entries = Vec::new();
    let mut providers = Vec::new();
    for (plugin_id, contributions) in enabled {
        let before = entries.len();
        for contribution in contributions {
            let topic = &contribution.topic;
            if plugin_id == receiver || consumed.contains(topic) && owner_consumes.is_none_or(|topics| topics.contains(topic)) {
                entries.push(semio_framework::ProgramContributionEntry { plugin_id: plugin_id.into(), topic_contribution: Some(contribution.clone()) });
            }
        }
        if entries.len() != before {
            providers.push(plugin_id.into());
        }
    }
    if entries.is_empty() {
        return None;
    }
    let json = semio_framework_pack_json::to_json_string(&entries);
    let address = CommandAddress {
        owner: CommandOwnerAddress::App { plugin_id: receiver.into(), app_id: app_id.into() },
        command_id: "setContributions".into(),
    };
    let arguments = [("json".into(), DslValue::String(json)), ("page".into(), DslValue::uint(0)), ("pageCount".into(), DslValue::uint(1))].into_iter().collect();
    Some((CommandInvocation { address, arguments }, providers))
}

//#region ShellActions
impl PluginState {
    /// 🧩️ Projects the enabled registry's contributions into the receiving app's host command.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn native_contribution_command(&self, receiver: &ProgramBridgeEntry, app_id: &str) -> Option<(semio_framework::manifest::CommandInvocation, Vec<String>)> {
        let enabled = self.plugins.iter().filter(|plugin| {
            !self.extensions.iter().any(|entry| !entry.enabled && entry.record.extension_id == plugin.plugin_id)
        });
        let owner = enabled.clone().find(|plugin| plugin.plugin_id != receiver.plugin_id && plugin.manifest.apps.iter().any(|app| app.id == app_id));
        scoped_contribution_command(
            &receiver.plugin_id, app_id, receiver.native_consumes(), owner.map(ProgramBridgeEntry::native_consumes),
            enabled.map(|plugin| (plugin.plugin_id.as_str(), plugin.manifest.topic_contributions.as_slice())),
        )
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub fn installed_document_http_port(&self, owner:&str, service_id:&str) -> Option<CompiledDocumentHttpPortV1> {
        let mut found=None;
        for plugin in &self.plugins {
            if plugin.plugin_id!=owner {continue;}
            for contribution in &plugin.manifest.topic_contributions {
                if contribution.topic!=DOCUMENT_HTTP_PORT_TOPIC {continue;}
                let declaration=DocumentHttpPortDeclarationV1::from_value(contribution.payload.clone()).ok()?;
                if declaration.service_id!=service_id || declaration.owner!=owner {continue;}
                if found.is_some() {return None;}
                found=Some(CompiledDocumentHttpPortV1::compile(owner,declaration).ok()?);
            }
        }
        found
    }

    pub fn project_extension_record(&mut self, record: ShellExtensionStoreRecord) -> Result<usize, String> {
        validate_extension_record(&record)?;
        if let Some(index) = self.extensions.iter().position(|entry| entry.record.extension_id == record.extension_id) {
            self.extensions[index].record = record;
            return Ok(index);
        }
        if self.extensions.len() >= SHELL_EXTENSION_LEDGER_CAPACITY {
            return Err("extension projection capacity exceeded".into());
        }
        self.extensions.push(ShellExtensionProjection { record, enabled: true, load_status: ShellExtensionLoadStatus::Available, program: None, #[cfg(not(target_arch = "wasm32"))] native_registration: None });
        Ok(self.extensions.len() - 1)
    }

    /// 🗂️ Answers one `extension-store-*` request through the host's store door: the page's `semioWgpuHostIo` in the browser, the native store door over the same install-root layout natively. Both answer the same shapes.
    pub async fn extension_store(&self, request: serde_json::Value) -> Result<serde_json::Value, String> {
        #[cfg(target_arch = "wasm32")]
        {
            extension_store_answer(request).await
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            semio_renderer_wgpu_program_bridge::native_extension_store_answer(&request, &self.native_extension_root()?).await
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn native_extension_root(&self) -> Result<std::path::PathBuf, String> {
        self.plugin_modules_root.as_ref().map(|modules| semio_renderer_wgpu_program_bridge::native_extension_install_root(modules)).ok_or_else(|| "plugin modules root is unavailable".to_string())
    }

    /// 🏪️ Validates and synchronizes a freshly read browser Store roster.
    #[cfg(target_arch = "wasm32")]
    pub fn sync_browser_extension_authority(answer: &str) -> Result<bool, String> {
        let answer: serde_json::Value = serde_json::from_str(answer).map_err(|error| format!("extension store answer: {error}"))?;
        if let Some(error) = answer.get("error").and_then(|value| value.as_str()) { return Err(error.to_string()); }
        parse_extension_store_records(&answer)?;
        semio_renderer_wgpu_program_bridge::sync_js_extension_records(&answer.to_string())
    }

    /// 🏷️ Accepts exact Store metadata only after the Worker confirms its paired roster.
    #[cfg(target_arch = "wasm32")]
    pub fn accept_browser_store_groups(&mut self, snapshot: BrowserStoreGroups) -> Result<bool, String> {
        if !Self::sync_browser_extension_authority(&snapshot.base_roster_json()?)? { return Err("extension-store.roster-changed".into()); }
        let changed = self.browser_store_groups.as_ref() != Some(&snapshot);
        if let Some(previous) = &self.browser_store_groups {
            for id in previous.groups.iter().map(|group| &group.extension_id).chain(previous.failures.iter().map(|failure| &failure.extension_id)) { self.retained_plugin_groups.remove(id); }
        }
        for id in snapshot.groups.iter().map(|group| &group.extension_id).chain(snapshot.failures.iter().map(|failure| &failure.extension_id)) { self.retained_plugin_groups.remove(id); }
        self.browser_store_groups = Some(snapshot);
        Ok(changed)
    }

    /// 🛑️ Withdraws stale unmounted group metadata after a failed Store observation.
    #[cfg(target_arch = "wasm32")]
    fn invalidate_browser_store_groups(&mut self) -> bool {
        let Some(snapshot) = self.browser_store_groups.as_mut() else { return false; };
        let changed = !snapshot.groups.is_empty();
        for group in snapshot.groups.drain(..) {
            self.retained_plugin_groups.remove(&group.extension_id);
            snapshot.failures.push(BrowserStoreGroupFailure { extension_id: group.extension_id, package_hash: group.package_hash, error: "extension-store.metadata-unavailable".into() });
        }
        changed
    }

    /// 🔄️ Synchronizes Store authority without mutating resident extension owners.
    #[cfg(target_arch = "wasm32")]
    pub async fn refresh_browser_extension_authority(&self) -> Result<bool, String> {
        let answer = self.extension_store(serde_json::json!({ "op": "extension-store-list" })).await?;
        Self::sync_browser_extension_authority(&answer.to_string())
    }

    /// 📌️ Synchronizes the authoritative roster before directly admitting one installed package.
    #[cfg(target_arch = "wasm32")]
    pub async fn verify_browser_extension_record(&self, record: &ShellExtensionStoreRecord) -> Result<(), String> {
        let answer = self.extension_store(serde_json::json!({ "op": "extension-store-list" })).await?;
        if !parse_extension_store_records(&answer)?.contains(record)
            || !semio_renderer_wgpu_program_bridge::sync_js_extension_records(&answer.to_string())?
        {
            return Err("extension Store generation is no longer current".into());
        }
        Ok(())
    }

    /// 🔌️ Admits one browser Store record through the guarded resident graph.
    #[cfg(target_arch = "wasm32")]
    pub async fn load_extension_record(&mut self, record: ShellExtensionStoreRecord, terminology: semio_ui_locale::Terminology, locale: semio_ui_locale::Locale) -> Result<(), String> {
        self.load_browser_store_record(record, terminology, locale).await
    }

    #[cfg(not(target_arch = "wasm32"))]
    async fn admit_extension_program(&self, record: &ShellExtensionStoreRecord, expected: Option<semio_renderer_wgpu_program_bridge::NativeExtensionRegistration>, enabled: bool) -> Result<AdmittedExtensionProgram, String> {
        let native: semio_renderer_wgpu_program_bridge::NativeExtensionRecord = serde_json::from_value(serde_json::to_value(record).map_err(|error| error.to_string())?).map_err(|error| error.to_string())?;
        let (program, registration) = semio_renderer_wgpu_program_bridge::install_native_extension(&self.native_extension_root()?, &native, expected, enabled)?;
        Ok(AdmittedExtensionProgram { program, registration })
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub async fn load_extension_record(&mut self, record: ShellExtensionStoreRecord, terminology: semio_ui_locale::Terminology, locale: semio_ui_locale::Locale) -> Result<(), String> {
        if let Some(extension) = self.extensions.iter().find(|entry| entry.record == record && entry.program.is_some() && entry.load_status == ShellExtensionLoadStatus::Loaded) {
            let program = extension.program.as_ref().expect("loaded extension retains its program");
            let registration = extension.native_registration.as_ref().ok_or("native extension registration missing")?;
            if !semio_renderer_wgpu_program_bridge::native_extension_registration_is_current(&record.extension_id, program, registration) { return Err("native extension predecessor changed".into()); }
            return Ok(());
        }
        let previous = self.extensions.iter().find(|entry| entry.record.extension_id == record.extension_id && entry.program.is_some()).map(|entry| entry.record.clone());
        if previous.is_none() && self.plugins.iter().any(|entry| entry.plugin_id == record.extension_id) {
            return Err(format!("extension {} conflicts with a resident plugin", record.extension_id));
        }
        let index = self.project_extension_record(record.clone())?;
        let admitted = self.admit_extension_program(&record, self.extensions[index].native_registration.clone(), self.extensions[index].enabled).await;
        match admitted {
            Ok(admitted) => {
                let program = admitted.program;
                self.extensions[index].native_registration = Some(admitted.registration);
                let enabled = self.extensions[index].enabled;
                self.plugins.retain(|entry| entry.plugin_id != record.extension_id);
                if enabled {
                    self.plugins.push(program.clone());
                }
                self.extensions[index].program = Some(program);
                self.extensions[index].load_status = ShellExtensionLoadStatus::Loaded;
                if enabled {
                    semio_ui_retained_tree::reconcile::register_extension_host(&record.extension_id, record.label.resolve(terminology, locale), |_| Vec::new());
                }
                Ok(())
            }
            Err(error) => {
                if let Some(previous) = previous {
                    self.extensions[index].record = previous;
                } else {
                    self.extensions[index].load_status = ShellExtensionLoadStatus::Failed(error.clone());
                }
                Err(error)
            }
        }
    }

    /// 🧭️ Publishes a Store candidate only after validating the resident graph.
    #[cfg(target_arch = "wasm32")]
    async fn load_browser_store_record(&mut self, record: ShellExtensionStoreRecord, terminology: semio_ui_locale::Terminology, locale: semio_ui_locale::Locale) -> Result<(), String> {
        validate_extension_record(&record)?;
        let existing = self.extensions.iter().find(|entry| entry.record.extension_id == record.extension_id);
        if existing.is_none() && self.extensions.len() >= SHELL_EXTENSION_LEDGER_CAPACITY { return Err("extension projection capacity exceeded".into()); }
        let previous = existing.and_then(|entry| entry.program.as_ref());
        if let Some(resident) = self.plugins.iter().find(|entry| entry.plugin_id == record.extension_id) {
            if !previous.is_some_and(|program| program.same_browser_identity(resident) && program.manifest == resident.manifest) {
                return Err(format!("extension {} conflicts with a resident plugin", record.extension_id));
            }
        }
        let had_program = previous.is_some();
        if had_program && existing.is_some_and(|entry| entry.record == record && entry.load_status == ShellExtensionLoadStatus::Loaded) { return Ok(()); }
        let enabled = existing.is_none_or(|entry| entry.enabled);
        let manifests: Vec<_> = self.plugins.iter().filter(|entry| entry.plugin_id != record.extension_id).map(|entry| entry.manifest.clone()).collect();
        let record_json = serde_json::to_string(&record).map_err(|error| error.to_string())?;
        let admission = semio_renderer_wgpu_program_bridge::install_js_extension_checked(&record_json, &record.extension_id, &record.version, |candidate| {
            let mut planned = manifests;
            if enabled { planned.push(candidate.manifest.clone()); }
            semio_framework::manifest::resolve_load_order(&planned).map_err(|error| format!("extension dependency graph: {error:?}"))?;
            Ok(())
        }).await;
        let program = match admission {
            Ok(program) => program,
            Err(error) => {
                if !had_program {
                    let index = self.project_extension_record(record)?;
                    self.extensions[index].load_status = ShellExtensionLoadStatus::Failed(error.clone());
                }
                return Err(error);
            }
        };
        let index = self.project_extension_record(record.clone())?;
        self.plugins.retain(|entry| entry.plugin_id != record.extension_id);
        if enabled { self.plugins.push(program.clone()); }
        self.retained_plugin_groups.insert(record.extension_id.clone(), PluginGroupMetadata::from_manifest(&program.manifest));
        self.extensions[index].program = Some(program);
        self.extensions[index].load_status = ShellExtensionLoadStatus::Loaded;
        semio_renderer_wgpu_program_bridge::set_extension_program_enabled(&record.extension_id, enabled);
        if enabled { semio_ui_retained_tree::reconcile::register_extension_host(&record.extension_id, record.label.resolve(terminology, locale), |_| Vec::new()); }
        Ok(())
    }

    /// 🧾️ Validates Store projections before publishing a prepared browser group.
    #[cfg(target_arch = "wasm32")]
    pub fn plan_browser_group_store_projection(&self, candidates: &[ProgramBridgeEntry], fresh_roster: &str) -> Result<BrowserGroupStoreProjection, String> {
        let answer: serde_json::Value = serde_json::from_str(fresh_roster).map_err(|error| format!("extension store answer: {error}"))?;
        if let Some(error) = answer.get("error").and_then(|value| value.as_str()) { return Err(error.to_string()); }
        let records = parse_extension_store_records(&answer)?;
        let mut ids = std::collections::BTreeSet::new();
        let mut entries = Vec::new();
        let mut added = 0;
        for candidate in candidates {
            if !ids.insert(candidate.plugin_id.as_str()) { return Err("extension Store returned a duplicate candidate".into()); }
            let record = records.iter().find(|record| record.extension_id == candidate.plugin_id).ok_or("extension Store candidate is missing")?;
            if candidate.manifest.version != record.version { return Err("extension Store candidate version changed".into()); }
            let existing = self.extensions.iter().find(|entry| entry.record.extension_id == candidate.plugin_id);
            if let Some(resident) = self.plugins.iter().find(|entry| entry.plugin_id == candidate.plugin_id) {
                let owns_resident = existing.and_then(|entry| entry.program.as_ref()).is_some_and(|program| program.same_browser_identity(resident) && program.manifest == resident.manifest);
                if !owns_resident { return Err(format!("extension {} conflicts with a resident plugin", candidate.plugin_id)); }
            }
            if existing.is_none() { added += 1; }
            entries.push((record.clone(), candidate.clone(), existing.is_none_or(|entry| entry.enabled)));
        }
        if self.extensions.len() + added > SHELL_EXTENSION_LEDGER_CAPACITY { return Err("extension projection capacity exceeded".into()); }
        Ok(BrowserGroupStoreProjection { entries })
    }

    /// 📌️ Applies a prevalidated group projection without changing the resident roster.
    #[cfg(target_arch = "wasm32")]
    pub fn apply_browser_group_store_projection(&mut self, plan: BrowserGroupStoreProjection, terminology: semio_ui_locale::Terminology, locale: semio_ui_locale::Locale) {
        for (record, program, enabled) in plan.entries {
            let index = match self.extensions.iter().position(|entry| entry.record.extension_id == record.extension_id) {
                Some(index) => index,
                None => {
                    self.extensions.push(ShellExtensionProjection { record: record.clone(), enabled, load_status: ShellExtensionLoadStatus::Available, program: None });
                    self.extensions.len() - 1
                }
            };
            semio_renderer_wgpu_program_bridge::register_extension_program(&record.extension_id, program.clone(), None);
            semio_renderer_wgpu_program_bridge::set_extension_program_enabled(&record.extension_id, enabled);
            self.extensions[index].record = record.clone();
            self.extensions[index].program = Some(program);
            self.extensions[index].load_status = ShellExtensionLoadStatus::Loaded;
            if enabled { semio_ui_retained_tree::reconcile::register_extension_host(&record.extension_id, record.label.resolve(terminology, locale), |_| Vec::new()); }
        }
    }

    /// 📥️ Reconciles the authoritative Store listing with this shell's admitted extensions.
    pub async fn refresh_extension_store(&mut self, terminology: semio_ui_locale::Terminology, locale: semio_ui_locale::Locale) -> Result<(bool, Vec<String>), String> {
        let (changed, failures, _) = self.refresh_extension_store_inner(terminology, locale, &std::collections::BTreeSet::new()).await?;
        Ok((changed, failures))
    }

    /// 🛑️ Gives an explicit lifecycle action priority over automatic Store preparation.
    #[cfg(target_arch = "wasm32")]
    pub fn preempt_browser_store_refresh(&mut self) {
        if self.browser_store_refresh.take().is_some() {
            self.deferred_browser_store_refresh = true;
            self.browser_store_refresh_gate = None;
        }
    }

    /// 🧵️ Prepares a browser Store roster and candidate delta outside the interactive Shell turn.
    #[cfg(target_arch = "wasm32")]
    pub fn begin_browser_store_refresh(&mut self) {
        if self.browser_store_refresh.is_some() { self.deferred_browser_store_refresh = true; return; }
        let projections = self.extensions.clone();
        let residents = self.plugins.clone();
        let worker_projections = projections.clone();
        let worker_residents = residents.clone();
        let cancel = semio_framework_async::CancelToken::root_now();
        let worker_cancel = cancel.clone();
        let active = std::rc::Rc::new(std::cell::Cell::new(false));
        let worker_active = active.clone();
        let answer = semio_renderer_wgpu_shell_surfaces::ShellDetached::spawn_waking(async move {
            let request = async {
                let initial = semio_renderer_wgpu_program_bridge::read_js_extension_store_groups().await?;
                let groups = parse_browser_store_groups(&initial)?;
                let records = parse_extension_store_records(&groups.roster)?;
                if !Self::sync_browser_extension_authority(&groups.base_roster_json()?)? { return Err("extension-store.roster-changed".into()); }
                let installed: std::collections::BTreeSet<_> = records.iter().map(|record| record.extension_id.clone()).collect();
                let suppressed: std::collections::BTreeSet<_> = records.iter().filter(|record| semio_renderer_wgpu_program_bridge::js_plugin_suppressed(&record.extension_id)).map(|record| record.extension_id.clone()).collect();
                let replacements: Vec<_> = records.iter().filter(|record| groups.groups.iter().any(|group| group.extension_id == record.extension_id) && !suppressed.contains(&record.extension_id)
                    && !worker_projections.iter().any(|entry| entry.record == **record && entry.program.is_some() && entry.load_status == ShellExtensionLoadStatus::Loaded)).map(|record| record.extension_id.clone()).collect();
                let removals: Vec<_> = worker_projections.iter().filter(|entry| !installed.contains(&entry.record.extension_id) && entry.program.is_some()).map(|entry| entry.record.extension_id.clone()).collect();
                let (prepared, prepare_error) = if replacements.is_empty() && removals.is_empty() { (None, None) } else {
                    let ids: Vec<_> = worker_residents.iter().map(|entry| entry.plugin_id.clone()).collect();
                    worker_active.set(true);
                    match semio_renderer_wgpu_program_bridge::prepare_js_store_delta("extension-store-refresh", &replacements, &ids, &removals).await {
                        Ok(prepared) => (Some(prepared), None),
                        Err(error) => { worker_active.set(false); (None, Some(error)) },
                    }
                };
                let fresh = semio_renderer_wgpu_program_bridge::read_js_extension_store_groups().await?;
                let current = parse_browser_store_groups(&fresh)?;
                if current != groups || !Self::sync_browser_extension_authority(&current.base_roster_json()?)? { return Err("extension-store.roster-changed".into()); }
                Ok(BrowserStoreCandidate { records, groups: current, prepare_error, replacements, removals, suppressed, prepared })
            };
            let result = match semio_framework_async::select2(worker_cancel.cancelled(), request).await {
                semio_framework_async::Either::Left(()) => Err("extension-store.cancelled".into()),
                semio_framework_async::Either::Right(answer) => answer,
            };
            if result.is_err() { worker_active.set(false); }
            result
        });
        self.browser_store_refresh = Some(BrowserStoreRefresh { projections, residents, cancel, armed: true, active, answer });
    }

    /// 📬️ Settles a staged Store delta against current Shell owners and graph.
    #[cfg(target_arch = "wasm32")]
    pub fn poll_browser_store_refresh(&mut self, terminology: semio_ui_locale::Terminology, locale: semio_ui_locale::Locale, protected: &std::collections::BTreeSet<String>) -> Result<Option<(bool, Vec<String>, bool)>, String> {
        let Some(result) = self.browser_store_refresh.as_mut().and_then(|task| task.answer.take()) else { return Ok(None); };
        let mut task = self.browser_store_refresh.take().expect("browser Store refresh remains present");
        task.armed = false;
        let candidate = match result { Ok(candidate) => candidate, Err(error) => { let changed = self.invalidate_browser_store_groups(); return Ok(Some((changed, vec![error], true))); } };
        let metadata_changed = match self.accept_browser_store_groups(candidate.groups.clone()) {
            Ok(changed) => changed,
            Err(error) => return Ok(Some((false, vec![error], true))),
        };
        if let Some(error) = candidate.prepare_error { return Ok(Some((metadata_changed, vec![error], true))); }
        let projections_match = task.projections.len() == self.extensions.len() && task.projections.iter().zip(&self.extensions).all(|(old, current)| {
            old.record == current.record && old.enabled == current.enabled && old.load_status == current.load_status && match (&old.program, &current.program) {
                (None, None) => true,
                (Some(old), Some(current)) => old.same_browser_identity(current) && old.manifest == current.manifest,
                _ => false,
            }
        });
        let residents_match = task.residents.len() == self.plugins.len() && task.residents.iter().zip(&self.plugins).all(|(old, current)| old.same_browser_identity(current) && old.manifest == current.manifest && old.package_id == current.package_id && old.component_sha256 == current.component_sha256);
        let suppressed: std::collections::BTreeSet<_> = candidate.records.iter().filter(|record| semio_renderer_wgpu_program_bridge::js_plugin_suppressed(&record.extension_id)).map(|record| record.extension_id.clone()).collect();
        if !projections_match || !residents_match || suppressed != candidate.suppressed { return Ok(Some((metadata_changed, vec!["extension-store.roster-changed".into()], true))); }
        let records = candidate.records;
        let replacements = candidate.replacements;
        let removals = candidate.removals;
        let installed: std::collections::BTreeSet<_> = records.iter().map(|record| record.extension_id.clone()).collect();
        let selected: std::collections::BTreeSet<_> = replacements.iter().chain(&removals).cloned().collect();
        let mut deferred = false;
        let mut changed = metadata_changed;
        let mut failures: Vec<_> = candidate.groups.failures.iter().map(|failure| format!("{}: {}", failure.extension_id, failure.error)).collect();
        if !selected.is_empty() {
            let prepared = candidate.prepared.ok_or("browser Store delta omitted its staged candidates")?;
            let staged: std::collections::BTreeSet<_> = prepared.entries().iter().map(|entry| entry.plugin_id.clone()).collect();
            let accounted: std::collections::BTreeSet<_> = staged.iter().cloned().chain(prepared.failures().iter().map(|(id, _)| id.clone())).collect();
            if replacements.iter().any(|id| !accounted.contains(id)) || staged.iter().any(|id| !replacements.contains(id)) { return Err("extension Store returned a different candidate set".into()); }
            failures.extend(prepared.failures().iter().map(|(id, error)| format!("{id}: {error}")));
            for entry in prepared.entries() {
                let record = records.iter().find(|record| record.extension_id == entry.plugin_id).ok_or("extension Store candidate is missing")?;
                if entry.manifest.version != record.version { return Err("extension Store candidate version changed".into()); }
                if !self.extensions.iter().any(|extension| extension.record.extension_id == entry.plugin_id && extension.program.is_some()) && self.plugins.iter().any(|resident| resident.plugin_id == entry.plugin_id) { return Err(format!("extension {} conflicts with a resident plugin", entry.plugin_id)); }
            }
            let mut blocked = protected.clone();
            blocked.extend(prepared.failures().iter().map(|(id, _)| id.clone()));
            blocked.extend(self.plugins.iter().filter(|entry| !selected.contains(&entry.plugin_id)).map(|entry| entry.plugin_id.clone()));
            let edges: Vec<_> = self.plugins.iter().chain(self.extensions.iter().filter_map(|entry| entry.program.as_ref())).chain(prepared.entries()).map(|entry| (entry.plugin_id.clone(), entry.manifest.dependencies.iter().map(|dependency| dependency.plugin_id.clone()).collect())).collect();
            let (safe, held, order) = loop {
                let (safe, held) = partition_plugin_reload(&selected, &edges, &blocked);
                if safe.is_empty() { return Ok(Some((metadata_changed, failures, !held.is_empty()))); }
                let safe_replacements: std::collections::BTreeSet<_> = replacements.iter().filter(|id| safe.contains(*id)).cloned().collect();
                let mut planned: std::collections::BTreeMap<_, _> = self.plugins.iter().filter(|entry| !safe.contains(&entry.plugin_id)).map(|entry| (entry.plugin_id.clone(), entry.manifest.clone())).collect();
                for entry in prepared.entries().iter().filter(|entry| safe_replacements.contains(&entry.plugin_id)) {
                    if self.extensions.iter().find(|extension| extension.record.extension_id == entry.plugin_id).is_none_or(|extension| extension.enabled) { planned.insert(entry.plugin_id.clone(), entry.manifest.clone()); }
                }
                let manifests: Vec<_> = planned.values().cloned().collect();
                match semio_framework::manifest::resolve_load_order(&manifests) {
                    Ok(order) => break (safe, held, order.into_iter().filter(|id| safe_replacements.contains(id)).collect::<Vec<_>>()),
                    Err(error) => {
                        failures.push(format!("extension dependency graph: {error:?}"));
                        match error {
                            semio_framework::manifest::DependencyGraphError::MissingDependency { plugin_id, depends_on } | semio_framework::manifest::DependencyGraphError::VersionMismatch { plugin_id, depends_on, .. } => { blocked.insert(plugin_id); blocked.insert(depends_on); }
                            semio_framework::manifest::DependencyGraphError::Cycle { members } => blocked.extend(members),
                        }
                        if partition_plugin_reload(&selected, &edges, &blocked).0 == safe { return Ok(Some((metadata_changed, failures, true))); }
                    }
                }
            };
            deferred = !held.is_empty();
            let safe_removals: Vec<_> = removals.iter().filter(|id| safe.contains(*id)).cloned().collect();
            let safe_replacements: std::collections::BTreeSet<_> = replacements.iter().filter(|id| safe.contains(*id)).cloned().collect();
            let retained = self.extensions.iter().filter(|entry| installed.contains(&entry.record.extension_id) || held.contains(&entry.record.extension_id)).count();
            let added = records.iter().filter(|record| (safe_replacements.contains(&record.extension_id) || semio_renderer_wgpu_program_bridge::js_plugin_suppressed(&record.extension_id)) && !self.extensions.iter().any(|entry| entry.record.extension_id == record.extension_id)).count();
            if retained + added > SHELL_EXTENSION_LEDGER_CAPACITY { return Err("extension projection capacity exceeded".into()); }
            let entries = match prepared.commit_store_delta(&order, &safe_removals) {
                Ok(entries) => entries,
                Err(error) => return Ok(Some((metadata_changed, vec![error], true))),
            };
            for id in &safe_removals {
                semio_renderer_wgpu_program_bridge::unregister_extension_program(id);
                semio_ui_retained_tree::reconcile::retire_extension_host(id);
                self.plugins.retain(|entry| entry.plugin_id != *id);
                self.extensions.retain(|entry| entry.record.extension_id != *id);
                self.retained_plugin_groups.remove(id);
                changed = true;
            }
            let before_projection = self.extensions.len();
            self.extensions.retain(|entry| installed.contains(&entry.record.extension_id) || entry.program.is_some());
            changed |= self.extensions.len() != before_projection;
            for entry in entries {
                let record = records.iter().find(|record| record.extension_id == entry.plugin_id).expect("validated Store candidate").clone();
                let index = self.project_extension_record(record.clone())?;
                let enabled = self.extensions[index].enabled;
                self.plugins.retain(|resident| resident.plugin_id != entry.plugin_id);
                if enabled { self.plugins.push(entry.clone()); }
                semio_renderer_wgpu_program_bridge::register_extension_program(&entry.plugin_id, entry.clone(), None);
                semio_renderer_wgpu_program_bridge::set_extension_program_enabled(&entry.plugin_id, enabled);
                self.retained_plugin_groups.insert(entry.plugin_id.clone(), PluginGroupMetadata::from_manifest(&entry.manifest));
                self.extensions[index].program = Some(entry);
                self.extensions[index].load_status = ShellExtensionLoadStatus::Loaded;
                if enabled { semio_ui_retained_tree::reconcile::register_extension_host(&record.extension_id, record.label.resolve(terminology, locale), |_| Vec::new()); }
                changed = true;
            }
        }
        let before = self.extensions.len();
        self.extensions.retain(|entry| installed.contains(&entry.record.extension_id) || entry.program.is_some());
        changed |= self.extensions.len() != before;
        for record in records.into_iter().filter(|record| semio_renderer_wgpu_program_bridge::js_plugin_suppressed(&record.extension_id)) {
            if self.extensions.iter().any(|entry| entry.record.extension_id == record.extension_id && entry.program.is_some()) { deferred = true; continue; }
            let unchanged = self.extensions.iter().any(|entry| entry.record == record);
            self.project_extension_record(record)?;
            changed |= !unchanged;
        }
        Ok(Some((changed, failures, deferred)))
    }


    async fn refresh_extension_store_inner(&mut self, terminology: semio_ui_locale::Terminology, locale: semio_ui_locale::Locale, protected: &std::collections::BTreeSet<String>) -> Result<(bool, Vec<String>, bool), String> {
        let answer = self.extension_store(serde_json::json!({ "op": "extension-store-list" })).await?;
        let records = parse_extension_store_records(&answer)?;
        #[cfg(target_arch = "wasm32")]
        {
            let groups = parse_browser_store_groups(&semio_renderer_wgpu_program_bridge::read_js_extension_store_groups().await?)?;
            if groups.roster != answer { return Err("extension-store.roster-changed".into()); }
            self.accept_browser_store_groups(groups)?;
        }
        let installed: std::collections::BTreeSet<_> = records.iter().map(|record| record.extension_id.as_str()).collect();
        #[cfg(target_arch = "wasm32")]
        if !semio_renderer_wgpu_program_bridge::sync_js_extension_records(&answer.to_string())? {
            return Ok((false, Vec::new(), false));
        }
        let retired: Vec<(String, bool)> = self.extensions.iter().filter(|entry| !installed.contains(entry.record.extension_id.as_str())).map(|entry| (entry.record.extension_id.clone(), entry.program.is_some())).collect();
        drop(installed);
        let mut changed = false;
        let mut failures = Vec::new();
        let mut deferred = false;
        for (id, has_program) in retired {
            if browser_store_change_deferred(has_program, true, protected.contains(&id)) { deferred = true; continue; }
            if has_program {
                #[cfg(target_arch = "wasm32")]
                if let Err(failure) = semio_renderer_wgpu_program_bridge::retire_js_extension(&id).await {
                    deferred |= failure.contains("extension-store.owner-active");
                    failures.push(format!("{id}: {failure}"));
                    continue;
                }
                #[cfg(not(target_arch = "wasm32"))]
                {
                    let registration = self.extensions.iter().find(|entry| entry.record.extension_id == id).and_then(|entry| entry.native_registration.as_ref()).ok_or("native extension registration missing")?;
                    if let Err(failure) = semio_renderer_wgpu_program_bridge::retire_native_extension_registration(&id, registration) { failures.push(format!("{id}: {failure}")); continue; }
                }
                semio_ui_retained_tree::reconcile::retire_extension_host(&id);
                self.plugins.retain(|entry| entry.plugin_id != id);
            }
            self.extensions.retain(|entry| entry.record.extension_id != id);
            #[cfg(target_arch = "wasm32")]
            self.retained_plugin_groups.remove(&id);
            changed = true;
        }
        for record in records {
            let resident = self.extensions.iter().find(|entry| entry.record.extension_id == record.extension_id);
            if resident.is_some_and(|entry| browser_store_change_deferred(entry.program.is_some(), entry.record != record, protected.contains(&record.extension_id))) { deferred = true; continue; }
            #[cfg(target_arch = "wasm32")]
            if semio_renderer_wgpu_program_bridge::js_plugin_suppressed(&record.extension_id) {
                let unchanged = self.extensions.iter().any(|entry| entry.record == record);
                self.project_extension_record(record)?;
                changed |= !unchanged;
                continue;
            }
            #[cfg(not(target_arch = "wasm32"))]
            if self.suppressed_native_plugins.contains(&record.extension_id) {
                let unchanged = self.extensions.iter().any(|entry| entry.record == record);
                self.project_extension_record(record)?;
                changed |= !unchanged;
                continue;
            }
            if self.extensions.iter().any(|entry| entry.record == record && entry.program.is_some() && entry.load_status == ShellExtensionLoadStatus::Loaded) { continue; }
            let id = record.extension_id.clone();
            #[cfg(target_arch = "wasm32")]
            let admission = self.load_browser_store_record(record, terminology, locale).await;
            #[cfg(not(target_arch = "wasm32"))]
            let admission = self.load_extension_record(record, terminology, locale).await;
            match admission {
                Ok(()) => changed = true,
                Err(failure) => {
                    deferred |= failure.contains("extension-store.owner-active") || failure.contains("extension dependency graph:");
                    #[cfg(not(target_arch = "wasm32"))]
                    changed |= self.extensions.iter().any(|entry| entry.record.extension_id == id && entry.program.is_none());
                    failures.push(format!("{id}: {failure}"));
                }
            }
        }
        Ok((changed, failures, deferred))
    }

    /// 🧵️ Prepares a Store watch refresh without holding the Shell interaction checkout.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn begin_native_store_refresh(&mut self) -> Result<(), String> {
        if self.native_store_refresh.is_some() { self.deferred_native_store_refresh = true; return Ok(()); }
        let root = self.native_extension_root()?;
        let projections = self.extensions.clone();
        let registrations: Vec<_> = self.extensions.iter().filter_map(|extension| extension.native_registration.as_ref().map(|registration| (extension.record.extension_id.clone(), registration.clone()))).collect();
        let residents = self.plugins.clone();
        let suppressed = self.suppressed_native_plugins.clone();
        let worker_root = root.clone();
        let worker_projections = projections.clone();
        let worker_suppressed = suppressed.clone();
        let cancel = semio_framework_async::CancelToken::root_now();
        let worker_cancel = cancel.clone();
        let answer = semio_renderer_wgpu_shell_surfaces::ShellDetached::spawn_waking(async move {
            let pool = semio_renderer_wgpu_host_base::renderer_worker_pool();
            'refresh: loop {
                let initial = loop {
                    if worker_cancel.is_cancelled_now() { return Err("native Store refresh cancelled".to_string()); }
                    if let Some(publication) = semio_renderer_wgpu_program_bridge::try_pin_current_native_extensions(&worker_root, &[])? { break publication; }
                    let deadline = pool.now_ms().saturating_add(50);
                    semio_framework_async::race2(pool.timer().sleep_until(deadline), worker_cancel.cancelled()).await;
                };
                let records = initial.current_records().to_vec();
                drop(initial);
                let mut prepared = Vec::new();
                let mut failures = Vec::new();
                for record in &records {
                    if worker_cancel.is_cancelled_now() { return Err("native Store refresh cancelled".to_string()); }
                    let result: Result<Option<semio_renderer_wgpu_program_bridge::PreparedNativeExtension>, String> = async {
                        let shell: ShellExtensionStoreRecord = serde_json::from_value(serde_json::to_value(record).map_err(|error| error.to_string())?).map_err(|error| error.to_string())?;
                        validate_extension_record(&shell)?;
                        if worker_suppressed.contains(&record.extension_id) { return Ok(None); }
                        if worker_projections.iter().any(|entry| entry.record == shell && entry.program.is_some() && entry.load_status == ShellExtensionLoadStatus::Loaded) { return Ok(None); }
                        let candidate = semio_renderer_wgpu_program_bridge::prepare_native_extension(&worker_root, record)?;
                        candidate.entry().preflight_native_component(&worker_cancel).await?;
                        Ok(Some(candidate))
                    }.await;
                    if worker_cancel.is_cancelled_now() { return Err("native Store refresh cancelled".to_string()); }
                    collect_native_store_candidate(&record.extension_id, result, &mut prepared, &mut failures);
                }
                loop {
                    if worker_cancel.is_cancelled_now() { return Err("native Store refresh cancelled".to_string()); }
                    let attempt = match semio_renderer_wgpu_program_bridge::try_pin_current_native_extensions(&worker_root, &prepared) {
                        Err(error) if error == "prepared extension generation is no longer current" => continue 'refresh,
                        other => other?,
                    };
                    if let Some(publication) = attempt {
                        if publication.current_records() == records.as_slice() { return Ok((records, prepared, failures, publication)); }
                        break;
                    }
                    let deadline = pool.now_ms().saturating_add(50);
                    semio_framework_async::race2(pool.timer().sleep_until(deadline), worker_cancel.cancelled()).await;
                }
            }
        });
        self.native_store_refresh = Some(NativeStoreRefresh { root, registrations, projections, residents, suppressed, cancel, answer });
        Ok(())
    }

    /// 📬️ Publishes a detached Store refresh only against the Shell custody it captured.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn poll_native_store_refresh(&mut self, terminology: semio_ui_locale::Terminology, locale: semio_ui_locale::Locale, protected: &std::collections::BTreeSet<String>) -> Result<Option<bool>, String> {
        let Some(result) = self.native_store_refresh.as_mut().and_then(|task| task.answer.take()) else { return Ok(None); };
        let task = self.native_store_refresh.take().expect("native Store refresh remains present");
        let (records, prepared, failures, publication) = result?;
        let projections_match = task.projections.len() == self.extensions.len() && task.projections.iter().zip(&self.extensions).all(|(old, current)| {
            old.record == current.record && old.enabled == current.enabled && old.load_status == current.load_status && match (&old.native_registration, &current.native_registration) {
                (None, None) => true,
                (Some(old), Some(current)) => old.same_tenure(current),
                _ => false,
            } && match (&old.program, &current.program) {
                (None, None) => true,
                (Some(old), Some(current)) => old.same_native_identity(current),
                _ => false,
            }
        });
        let residents_match = task.residents.len() == self.plugins.len() && task.residents.iter().zip(&self.plugins).all(|(old, current)| old.same_native_identity(current));
        if task.cancel.is_cancelled_now() || self.native_extension_root().ok().as_ref() != Some(&task.root) || !projections_match || !residents_match || task.suppressed != self.suppressed_native_plugins {
            self.deferred_native_store_refresh = true;
            return Ok(Some(false));
        }
        if publication.current_records() != records.as_slice() { self.deferred_native_store_refresh = true; return Ok(Some(false)); }
        let failed_ids: std::collections::BTreeSet<_> = failures.iter().map(|(id, _)| id.as_str()).collect();
        let shell_records: Vec<ShellExtensionStoreRecord> = records.iter().filter(|record| !failed_ids.contains(record.extension_id.as_str())).map(|record| serde_json::from_value(serde_json::to_value(record).map_err(|error| error.to_string())?).map_err(|error| error.to_string())).collect::<Result<_, _>>()?;
        for record in &shell_records { validate_extension_record(record)?; }
        let installed: std::collections::BTreeSet<_> = records.iter().map(|record| record.extension_id.as_str()).collect();
        let retired_ids: Vec<_> = self.extensions.iter().filter(|extension| !installed.contains(extension.record.extension_id.as_str())).map(|extension| extension.record.extension_id.clone()).collect();
        for (id, error) in &failures { debug_log(&format!("[TRACE] extension Store candidate {id} deferred: {error}")); }
        let selected: std::collections::BTreeSet<_> = prepared.iter().map(|candidate| candidate.record().extension_id.clone()).chain(failures.iter().map(|(id, _)| id.clone())).chain(retired_ids.iter().cloned()).collect();
        let mut blocked = protected.clone();
        blocked.extend(failures.iter().map(|(id, _)| id.clone()));
        let edges: Vec<_> = self.plugins.iter().chain(self.extensions.iter().filter_map(|extension| extension.program.as_ref())).chain(prepared.iter().map(|candidate| candidate.entry())).map(|entry| (entry.plugin_id.clone(), entry.manifest.dependencies.iter().map(|dependency| dependency.plugin_id.clone()).collect())).collect();
        let (safe, deferred) = partition_plugin_reload(&selected, &edges, &blocked);
        if !deferred.is_empty() && safe.is_empty() {
            self.deferred_native_store_refresh = true;
            self.native_store_refresh_gate = Some(protected.clone());
            self.native_store_refresh_gate_residents = self.plugins.iter().map(|entry| (entry.plugin_id.clone(), entry.package_id.clone(), entry.component_sha256.clone(), entry.manifest.clone())).collect();
            return Ok(Some(false));
        }
        let prepared: Vec<_> = prepared.into_iter().filter(|candidate| safe.contains(&candidate.record().extension_id)).collect();
        let retired_ids: Vec<_> = retired_ids.into_iter().filter(|id| safe.contains(id)).collect();
        let remaining = self.extensions.iter().filter(|extension| installed.contains(extension.record.extension_id.as_str()) || deferred.contains(&extension.record.extension_id)).count();
        let added = shell_records.iter().filter(|record| !deferred.contains(&record.extension_id) && !self.extensions.iter().any(|extension| extension.record.extension_id == record.extension_id)).count();
        if remaining + added > SHELL_EXTENSION_LEDGER_CAPACITY { return Err("extension projection capacity exceeded".into()); }
        for candidate in &prepared {
            let id = &candidate.record().extension_id;
            if !self.extensions.iter().any(|extension| extension.record.extension_id == *id && extension.program.is_some()) && self.plugins.iter().any(|entry| entry.plugin_id == *id) { return Err(format!("extension {id} conflicts with a resident plugin")); }
        }
        let expected: Vec<_> = prepared.iter().map(|candidate| {
            let id = &candidate.record().extension_id;
            let entry = self.extensions.iter().find(|extension| &extension.record.extension_id == id).and_then(|extension| extension.program.as_ref());
            semio_renderer_wgpu_program_bridge::native_extension_expected_registration(&task.registrations, id, entry)
        }).collect::<Result<_, String>>()?;
        let removals: Vec<_> = self.extensions.iter().filter(|extension| retired_ids.contains(&extension.record.extension_id)).filter_map(|extension| extension.program.as_ref().map(|program| (&extension.record.extension_id, program))).map(|(id, program)| semio_renderer_wgpu_program_bridge::native_extension_expected_registration(&task.registrations, id, Some(program)).and_then(|entry| entry.map(|entry| (id.to_string(), entry)).ok_or_else(|| format!("native extension predecessor missing: {id}")))).collect::<Result<_, String>>()?;
        let graph_current = (|| -> Result<(), String> {
        let removed: std::collections::BTreeSet<_> = removals.iter().map(|(id, _)| id.as_str()).collect();
        let replacements: std::collections::BTreeSet<_> = prepared.iter().map(|candidate| candidate.record().extension_id.as_str()).collect();
        let mut planned: std::collections::BTreeMap<_, _> = self.plugins.iter().filter(|entry| !removed.contains(entry.plugin_id.as_str()) && !replacements.contains(entry.plugin_id.as_str())).map(|entry| (entry.plugin_id.clone(), entry.manifest.clone())).collect();
        for candidate in &prepared {
            let enabled = self.extensions.iter().find(|extension| extension.record.extension_id == candidate.record().extension_id).is_none_or(|extension| extension.enabled);
            if enabled { planned.insert(candidate.entry().plugin_id.clone(), candidate.entry().manifest.clone()); }
        }
        if planned.values().any(|manifest| manifest.dependencies.iter().any(|dependency| removed.contains(dependency.plugin_id.as_str()))) { return Err("a resident plugin depends on a removed extension".into()); }
        let mut closure: std::collections::BTreeSet<_> = prepared.iter().filter(|candidate| planned.contains_key(&candidate.entry().plugin_id)).map(|candidate| candidate.entry().plugin_id.clone()).collect();
        let mut pending: Vec<_> = closure.iter().cloned().collect();
        while let Some(id) = pending.pop() {
            let manifest = planned.get(&id).ok_or_else(|| format!("plugin dependency missing: {id}"))?;
            for dependency in &manifest.dependencies {
                if closure.insert(dependency.plugin_id.clone()) { pending.push(dependency.plugin_id.clone()); }
            }
        }
        let manifests: Vec<_> = closure.iter().map(|id| planned.get(id).cloned().ok_or_else(|| format!("plugin dependency missing: {id}"))).collect::<Result<_, _>>()?;
        semio_framework::manifest::resolve_load_order(&manifests).map_err(|error| format!("plugin dependency graph: {error:?}"))?;
            Ok(())
        })();
        if let Err(error) = graph_current {
            debug_log(&format!("[TRACE] extension Store refresh deferred: {error}"));
            self.deferred_native_store_refresh = true;
            self.native_store_refresh_gate = Some(protected.clone());
            self.native_store_refresh_gate_residents = self.plugins.iter().map(|entry| (entry.plugin_id.clone(), entry.package_id.clone(), entry.component_sha256.clone(), entry.manifest.clone())).collect();
            return Ok(Some(false));
        }
        let replacements: Vec<_> = prepared.iter().zip(&expected).map(|(candidate, predecessor)| {
            let enabled = self.extensions.iter().find(|extension| extension.record.extension_id == candidate.record().extension_id).is_none_or(|extension| extension.enabled);
            (candidate.record().extension_id.clone(), predecessor.clone(), enabled)
        }).collect();
        let published = publication.commit_selected_with_removals(&replacements, &removals)?;
        let mut changed = false;
        for (id, _) in &removals {
            self.plugins.retain(|entry| entry.plugin_id != *id);
            semio_ui_retained_tree::reconcile::retire_extension_host(id);
        }
        let before = self.extensions.len();
        self.extensions.retain(|extension| installed.contains(extension.record.extension_id.as_str()) || deferred.contains(&extension.record.extension_id));
        changed |= self.extensions.len() != before;
        for record in shell_records {
            if deferred.contains(&record.extension_id) { continue; }
            let id = record.extension_id.clone();
            let index = match self.extensions.iter().position(|extension| extension.record.extension_id == id) {
                Some(index) => { changed |= self.extensions[index].record != record; self.extensions[index].record = record; index },
                None => { self.extensions.push(ShellExtensionProjection { record, enabled: true, load_status: ShellExtensionLoadStatus::Available, program: None, #[cfg(not(target_arch = "wasm32"))] native_registration: None }); changed = true; self.extensions.len() - 1 },
            };
            if let Some(candidate) = prepared.iter().find(|candidate| candidate.record().extension_id == id) {
                let extension = &mut self.extensions[index];
                extension.program = Some(candidate.entry().clone());
                extension.native_registration = Some(published.iter().find(|(owner, _)| owner == &id).expect("committed extension tenure").1.clone());
                extension.load_status = ShellExtensionLoadStatus::Loaded;
                self.plugins.retain(|entry| entry.plugin_id != id);
                if extension.enabled {
                    self.plugins.push(candidate.entry().clone());
                    semio_ui_retained_tree::reconcile::register_extension_host(&id, extension.record.label.resolve(terminology, locale), |_| Vec::new());
                }
                self.retained_plugin_groups.insert(id, PluginGroupMetadata::from_manifest(&candidate.entry().manifest));
                changed = true;
            }
        }
        for id in &retired_ids { self.retained_plugin_groups.remove(id); }
        if !deferred.is_empty() {
            self.deferred_native_store_refresh = true;
            self.native_store_refresh_gate = Some(protected.clone());
            self.native_store_refresh_gate_residents = self.plugins.iter().map(|entry| (entry.plugin_id.clone(), entry.package_id.clone(), entry.component_sha256.clone(), entry.manifest.clone())).collect();
        }
        drop(publication);
        Ok(Some(changed))
    }

    /// 🎯️ Refuses an install this target could never complete, BEFORE any install record is minted —
    /// native needs a resident program to read the `<modules_root>/<plugin_id>/<file>.wasm` root back
    /// off, the browser needs the frame Worker's own module door. A refusal here is not a phase: there
    /// is nothing in flight to report, and chrome must not show a cancellable install that never began.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn plugin_install_precondition(&self) -> Result<(), String> {
        self.plugin_modules_root.as_ref().map(|_| ()).ok_or_else(|| "plugin modules root is unavailable".to_string())
    }

    /// 🎯️ Browser twin of the native precondition — see that method's own doc.
    #[cfg(target_arch = "wasm32")]
    pub fn plugin_install_precondition(&self) -> Result<(), String> {
        semio_renderer_wgpu_program_bridge::js_plugin_install_door_available().then_some(()).ok_or_else(|| "this isolate installs no semioWgpuInstallPlugin door".to_string())
    }

    /// 📦️ The one step that differs per target: hand back a `ProgramBridgeEntry` for `plugin_id`.
    /// An unbrokered native launch re-reads the runtime manifest without instantiating anything;
    /// brokered misses require the detached accepted-catalogue admission. The browser asks the frame Worker's module loader for
    /// the SAME `pluginHandleForBridge` handle the boot plan's eager mount produces, because the wasm
    /// renderer cannot fetch a module itself.
    #[cfg(not(target_arch = "wasm32"))]
    pub async fn acquire_plugin_program(&mut self, plugin_id: &str, _explicit: bool) -> Result<ProgramBridgeEntry, String> {
        if semio_renderer_wgpu_host_base::native_generation_channel::enabled() { return Err("native plugin requires detached catalogue admission".into()); }
        let modules_root = self.plugin_modules_root.clone().ok_or_else(|| "plugin modules root is unavailable".to_string())?;
        let plugin_filter = self.plugin_filter.clone();
        let entries = semio_renderer_wgpu_program_bridge::load_wasm_plugins(&plugin_filter, &modules_root).await?;
        entries.into_iter().find(|entry| entry.plugin_id == plugin_id).ok_or_else(|| format!("native runtime manifest declares no module for {plugin_id}"))
    }

    /// 📦️ Browser twin of the native acquisition — see that method's own doc.
    #[cfg(target_arch = "wasm32")]
    pub async fn acquire_plugin_program(&mut self, plugin_id: &str, explicit: bool) -> Result<ProgramBridgeEntry, String> {
        semio_renderer_wgpu_program_bridge::install_js_plugin(plugin_id, explicit).await
    }

    /// 🧩️ Plans one exact dependency closure from the currently retained native catalogue.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn plan_native_catalog_install(&self, plugin_id: &str) -> Result<Vec<ProgramBridgeEntry>, String> {
        self.plan_native_catalog_programs(plugin_id).map(|programs| programs.into_iter()
            .filter(|program| !self.plugins.iter().any(|entry| entry.plugin_id == program.plugin_id))
            .cloned().collect())
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn plan_native_catalog_programs(&self, plugin_id: &str) -> Result<Vec<&ProgramBridgeEntry>, String> {
        use std::collections::{BTreeMap, BTreeSet};
        if !semio_renderer_wgpu_host_base::native_generation_channel::healthy() { return Err("native generation authority is unavailable".into()); }
        let catalog = self.native_catalog.as_ref().ok_or("native generation catalogue is not ready")?;
        let mut planned: BTreeMap<_, _> = catalog.iter().map(|entry| (entry.plugin_id.as_str(), entry)).collect();
        for entry in &self.plugins { planned.insert(entry.plugin_id.as_str(), entry); }
        let mut visiting = BTreeSet::new();
        let mut visited = BTreeSet::new();
        let mut stack = vec![(plugin_id, false)];
        let mut ordered = Vec::new();
        while let Some((id, complete)) = stack.pop() {
            if complete { visiting.remove(id); visited.insert(id); ordered.push(id); continue; }
            if visited.contains(id) { continue; }
            if !visiting.insert(id) { return Err(format!("plugin dependency cycle at {id}")); }
            let entry = planned.get(id).ok_or_else(|| format!("plugin dependency {id} is unavailable"))?;
            stack.push((id, true));
            stack.extend(entry.manifest.dependencies.iter().rev().map(|dependency| (dependency.plugin_id.as_str(), false)));
        }
        for id in &ordered {
            if let Some(resident) = self.plugins.iter().find(|entry| entry.plugin_id == *id) {
                let current = catalog.iter().find(|entry| entry.plugin_id == *id).is_some_and(|entry| entry.native_generation_is_active() && entry.package_id == resident.package_id && entry.component_sha256.is_some() && entry.component_sha256 == resident.component_sha256 && entry.manifest == resident.manifest && entry.native_consumes() == resident.native_consumes() && entry.native_artifact_kinds() == resident.native_artifact_kinds());
                if !current { return Err(format!("native prerequisite generation changed: {id}")); }
            }
        }
        let manifests: Vec<_> = ordered.iter().map(|id| planned[id].manifest.clone()).collect();
        semio_framework::manifest::resolve_load_order(&manifests).map_err(|error| format!("plugin dependency graph: {error:?}"))?;
        Ok(ordered.into_iter().map(|id| planned[id]).collect())
    }

    /// 🎧️ Borrows an admitted reader without changing which editor plugins are resident.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn native_program_for_linked_reader(&self, plugin_id: &str) -> Result<ProgramBridgeEntry, String> {
        use semio_renderer_wgpu_host_base::native_generation_channel;
        if self.suppressed_native_plugins.contains(plugin_id) {
            return Err("native linked artifact editor is disabled".into());
        }
        let mut residents = self.plugins.iter().filter(|entry| entry.plugin_id == plugin_id);
        if residents.next().is_some() {
            if residents.next().is_some() { return Err("native linked artifact editor is ambiguous".into()); }
            return self.native_program_for_new_actor(plugin_id);
        }
        if !native_generation_channel::enabled() { return Err("native linked artifact editor is unavailable".into()); }
        let programs = self.plan_native_catalog_programs(plugin_id)?;
        let catalog = self.native_catalog.as_ref().ok_or("native generation catalogue is not ready")?;
        let mut reader = None;
        for program in programs {
            if self.suppressed_native_plugins.contains(&program.plugin_id) {
                return Err("native linked artifact editor dependency is disabled".into());
            }
            let mut candidates = catalog.iter().filter(|entry| entry.plugin_id == program.plugin_id);
            let accepted = candidates.next().ok_or("native linked artifact editor dependency is unavailable")?;
            if candidates.next().is_some() || !accepted.has_native_generation_lease() || !accepted.native_generation_is_active() {
                return Err("native linked artifact editor dependency has no unique active generation".into());
            }
            if program.plugin_id == plugin_id { reader = Some(accepted.clone()); }
        }
        reader.ok_or_else(|| "native linked artifact editor is unavailable".into())
    }

    /// 🪢️ Borrows the accepted leased equivalent before creating another native actor.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn native_program_for_new_actor(&self, plugin_id: &str) -> Result<ProgramBridgeEntry, String> {
        let resident = self.plugins.iter().find(|entry| entry.plugin_id == plugin_id).ok_or("native resident program is unavailable")?;
        let broker = semio_renderer_wgpu_host_base::native_generation_channel::enabled();
        if !broker { return Ok(resident.clone()); }
        let healthy = semio_renderer_wgpu_host_base::native_generation_channel::healthy();
        let candidate = self.native_catalog.as_ref().and_then(|entries| entries.iter().find(|entry| entry.plugin_id == plugin_id));
        let leased = candidate.is_some_and(|entry| entry.has_native_generation_lease());
        let active = candidate.is_some_and(|entry| entry.native_generation_is_active());
        let matching = candidate.is_some_and(|entry| native_open_identity_matches(
            (&resident.plugin_id, resident.package_id.as_deref(), resident.component_sha256.as_deref(), &resident.manifest, resident.native_consumes(), resident.native_artifact_kinds()),
            (&entry.plugin_id, entry.package_id.as_deref(), entry.component_sha256.as_deref(), &entry.manifest, entry.native_consumes(), entry.native_artifact_kinds()),
        ));
        match native_actor_source(broker, healthy, leased, active, matching) {
            NativeActorSource::Resident => Ok(resident.clone()),
            NativeActorSource::Accepted => Ok(candidate.expect("accepted source has a candidate").clone()),
            NativeActorSource::Refuse => Err("native accepted program generation is unavailable or changed".into()),
        }
    }

    /// 🎬️ Makes `plugin_id` resident, the wgpu twin of React's `installPlugin`
    /// (`🏛️ShellHost/🟦️.tsx`), on BOTH targets. A hub session lists every registered plugin in its
    /// session but instantiates none of them eagerly on native — `ProgramBridgeEntry::from_wasm`
    /// compiles nothing until `create_app` — so a native miss means the manifest this shell booted
    /// from predates the module, which one re-read fixes. In the browser the boot plan DOES eager-mount
    /// the variant's plugins, so a miss means the owner was outside that plan or its mount faulted and
    /// was skipped (`mountPluginHandles`'s per-plugin isolation); either way the frame Worker can still
    /// load one more module on demand. Already-resident is the common case and costs one scan.
    ///
    /// ⏱️ Progress and cancellation ride [`ShellState::plugin_install`]: the phase advances
    /// `Resolving` → `Loading` → cleared, and every step boundary checks the retained `CancelToken`, so
    /// [`Self::cancel_plugin_install`] stops the install before it commits an entry rather than after.
    /// One install at a time — a second request for the SAME plugin while one runs is refused rather
    /// than racing a second acquisition against the first one's commit.
    pub async fn install_plugin(&mut self, plugin_id: &str) -> Result<(), String> {
        self.install_plugin_with_intent(plugin_id, true).await
    }

    /// 🌱️ An automatic activation never overrides a manual unload.
    #[cfg(target_arch = "wasm32")]
    pub async fn install_plugin_background(&mut self, plugin_id: &str) -> Result<(), String> {
        self.install_plugin_with_intent(plugin_id, false).await
    }

    /// 🔒️ Keeps lifecycle actions exclusive until the owner of the detached work has settled.
    pub fn plugin_operation_running(&self) -> bool {
        if self.plugin_install.as_ref().is_some_and(ShellPluginInstall::is_running) { return true; }
        #[cfg(not(target_arch = "wasm32"))]
        { self.native_reload.is_some() || self.native_generation_load.is_some() || self.native_group_catalog_load.is_some() || self.native_hub_group_load.is_some() }
        #[cfg(target_arch = "wasm32")]
        { self.browser_reload.is_some() || self.browser_hub_refresh.is_some() || self.browser_group_retirement.is_some() }
    }

    async fn install_plugin_with_intent(&mut self, plugin_id: &str, explicit: bool) -> Result<(), String> {
        if self.plugins.iter().any(|entry| entry.plugin_id == plugin_id) {
            return Ok(());
        }
        if self.plugin_operation_running() || (!explicit && self.plugin_install.is_some()) {
            return Err(format!("plugin install already in flight, {plugin_id} not admitted"));
        }
        self.plugin_install_precondition()?;
        let cancel = CancelToken::root_now();
        self.plugin_install = Some(ShellPluginInstall::new(plugin_id.to_string(), ShellPluginInstallPhase::Resolving, None, cancel.clone()));
        if let Some(install) = self.plugin_install.as_mut() {
            install.phase = ShellPluginInstallPhase::Loading;
        }
        let loaded = self.acquire_plugin_program(plugin_id, explicit).await;
        let settled = match loaded {
            Ok(entry) if cancel.is_cancelled_now() => {
                #[cfg(target_arch = "wasm32")]
                let _ = semio_renderer_wgpu_program_bridge::settle_js_plugin_install(plugin_id, &entry, false);
                Err(ShellPluginInstallPhase::Cancelled)
            }
            Err(_) if cancel.is_cancelled_now() => Err(ShellPluginInstallPhase::Cancelled),
            Err(error) => Err(ShellPluginInstallPhase::Failed(error)),
            Ok(entry) => {
                #[cfg(target_arch = "wasm32")]
                { semio_renderer_wgpu_program_bridge::settle_js_plugin_install(plugin_id, &entry, true).map(|()| entry).map_err(ShellPluginInstallPhase::Failed) }
                #[cfg(not(target_arch = "wasm32"))]
                { Ok(entry) }
            }
        };
        match settled {
            Ok(entry) => {
                if !self.plugins.iter().any(|resident| resident.plugin_id == plugin_id) {
                    #[cfg(not(target_arch = "wasm32"))]
                    if self.plugin_modules_root.as_deref().is_some_and(|root| entry.wasm_artifact_path().and_then(|path| path.parent()).and_then(|directory| directory.parent()) == Some(root)) {
                        self.retained_plugin_groups.insert(plugin_id.to_string(), PluginGroupMetadata::from_manifest(&entry.manifest));
                    }
                    self.plugins.push(entry);
                }
                self.plugin_install = None;
                Ok(())
            }
            Err(phase) => {
                let message = match &phase {
                    ShellPluginInstallPhase::Cancelled => format!("plugin install cancelled: {plugin_id}"),
                    ShellPluginInstallPhase::Failed(error) => error.clone(),
                    _ => format!("plugin install refused: {plugin_id}"),
                };
                if let Some(install) = self.plugin_install.as_mut() {
                    install.phase = phase;
                }
                debug_log(&format!("[TRACE] wgpu shell plugin install failed: {message}"));
                Err(message)
            }
        }
    }

    /// 🛑️ Cancels the retained lazy install. The phase does NOT move here: only the install's own next
    /// step boundary may report `Cancelled`, so an install that already committed is never misreported
    /// as having been stopped. Clearing a settled `Failed`/`Cancelled` record is the same call. In the
    /// browser the frame Worker's own request is withdrawn too, so a cancel during a long module fetch
    /// settles the awaited promise now instead of at the end of the fetch.
    pub fn cancel_plugin_install(&mut self) {
        let settled = self.plugin_install.as_ref().is_some_and(|install| !install.is_running());
        if settled {
            self.plugin_install = None;
            return;
        }
        if let Some(install) = self.plugin_install.as_ref() {
            install.cancel.cancel_now();
            #[cfg(target_arch = "wasm32")]
            if let Some(reload) = self.browser_reload.as_ref() {
                semio_renderer_wgpu_program_bridge::cancel_js_plugin_reload(&reload.operation);
            } else if self.browser_hub_refresh.is_some() {
                semio_renderer_wgpu_program_bridge::cancel_js_plugin_reload("hub discovery");
            } else if self.browser_group_retirement.is_none() {
                semio_renderer_wgpu_program_bridge::cancel_js_plugin_install(&install.plugin_id);
            }
        }
    }

    /// 🎬️ The plugin that opens `dialect`, from the catalog's declared `on-artifact-kind:` rows — the
    /// wgpu twin of React's `artifactKindActivationOwner` lookup, and the only resolution that works
    /// before the owner's manifest is resident. Returns the owner and its app for `role` once that
    /// owner is installed, so the relay below can hand both straight to [`Self::switch_to_app`].
    /// Both targets: the table is generated into this crate and the install is [`Self::install_plugin`],
    /// which O2 made target-neutral.
    pub async fn resolve_activation_owner_app(&mut self, dialect: &semio_framework_artifact_reference::ArtifactDialect, role: semio_framework::manifest::AppRole) -> Option<(String, AppDefinition)> {
        use semio_framework_artifact_reference::io::text::artifact_reference::DialectCoordinateText as _;
        if let Some((plugin_id, app_id)) = pinned_app_for(&self.default_app_pins, &dialect.to_coordinate(), role.as_str()) {
            match self.install_plugin(&plugin_id).await {
                Ok(()) => {
                    if let Some(app) = self.plugins.iter().find(|entry| entry.plugin_id == plugin_id).and_then(|program| program.manifest.apps.iter().find(|app| app.id == app_id && &app.dialect == dialect && app.role == role)) {
                        return Some((plugin_id, app.clone()));
                    }
                }
                Err(error) => debug_log(&format!("[TRACE] wgpu shell os.open-artifact could not install pinned {plugin_id}: {error}")),
            }
        }
        let owner = semio_renderer_wgpu_program_bridge::resolve_artifact_kind_activation_owner(&dialect.artifact_kind, semio_renderer_wgpu_program_bridge::plugin_artifact_kind_activations())?;
        if let Err(error) = self.install_plugin(owner).await {
            debug_log(&format!("[TRACE] wgpu shell os.open-artifact could not install {owner}: {error}"));
            return None;
        }
        let program = self.plugins.iter().find(|entry| entry.plugin_id == owner)?;
        let app = find_dialect_app(program, dialect, role)?;
        Some((owner.to_string(), app.clone()))
    }
}

//#endregion ShellActions

#[cfg(target_arch = "wasm32")]
pub async fn extension_store_answer(request: serde_json::Value) -> Result<serde_json::Value, String> {
    let answer = host_io_call(&request.to_string(), None).await?;
    let decoded: serde_json::Value = serde_json::from_str(&answer).map_err(|error| format!("extension store answer: {error}"))?;
    if let Some(error) = decoded.get("error").and_then(|value| value.as_str()) {
        return Err(error.to_string());
    }
    Ok(decoded)
}

pub fn validate_extension_record(record: &ShellExtensionStoreRecord) -> Result<(), String> {
    if record.extension_id.is_empty() || record.directory_name.is_empty() || record.version.is_empty() || record.extends_host.is_empty() || record.module_url.is_empty() || record.package_hash.is_empty() {
        return Err("extension store returned an incomplete record".into());
    }
    Ok(())
}

/// 🏷️ Parses a complete Store metadata snapshot bound to its exact roster.
#[cfg(target_arch = "wasm32")]
pub fn parse_browser_store_groups(answer: &str) -> Result<BrowserStoreGroups, String> {
    let snapshot: BrowserStoreGroups = serde_json::from_str(answer).map_err(|error| format!("extension Store groups: {error}"))?;
    let roster = snapshot.roster.as_object().ok_or("extension Store roster is invalid")?;
    if roster.len() != 3 || !roster.contains_key("extensions") { return Err("extension Store roster is invalid".into()); }
    let store_id = roster.get("storeId").and_then(|value| value.as_str()).ok_or("extension Store identity is missing")?;
    if store_id.len() != 32 || !store_id.bytes().all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte)) || roster.get("revision").and_then(|value| value.as_u64()).is_none_or(|value| value > 9_007_199_254_740_991) { return Err("extension Store identity is invalid".into()); }
    let records = parse_extension_store_records(&snapshot.roster)?;
    let mut owners: std::collections::BTreeMap<_, _> = records.iter().map(|record| (record.extension_id.as_str(), record.package_hash.as_str())).collect();
    for group in &snapshot.groups {
        let expected = owners.remove(group.extension_id.as_str()).ok_or("extension Store metadata owner is invalid")?;
        if expected != group.package_hash || group.package_hash.len() != 64 || !group.package_hash.bytes().all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte)) { return Err("extension Store metadata generation changed".into()); }
        let mut tags = std::collections::BTreeSet::new();
        if group.tags.len() > 256 || group.tags.iter().any(|tag| tag.len() > 256 || tag.is_empty() || !tag.split('-').all(|part| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit())) || !tags.insert(tag)) { return Err("extension Store tags are invalid".into()); }
        let mut dependencies = std::collections::BTreeSet::new();
        if group.dependencies.is_empty() || group.dependencies.len() > 256 || group.dependencies.iter().any(|dependency| dependency.plugin_id.is_empty() || dependency.plugin_id.len() > 256 || !dependencies.insert(&dependency.plugin_id) || dependency.version.len() > 256 || !exact_extension_dependency(&dependency.version)) { return Err("extension Store dependencies are invalid".into()); }
        let record = records.iter().find(|record| record.extension_id == group.extension_id).ok_or("extension Store metadata owner is invalid")?;
        if group.dependencies[0].plugin_id != record.extends_host { return Err("extension Store host dependency changed".into()); }
    }
    for failure in &snapshot.failures {
        let expected = owners.remove(failure.extension_id.as_str()).ok_or("extension Store metadata owner is invalid")?;
        if expected != failure.package_hash || failure.package_hash.len() != 64 || !failure.package_hash.bytes().all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte)) || failure.error.is_empty() || failure.error.len() > 4096 { return Err("extension Store metadata failure is invalid".into()); }
    }
    if !owners.is_empty() { return Err("extension Store metadata is incomplete".into()); }
    Ok(snapshot)
}

#[cfg(target_arch = "wasm32")]
fn exact_extension_dependency(version: &str) -> bool {
    version.strip_prefix('=').is_some_and(|version| { let parts: Vec<_> = version.split('.').collect(); parts.len() == 3 && parts.iter().all(|part| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit())) })
}

#[cfg(target_arch = "wasm32")]
impl BrowserStoreGroups {
    /// 📋️ Returns the strictly paired base roster for Worker authority synchronization.
    pub fn base_roster_json(&self) -> Result<String, String> { serde_json::to_string(&self.roster).map_err(|error| error.to_string()) }

    /// 🧩️ Requires the staged manifest to match its current verified Store group evidence.
    pub fn matches_store_group_candidate(&self, entry: &ProgramBridgeEntry) -> bool {
        self.groups.iter().find(|group| group.extension_id == entry.plugin_id).is_some_and(|group| group.tags == entry.manifest.tags && group.dependencies.len() == entry.manifest.dependencies.len() && group.dependencies.iter().zip(&entry.manifest.dependencies).all(|(expected, actual)| expected.plugin_id == actual.plugin_id && expected.version == actual.version.to_string()))
    }
}

/// 📋️ Validates a complete authoritative extension Store listing before projection.
pub fn parse_extension_store_records(answer: &serde_json::Value) -> Result<Vec<ShellExtensionStoreRecord>, String> {
    let records: Vec<ShellExtensionStoreRecord> = serde_json::from_value(answer.get("extensions").cloned().ok_or("extension store list missing extensions")?).map_err(|error| error.to_string())?;
    if records.len() > SHELL_EXTENSION_LEDGER_CAPACITY { return Err("extension store list exceeds projection capacity".into()); }
    let mut installed = std::collections::BTreeSet::new();
    for record in &records {
        validate_extension_record(record)?;
        if !installed.insert(record.extension_id.as_str()) { return Err("extension store listed a duplicate owner".into()); }
    }
    Ok(records)
}

/// 🛡️ Keeps an owned predecessor while the Store offers a replacement or withdrawal.
pub fn browser_store_change_deferred(resident: bool, changed: bool, protected: bool) -> bool {
    resident && changed && protected
}

/// 🔔️ Retries a deferred Store change only after a new event or changed protection.
pub fn browser_store_refresh_should_run(event: bool, deferred: bool, gate_matches: bool) -> bool {
    event || deferred && !gate_matches
}
