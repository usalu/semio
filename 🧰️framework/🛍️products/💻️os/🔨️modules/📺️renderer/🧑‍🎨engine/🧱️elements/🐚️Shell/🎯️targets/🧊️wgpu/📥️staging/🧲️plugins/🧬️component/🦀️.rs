//! 🧲️ `shell-plugins` component structs: `PluginState` (RENDERER-WP4 step T1).
//!
//! Fields are cut from the former `ShellState` in declaration order and keep their names.

use super::*;

/// 🧲️ `PluginState`: plugins, extensions, the host capability, panel-run ledger, faults and the app catalogue.
///
/// Fields keep the names they had on the former `ShellState`; the composer owns one value of this struct as `plugins`.
#[derive(Clone,Copy)]
pub struct TrustedDrawRosterInstance { instance:u32, component:[u8;32] }

/// 🧭️ The tags and direct dependencies of an admitted plugin generation.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PluginGroupMetadata {
    pub tags: Vec<String>,
    pub dependencies: Vec<String>,
}

impl PluginGroupMetadata {
    /// 📋️ Extracts the group and dependency information of a plugin manifest.
    pub fn from_manifest(manifest: &semio_framework::manifest::PluginManifest) -> Self {
        Self {
            tags: manifest.tags.clone(),
            dependencies: manifest.dependencies.iter().map(|dependency| dependency.plugin_id.clone()).collect(),
        }
    }
}

/// 🧩️ Overlays admitted generations and resident plugins onto the boot catalogue.
pub fn effective_plugin_groups(
    catalog: impl IntoIterator<Item = (String, PluginGroupMetadata)>,
    retained: impl IntoIterator<Item = (String, PluginGroupMetadata)>,
    resident: impl IntoIterator<Item = (String, PluginGroupMetadata)>,
) -> std::collections::BTreeMap<String, PluginGroupMetadata> {
    let mut groups: std::collections::BTreeMap<_, _> = catalog.into_iter().collect();
    groups.extend(retained);
    groups.extend(resident);
    groups
}

/// 📋️ Selects tagged members from the source and includes withdrawn residents when unloading.
pub fn source_plugin_group_ids(
    tag: &str,
    source: impl IntoIterator<Item = (String, Vec<String>)>,
    residents: impl IntoIterator<Item = (String, Vec<String>)>,
    unloading: bool,
) -> Vec<String> {
    let mut groups: std::collections::BTreeMap<_, _> = source.into_iter().collect();
    if unloading {
        groups.extend(residents);
    } else {
        for (id, tags) in residents {
            if let Some(current) = groups.get_mut(&id) {
                *current = tags;
            }
        }
    }
    groups.into_iter().filter(|(_, tags)| tags.iter().any(|value| value == tag)).map(|(id, _)| id).collect()
}

#[cfg(test)]
mod plugin_group_metadata_tests {
    use super::{effective_plugin_groups, source_plugin_group_ids, PluginGroupMetadata};

    fn rows(value: &serde_json::Value) -> Vec<(String, PluginGroupMetadata)> {
        value.as_array().unwrap().iter().map(|row| {
            let strings = |name: &str| row[name].as_array().unwrap().iter().map(|value| value.as_str().unwrap().to_string()).collect();
            (row["id"].as_str().unwrap().to_string(), PluginGroupMetadata { tags: strings("tags"), dependencies: strings("dependencies") })
        }).collect()
    }

    #[test]
    fn source_group_membership_follows_portable_cases() {
        let cases: serde_json::Value = serde_json::from_str(include_str!("🧪️membership.json")).unwrap();
        for case in cases.as_array().unwrap() {
            let metadata = |key: &str| serde_json::from_value::<Vec<(String, Vec<String>)>>(case[key].clone()).unwrap();
            let tag = case["tag"].as_str().unwrap();
            let unloading = case["unloading"].as_bool().unwrap();
            let prior = source_plugin_group_ids(tag, metadata("before"), metadata("resident"), unloading);
            let observed = source_plugin_group_ids(tag, metadata("after"), metadata("resident"), unloading);
            assert_eq!(prior, serde_json::from_value::<Vec<String>>(case["prior"].clone()).unwrap(), "{}", case["name"]);
            assert_eq!(observed, serde_json::from_value::<Vec<String>>(case["current"].clone()).unwrap(), "{}", case["name"]);
            assert_eq!(prior == observed, case["stable"].as_bool().unwrap(), "{}", case["name"]);
        }
    }

