//! 🧲️ `shell-plugins` staging of `command-dispatch`: RENDERER-WP4 steps S0 and T1, the part of the former chunk that plan Appendix B and C (re-homed by the call graph) assign to this crate.
//!
//! Members of tier-1 crates are methods of their component struct with the lower components as parameters; use-case members stay `impl ShellState` and address the components as `self.<component>.<field>`; a private item that crossed a module boundary was widened to `pub(super)`.

use super::*;

#[cfg(all(test, not(target_arch = "wasm32")))]
#[path = "🧪️tests/🦀️.rs"]
mod native_contribution_tests;

#[cfg(not(target_arch = "wasm32"))]
/// 🪪️ Compares the exact resident and accepted descriptor identity.
pub fn native_open_identity_matches<T: PartialEq>(left: (&str, Option<&str>, Option<&str>, &T, &[String], &[String]), right: (&str, Option<&str>, Option<&str>, &T, &[String], &[String])) -> bool {
    left.2.is_some() && left == right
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
        self.extensions.push(ShellExtensionProjection { record, enabled: true, load_status: ShellExtensionLoadStatus::Available, program: None });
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

    /// 🔌️ Admits one store record as a program on this host (`install_js_extension` in the browser, `install_native_extension` natively) and registers it as the host of its extension nodes.
    async fn admit_extension_program(&self, record: &ShellExtensionStoreRecord) -> Result<ProgramBridgeEntry, String> {
        #[cfg(target_arch = "wasm32")]
        {
            let record_json = serde_json::to_string(record).map_err(|error| error.to_string())?;
            semio_renderer_wgpu_program_bridge::install_js_extension(&record_json, &record.extension_id, &record.version).await
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let native: semio_renderer_wgpu_program_bridge::NativeExtensionRecord = serde_json::from_value(serde_json::to_value(record).map_err(|error| error.to_string())?).map_err(|error| error.to_string())?;
            semio_renderer_wgpu_program_bridge::install_native_extension(&self.native_extension_root()?, &native)
        }
    }

    pub async fn load_extension_record(&mut self, record: ShellExtensionStoreRecord) -> Result<(), String> {
        let index = self.project_extension_record(record.clone())?;
        match self.admit_extension_program(&record).await {
            Ok(program) => {
                let enabled = self.extensions[index].enabled;
                self.plugins.retain(|entry| entry.plugin_id != record.extension_id);
                if enabled {
                    self.plugins.push(program.clone());
                }
                self.extensions[index].program = Some(program);
                self.extensions[index].load_status = ShellExtensionLoadStatus::Loaded;
                semio_renderer_wgpu_program_bridge::set_extension_program_enabled(&record.extension_id, enabled);
                if enabled {
                    semio_ui_retained_tree::reconcile::register_extension_host(&record.extension_id, &record.label, |_| Vec::new());
                }
                Ok(())
            }
            Err(error) => {
                self.extensions[index].program = None;
                self.extensions[index].load_status = ShellExtensionLoadStatus::Failed(error.clone());
                semio_ui_retained_tree::reconcile::retire_extension_host(&record.extension_id);
                semio_renderer_wgpu_program_bridge::unregister_extension_program(&record.extension_id);
                Err(error)
            }
        }
    }

    pub async fn refresh_extension_store(&mut self) -> Result<(), String> {
        let answer = self.extension_store(serde_json::json!({ "op": "extension-store-list" })).await?;
        let records: Vec<ShellExtensionStoreRecord> = serde_json::from_value(answer.get("extensions").cloned().ok_or("extension store list missing extensions")?).map_err(|error| error.to_string())?;
        if records.len() > SHELL_EXTENSION_LEDGER_CAPACITY {
            return Err("extension store list exceeds projection capacity".into());
        }
        let retired: Vec<String> = self.extensions.iter().filter(|entry| !records.iter().any(|record| record.extension_id == entry.record.extension_id)).map(|entry| entry.record.extension_id.clone()).collect();
        retired.iter().for_each(|id| {
            semio_ui_retained_tree::reconcile::retire_extension_host(id);
            semio_renderer_wgpu_program_bridge::unregister_extension_program(id);
        });
        self.plugins.retain(|entry| !retired.contains(&entry.plugin_id));
        self.extensions.retain(|entry| !retired.contains(&entry.record.extension_id));
        for record in records {
            let _ = self.load_extension_record(record).await;
        }
        Ok(())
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
        Ok(ordered.into_iter().filter(|id| !self.plugins.iter().any(|entry| entry.plugin_id == *id)).map(|id| (*planned[id]).clone()).collect())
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

    async fn install_plugin_with_intent(&mut self, plugin_id: &str, explicit: bool) -> Result<(), String> {
        if self.plugins.iter().any(|entry| entry.plugin_id == plugin_id) {
            return Ok(());
        }
        if self.plugin_install.is_some() {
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
        let settled = matches!(self.plugin_install.as_ref().map(|install| &install.phase), Some(ShellPluginInstallPhase::Failed(_)) | Some(ShellPluginInstallPhase::Cancelled));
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
            } else {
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