    #[test]
    fn effective_groups_follow_the_portable_generation_cases() {
        let cases: serde_json::Value = serde_json::from_str(include_str!("🧪️group-metadata.json")).unwrap();
        for case in cases.as_array().unwrap() {
            let groups = effective_plugin_groups(rows(&case["catalog"]), rows(&case["retained"]), rows(&case["resident"]));
            let expected: std::collections::BTreeMap<_, _> = rows(&case["expected"]).into_iter().collect();
            assert_eq!(groups, expected, "{}", case["name"]);
        }
    }
}

/// 🧾️ The pinned Store roster, its descriptors and only the candidates admitted for mounting.
#[cfg(not(target_arch = "wasm32"))]
#[derive(Clone, Default)]
pub struct NativeStoreGroupCatalog {
    pub records: Vec<semio_renderer_wgpu_program_bridge::NativeExtensionRecord>,
    pub catalog_entries: Vec<ProgramBridgeEntry>,
    pub prepared: Vec<semio_renderer_wgpu_program_bridge::PreparedNativeExtension>,
    pub failures: Vec<(String, String)>,
}

#[cfg(not(target_arch = "wasm32"))]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NativeHubGroupProgress {
    pub counts: (usize, usize),
    pub detail: Option<crate::ShellPluginInstallDetail>,
}

/// 🛰️ A staged native Hub group operation owned by one exact Marketplace offer.
#[cfg(not(target_arch = "wasm32"))]
pub struct NativeHubGroupLoad {
    pub source: crate::NativeHubPluginSource,
    pub offer: u64,
    pub operation_id: u64,
    pub unloading: bool,
    pub reloading: bool,
    pub selected: Vec<String>,
    pub residents: Vec<ProgramBridgeEntry>,
    pub affected: std::collections::BTreeSet<String>,
    pub catalog: Vec<(String, Vec<String>)>,
    pub cancel: semio_framework_async::CancelToken,
    pub progress: std::sync::Arc<std::sync::Mutex<NativeHubGroupProgress>>,
    pub observed: NativeHubGroupProgress,
    pub answer: semio_renderer_wgpu_shell_surfaces::ShellDetached<Result<(Vec<ProgramBridgeEntry>, Vec<String>, Vec<String>), String>>,
}

#[cfg(not(target_arch = "wasm32"))]
impl Drop for NativeHubGroupLoad {
    fn drop(&mut self) { self.cancel.cancel_now(); }
}

/// 📥️ A cancellable unbrokered group catalogue read with its exact interaction snapshot.
#[cfg(not(target_arch = "wasm32"))]
pub struct NativeGroupCatalogLoad {
    pub tag: String,
    pub unloading: bool,
    pub reloading: bool,
    pub direct: Option<semio_renderer_wgpu_program_bridge::NativeExtensionRecord>,
    pub operation_id: u64,
    pub root: std::path::PathBuf,
    pub filter: String,
    pub brokered: bool,
    pub residents: Vec<ProgramBridgeEntry>,
    pub cancel: Option<CancelToken>,
    pub completed: std::sync::Arc<std::sync::atomic::AtomicUsize>,
    pub total: std::sync::Arc<std::sync::atomic::AtomicUsize>,
    pub observed: Option<(usize, usize)>,
    pub answer: semio_renderer_wgpu_shell_surfaces::ShellDetached<Result<(Vec<ProgramBridgeEntry>, NativeStoreGroupCatalog), String>>,
}

#[cfg(not(target_arch = "wasm32"))]
impl Drop for NativeGroupCatalogLoad {
    fn drop(&mut self) { if let Some(cancel) = &self.cancel { cancel.cancel_now(); } }
}

/// 📥️ A cancellable detached receipt and descriptor loading stage.
#[cfg(not(target_arch = "wasm32"))]
pub struct NativeGenerationLoad {
    pub cancel: Option<CancelToken>,
    pub completed: std::sync::Arc<std::sync::atomic::AtomicUsize>,
    pub observed: usize,
    pub total: usize,
    pub answer: semio_renderer_wgpu_shell_surfaces::ShellDetached<Result<Vec<ProgramBridgeEntry>, String>>,
}

#[cfg(not(target_arch = "wasm32"))]
impl Drop for NativeGenerationLoad {
    fn drop(&mut self) { if let Some(cancel) = &self.cancel { cancel.cancel_now(); } }
}

/// 🗂️ One detached native Store refresh with its original Shell custody.
#[cfg(not(target_arch = "wasm32"))]
pub struct NativeStoreRefresh {
    pub root: std::path::PathBuf,
    pub registrations: Vec<(String, semio_renderer_wgpu_program_bridge::NativeExtensionRegistration)>,
    pub projections: Vec<ShellExtensionProjection>,
    pub residents: Vec<ProgramBridgeEntry>,
    pub suppressed: std::collections::BTreeSet<String>,
    pub cancel: CancelToken,
    pub answer: semio_renderer_wgpu_shell_surfaces::ShellDetached<Result<(Vec<semio_renderer_wgpu_program_bridge::NativeExtensionRecord>, Vec<semio_renderer_wgpu_program_bridge::PreparedNativeExtension>, Vec<(String, String)>, semio_renderer_wgpu_program_bridge::NativeExtensionPublication), String>>,
}

#[cfg(not(target_arch = "wasm32"))]
impl Drop for NativeStoreRefresh {
    fn drop(&mut self) { self.cancel.cancel_now(); }
}

/// ⏳️ The eligibility snapshot used to retry a deferred native roster without spinning.
#[cfg(not(target_arch = "wasm32"))]
pub struct NativeReloadGate {
    pub selected: std::collections::BTreeSet<String>,
    pub blocked: std::collections::BTreeSet<String>,
    pub suppressed: std::collections::BTreeSet<String>,
    pub residents: Vec<ProgramBridgeEntry>,
}

/// 🧵️ A native reload owns its detached admission and the exact resident generation it observed.
#[cfg(not(target_arch = "wasm32"))]
pub struct NativePluginReload {
    pub group: bool,
    pub unloading: bool,
    pub group_selection: Option<(String, Vec<String>)>,
    pub store: Option<NativeStoreGroupCatalog>,
    pub store_expected: Vec<Option<semio_renderer_wgpu_program_bridge::NativeExtensionRegistration>>,
    pub registrations: Vec<(String, semio_renderer_wgpu_program_bridge::NativeExtensionRegistration)>,
    pub root: std::path::PathBuf,
    pub filter: String,
    pub brokered: bool,
    pub residents: Vec<ProgramBridgeEntry>,
    pub ids: Vec<String>,
    pub ordered: Vec<String>,
    pub retirement_order: Vec<String>,
    pub lease_guard: Option<ProgramBridgeEntry>,
    pub catalog: Option<Vec<ProgramBridgeEntry>>,
    pub offer_entries: Vec<ProgramBridgeEntry>,
    pub previous_pending: Option<Vec<ProgramBridgeEntry>>,
    pub previous_gate: Option<NativeReloadGate>,
    pub automatic: bool,
    pub destructive: bool,
    pub retiring: std::collections::BTreeSet<String>,
    pub mounting: Vec<ProgramBridgeEntry>,
    pub groups: std::collections::BTreeMap<String, PluginGroupMetadata>,
    pub cancel: CancelToken,
    pub completed: std::sync::Arc<std::sync::atomic::AtomicUsize>,
    pub observed: usize,
    pub answer: semio_renderer_wgpu_shell_surfaces::ShellDetached<Result<Option<semio_renderer_wgpu_program_bridge::NativeExtensionPublication>, String>>,
}

#[cfg(not(target_arch = "wasm32"))]
impl Drop for NativePluginReload {
    fn drop(&mut self) { self.cancel.cancel_now(); }
}

/// 🌐️ Retains a browser candidate lease until a fresh shell turn admits it.
#[cfg(target_arch = "wasm32")]
pub struct BrowserPluginReload {
    pub operation: String,
    pub group: bool,
    pub group_members: Option<Vec<String>>,
    pub store_group_snapshot: Option<BrowserStoreGroups>,
    pub selected: Vec<String>,
    pub residents: Vec<ProgramBridgeEntry>,
    pub granting_order: Option<Vec<String>>,
    pub hub_scoped: bool,
    pub hub_admission: Option<String>,
    pub cancel: CancelToken,
    pub answer: semio_renderer_wgpu_shell_surfaces::ShellDetached<Result<(semio_renderer_wgpu_program_bridge::PreparedJsPluginReload, Option<String>), String>>,
}

#[cfg(target_arch = "wasm32")]
impl Drop for BrowserPluginReload {
    fn drop(&mut self) { self.cancel.cancel_now(); semio_renderer_wgpu_program_bridge::cancel_js_plugin_reload(&self.operation); }
}

/// 📆️ Carries a cancellable observation or a scoped retirement until its receipt settles.
#[cfg(target_arch = "wasm32")]
pub struct BrowserGroupRetirement {
    pub tag: String,
    pub operation_id: u64,
    pub cancel: CancelToken,
    pub stage: BrowserGroupRetirementStage,
}

/// 📮️ Separates Store discovery from the already planned Hub retirement.
#[cfg(target_arch = "wasm32")]
pub enum BrowserGroupRetirementStage {
    Store(semio_renderer_wgpu_shell_surfaces::ShellDetached<Result<BrowserStoreGroups, String>>),
    Scoped(semio_renderer_wgpu_shell_surfaces::ShellDetached<Result<(Vec<String>, Option<String>, usize), String>>),
}

#[cfg(target_arch = "wasm32")]
impl Drop for BrowserGroupRetirement {
    fn drop(&mut self) { self.cancel.cancel_now(); }
}

/// 🏷️ Exact Store metadata and its roster generation.
#[cfg(target_arch = "wasm32")]
#[derive(Clone, Debug, PartialEq, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct BrowserStoreGroups {
    pub roster: serde_json::Value,
    pub groups: Vec<BrowserStoreGroup>,
    pub failures: Vec<BrowserStoreGroupFailure>,
}

#[cfg(target_arch = "wasm32")]
#[derive(Clone, Debug, PartialEq, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct BrowserStoreGroup {
    pub extension_id: String,
    pub package_hash: String,
    pub tags: Vec<String>,
    pub dependencies: Vec<BrowserStoreGroupDependency>,
}

#[cfg(target_arch = "wasm32")]
#[derive(Clone, Debug, PartialEq, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct BrowserStoreGroupDependency {
    pub plugin_id: String,
    pub version: String,
}

#[cfg(target_arch = "wasm32")]
#[derive(Clone, Debug, PartialEq, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct BrowserStoreGroupFailure {
    pub extension_id: String,
    pub package_hash: String,
    pub error: String,
}

/// 🏪️ A prepared Store roster and its exact staged delta.
#[cfg(target_arch = "wasm32")]
pub struct BrowserStoreCandidate {
    pub records: Vec<ShellExtensionStoreRecord>,
    pub groups: BrowserStoreGroups,
    pub prepare_error: Option<String>,
    pub replacements: Vec<String>,
    pub removals: Vec<String>,
    pub suppressed: std::collections::BTreeSet<String>,
    pub prepared: Option<semio_renderer_wgpu_program_bridge::PreparedJsPluginReload>,
}

/// 🧵️ A cancellable Store preparation that never owns the interactive Shell checkout.
#[cfg(target_arch = "wasm32")]
pub struct BrowserStoreRefresh {
    pub projections: Vec<ShellExtensionProjection>,
    pub residents: Vec<ProgramBridgeEntry>,
    pub cancel: CancelToken,
    pub armed: bool,
    pub active: std::rc::Rc<std::cell::Cell<bool>>,
    pub answer: semio_renderer_wgpu_shell_surfaces::ShellDetached<Result<BrowserStoreCandidate, String>>,
}

#[cfg(target_arch = "wasm32")]
impl Drop for BrowserStoreRefresh {
    fn drop(&mut self) { if self.armed { self.cancel.cancel_now(); if self.active.get() { semio_renderer_wgpu_program_bridge::cancel_js_store_delta("extension-store-refresh"); } } }
}

/// 📇️ One cancellable scoped Hub snapshot refresh.
#[cfg(target_arch = "wasm32")]
pub struct BrowserHubRefresh {
    pub cancel: CancelToken,
    pub answer: semio_renderer_wgpu_shell_surfaces::ShellDetached<Result<semio_renderer_wgpu_program_bridge::BrowserHubSnapshot, String>>,
}

#[cfg(target_arch = "wasm32")]
impl Drop for BrowserHubRefresh {
    fn drop(&mut self) { self.cancel.cancel_now(); semio_renderer_wgpu_program_bridge::cancel_js_plugin_reload("hub discovery"); }
}

pub struct PluginState {
    pub plugins: Vec<ProgramBridgeEntry>,
    #[cfg(not(target_arch = "wasm32"))]
    pub plugin_modules_root: Option<std::path::PathBuf>,
    pub retained_plugin_groups: std::collections::BTreeMap<String, PluginGroupMetadata>,
    #[cfg(not(target_arch = "wasm32"))]
    pub gateway_transactions: semio_renderer_wgpu_program_bridge::transaction_registry::TransactionRegistry<semio_renderer_wgpu_program_bridge::transaction_owner::GatewayTransactionOwner>,
    #[cfg(not(target_arch = "wasm32"))]
    pub gateway_cleanup: Option<(semio_renderer_wgpu_program_bridge::transaction_registry::TransactionKey, semio_renderer_wgpu_program_bridge::transaction_owner::GatewayCleanupCell)>,
    pub trusted_draw_roster_instances: [Option<TrustedDrawRosterInstance>;64],
    pub trusted_draw_roster_policy: Option<[u8;32]>,
    pub extensions: Vec<ShellExtensionProjection>,
    pub plugin_filter: String,
    pub host_capability: Option<&'static PluginHostConfig>,
    pub space_mode: bool,
    pub tool_run_panel_runs: std::collections::BTreeSet<u64>,
    /// 🧯 One entry per plugin whose boot activation faulted — the per-plugin status that replaces
    /// the old "any `create_app` failure aborts the whole shell boot" rule. A trapped actor belongs
    /// to exactly one plugin: every OTHER plugin, and the requested app itself, must still boot.
    pub plugin_faults: Vec<ShellPluginFault>,
    /// 🧯 One entry per surface whose document could not be rendered this refresh. The shell keeps
    /// painting every OTHER surface and shows this one as a typed fault card, instead of failing the
    /// boot — see [`ShellSurfaceFault`].
    pub surface_faults: Vec<ShellSurfaceFault>,
    /// 🛍️ The active app instance's APP-STATIC operator/palette catalogue, fetched once per instance
    /// from the reserved `framework.section.catalogue` retained surface and pushed into every live
    /// node-graph engine host. Mirrors the React shell's `appCatalogue`
    /// (`🐚️Shell/🟦️.tsx`) and its `uiRefreshWantsCatalogue` "full scope only" rule: the payload is
    /// app-static, so an instance fetches it exactly once and never on a scene change.
    /// Never carried on a `NodeGraphScene` — see `ArtifactApp::app_catalogue_json`.
    pub app_catalogue_json: String,
    /// 🛍️ Which app instance [`Self::app_catalogue_json`] was fetched for — the cache key that makes
    /// the fetch once-per-instance rather than once-per-refresh.
    pub app_catalogue_instance: Option<u32>,
    pub active_example_id: Option<String>,
    /// 📥️ Extension invocations the guest asked for, parked until a flush that owns `&mut self`
    /// can run them AND fold their answers' own effects back in — see `flush_deferred_actions`.
    pub pending_extension_invocations: Vec<PendingExtensionInvocation>,
    #[cfg(not(target_arch = "wasm32"))]
    pub draining_native_extension_invocations: Vec<String>,
    /// 👁️✏️ Pinned default app per `"<dialectCoordinate>/<role>"` — the projection React reads
    /// off `OpeningPreferences`, each value `"<pluginId> <appId>"` or `"none"`.
    pub default_app_pins: HashMap<String, String>,
    /// 🎬️ The ONE lazy plugin install this shell runs at a time, retained for exactly as long as it
    /// takes — the wgpu twin of React's `pluginOpInFlightRef` + `SET_PLUGIN_STATUS` pair. Its phase is
    /// what chrome reads; its `cancel` is what [`Self::cancel_plugin_install`] fires. Never persisted,
    /// never a document command.
    pub plugin_install: Option<ShellPluginInstall>,
    #[cfg(target_arch = "wasm32")]
    pub browser_reload: Option<BrowserPluginReload>,
    #[cfg(target_arch = "wasm32")]
    pub browser_group_retirement: Option<BrowserGroupRetirement>,
    #[cfg(target_arch = "wasm32")]
    pub deferred_browser_store_refresh: bool,
    #[cfg(target_arch = "wasm32")]
    pub browser_store_refresh: Option<BrowserStoreRefresh>,
    #[cfg(target_arch = "wasm32")]
    pub browser_store_groups: Option<BrowserStoreGroups>,
    #[cfg(target_arch = "wasm32")]
    pub browser_store_refresh_gate: Option<std::collections::BTreeSet<String>>,
    #[cfg(target_arch = "wasm32")]
    pub browser_store_refresh_gate_residents: Vec<(String, semio_framework::manifest::PluginManifest)>,
    #[cfg(target_arch = "wasm32")]
    pub browser_hub_snapshot: Option<semio_renderer_wgpu_program_bridge::BrowserHubSnapshot>,
    #[cfg(target_arch = "wasm32")]
    pub browser_hub_refresh: Option<BrowserHubRefresh>,
    #[cfg(not(target_arch = "wasm32"))]
    pub native_reload: Option<NativePluginReload>,
    #[cfg(not(target_arch = "wasm32"))]
    pub native_generation_load: Option<NativeGenerationLoad>,
    #[cfg(not(target_arch = "wasm32"))]
    pub native_group_catalog_load: Option<NativeGroupCatalogLoad>,
    #[cfg(not(target_arch = "wasm32"))]
    pub native_hub_group_load: Option<NativeHubGroupLoad>,
    #[cfg(not(target_arch = "wasm32"))]
    pub deferred_native_store_refresh: bool,
    #[cfg(not(target_arch = "wasm32"))]
    pub native_store_refresh: Option<NativeStoreRefresh>,
    #[cfg(not(target_arch = "wasm32"))]
    pub native_store_refresh_gate: Option<std::collections::BTreeSet<String>>,
    #[cfg(not(target_arch = "wasm32"))]
    pub native_store_refresh_gate_residents: Vec<(String, Option<String>, Option<String>, semio_framework::manifest::PluginManifest)>,
    #[cfg(not(target_arch = "wasm32"))]
    pub pending_native_offer: Option<semio_renderer_wgpu_host_base::native_generation_channel::HeldNativeOffer>,
    #[cfg(not(target_arch = "wasm32"))]
    pub pending_native_reload: Option<Vec<ProgramBridgeEntry>>,
    #[cfg(not(target_arch = "wasm32"))]
    pub native_catalog: Option<Vec<ProgramBridgeEntry>>,
    #[cfg(not(target_arch = "wasm32"))]
    pub native_deferred_gate: Option<NativeReloadGate>,
    #[cfg(not(target_arch = "wasm32"))]
    pub suppressed_native_plugins: std::collections::BTreeSet<String>,
    #[cfg(not(target_arch = "wasm32"))]
    pub native_known_plugins: std::collections::BTreeSet<String>,
    #[cfg(not(target_arch = "wasm32"))]
    pub native_hub_ownership: crate::NativeHubPluginOwnership,
    #[cfg(not(target_arch = "wasm32"))]
    pub native_channel_loss_reported: bool,
    #[cfg(not(target_arch = "was32"))]
    pub native_capacity_waiting: bool,
}

fn draw_roster_identity_matches(pin:Option<&[u8;32]>,plugin:&str,package:Option<&str>,hash:Option<&str>,manifest_plugin:&str,version:&str,app:&str,window_kind:&str,body:&str)->bool {
    let Some(pin)=pin else{return false};let Some(hash)=hash else{return false};
    if plugin!="draw"||manifest_plugin!="draw"||package!=Some("semio:draw")||version!="0.1.0"||hash.len()!=64{return false}
    if !matches!((app,window_kind,body),("s.draw.drawing@1/*#editor","drawing-composite","drawing.play.composite")|("s.draw.drawing@1/*#viewer","drawing-view-canvas","drawing.view.canvas")){return false}
    const HEX:&[u8;16]=b"0123456789abcdef";hash.as_bytes().chunks_exact(2).zip(pin).all(|(pair,byte)|pair[0]==HEX[(*byte>>4)as usize]&&pair[1]==HEX[(*byte&15)as usize])
}
fn parse_draw_roster_policy(value:&str)->Option<[u8;32]> {
    if value.len()!=64{return None}
    let mut digest=[0;32];
    for (index,pair) in value.as_bytes().chunks_exact(2).enumerate() {
        let digit=|byte:u8| match byte { b'0'..=b'9'=>Some(byte-b'0'), b'a'..=b'f'=>Some(byte-b'a'+10), _=>None };
        digest[index]=(digit(pair[0])?<<4)|digit(pair[1])?;
    }
    Some(digest)
}

/// 🔐 Loads the native operator's explicit authored-roster artifact pin once at startup.
pub fn native_draw_roster_policy()->Option<[u8;32]> {
    #[cfg(not(target_arch="wasm32"))]
    {
        match std::env::var("SEMIO_DRAW_AUTHORED_RASTER_SHA256") {
            Ok(value)=>match parse_draw_roster_policy(&value) { Some(pin)=>Some(pin), None=>{eprintln!("SEMIO_DRAW_AUTHORED_RASTER_SHA256 rejected: expected 64 lowercase hexadecimal characters");None} },
            Err(std::env::VarError::NotPresent)=>None,
            Err(std::env::VarError::NotUnicode(_))=>{eprintln!("SEMIO_DRAW_AUTHORED_RASTER_SHA256 rejected: value is not Unicode");None},
        }
    }
    #[cfg(target_arch="wasm32")]
    { None }
}

fn trusted_draw_program(pin:Option<&[u8;32]>,program:&ProgramBridgeEntry,plugin_id:&str,app:&AppDefinition,window_kind:&str,body:&str)->bool {
    if program.plugin_id!=plugin_id||program.manifest.apps.len()>64{return false}
    if !draw_roster_identity_matches(pin,plugin_id,program.package_id.as_deref(),program.component_sha256.as_deref(),&program.manifest.plugin_id,&program.manifest.version,&app.id,window_kind,body){return false}
    let role=if app.id.ends_with("#editor"){"editor"}else{"viewer"};
    app.role.as_str()==role&&app.controller_id==app.id&&app.dialect.artifact_kind=="s.draw.drawing"&&app.dialect.standard=="1"&&app.dialect.subset=="*"&&program.manifest.apps.iter().filter(|candidate|candidate.id==app.id&&candidate.role==app.role&&candidate.dialect==app.dialect&&candidate.controller_id==app.id&&candidate.window_kinds.iter().take(17).count()<=16&&candidate.window_kinds.iter().any(|kind|kind.id==window_kind&&kind.body_key==body)).count()==1
}
fn set_draw_roster_instance(slots:&mut [Option<TrustedDrawRosterInstance>;64],instance:u32,digest:Option<[u8;32]>)->bool {
    if instance==0{return false}
    if let Some(slot)=slots.iter_mut().find(|slot|slot.as_ref().is_some_and(|entry|entry.instance==instance)){*slot=digest.map(|component|TrustedDrawRosterInstance{instance,component});return true}
    let Some(component)=digest else{return true};let Some(slot)=slots.iter_mut().find(|slot|slot.is_none())else{return false};*slot=Some(TrustedDrawRosterInstance{instance,component});true
}
fn draw_roster_digest(slots:&[Option<TrustedDrawRosterInstance>;64],instance:u32)->Option<[u8;32]> { slots.iter().flatten().find(|entry|entry.instance==instance).map(|entry|entry.component) }
impl PluginState {
    /// 🌐️ Resolves the latest known plugin group metadata for selection and display.
    pub fn plugin_group_metadata(&self) -> std::collections::BTreeMap<String, PluginGroupMetadata> {
        #[cfg(target_arch = "wasm32")]
        let catalog = semio_renderer_wgpu_program_bridge::plugin_catalog_v1().plugins.iter().map(|entry| (
            entry.plugin_id.clone(),
            PluginGroupMetadata { tags: entry.tags.clone(), dependencies: entry.depends_on.clone() },
        ));
        #[cfg(not(target_arch = "wasm32"))]
        let catalog = std::iter::empty();
        let retained = self.retained_plugin_groups.iter().map(|(id, metadata)| (id.clone(), metadata.clone()));
        let mut groups = effective_plugin_groups(catalog, retained, std::iter::empty());
        #[cfg(target_arch = "wasm32")]
        if let Some(snapshot) = &self.browser_store_groups {
            for record in snapshot.roster.get("extensions").and_then(|value| value.as_array()).into_iter().flatten() {
                if let Some(id) = record.get("extensionId").and_then(|value| value.as_str()) { groups.remove(id); }
            }
            for group in &snapshot.groups {
                groups.insert(group.extension_id.clone(), PluginGroupMetadata { tags: group.tags.clone(), dependencies: group.dependencies.iter().map(|dependency| dependency.plugin_id.clone()).collect() });
            }
        }
        groups.extend(self.plugins.iter().map(|entry| (entry.plugin_id.clone(), PluginGroupMetadata::from_manifest(&entry.manifest))));
        groups
    }

    /// 🔐️ Grants one verified immutable instance, or revokes it before replacement or close.
    pub fn set_trusted_draw_roster_instance(&mut self, instance:u32, digest:Option<[u8;32]>)->bool { set_draw_roster_instance(&mut self.trusted_draw_roster_instances,instance,digest) }
    /// 🔐 Admits only a live instance whose consumed bytes and canonical window match the operator pin.
    pub fn admit_verified_draw_roster_instance(&mut self,program:&ProgramBridgeEntry,plugin_id:&str,instance:u32,app:&AppDefinition,kind:&str,body:&str)->bool {
        for slot in &mut self.trusted_draw_roster_instances {
            if slot.as_ref().is_some_and(|grant| program.verified_instance_component(grant.instance)!=Some(grant.component)) {*slot=None;}
        }
        let Some(pin)=self.trusted_draw_roster_policy else{return false};
        if program.verified_instance_component(instance)!=Some(pin)||!trusted_draw_program(Some(&pin),program,plugin_id,app,kind,body){return false}
        self.set_trusted_draw_roster_instance(instance,Some(pin))
    }
    /// 🔎️ Borrows the host grant for one live instance.
    pub fn trusted_draw_roster_digest(&self,instance:u32)->Option<[u8;32]> { draw_roster_digest(&self.trusted_draw_roster_instances,instance) }
    /// 🧾️ Requires the session's exact app to belong to the pinned mounted Draw component.
    pub fn permits_draw_authored_raster_roster(&self, plugin_id:&str, instance_id:u32, app:&AppDefinition, window_kind:&str, body:&str)->bool {
        if instance_id==0||self.plugins.len()>64{return false}
        let mut programs=self.plugins.iter().filter(|program|program.plugin_id==plugin_id);let Some(program)=programs.next() else{return false};if programs.next().is_some(){return false}
        self.trusted_draw_roster_digest(instance_id).is_some_and(|pin| program.verified_instance_component(instance_id)==Some(pin)) &&
        trusted_draw_program(self.trusted_draw_roster_digest(instance_id).as_ref(),program,plugin_id,app,window_kind,body)
    }
    /// 🪪️ Also checks the exact bridge used to produce this document.
    pub fn permits_draw_authored_raster_render(&self, rendered:&ProgramBridgeEntry, plugin_id:&str, instance_id:u32, app:&AppDefinition, window_kind:&str, body:&str)->bool {
        self.permits_draw_authored_raster_roster(plugin_id,instance_id,app,window_kind,body)&&trusted_draw_program(self.trusted_draw_roster_digest(instance_id).as_ref(),rendered,plugin_id,app,window_kind,body)
    }
}

#[cfg(test)]
mod roster_scope_tests {
    use super::*;
    #[test]
    fn operator_policy_requires_exact_lowercase_sha256() {
        assert_eq!(parse_draw_roster_policy(&"ab".repeat(32)), Some([0xab; 32]));
        assert_eq!(parse_draw_roster_policy(&"AB".repeat(32)), None);
        assert_eq!(parse_draw_roster_policy("ab"), None);
        let fixture:serde_json::Value=serde_json::from_str(include_str!("🔣️roster.json")).unwrap();
        for case in fixture["policyCases"].as_array().unwrap(){assert_eq!(parse_draw_roster_policy(case["value"].as_str().unwrap()).is_some(),case["valid"].as_bool().unwrap());}
    }
    #[test]
    fn only_a_pinned_draw_component_and_its_own_canvas_receive_scope() {
        let pin=[0x11;32];let hash="11".repeat(32);
        let mut slots=[None;64];assert!(!set_draw_roster_instance(&mut slots,0,Some(pin)));assert!(set_draw_roster_instance(&mut slots,7,Some(pin)));assert_eq!(draw_roster_digest(&slots,7),Some(pin));assert_eq!(draw_roster_digest(&slots,8),None);assert!(set_draw_roster_instance(&mut slots,7,None));assert_eq!(draw_roster_digest(&slots,7),None);
        assert!(draw_roster_identity_matches(Some(&pin),"draw",Some("semio:draw"),Some(&hash),"draw","0.1.0","s.draw.drawing@1/*#editor","drawing-composite","drawing.play.composite"));
        assert!(draw_roster_identity_matches(Some(&pin),"draw",Some("semio:draw"),Some(&hash),"draw","0.1.0","s.draw.drawing@1/*#viewer","drawing-view-canvas","drawing.view.canvas"));
        assert!(!draw_roster_identity_matches(None,"draw",Some("semio:draw"),Some(&hash),"draw","0.1.0","s.draw.drawing@1/*#editor","drawing-composite","drawing.play.composite"));
        assert!(!draw_roster_identity_matches(Some(&[0x22;32]),"draw",Some("semio:draw"),Some(&hash),"draw","0.1.0","s.draw.drawing@1/*#editor","drawing-composite","drawing.play.composite"));
        assert!(!draw_roster_identity_matches(Some(&pin),"other",Some("semio:draw"),Some(&hash),"draw","0.1.0","s.draw.drawing@1/*#editor","drawing-composite","drawing.play.composite"));
        assert!(!draw_roster_identity_matches(Some(&pin),"draw",Some("semio:draw"),Some(&hash),"draw","0.1.0","s.draw.drawing@1/*#viewer","drawing-composite","drawing.play.composite"));
        let fixture:serde_json::Value=serde_json::from_str(include_str!("🔣️roster.json")).unwrap();for case in fixture["cases"].as_array().unwrap(){let selected=match case["pin"].as_str(){None=>None,Some(value) if value.starts_with("11")=>Some([0x11;32]),Some(_)=>Some([0x22;32])};let actual=draw_roster_identity_matches(selected.as_ref(),case["plugin"].as_str().unwrap(),case["package"].as_str(),case["hash"].as_str(),case["manifest"].as_str().unwrap(),case["version"].as_str().unwrap(),case["app"].as_str().unwrap(),case["kind"].as_str().unwrap(),case["body"].as_str().unwrap());assert_eq!(actual,case["allowed"].as_bool().unwrap(),"{}",case["name"]);}
    }
}
