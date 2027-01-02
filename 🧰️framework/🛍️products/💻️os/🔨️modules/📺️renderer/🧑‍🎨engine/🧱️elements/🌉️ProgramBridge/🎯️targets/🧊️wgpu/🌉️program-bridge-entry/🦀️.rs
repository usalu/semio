//! 🌉️ Program bridge entry: the program identity and ephemeral snapshot, the bridge backend and entry, the fixture document, the `ProgramBridgeEntry` methods and the window, tool and engagement section helpers. See [`super`].

use super::*;

#[cfg(target_arch = "wasm32")]
#[path = "browser-natural-save.rs"]
mod browser_natural_save;
#[cfg(target_arch = "wasm32")]
pub use browser_natural_save::{BrowserNaturalFrontier, BrowserPreparedNaturalSave};

#[cfg(not(target_arch = "wasm32"))]
#[path = "staged-body.rs"]
mod staged_body;
#[cfg(not(target_arch = "wasm32"))]
pub use staged_body::{inspect_native_staged_body,NativeStagedBody};
#[cfg(not(target_arch = "wasm32"))]
#[path = "staged-lifecycle.rs"]
mod staged_lifecycle;
#[cfg(not(target_arch = "wasm32"))]
pub use staged_lifecycle::{NativeStagedFrontier, NativeStagedFrontierReceipt, NativeStagedPublicationReceipt, NativeStagedSeedText, NativeStagedSurface, NativeStagedSurfaceOwner, NativeStagedTarget};
#[cfg(not(target_arch = "wasm32"))]
#[path = "staged-token.rs"]
mod staged_token;
#[cfg(not(target_arch = "wasm32"))]
pub use staged_token::NativeStagedTokenOwner;
#[cfg(not(target_arch = "wasm32"))]
#[path = "staged-commit.rs"]
mod staged_commit;
#[cfg(not(target_arch = "wasm32"))]
pub use staged_commit::{NativeStagedCommitCursor, NativeStagedCommitPart, NativeStagedCommitStep, NativeStagedOwnedFragment, NativeStagedFragmentHandoff};
#[cfg(not(target_arch = "wasm32"))]
#[path = "staged-commit-capture.rs"]
mod staged_commit_capture;
#[cfg(not(target_arch = "wasm32"))]
pub use staged_commit_capture::{NativeStagedCommitCapture, NativeStagedEmissionProof};
#[cfg(not(target_arch = "wasm32"))]
#[path = "staged-commit-tape.rs"]
mod staged_commit_tape;
#[cfg(not(target_arch = "wasm32"))]
pub use staged_commit_tape::NativeStagedCommitTape;
#[cfg(not(target_arch = "wasm32"))]
#[path = "staged-commit-duplicates.rs"]
mod staged_commit_duplicates;
#[cfg(not(target_arch = "wasm32"))]
pub use staged_commit_duplicates::NativeStagedCommitDuplicates;
#[cfg(not(target_arch = "wasm32"))]
#[path = "staged-commit-spans.rs"]
mod staged_commit_spans;
#[cfg(not(target_arch = "wasm32"))]
pub use staged_commit_spans::{NativeStagedCommitSpan, NativeStagedCommitSpans};
#[cfg(not(target_arch = "wasm32"))]
#[path = "staged-commit-order.rs"]
mod staged_commit_order;
#[cfg(not(target_arch = "wasm32"))]
pub use staged_commit_order::{NativeStagedCommitMapMetadata, NativeStagedCommitMapOrder, NativeStagedCommitOrder};
#[cfg(not(target_arch = "wasm32"))]
#[path = "staged-commit-directory.rs"]
mod staged_commit_directory;
#[cfg(not(target_arch = "wasm32"))]
pub use staged_commit_directory::{NativeStagedCommitDirectory, NativeStagedCommitDirectorySeek};
#[cfg(not(target_arch = "wasm32"))]
#[path = "staged-commit-path.rs"]
mod staged_commit_path;
#[cfg(not(target_arch = "wasm32"))]
pub use staged_commit_path::{NativeStagedCommitLocation, NativeStagedCommitPath};
#[cfg(not(target_arch = "wasm32"))]
#[path = "staged-invocation-source.rs"]
mod staged_invocation_source;
#[cfg(not(target_arch = "wasm32"))]
pub use staged_invocation_source::{NativeStagedInvocationField, NativeStagedInvocationSource, NativeStagedProjectedValue, NativeStagedVerified};

/// 🪪️ Whether this exact mounted command may acquire a native operation and window witness.
#[cfg(not(target_arch = "wasm32"))]
pub fn native_command_needs_custody(owner: &semio_framework::manifest::CommandOwnerAddress, command: &str, plugin: &str, app: &str) -> bool {
    use semio_framework::manifest::CommandOwnerAddress;
    (command == "exportBrepSource" || command == "openImportBrep" && plugin == "block" && app == "s.block.block3d@1/*#editor" || command == "exportSnapshot" && plugin == "puzzle" && app == "s.puzzle.puzzle5d@1/*#editor") && match owner {
        CommandOwnerAddress::App { plugin_id, app_id } | CommandOwnerAddress::Mode { plugin_id, app_id, .. } => plugin_id == plugin && app_id == app,
        _ => false,
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
#[path = "mounted-command-tests.rs"]
mod mounted_command_tests;

#[cfg(not(target_arch = "wasm32"))]
#[path = "🎛️handle-doors.rs"]
mod handle_doors;

/// 🪪️ The package a browser program mounts, as the JS bridge's `packageIdentity` reads it off the
/// served package descriptor the module was admitted with.
#[cfg(target_arch = "wasm32")]
#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct ProgramPackageIdentityV1 {
    pub(super) package_id: String,
    component_sha256: String,
}

enum ProgramBridgeBackend {
    #[cfg(target_arch = "wasm32")]
    Js(Rc<JsValue>),
    /// 🎠️ H3-wgpu-native — replaces `Arc<WasmPluginRuntime>`. `KernelClient` is a cheap channel
    /// handle to the dedicated kernel thread (`crate::kernel_runtime`); `wasm_path` is carried here
    /// (not resolved through the client) because instantiation is now lazy — `create_app` is the
    /// first moment the kernel thread actually reads+compiles the component, per item 3 of this
    /// packet ("no eager loading").
    #[cfg(not(target_arch = "wasm32"))]
    Wasm { client: KernelClient, wasm_path: std::path::PathBuf },
}

impl Clone for ProgramBridgeBackend {
    fn clone(&self) -> Self {
        match self {
            #[cfg(target_arch = "wasm32")]
            Self::Js(handle) => Self::Js(handle.clone()),
            #[cfg(not(target_arch = "wasm32"))]
            Self::Wasm { client, wasm_path } => Self::Wasm { client: client.clone(), wasm_path: wasm_path.clone() },
        }
    }
}

#[derive(Clone)]
pub struct ProgramBridgeEntry {
    pub plugin_id: String,
    pub package_id: Option<String>,
    /// 🪪️ The SHA-256 of the component this entry mounts, as its verified package descriptor names it —
    /// what a hub-selected execution-target lease must name for this entry to carry its document.
    pub component_sha256: Option<String>,
    pub manifest: PluginManifest,
    #[cfg(not(target_arch = "wasm32"))]
    native_consumes: Vec<String>,
    #[cfg(not(target_arch = "wasm32"))]
    native_artifact_kinds: Vec<String>,
    #[cfg(not(target_arch = "wasm32"))]
    native_identity: std::sync::Arc<()>,
    #[cfg(not(target_arch = "wasm32"))]
    native_frontier_serial: u64,
    #[cfg(not(target_arch = "wasm32"))]
    native_generation_lease: Option<std::sync::Arc<semio_renderer_wgpu_host_base::native_generation_channel::NativeModelLease>>,
    #[cfg(not(target_arch = "wasm32"))]
    native_generation_bytes: Option<u64>,
    backend: ProgramBridgeBackend,
    #[cfg(not(target_arch="wasm32"))]
    native_observed_mtime:Option<std::time::SystemTime>,
    #[cfg(any(test, feature = "testkit"))]
    fixture_render: Option<fn(u32, &str, &str, &ViewModel, Option<&str>, Option<&mut Vec<Effect>>) -> Result<UiDocumentLease, String>>,
    #[cfg(any(test, feature = "testkit"))]
    fixture_action: Option<fn(u32, &str, &ViewModel) -> Result<semio_framework::kernel::InvocationResult, String>>,
    #[cfg(any(test, feature = "testkit"))]
    fixture_command: Option<fn(u32, &str, &ViewModel) -> Result<semio_framework::kernel::InvocationResult, String>>,
    #[cfg(any(test, feature = "testkit"))]
    fixture_publications: Option<fn(u32) -> Vec<OperationPublication>>,
    #[cfg(any(test, feature = "testkit"))]
    fixture_document: Option<ProgramFixtureDocument>,
}

/// 🪪️ A mounted operation witness tied to its bridge generation.
#[cfg(not(target_arch = "wasm32"))]
pub struct NativeOperationWitness { program: ProgramBridgeEntry, operation: semio_renderer_wgpu_kernel_pool::OperationWitness }

#[cfg(not(target_arch = "wasm32"))]
impl NativeOperationWitness {
    /// 🔎️ Rechecks the component generation and the original operation custody.
    pub fn is_live(&self) -> bool { self.program.native_generation_is_active() && self.operation.is_live() }

    /// 📄️ Rechecks the original mounted document as well as the component activation.
    pub fn matches_document(&self, document: crate::native_query_replies::NativeQueryDocument<'_>) -> bool {
        self.program.native_generation_is_active() && document.matches(&self.operation)
    }

    pub(crate) fn into_custody(self) -> semio_renderer_wgpu_kernel_pool::OperationWitness { self.operation }
}

/// 🪟️ A locally admitted native component and its exact mounted window.
#[cfg(not(target_arch = "wasm32"))]
pub struct NativePickerOwner { program: ProgramBridgeEntry, instance: u32, app: String, window: String, witness: crate::NativeWindowWitness }

#[cfg(not(target_arch = "wasm32"))]
impl NativePickerOwner {
    /// 🔎️ Rechecks generation, mounted actor and the original window scope.
    pub fn is_live(&self) -> bool {
        self.program.has_live_native_window(self.instance, &self.app, &self.window, &self.witness)
    }

    /// 🎯️ Checks that the live owner belongs to the exact actor instance.
    pub fn owns_instance(&self, instance: u32) -> bool { self.instance == instance && self.is_live() }

    /// 🧷️ Checks the exact mounted plugin, app and instance before binding a document.
    pub fn owns_binding(&self, plugin: &str, app: &str, instance: u32) -> bool {
        self.program.plugin_id == plugin && self.app == app && self.instance == instance && self.is_live()
    }
}

/// 🧪️ A law's stand-in for a program's document doors: loading an archive and answering the history snapshot.
#[cfg(any(test, feature = "testkit"))]
#[derive(Clone, Copy)]
pub struct ProgramFixtureDocument {
    pub load: fn(u32, &protocol::DocumentArchivePack) -> Result<(), String>,
    pub archive: fn(u32) -> Result<protocol::DocumentArchivePack, String>,
    pub history: fn(u32) -> Result<semio_framework::kernel::HistoryPatch, String>,
    #[cfg(not(target_arch = "wasm32"))]
    pub folder_exchange: Option<for<'a> fn(protocol::channel::archive_ingress::folder_archive_load::FolderArchiveLoadRequest<'a>) -> Result<protocol::channel::archive_ingress::folder_archive_load::FolderArchiveLoadReply, String>>,
    #[cfg(not(target_arch = "wasm32"))]
    pub folder_finish: Option<fn(u32, u64, bool) -> Result<protocol::DocumentArchiveLoadOutcome, String>>,
}

/// 🧷️ A complete paid body observed before the actor membership query begins.
#[cfg(not(target_arch = "wasm32"))]
#[derive(Clone, Copy)]
pub struct NativeRangeBodyChallenge {
    lease: semio_renderer_wgpu_kernel_pool::NativeRangeLeaseIdentity,
    body: semio_renderer_wgpu_native_archive::range_recipient::NativeRangeBodyIdentity,
}

#[cfg(not(target_arch = "wasm32"))]
impl NativeRangeBodyChallenge {
    /// 📥️ Captures only the actual complete body of the exact live packet.
    pub fn capture(range: &crate::NativeRangeLease, body: &semio_renderer_wgpu_native_archive::range_recipient::NativeRangeCompletedBody<'_>) -> Option<Self> {
        let packet = range.packet();
        let to = packet.offset().checked_add(u64::from(packet.length()))?;
        if !range.actor_returned() || !range.fence().ready_for(packet.instance())
            || !body.matches_url(packet.url(), packet.offset(), to) || usize::try_from(packet.length()).ok() != Some(body.len()) { return None; }
        Some(Self { lease: range.identity(), body: body.identity() })
    }
}

/// 🧾 Actor membership observed through the bound query for one live lease.
#[cfg(not(target_arch = "wasm32"))]
pub struct NativeRangeMembershipReceipt {
    lease: semio_renderer_wgpu_kernel_pool::NativeRangeLeaseIdentity,
    identity: crate::NativeCurrentByteIdentity,
    body: Option<semio_renderer_wgpu_native_archive::range_recipient::NativeRangeBodyIdentity>,
}

#[cfg(not(target_arch = "wasm32"))]
impl NativeRangeMembershipReceipt {
    /// 🪪️ Returns the actor-observed byte identity.
    pub fn identity(&self) -> crate::NativeCurrentByteIdentity { self.identity }
    /// 🧷️ Requires the same body captured before this actor query.
    pub fn matches_body(&self, body: &semio_renderer_wgpu_native_archive::range_recipient::NativeRangeCompletedBody<'_>) -> bool { self.body == Some(body.identity()) }
    /// 🔒️ Requires the same still-live positive lease and returned checkout.
    pub fn matches(&self, range: &crate::NativeRangeLease) -> bool {
        self.lease == range.identity() && range.actor_returned() && range.fence().ready_for(range.packet().instance())
    }
}

impl ProgramBridgeEntry {
    /// 📸️ Reads the exact browser document revision through its bounded snapshot export owner.
    #[cfg(target_arch = "wasm32")]
    pub async fn read_snapshot_pack(&self, instance: u32, document_id: &str, revision: u64, cancelled: impl Fn() -> bool + 'static) -> Result<Vec<u8>, String> {
        use wasm_bindgen::JsCast;
        let probe = wasm_bindgen::closure::Closure::<dyn Fn() -> bool>::new(cancelled);
        let args = Array::new();
        args.push(&JsValue::from_f64(f64::from(instance)));
        args.push(&JsValue::from_str(document_id));
        args.push(&JsValue::from_str(&revision.to_string()));
        args.push(probe.as_ref().unchecked_ref());
        let answer = call_js(self.js_bridge(), "readSnapshotPack", &args).await?;
        let bytes: js_sys::Uint8Array = answer.dyn_into().map_err(|_| "snapshot-read.invalid-answer")?;
        Ok(bytes.to_vec())
    }

    /// 🔐 Returns the digest of the immutable bytes consumed to create this live native instance.
    pub fn verified_instance_component(&self, instance: u32) -> Option<[u8; 32]> {
        #[cfg(not(target_arch = "wasm32"))]
        { semio_renderer_wgpu_kernel_pool::verified_native_instance_component(instance) }
        #[cfg(target_arch = "wasm32")]
        { let _ = instance; None }
    }

    #[cfg(target_arch = "wasm32")]
    pub fn from_js(plugin_id: String, handle: JsValue) -> Result<Self, String> {
        let manifest_fn = Reflect::get(&handle, &JsValue::from_str("manifest")).map_err(|_| "missing manifest")?;
        let manifest_fn: Function = manifest_fn.dyn_into().map_err(|_| "manifest not fn")?;
        let manifest_json = manifest_fn.call0(&JsValue::NULL).map_err(|_| "manifest call failed")?.as_string().ok_or("manifest not string")?;
        let manifest: PluginManifest = serde_json::from_str(&manifest_json).map_err(|err| format!("manifest parse: {err}"))?;
        let _create_app = get_fn(&handle, "createApp")?;
        let identity_json = get_fn(&handle, "packageIdentity")?.call0(&JsValue::NULL).map_err(|_| "packageIdentity call failed")?.as_string().ok_or("packageIdentity not string")?;
        let identity: ProgramPackageIdentityV1 = serde_json::from_str(&identity_json).map_err(|err| format!("packageIdentity parse: {err}"))?;
        Ok(Self {
            plugin_id,
            package_id: Some(identity.package_id),
            component_sha256: Some(identity.component_sha256),
            manifest,
            backend: ProgramBridgeBackend::Js(Rc::new(handle)),
            #[cfg(any(test, feature = "testkit"))]
            fixture_render: None,
            #[cfg(any(test, feature = "testkit"))]
            fixture_action: None,
            #[cfg(any(test, feature = "testkit"))]
            fixture_command: None,
            #[cfg(any(test, feature = "testkit"))]
            fixture_publications: None,
            #[cfg(any(test, feature = "testkit"))]
            fixture_document: None,
        })
    }

    /// 🎠️ H3-wgpu-native — no longer instantiates anything (see `load_wasm_plugins` below, item 3
    /// "no eager loading"): `manifest` is whatever `load_wasm_plugins` could establish without
    /// running the component (a build-time `PackageDescriptor` when one exists, an honest empty
    /// placeholder otherwise — no plugin has migrated to emit one yet, E1-describe is a sibling
    /// packet still in flight). The kernel thread only ever sees `wasm_path` once `create_app` is
    /// actually called.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn from_wasm(plugin_id: String, package_id: Option<String>, component_sha256: Option<String>, wasm_path: std::path::PathBuf, manifest: PluginManifest) -> Result<Self, String> {
        Ok(Self {
            plugin_id: plugin_id.clone(),
            package_id,
            component_sha256,
            manifest,
            backend: ProgramBridgeBackend::Wasm { client: KernelClient::get(), wasm_path },
            native_consumes: Vec::new(),
            native_artifact_kinds: Vec::new(),
            native_identity: std::sync::Arc::new(()),
            #[cfg(not(target_arch = "wasm32"))]
            native_frontier_serial: staged_lifecycle::next_frontier_activation(),
            native_generation_lease: None,
            native_generation_bytes: None,
            native_observed_mtime:None,
            #[cfg(any(test, feature = "testkit"))]
            fixture_render: None,
            #[cfg(any(test, feature = "testkit"))]
            fixture_action: None,
            #[cfg(any(test, feature = "testkit"))]
            fixture_command: None,
            #[cfg(any(test, feature = "testkit"))]
            fixture_publications: None,
            #[cfg(any(test, feature = "testkit"))]
            fixture_document: None,
        })
    }

    /// 🔍️ Checks the selected native component bytes before replacing a resident program.
    #[cfg(not(target_arch = "wasm32"))]
    pub async fn preflight_native_component(&self, cancel: &semio_framework_async::CancelToken) -> Result<(), String> {
        let expected = self.component_sha256.as_deref().ok_or_else(|| format!("native component digest missing: {}", self.plugin_id))?;
        let ProgramBridgeBackend::Wasm { client, wasm_path } = &self.backend;
        match semio_framework_async::select2(cancel.cancelled(), client.preflight_component(wasm_path, &self.plugin_id, expected, self.native_generation_bytes, self.native_generation_lease.clone())).await {
            semio_framework_async::Either::Left(()) => Err("plugin reload was cancelled".to_owned()),
            semio_framework_async::Either::Right(result) => result.map_err(|error| error.to_string()),
        }
    }

    /// 🌉️ Checks that both views retain the same browser program handle generation.
    #[cfg(target_arch = "wasm32")]
    pub fn same_browser_identity(&self, other: &Self) -> bool {
        Rc::ptr_eq(self.js_bridge(), other.js_bridge())
    }

    /// 🪪️ Checks that both views name the same resident native entry generation.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn same_native_identity(&self, other: &Self) -> bool {
        std::sync::Arc::ptr_eq(&self.native_identity, &other.native_identity)
    }

    /// 🪢️ Retains the producer's model generation for every clone of this entry.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn retain_native_generation(&mut self, lease: std::sync::Arc<semio_renderer_wgpu_host_base::native_generation_channel::NativeModelLease>, wasm_bytes: u64) {
        self.native_generation_lease = Some(lease);
        self.native_generation_bytes = Some(wasm_bytes);
    }

    /// ✅️ Acknowledges an immutable producer lease or observes cancellation.
    #[cfg(not(target_arch = "wasm32"))]
    pub async fn accept_native_generation(&self, cancel: &semio_framework_async::CancelToken) -> Result<(), String> {
        let Some(lease) = self.native_generation_lease.as_ref() else { return Ok(()); };
        match semio_framework_async::select2(cancel.cancelled(), lease.accept()).await {
            semio_framework_async::Either::Left(()) => Err("plugin reload was cancelled".into()),
            semio_framework_async::Either::Right(result) => result,
        }
    }

    /// 🩺️ Whether the attached producer lease remains accepted and live.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn native_generation_is_active(&self) -> bool {
        self.native_generation_lease.as_ref().is_none_or(|lease| {
            let ProgramBridgeBackend::Wasm { wasm_path, .. } = &self.backend;
            self.package_id.as_deref().zip(self.component_sha256.as_deref()).is_some_and(|(package, digest)| lease.is_active_identity(&self.plugin_id, package, wasm_path, digest))
        })
    }

    /// 🔒️ Whether the selected model is retained by its generation owner.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn has_native_generation_lease(&self) -> bool {
        self.native_generation_lease.is_some()
    }

    /// 🎬️ Returns artifact activation kinds from the admitted native descriptor.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn native_artifact_kinds(&self) -> &[String] {
        &self.native_artifact_kinds
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub(super) fn with_native_artifact_kinds(mut self, kinds: Vec<String>) -> Self {
        self.native_artifact_kinds = kinds;
        self
    }

    /// 🧾️ Returns the installed runtime registry's consumed topics for this native program.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn native_consumes(&self) -> &[String] {
        &self.native_consumes
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub(super) fn with_native_consumes(mut self, consumes: Vec<String>) -> Self {
        self.native_consumes = consumes;
        self
    }

    #[cfg(any(test, feature = "testkit"))]
    pub fn install_fixture_render(&mut self, render: fn(u32, &str, &str, &ViewModel, Option<&str>, Option<&mut Vec<Effect>>) -> Result<UiDocumentLease, String>) {
        self.fixture_render = Some(render);
    }

    /// 🕰️ The observation belongs to this exact program path and uses only inline scalar state.
    #[cfg(not(target_arch="wasm32"))]
    pub fn observe_native_modification(&mut self,path:&std::path::Path,time:std::time::SystemTime)->bool{let ProgramBridgeBackend::Wasm{wasm_path,..}=&self.backend;if wasm_path.as_path()!=path{return false}let changed=self.native_observed_mtime.is_some_and(|previous|previous!=time);self.native_observed_mtime=Some(time);changed}

    #[cfg(any(test, feature = "testkit"))]
    pub fn install_fixture_action(&mut self, action: fn(u32, &str, &ViewModel) -> Result<semio_framework::kernel::InvocationResult, String>) {
        self.fixture_action = Some(action);
    }

    #[cfg(any(test, feature = "testkit"))]
    pub fn install_fixture_command(&mut self, command: fn(u32, &str, &ViewModel) -> Result<semio_framework::kernel::InvocationResult, String>) {
        self.fixture_command = Some(command);
    }

    #[cfg(any(test, feature = "testkit"))]
    pub fn install_fixture_document(&mut self, document: ProgramFixtureDocument) {
        self.fixture_document = Some(document);
    }

    #[cfg(any(test, feature = "testkit"))]
    pub fn install_fixture_publications(&mut self, publications: fn(u32) -> Vec<OperationPublication>) {
        self.fixture_publications = Some(publications);
    }

    /// 🎠️ H3-wgpu-native — replaces the old `Arc<WasmPluginRuntime>`-returning `wasm_runtime()`.
    /// `register_host_backbone`/`deregister_host_backbone` (its only real callers,
    /// `🐚️Shell/🎯️targets/🧊️wgpu/🦀️.rs`) had no in-process guest handle to call anyway once the guest moved to
    /// a separate kernel thread — that mechanism is the process-global `HostBackboneChannel`
    /// `📓️design-abi.md` §4 replaces with a per-instance `EffectBackbone`, flagged as an
    /// unimplemented critical-path gap in `📓️status.md`'s "A2-abi-sdk — honest partial" entry
    /// ("Registrar decision needed before W2 — critical path for both renderer packets"). Not this
    /// packet's to invent; callers get an honest `None`/gap message instead of a dangling type.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn wasm_artifact_path(&self) -> Option<&std::path::Path> {
        match &self.backend {
            ProgramBridgeBackend::Wasm { wasm_path, .. } => Some(wasm_path.as_path()),
            #[cfg(target_arch = "wasm32")]
            _ => None,
        }
    }

    /// 🧬️ The document schema `app_id` opens: its own declared schema, or — for a viewer, which declares
    /// none — the schema its package declares for the same dialect, so a spectator's mount makes the
    /// component the kind's codec exactly as an author's does. Empty for an app that opens no document.
    fn app_document_schema(&self, app_id: &str) -> &str {
        let Some(app) = self.manifest.apps.iter().find(|app| app.id == app_id) else { return "" };
        if !app.io.artifact_schema.is_empty() {
            return &app.io.artifact_schema;
        }
        self.manifest.apps.iter().find(|other| other.dialect == app.dialect && !other.io.artifact_schema.is_empty()).map(|other| other.io.artifact_schema.as_str()).unwrap_or("")
    }

    /// 🐣️ Opens one instance of `app_id`. A refusal keeps the structured fault behind it when the host or the browser bridge
    /// raised one — the host's guest admission (`plugin.channel-mismatch`) — so the shell tells it as its localized notice.
    pub async fn create_app(&self, app_id: &str) -> Result<u32, ProgramFault> {
        #[cfg(not(target_arch = "wasm32"))]
        if !self.native_generation_is_active() { return Err(ProgramFault::from("native generation identity is unavailable".to_string())); }
        match &self.backend {
            #[cfg(target_arch = "wasm32")]
            ProgramBridgeBackend::Js(handle) => {
                let instance_id = create_app_js(handle, app_id).await?;
                let schema = self.app_document_schema(app_id);
                if !schema.is_empty() {
                    browser_component_codec::register(handle.clone(), schema.to_owned())?;
                }
                Ok(instance_id)
            }
            #[cfg(not(target_arch = "wasm32"))]
            ProgramBridgeBackend::Wasm { client, wasm_path } => {
                let instance = client.create_app_with_purpose_and_generation(wasm_path, &self.plugin_id, app_id, self.app_document_schema(app_id), self.component_sha256.as_deref(), semio_framework::kernel::ActorInstanceOpenPurpose::Ordinary, self.native_generation_lease.clone()).await.map_err(ProgramFault::from)?;
                if !semio_renderer_wgpu_kernel_pool::activate_operation_custody(instance, &self.native_identity, app_id) {
                    client.destroy_app(instance);
                    return Err(ProgramFault::from("native operation activation is already owned"));
                }
                Ok(instance)
            },
        }
    }

    pub fn destroy_app(&self, instance_id: u32) {
        match &self.backend {
            #[cfg(target_arch = "wasm32")]
            ProgramBridgeBackend::Js(handle) => {
                browser_ephemeral::forget(instance_id);
                destroy_app_js(handle, instance_id);
            }
            #[cfg(not(target_arch = "wasm32"))]
            ProgramBridgeBackend::Wasm { client, .. } => {
                semio_renderer_wgpu_kernel_pool::retire_operation_custody(instance_id, &self.native_identity);
                wasm_program_exchange::forget_ephemeral_snapshot(instance_id);
                native_handle_doors::forget_document_pack(instance_id);
                crate::native_query_replies::retire_owner(&self.plugin_id, instance_id);
                extension_invoke::close_session(&self.plugin_id, instance_id);
                client.destroy_app(instance_id);
            }
        }
    }

    pub async fn handle_action(&self, instance_id: u32, action_json: &str, view_state: &ViewModel) -> Result<semio_framework::kernel::InvocationResult, ProgramFault> {
        #[cfg(any(test, feature = "testkit"))]
        if let Some(action) = self.fixture_action {
            return action(instance_id, action_json, view_state).map_err(ProgramFault::from);
        }
        match &self.backend {
            #[cfg(target_arch = "wasm32")]
            ProgramBridgeBackend::Js(handle) => {
                let result = handle_action_js(handle, instance_id, action_json, view_state).await;
                browser_ephemeral::observe(handle, instance_id).await;
                result
            }
            #[cfg(not(target_arch = "wasm32"))]
            ProgramBridgeBackend::Wasm { .. } => {
                let action: semio_framework::manifest::ActionInvocation = semio_framework_pack_json::from_json_str(action_json, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| ProgramFault::from(error.to_string()))?;
                self.handle_action_invocation(instance_id, &action, view_state).await
            },
        }
    }

    /// 🎛️ Delivers already resolved action arguments to the program's action transport.
    pub async fn handle_action_invocation(
        &self,
        instance_id: u32,
        action: &semio_framework::manifest::ActionInvocation,
        view_state: &ViewModel,
    ) -> Result<semio_framework::kernel::InvocationResult, ProgramFault> {
        #[cfg(target_arch = "wasm32")]
        {
            let action_json = semio_framework_pack_json::to_json_string(action);
            self.handle_action(instance_id, &action_json, view_state).await
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            #[cfg(any(test, feature = "testkit"))]
            if let Some(fixture) = self.fixture_action {
                let action_json = semio_framework_pack_json::to_json_string(action);
                return fixture(instance_id, &action_json, view_state).map_err(ProgramFault::from);
            }
            let owned = action.address.plugin_id == self.plugin_id && self.native_generation_is_active();
            if owned && action.address.action_id == "cancelTypedOperation" {
                let read = |key| {
                    let text = action.arguments.get(key)?.as_str()?;
                    (text.len() == 16 && text.bytes().all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))).then(|| u64::from_str_radix(text, 16).ok()).flatten()
                };
                if let Some((operation, generation)) = read("operationId").zip(read("generation")) {
                    semio_renderer_wgpu_kernel_pool::cancel_operation_custody(instance_id, &self.native_identity, &action.address.app_id, operation, generation);
                }
            }
            let ProgramBridgeBackend::Wasm { client, .. } = &self.backend;
            wasm_program_exchange::handle_action_invocation(client, instance_id, action, view_state).await
        }
    }

    #[cfg(target_arch = "wasm32")]
    pub async fn dispatch_invoke_extension(&self, instance_id: u32, extension_id: &str, capability: &str, request_json: &str, req: u64) -> Result<semio_framework::kernel::InvocationResult, ProgramFault> {
        match &self.backend {
            ProgramBridgeBackend::Js(handle) => dispatch_invoke_extension_js(handle, instance_id, extension_id, capability, request_json, req).await.map_err(ProgramFault::from),
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub async fn dispatch_invoke_extension(&self, instance_id: u32, extension_id: &str, capability: &str, request_json: &str, req: u64) -> Result<semio_framework::kernel::InvocationResult, ProgramFault> {
        extension_invoke::dispatch_native(self, instance_id, extension_id, capability, request_json, req).await
    }

    /// 📨️ Sends one inbound `Event::Request` (from the shell instance `origin`) to this extension's live `instance` and reads the actor's `Effect::Respond` for it out of the same exchange; a refused or failed exchange is `Failed`.
    #[cfg(not(target_arch = "wasm32"))]
    pub(super) async fn answer_extension_request(&self, instance: u32, origin: u32, req: semio_framework::kernel::RequestId, capability: &str, payload: Vec<u8>) -> extension_invoke::ExtensionAnswer {
        let ProgramBridgeBackend::Wasm { client, .. } = &self.backend;
        wasm_program_exchange::answer_extension_request(client, instance, origin, req, capability, payload).await
    }

    /// ✅️ Completes the requester's parked request once: delivers `Event::Completed` to `instance` and answers the effects that turn raised.
    #[cfg(not(target_arch = "wasm32"))]
    pub(super) async fn complete_extension_request(&self, instance: u32, req: u64, result: semio_framework::kernel::RequestOutcome) -> Result<semio_framework::kernel::InvocationResult, ProgramFault> {
        let ProgramBridgeBackend::Wasm { client, .. } = &self.backend;
        wasm_program_exchange::deliver_extension_completion(client, instance, req, result).await
    }

    /// 🧷️ Checks that this bridge generation still owns the mounted actor.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn owns_native_app_instance(&self, instance: u32) -> bool {
        self.native_generation_is_active() && semio_renderer_wgpu_kernel_pool::owns_operation_activation(instance, &self.native_identity)
    }

    /// 🔗️ Delivers a linked-artifact answer to its still-mounted requester.
    #[cfg(not(target_arch = "wasm32"))]
    pub async fn complete_linked_artifact_request(&self, instance: u32, req: u64, reply: Result<Vec<u8>, &'static str>) -> Result<semio_framework::kernel::InvocationResult, ProgramFault> {
        use semio_framework::{Fault, FaultCode, FaultOrigin, kernel::RequestOutcome};
        if !self.owns_native_app_instance(instance) {
            return Err(ProgramFault::from("linked-artifact requester was retired".to_owned()));
        }
        let result = match reply {
            Ok(pack) => RequestOutcome::Ok(pack),
            Err(reason) => {
                let fault = Fault::new(FaultOrigin::Framework, FaultCode::new("artifact.link.resolve"), reason);
                RequestOutcome::Err(wasm_program_exchange::fault_to_pack(&fault))
            }
        };
        self.complete_extension_request(instance, req, result).await
    }

    #[cfg(target_arch = "wasm32")]
    pub async fn push_scoped_contributions(&self, instance_id: u32, app_id: &str, view_state_json: &str) -> Result<semio_framework::kernel::InvocationResult, ProgramFault> {
        match &self.backend {
            ProgramBridgeBackend::Js(handle) => push_scoped_contributions_js(handle, instance_id, app_id, view_state_json).await.map_err(ProgramFault::from),
        }
    }

    pub async fn handle_command(&self, instance_id: u32, command_json: &str, view_state: &ViewModel) -> Result<semio_framework::kernel::InvocationResult, ProgramFault> {
        #[cfg(any(test, feature = "testkit"))]
        if let Some(command) = self.fixture_command { return command(instance_id, command_json, view_state).map_err(ProgramFault::from); }
        match &self.backend {
            #[cfg(target_arch = "wasm32")]
            ProgramBridgeBackend::Js(handle) => {
                let result = handle_command_js(handle, instance_id, command_json, view_state).await;
                browser_ephemeral::observe(handle, instance_id).await;
                result
            }
            #[cfg(not(target_arch = "wasm32"))]
            ProgramBridgeBackend::Wasm { client, .. } => wasm_program_exchange::handle_command(client, instance_id, command_json, view_state).await,
        }
    }

    /// 📨️ Sends a native host command through the same replay and effect pipeline as external commands.
    #[cfg(not(target_arch = "wasm32"))]
    pub async fn handle_command_invocation(&self, instance_id: u32, invocation: &semio_framework::manifest::CommandInvocation, view_state: &ViewModel) -> Result<semio_framework::kernel::InvocationResult, ProgramFault> {
        #[cfg(any(test, feature = "testkit"))]
        if let Some(command) = self.fixture_command {
            let json = semio_framework_pack_json::to_json_string(invocation);
            return command(instance_id, &json, view_state).map_err(ProgramFault::from);
        }
        match &self.backend {
            ProgramBridgeBackend::Wasm { client, .. } => wasm_program_exchange::handle_invocation(client, instance_id, invocation, view_state).await,
        }
    }

    /// 🌱️ Records an export birth only from the Shell's exact mounted command route.
    #[cfg(not(target_arch = "wasm32"))]
    pub async fn handle_mounted_command(&self, instance_id: u32, app_id: &str, invocation: &semio_framework::manifest::CommandInvocation, view_state: &ViewModel, window: Option<crate::NativeWindowWitness>) -> Result<semio_framework::kernel::InvocationResult, ProgramFault> {
        let eligible = self.native_generation_is_active() && native_command_needs_custody(&invocation.address.owner, &invocation.address.command_id, &self.plugin_id, app_id);
        let result = self.handle_command_invocation(instance_id, invocation, view_state).await?;
        if eligible && self.native_generation_is_active() {
            let decimal = |key| {
                let text = result.output.get(key)?.as_str()?;
                let value: u64 = text.parse().ok()?;
                (text == value.to_string()).then_some(value)
            };
            if let Some((operation, generation)) = decimal("operationId").zip(decimal("generation")) {
                if semio_renderer_wgpu_kernel_pool::record_operation_birth(instance_id, &self.native_identity, app_id, operation, generation) {
                    if let Some(window) = window.filter(|witness| witness.matches_program(&self.plugin_id, instance_id, app_id)) { semio_renderer_wgpu_kernel_pool::bind_operation_window(&self.plugin_id, instance_id, &self.native_identity, app_id, operation, generation, window); }
                }
            }
        }
        Ok(result)
    }

    /// 🖱️ On-demand context menu rows for the given surface hit and selection snapshot, asked of the guest through `AppCommand::ContextMenu`.
    pub async fn context_menu(&self, instance_id: u32, request: serde_json::Value) -> Result<Vec<semio_ui_declaration::ui::ContextMenuItemSpec>, ProgramFault> {
        match &self.backend {
            #[cfg(target_arch = "wasm32")]
            ProgramBridgeBackend::Js(handle) => context_menu_js(handle, instance_id, &request).await.map_err(ProgramFault::from),
            #[cfg(not(target_arch = "wasm32"))]
            ProgramBridgeBackend::Wasm { client, .. } => native_handle_doors::context_menu(client, instance_id, request).await,
        }
    }

    /// 🗃️ Loads a plain document through the stepped, acknowledged archive path.
    pub async fn load_app_document_pack(&self, instance_id: u32, pack: &[u8], spr: &[u8]) -> Result<(), ProgramFault> {
        let archive = protocol::document_archive_of_pair(pack.to_vec(), spr.to_vec()).await.map_err(|error| error.to_string())?;
        let loaded = self.load_app_document_archive(instance_id, &archive).await;
        #[cfg(not(target_arch = "wasm32"))]
        {
            if loaded.is_ok() {
                native_handle_doors::remember_document_pack(instance_id, &archive.parent_pack, &archive.parent_spr);
            }
        }
        loaded
    }

    /// 🛑️ Loads an operation's document.
    pub async fn load_operation_document_pack(&self,id:u32,pack:&[u8],spr:&[u8],origin:&semio_framework::kernel::HostEffectOrigin,cancelled:&std::sync::atomic::AtomicBool)->Result<(),ProgramFault>{
        use std::sync::atomic::Ordering;
        if origin.receiver!=id||cancelled.load(Ordering::Acquire){return Err("document.load-cancelled".into())}
        let archive=protocol::document_archive_of_pair(pack.to_vec(),spr.to_vec()).await.map_err(|error|error.to_string())?;
        #[cfg(any(test,feature="testkit"))]
        if let Some(document)=self.fixture_document{return (document.load)(id,&archive).map_err(ProgramFault::from)}
        #[cfg(not(target_arch="wasm32"))]
        {self.load_app_document_archive_observed(id,&archive,||cancelled.load(Ordering::Acquire),|_|{}).await?;native_handle_doors::remember_document_pack(id,&archive.parent_pack,&archive.parent_spr);Ok(())}
        #[cfg(target_arch="wasm32")]
        {let bytes=protocol::encode_document_archive_bytes(&archive).map_err(|error|error.to_string())?;let args=Array::new();args.push(&JsValue::from_f64(f64::from(id)));args.push(&js_sys::Uint8Array::from(bytes.as_slice()));args.push(&JsValue::from_str(&origin.operation));args.push(&JsValue::from_str(&origin.generation));args.push(&JsValue::from_f64(f64::from(origin.sequence)));args.push(&JsValue::from_f64(f64::from(origin.attempt)));let ProgramBridgeBackend::Js(handle)=&self.backend;call_js(handle,"loadAppDocumentArchive",&args).await.map(|_|()).map_err(ProgramFault::from)}
    }

    /// 🛑️ Cancels an operation's browser load.
    pub fn cancel_operation_document_load(&self,id:u32,operation:u64,generation:u64){
        #[cfg(target_arch="wasm32")]
        if let ProgramBridgeBackend::Js(handle)=&self.backend{if let Ok(cancel)=get_fn(handle.as_ref(),"cancelOperationDocumentLoad"){let _=cancel.call3(&JsValue::NULL,&JsValue::from_f64(f64::from(id)),&JsValue::from_str(&operation.to_string()),&JsValue::from_str(&generation.to_string()));}}
        #[cfg(not(target_arch="wasm32"))]
        let _=(id,operation,generation);
    }

    /// 🌐️ The JS bridge object this browser program answers through.
    #[cfg(target_arch = "wasm32")]
    pub(super) fn js_bridge(&self) -> &Rc<JsValue> {
        let ProgramBridgeBackend::Js(handle) = &self.backend;
        handle
    }

    /// 🪪️ Scalar document ownership query shared by native and browser bridges.
    pub async fn read_app_document_identity(&self, instance_id: u32) -> Result<protocol::AppDocumentIdentity, ProgramFault> {
        let identity = match &self.backend {
            #[cfg(not(target_arch = "wasm32"))]
            ProgramBridgeBackend::Wasm { client, .. } => wasm_program_exchange::read_app_document_identity(client, instance_id).await?,
            #[cfg(target_arch = "wasm32")]
            ProgramBridgeBackend::Js(handle) => {
                let args = Array::new();
                args.push(&JsValue::from_f64(f64::from(instance_id)));
                let result = call_js(handle, "readAppDocumentIdentity", &args).await?;
                let json = result.as_string().ok_or_else(|| "document identity reply is not a JSON string".to_string())?;
                if json.len() > 4_096 {
                    return Err("document identity reply byte budget exceeded".into());
                }
                serde_json::from_str::<protocol::AppDocumentIdentity>(&json).map_err(|error| error.to_string())?
            }
        };
        if identity.app_instance_id != instance_id || identity.parent_document_id.as_ref().is_some_and(|id| !(1..=512).contains(&id.chars().count())) {
            return Err("document identity reply authority mismatch".into());
        }
        Ok(identity)
    }

    /// 📋 Resolves the checked export from this program's own mounted app declaration.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn declared_native_media_save(&self, app_id: &str, action_id: &str) -> Option<NativeMediaDeclaration> {
        let mut candidates = self.manifest.apps.iter().filter(|app| app.id == app_id);
        let app = candidates.next()?;
        if candidates.next().is_some() { return None; }
        NativeMediaDeclaration::for_app(app, action_id)
    }

    /// 💾 Streams one source-checked binary export to the selected native destination.
    #[cfg(not(target_arch = "wasm32"))]
    pub async fn save_native_media(
        &self, owner: &protocol::AppDocumentIdentity, declaration: &NativeMediaDeclaration, destination: &std::path::Path,
        cancelled: impl Fn() -> bool, progress: impl FnMut(u64),
    ) -> Result<NativeSaveOutcome, ProgramFault> {
        let ProgramBridgeBackend::Wasm { client, .. } = &self.backend;
        native_save::save_media(client, owner, declaration, None, destination, None, cancelled, progress).await
    }

    /// 📦️ Streams a declared natural output into one root entry in an atomic stored ZIP.
    #[cfg(not(target_arch = "wasm32"))]
    pub async fn save_native_media_zip(
        &self, owner: &protocol::AppDocumentIdentity, declaration: &NativeMediaDeclaration, destination: &std::path::Path,
        member: &str, cancelled: impl Fn() -> bool, progress: impl FnMut(u64),
    ) -> Result<NativeSaveOutcome, ProgramFault> {
        let ProgramBridgeBackend::Wasm { client, .. } = &self.backend;
        native_save::save_media(client, owner, declaration, None, destination, Some(member), cancelled, progress).await
    }

    /// 🎧️ Streams the exact revision and variant published by a mounted playback surface.
    #[cfg(not(target_arch = "wasm32"))]
    pub async fn save_selected_native_media(
        &self, owner: &protocol::AppDocumentIdentity, declaration: &NativeMediaDeclaration,
        selection: &ProgramMediaPlaybackResource, destination: &std::path::Path,
        cancelled: impl Fn() -> bool, progress: impl FnMut(u64),
    ) -> Result<NativeSaveOutcome, ProgramFault> {
        let ProgramBridgeBackend::Wasm { client, .. } = &self.backend;
        native_save::save_media(client, owner, declaration, Some(selection), destination, None, cancelled, progress).await
    }

    /// 📏 The largest natural file the format's import command admits, as the browser bridge reports it.
    #[cfg(target_arch = "wasm32")]
    pub async fn natural_file_maximum_bytes(&self, format_kind: &str) -> Result<usize, String> {
        let ProgramBridgeBackend::Js(handle) = &self.backend;
        let answer = call_js(handle, "naturalFileMaximumBytes", &Array::of1(&JsValue::from_str(format_kind))).await?;
        answer.as_f64().filter(|bytes| bytes.is_finite() && *bytes >= 0.0).map(|bytes| bytes as usize).ok_or_else(|| "naturalFileMaximumBytes returned no byte count".to_string())
    }

    /// 📥 Imports one picked natural file into a fresh instance through the browser bridge's typed media door.
    #[cfg(target_arch = "wasm32")]
    pub async fn import_natural_file(&self, instance_id: u32, format_kind: &str, bytes: &[u8]) -> Result<(), String> {
        let ProgramBridgeBackend::Js(handle) = &self.backend;
        let args = Array::new();
        args.push(&JsValue::from_f64(f64::from(instance_id)));
        args.push(&JsValue::from_str(format_kind));
        args.push(&js_sys::Uint8Array::from(bytes));
        call_js(handle, "importNaturalFile", &args).await.map(|_| ())
    }

    /// 📥 Imports natural binary input through the mounted program's typed media door.
    #[cfg(not(target_arch = "wasm32"))]
    pub async fn import_native_file(
        &self, instance: u32, declaration: &NativeMediaDeclaration, bytes: Vec<u8>,
    ) -> Result<(), String> {
        let ProgramBridgeBackend::Wasm { client, .. } = &self.backend;
        native_save::import_media(client, instance, declaration, bytes).await
    }

    /// 📂 Launches one fresh instance for the selected extent and streams its source after issuance.
    #[cfg(not(target_arch = "wasm32"))]
    pub async fn import_native_pdf_source(
        &self, app_id: &str, declaration: &NativeMediaDeclaration, source: impl std::io::Read + Send,
        extent: u32, cancel: &semio_framework_async::CancelToken, progress: impl FnMut(u64, u64),
        mut retain_instance: impl FnMut(u32),
    ) -> Result<Option<semio_framework::kernel::NaturalSourceWireAck>, String> {
        use semio_framework::kernel::{ActorInstanceOpenPurpose, NaturalSourcePrepare};
        if !self.native_generation_is_active() { return Err("native generation identity is unavailable".to_string()); }
        let declaration = declaration.natural_pdf_source().ok_or("Open File requires the mounted PDF declaration")?;
        let ProgramBridgeBackend::Wasm { client, wasm_path } = &self.backend;
        if cancel.is_cancelled_now() { return Ok(None); }
        let sequence = semio_renderer_wgpu_kernel_protocol::next_seq()?;
        let instance = client.create_app_with_purpose_and_generation(
            wasm_path, &self.plugin_id, app_id, self.app_document_schema(app_id), self.component_sha256.as_deref(),
            ActorInstanceOpenPurpose::NaturalSource { declaration: declaration.clone(), extent }, self.native_generation_lease.clone(),
        ).await.map_err(|error| error.to_string())?;
        if !semio_renderer_wgpu_kernel_pool::activate_operation_custody(instance, &self.native_identity, app_id) {
            client.destroy_app(instance);
            return Err("native operation activation is already owned".into());
        }
        retain_instance(instance);
        let prepare = NaturalSourcePrepare { instance_id: instance, seq: sequence, declaration, extent, action: None };
        super::native_natural_source::stream(prepare, source, |event, closing| async move {
            let request = client.exchange_original_media(instance, event);
            let outcome = if closing {
                request.await
            } else {
                match semio_framework_async::select2(cancel.cancelled(), request).await {
                    semio_framework_async::Either::Left(()) => return Err("natural-source.cancelled".to_owned()),
                    semio_framework_async::Either::Right(outcome) => outcome,
                }
            }.map_err(|error| error.to_string())?;
            wasm_program_exchange::observe_ephemeral(instance, &outcome.frames).await;
            Ok(outcome.command_ingress)
        }, || !cancel.is_cancelled_now(), progress).await
    }

    /// 📤 Delivers one selected source through the same active component and exact picker loan.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn deliver_original_media<'a, F: std::future::Future<Output = ()> + Send + 'a>(
        &'a self, request: &'a super::NativeOriginalMediaRequest,
        source: Result<Option<(impl std::io::Read + Send + 'a, String, &'static str, u64)>, String>,
        observe: impl Fn(Vec<Effect>) -> F + Clone + Send + 'a,
        current: impl Fn() -> bool + Send + Sync + 'a, progress: impl FnMut(u64, u64) + Send + 'a,
    ) -> impl std::future::Future<Output = Result<bool, String>> + Send + 'a {
        async move {
            let ProgramBridgeBackend::Wasm { client, .. } = &self.backend;
            let sequence = semio_renderer_wgpu_kernel_protocol::next_seq()?;
            let instance = request.instance_id();
            super::native_original_media::NativeOriginalMediaTransfer::run(
                request, sequence, source, move |event| {
                    let client = client.clone();
                    let observe = observe.clone();
                    async move {
                        let outcome = client.exchange_original_media(instance, event).await.map_err(|error| error.to_string())?;
                        wasm_program_exchange::observe_ephemeral(instance, &outcome.frames).await;
                        observe(outcome.effects).await;
                        Ok(outcome.command_ingress)
                    }
                }, current, progress,
            ).await
        }
    }

    pub async fn read_app_document_archive(&self, instance_id: u32) -> Result<protocol::DocumentArchivePack, ProgramFault> {
        #[cfg(any(test, feature = "testkit"))]
        if let Some(document) = self.fixture_document {
            return (document.archive)(instance_id).map_err(ProgramFault::from);
        }
        match &self.backend {
            #[cfg(not(target_arch = "wasm32"))]
            ProgramBridgeBackend::Wasm { client, .. } => wasm_program_exchange::read_app_document_archive(client, instance_id).await,
            #[cfg(target_arch = "wasm32")]
            ProgramBridgeBackend::Js(handle) => {
                let args = Array::new();
                args.push(&JsValue::from_f64(f64::from(instance_id)));
                let result = call_js(handle, "readAppDocumentArchive", &args).await?;
                let bytes = result.dyn_into::<js_sys::Uint8Array>().map_err(|_| "readAppDocumentArchive returned no byte archive".to_string())?.to_vec();
                protocol::decode_document_archive_bytes(&bytes).await.map_err(|error| ProgramFault::from(error.to_string()))
            }
        }
    }

    /// 📬 Sends one scoped folder record request on the native bounded event queue.
    #[cfg(not(target_arch = "wasm32"))]
    pub async fn exchange_folder_archive(
        &self, request: protocol::channel::archive_ingress::folder_archive_load::FolderArchiveLoadRequest<'_>,
    ) -> Result<protocol::channel::archive_ingress::folder_archive_load::FolderArchiveLoadReply, String> {
        #[cfg(any(test, feature = "testkit"))]
        if let Some(exchange) = self.fixture_document.and_then(|document| document.folder_exchange) { return exchange(request); }
        use protocol::channel::archive_ingress::folder_archive_load::FolderArchiveLoadReply as Reply;
        use semio_framework::kernel::{Event, FolderArchiveLoadEvent, MessageEndpoint, PluginInstanceId};
        let ProgramBridgeBackend::Wasm { client, .. } = &self.backend;
        let instance = request.key.instance.to_string();
        let payload = request.encode().ok_or("folder archive request exceeded its wire authority")?;
        let event = Event::FolderArchiveLoad(FolderArchiveLoadEvent { instance: request.key.instance, request: payload });
        let outcome = client.exchange_original_media(request.key.instance, event).await.map_err(|error| error.to_string())?;
        let mut answer = None;
        for effect in outcome.effects {
            if let Effect::SendMessage { target: MessageEndpoint::Shell { instance: target }, payload , .. } = effect {
                if !Reply::is_wire(&payload) { continue; }
                if target.0 != instance || answer.is_some() { return Err("folder archive reply changed its Shell instance".into()); }
                answer = Some(Reply::decode(request, &payload).ok_or("folder archive reply changed its operation")?);
            }
        }
        Ok(answer.unwrap_or(Reply::Pending))
    }

    /// 🧾 Drives the transferred archive through status, cancellation and acknowledgement.
    #[cfg(not(target_arch = "wasm32"))]
    pub async fn finish_paged_folder_archive(&self, instance: u32, operation: u64, cancelled: &impl Fn() -> bool, progress: &mut impl FnMut(&protocol::DocumentArchiveLoadStatus)) -> Result<protocol::DocumentArchiveLoadOutcome, ProgramFault> {
        #[cfg(any(test, feature = "testkit"))]
        if let Some(finish) = self.fixture_document.and_then(|document| document.folder_finish) { return finish(instance, operation, cancelled()).map_err(ProgramFault::from); }
        let ProgramBridgeBackend::Wasm { client, .. } = &self.backend;
        wasm_program_exchange::drive_archive_outcome(client, instance, protocol::DocumentArchiveLoadHost::admitted(operation), cancelled, progress).await.map(|(outcome, _)| outcome)
    }

    /// 🔎️ Checks whether a folder transfer reached the exact document operation owner.
    #[cfg(not(target_arch = "wasm32"))]
    pub async fn paged_folder_archive_present(&self, instance: u32, operation: u64) -> Result<bool, ProgramFault> {
        let ProgramBridgeBackend::Wasm { client, .. } = &self.backend;
        wasm_program_exchange::archive_operation_present(client, instance, operation).await
    }

    /// 📂️ Loads a bounded folder archive with an acknowledged terminal outcome.
    #[cfg(not(target_arch = "wasm32"))]
    pub async fn load_folder_archive(&self, instance: u32, archive: &protocol::DocumentArchivePack, cancelled: &impl Fn() -> bool, progress: &mut impl FnMut(&protocol::DocumentArchiveLoadStatus)) -> Result<protocol::DocumentArchiveLoadOutcome, ProgramFault> {
        #[cfg(any(test, feature = "testkit"))]
        if let Some(document) = self.fixture_document {
            if cancelled() { return Ok(protocol::DocumentArchiveLoadOutcome::Cancelled); }
            (document.load)(instance, archive).map_err(ProgramFault::from)?;
            return Ok(protocol::DocumentArchiveLoadOutcome::Ready);
        }
        let ProgramBridgeBackend::Wasm { client, .. } = &self.backend;
        wasm_program_exchange::drive_archive_outcome(client, instance, protocol::DocumentArchiveLoadHost::new(archive.clone()), cancelled, progress).await.map(|(outcome, _)| outcome)
    }

    pub async fn load_app_document_archive(&self, instance_id: u32, archive: &protocol::DocumentArchivePack) -> Result<(), ProgramFault> {
        #[cfg(any(test, feature = "testkit"))]
        if let Some(document) = self.fixture_document {
            return (document.load)(instance_id, archive).map_err(ProgramFault::from);
        }
        match &self.backend {
            #[cfg(not(target_arch = "wasm32"))]
            ProgramBridgeBackend::Wasm { client, .. } => wasm_program_exchange::load_app_document_archive(client, instance_id, archive).await,
            #[cfg(target_arch = "wasm32")]
            ProgramBridgeBackend::Js(handle) => {
                let bytes = protocol::encode_document_archive_bytes(archive).map_err(|error| error.to_string())?;
                call_js_bytes(handle, "loadAppDocumentArchive", instance_id, &[bytes.as_slice()]).await.map_err(ProgramFault::from)
            }
        }
    }

    pub async fn render(&self, instance_id: u32, surface_id: &str, body_key: &str, view_state: &ViewModel) -> Result<UiDocumentLease, ProgramFault> {
        self.render_with_document(instance_id, surface_id, body_key, view_state, None, None).await
    }

    pub async fn render_with_document(&self, instance_id: u32, surface_id: &str, body_key: &str, view_state: &ViewModel, document_dsl: Option<&str>, refresh_effects: Option<&mut Vec<Effect>>) -> Result<UiDocumentLease, ProgramFault> {
        let _latency = crate::frame_latency::FrameLatencyTimer::start(crate::frame_latency::latest_frame_authority(), crate::frame_latency::FrameLatencyStage::RetainedExchange, 1);
        #[cfg(any(test, feature = "testkit"))]
        if let Some(render) = self.fixture_render {
            return render(instance_id, surface_id, body_key, view_state, document_dsl, refresh_effects).map_err(ProgramFault::from);
        }
        match &self.backend {
            #[cfg(target_arch = "wasm32")]
            ProgramBridgeBackend::Js(handle) => render_with_document_js(handle, instance_id, surface_id, body_key, view_state, document_dsl, refresh_effects).await.map_err(ProgramFault::from),
            #[cfg(not(target_arch = "wasm32"))]
            ProgramBridgeBackend::Wasm { client, .. } => {
                let mut effects = Vec::new();
                let lease = wasm_program_exchange::render_with_document(client, instance_id, surface_id, body_key, view_state, document_dsl, Some(&mut effects)).await?;
                let lease = extension_splice::splice_native_extensions(lease, instance_id, view_state, Some(&mut effects)).await?;
                if let Some(sink) = refresh_effects {
                    sink.append(&mut effects);
                }
                Ok(lease)
            }
        }
    }

    /// 🧩️ Activates this extension program in the kernel beside the live instance `parent_instance` of plugin `parent_plugin` — no parent re-creation — and answers the extension's own instance id.
    #[cfg(not(target_arch = "wasm32"))]
    pub(super) async fn activate_extension_instance(&self, parent_instance: u32, parent_plugin: &str, capabilities: &[String]) -> Result<u32, ProgramFault> {
        let ProgramBridgeBackend::Wasm { client, wasm_path } = &self.backend;
        if !self.native_generation_is_active() { return Err(ProgramFault::from("native generation identity is unavailable".to_string())); }
        let activation = semio_renderer_wgpu_kernel_protocol::ExtensionActivation { parent_instance, parent_plugin: parent_plugin.to_string(), extension: semio_renderer_wgpu_kernel_protocol::ExtensionRecord::installed(&self.plugin_id, capabilities) };
        client.activate_extension_with_generation(wasm_path, activation, self.component_sha256.as_deref(), self.native_generation_lease.clone()).await
    }

    /// 🗑️ Begins retiring this extension's kernel instance (the ordinary app close).
    #[cfg(not(target_arch = "wasm32"))]
    pub(super) fn begin_retire_extension_instance(&self, instance: u32) -> Result<semio_renderer_wgpu_kernel_protocol::KernelCloseHandle, String> {
        let ProgramBridgeBackend::Wasm { client, .. } = &self.backend;
        client.begin_destroy_app(instance)
    }

    /// 🧩️ This program's own (non-splicing) render as the records and root id an extension host splices into its parent, with the effects the render raised; `None` when the render fails or publishes nothing.
    pub(super) async fn render_extension_records(&self, instance_id: u32, extension: &str, view_state: &ViewModel) -> Option<(Vec<ui_contract::UiNodeRecord>, u64, Vec<Effect>)> {
        match &self.backend {
            #[cfg(target_arch = "wasm32")]
            ProgramBridgeBackend::Js(handle) => {
                let (document, effects) = render_browser_document(handle, instance_id, extension, extension, view_state).await.ok()?;
                Some((document.nodes, document.root?, effects))
            }
            #[cfg(not(target_arch = "wasm32"))]
            ProgramBridgeBackend::Wasm { client, .. } => {
                let mut effects = Vec::new();
                let lease = wasm_program_exchange::render_with_document(client, instance_id, extension, extension, view_state, None, Some(&mut effects)).await.ok()?;
                let (header, nodes) = extension_splice::lease_records(&lease)?;
                Some((nodes, header.root.0, effects))
            }
        }
    }

    /// 🎬️ Publishes the instance's reserved `framework.section.engagements` surface through the
    /// canonical retained render route shared by native and browser guests. The caller owns the
    /// returned lease and must retire it after [`window_engagements_from_section`] reads it.
    pub async fn window_engagements_section(&self, instance_id: u32, view_state: &ViewModel) -> Result<UiDocumentLease, ProgramFault> {
        let body_key = semio_framework::UiRefreshSection::Engagements.body_key();
        self.render_with_document(instance_id, body_key, body_key, view_state, None, None).await
    }

    /// 📏️ Publishes the instance's reserved `framework.section.measures` surface — the ONE retained wire
    /// home window measures have on both backends: the guest's `plugin_render_section` carries
    /// `window_measures(view_state)` as canonical JSON in a paged-text carrier, exactly like the
    /// app-static catalogue. The caller owns the returned lease and retires it through its registry
    /// after [`window_measures_from_section`] has read it.
    pub async fn window_measures_section(&self, instance_id: u32, view_state: &ViewModel) -> Result<UiDocumentLease, ProgramFault> {
        let body_key = semio_framework::UiRefreshSection::Measures.body_key();
        self.render_with_document(instance_id, body_key, body_key, view_state, None, None).await
    }

    /// 🛠️ Publishes the instance's reserved `framework.section.tools` surface — the tool twin of
    /// {@link ProgramBridgeEntry::window_measures_section}, carrying `ArtifactApp::tool_measures`
    /// keyed by TOOL id (`🔌️plugin/🦀️.rs`'s `UiRefreshSection::Tools` arm). This is the reader React's
    /// `toolMeasuresByToolId` ref has had all along and this renderer had not, which is why
    /// `build_tool_panel_ui` could only render the tool's armed state. The caller owns the returned
    /// lease and retires it through its registry after {@link tool_measures_from_section} read it.
    pub async fn tool_measures_section(&self, instance_id: u32, view_state: &ViewModel) -> Result<UiDocumentLease, ProgramFault> {
        let body_key = semio_framework::UiRefreshSection::Tools.body_key();
        self.render_with_document(instance_id, body_key, body_key, view_state, None, None).await
    }

    /// ⚔️ This artifact's currently open conflicts — native-only for the same reason `read_history`
    /// is (the JS backend has no `exchange` door). React's twin is the `AppCommand::ReadConflicts`
    /// seed `🏛️ShellHost/🟦️.tsx` fires on session start/switch.
    #[cfg(not(target_arch = "wasm32"))]
    pub async fn read_conflicts(&self, instance_id: u32) -> Result<Vec<protocol::Conflict>, ProgramFault> {
        match &self.backend {
            ProgramBridgeBackend::Wasm { client, .. } => wasm_program_exchange::read_conflicts(client, instance_id).await,
            #[cfg(target_arch = "wasm32")]
            _ => Err("read_conflicts unavailable".into()),
        }
    }

    /// ⚔️ Accept or discard one open conflict, answering the roster that survives it — React's
    /// `dispatchResolveConflict`.
    #[cfg(not(target_arch = "wasm32"))]
    pub async fn resolve_conflict(&self, instance_id: u32, conflict_id: &str, accept: bool) -> Result<Vec<protocol::Conflict>, ProgramFault> {
        match &self.backend {
            ProgramBridgeBackend::Wasm { client, .. } => wasm_program_exchange::resolve_conflict(client, instance_id, conflict_id, accept).await,
            #[cfg(target_arch = "wasm32")]
            _ => Err("resolve_conflict unavailable".into()),
        }
    }

    pub async fn bind_document_backbone(&self, instance_id: u32, binding_generation: u64, uri: &str) -> Result<Vec<Effect>, ProgramFault> {
        match &self.backend {
            #[cfg(not(target_arch = "wasm32"))]
            ProgramBridgeBackend::Wasm { client, .. } => wasm_program_exchange::bind_document_backbone(client, instance_id, binding_generation, uri).await,
            #[cfg(target_arch = "wasm32")]
            ProgramBridgeBackend::Js(handle) => document_backbone_js(handle, instance_id, "bind", binding_generation, uri).await.map_err(ProgramFault::from),
        }
    }

    pub async fn retire_document_backbone(&self, instance_id: u32, binding_generation: u64, uri: &str) -> Result<Vec<Effect>, ProgramFault> {
        match &self.backend {
            #[cfg(not(target_arch = "wasm32"))]
            ProgramBridgeBackend::Wasm { client, .. } => wasm_program_exchange::retire_document_backbone(client, instance_id, binding_generation, uri).await,
            #[cfg(target_arch = "wasm32")]
            ProgramBridgeBackend::Js(handle) => document_backbone_js(handle, instance_id, "retire", binding_generation, uri).await.map_err(ProgramFault::from),
        }
    }

    pub async fn receive_document_backbone(&self, instance_id: u32, uri: &str, payload: Vec<u8>) -> Result<Vec<Effect>, ProgramFault> {
        match &self.backend {
            #[cfg(not(target_arch = "wasm32"))]
            ProgramBridgeBackend::Wasm { client, .. } => wasm_program_exchange::receive_document_backbone(client, instance_id, uri, payload).await,
            #[cfg(target_arch = "wasm32")]
            ProgramBridgeBackend::Js(handle) => receive_document_backbone_js(handle, instance_id, uri, &payload).await.map_err(ProgramFault::from),
        }
    }

    /// 👥️ The ephemeral state this instance's guest last published on a command turn — what the presence
    /// heartbeat carries as the peer's app presence pack, interaction and tool run (React's
    /// `ephemeralSnapshot`). `None` until the guest answered its first command.
    pub fn ephemeral_snapshot(&self, instance_id: u32) -> Option<ProgramEphemeralSnapshot> {
        match &self.backend {
            #[cfg(not(target_arch = "wasm32"))]
            ProgramBridgeBackend::Wasm { .. } => wasm_program_exchange::ephemeral_snapshot(instance_id),
            #[cfg(target_arch = "wasm32")]
            ProgramBridgeBackend::Js(_) => browser_ephemeral::snapshot(instance_id),
        }
    }

    /// 🤝️ Runs one phase of a gateway transaction on `instance_id` and answers its complete turn.
    #[cfg(not(target_arch = "wasm32"))]
    #[allow(clippy::too_many_arguments)]
    pub async fn transaction_turn(&self, instance_id: u32, txn: &str, phase: TransactionPhase, prepared_ops: Vec<Vec<u8>>, origin: Vec<u8>, prepared_child_ops: Vec<u8>) -> Result<TransactionTurn, ProgramFault> {
        match &self.backend {
            ProgramBridgeBackend::Wasm { client, .. } => semio_renderer_wgpu_program_exchange::native_transaction::transaction_turn(client, instance_id, txn, phase, prepared_ops, origin, prepared_child_ops).await,
        }
    }

    /// 🏁️ What this instance's guest published between two host calls since the last take — typed-operation completions
    /// and UI-progress frames, React's `subscribeOperationCompletions` and `subscribeOperationProgress` lanes. The
    /// browser takes them off the JS bridge's queue (`takeOperationPublications`); natively they are what the kernel
    /// pool's background operations published.
    #[cfg(target_arch = "wasm32")]
    pub(super) fn take_js_settlements(&self, instance_id: u32) -> (Vec<((u64, u64), Option<semio_framework::Fault>)>, bool) {
        let ProgramBridgeBackend::Js(handle) = &self.backend;
        let Some(take) = Reflect::get(handle.as_ref(), &JsValue::from_str("takeOperationSettlements")).ok().and_then(|value| value.dyn_into::<Function>().ok()) else { return (Vec::new(), true) };
        let Some(json) = take.call1(handle.as_ref(), &JsValue::from_f64(instance_id as f64)).ok().and_then(|value| value.as_string()) else { return (Vec::new(), true) };
        let Ok(batch) = serde_json::from_str::<serde_json::Value>(&json) else { return (Vec::new(), true) };
        let Some(rows) = batch.get("receipts").and_then(|value| value.as_array()) else { return (Vec::new(), true) };
        let mut overflow = batch.get("overflow").and_then(|value| value.as_bool()).unwrap_or(true);
        let mut settled = Vec::new();
        for row in rows {
            let parsed = (|| {
            let operation = row.get("operation")?.as_str()?.parse().ok()?;
            let generation = row.get("generation")?.as_str()?.parse().ok()?;
            let status = row.get("status")?.as_str()?;
            let fault = match status {
                "succeeded" => None,
                "cancelled" => Some(semio_framework::Fault::new(semio_framework::FaultOrigin::Framework, "interactive-job.cancelled", "The operation was cancelled")),
                "faulted" => Some(semio_framework::Fault::new(semio_framework::FaultOrigin::Framework, semio_framework::FaultCode::new(row.get("code").and_then(|value| value.as_str()).unwrap_or("interactive-job.publication-refused")), row.get("message").and_then(|value| value.as_str()).unwrap_or("The operation was refused during publication"))),
                _ => Some(semio_framework::Fault::new(semio_framework::FaultOrigin::Framework, "interactive-job.unconfirmed-terminal", "The operation\x27s terminal result could not be confirmed")),
            };
            Some(((operation, generation), fault))
            })();
            if let Some(value) = parsed { settled.push(value); } else { overflow = true; }
        }
        (settled, overflow)
    }

    /// 📨 Begins a bounded current-byte query with its full turn retained in the pool publication barrier.
    /// The returned fallback outcome remains owned by the caller if pool custody cannot be completed.
    #[cfg(not(target_arch = "wasm32"))]
    pub async fn begin_native_current_byte_query(&self, instance_id: u32, payload: &str) -> Result<(crate::native_query_replies::NativeQueryWait, ExchangeOutcome), ProgramFault> {
        if payload != "identity" && (payload.len() > 87 || !payload.starts_with("semio-blob:")) { return Err("native-query.invalid-payload".into()); }
        let (req, wait) = crate::native_query_replies::reserve(&self.plugin_id, instance_id).map_err(ProgramFault::from)?;
        let event = semio_framework::kernel::Event::Request { req, from: semio_framework::kernel::MessageEndpoint::Shell { instance: semio_framework::kernel::PluginInstanceId(instance_id.to_string()) }, capability: "current-byte-reference-v1".into(), payload: payload.as_bytes().to_vec() };
        let ProgramBridgeBackend::Wasm { client, .. } = &self.backend;
        match client.exchange_current_byte_query_published(instance_id, event).await? {
            Some(outcome) => Ok((wait, outcome)),
            None => {
                crate::native_query_replies::discard_declined(&self.plugin_id, instance_id, req, &wait);
                Err("kernel: query publication was not admitted".into())
            }
        }
    }

    /// 🪪️ Queries only the current actor of an admitted range after its background drain returns.
    #[cfg(not(target_arch = "wasm32"))]
    pub async fn begin_native_operation_byte_query(&self, range: &semio_renderer_wgpu_kernel_pool::NativeRangeLease, payload: &str,
        document: crate::native_query_replies::NativeQueryDocument<'_>,
    ) -> Result<Option<(crate::native_query_replies::NativeQueryWait, ExchangeOutcome)>, ProgramFault> {
        let packet = range.packet();
        let (instance_id, operation, generation) = (packet.instance(), packet.operation(), packet.generation());
        if !range.actor_returned() { return Err("native-query.original-actor-pending".into()); }
        if !range.fence().ready_for(instance_id) { return Err("native-query.background-checkout-pending".into()); }
        if !crate::native_query_replies::operation_query_payload(packet.url(), payload) {
            return Err("native-query.invalid-effect-or-payload".into());
        }
        if !self.owns_native_custody_witness(packet.witness(), instance_id, operation, generation) || !document.matches(packet.witness()) {
            return Err("native-query.document-changed".into());
        }
        let witness = self.capture_native_operation(instance_id, document.app_id, operation, generation)
            .ok_or_else(|| ProgramFault::from("native-query.invalid-owner"))?;
        let (req, wait) = match crate::native_query_replies::reserve(&self.plugin_id, instance_id) {
            Ok(held) => held,
            Err("native-query.owner-busy") => return Ok(None),
            Err(error) => return Err(ProgramFault::from(error)),
        };
        if !crate::native_query_replies::bind_operation_scope(&self.plugin_id, instance_id, req, &wait, self, witness, operation, generation) {
            crate::native_query_replies::discard_declined(&self.plugin_id, instance_id, req, &wait);
            return Err("native-query.invalid-owner".into());
        }
        let event = semio_framework::kernel::Event::Request { req, from: semio_framework::kernel::MessageEndpoint::Shell { instance: semio_framework::kernel::PluginInstanceId(instance_id.to_string()) }, capability: "current-byte-reference-v1".into(), payload: payload.as_bytes().to_vec() };
        let ProgramBridgeBackend::Wasm { client, .. } = &self.backend;
        match client.exchange_current_byte_query_published(instance_id, event).await? {
            Some(outcome) => Ok(Some((wait, outcome))),
            None => {
                crate::native_query_replies::discard_declined(&self.plugin_id, instance_id, req, &wait);
                Ok(None)
            }
        }
    }

    /// 🧾 Awaits an actor-issued membership receipt for the exact live lease.
    #[cfg(not(target_arch = "wasm32"))]
    pub async fn read_native_range_membership_receipt(&self, range: &crate::NativeRangeLease, document: crate::native_query_replies::NativeQueryDocument<'_>, expected: Option<crate::NativeCurrentByteIdentity>) -> Result<Option<NativeRangeMembershipReceipt>, ProgramFault> {
        let identity = self.read_native_range_membership(range, document, expected).await?;
        Ok(identity.filter(|_| range.actor_returned() && range.fence().ready_for(range.packet().instance())).map(|identity| NativeRangeMembershipReceipt { lease: range.identity(), identity, body: None }))
    }

    /// 🧾 Revalidates the actor after a complete-body challenge for this exact lease.
    #[cfg(not(target_arch = "wasm32"))]
    pub async fn read_native_range_body_membership_receipt(&self, range: &crate::NativeRangeLease, document: crate::native_query_replies::NativeQueryDocument<'_>, expected: crate::NativeCurrentByteIdentity, challenge: NativeRangeBodyChallenge) -> Result<Option<NativeRangeMembershipReceipt>, ProgramFault> {
        if challenge.lease != range.identity() || !range.actor_returned() || !range.fence().ready_for(range.packet().instance()) { return Ok(None); }
        let identity = self.read_native_range_membership(range, document, Some(expected)).await?;
        Ok(identity.filter(|_| challenge.lease == range.identity() && range.actor_returned() && range.fence().ready_for(range.packet().instance()))
            .map(|identity| NativeRangeMembershipReceipt { lease: challenge.lease, identity, body: Some(challenge.body) }))
    }

    /// 🔗️ Awaits the actor's exact membership reply through ordinary Shell publication.
    #[cfg(not(target_arch = "wasm32"))]
    pub async fn read_native_range_membership(&self, range: &crate::NativeRangeLease, document: crate::native_query_replies::NativeQueryDocument<'_>,
        expected: Option<crate::NativeCurrentByteIdentity>,
    ) -> Result<Option<crate::NativeCurrentByteIdentity>, ProgramFault> {
        let packet = range.packet();
        let Some((wait, _)) = self.begin_native_operation_byte_query(range, packet.url(), document).await? else { return Ok(None); };
        let answer = match wait.await.map_err(ProgramFault::from)? {
            semio_framework::kernel::RequestOutcome::Ok(bytes) => bytes,
            semio_framework::kernel::RequestOutcome::Err(_) => return Err("native-query.range-membership-refused".into()),
        };
        let (identity, _) = crate::NativeCurrentByteIdentity::capture_owned(packet.url(), packet.revision(), &answer).map_err(ProgramFault::from)?;
        if expected.is_some_and(|expected| identity != expected) {
            return Err("native-query.document-changed".into());
        }
        Ok(Some(identity))
    }

    /// 📥️ Submits a current-byte query only after binding its reserved request to the exact retained terminal.
    #[cfg(not(target_arch = "wasm32"))]
    pub async fn begin_native_retained_byte_query(&self, instance_id: u32, payload: &str, handoff: &std::sync::Arc<semio_renderer_wgpu_kernel_pool::RetainedTerminalPage>) -> Result<(crate::native_query_replies::NativeQueryWait, ExchangeOutcome), ProgramFault> {
        if !self.owns_native_retained_handoff(instance_id, handoff) { return Err("native-query.invalid-owner".into()); }
        let plan = semio_renderer_wgpu_native_archive::retained_byte_plan::RetainedBytePlan::parse(handoff.page().bytes()).map_err(ProgramFault::from)?;
        if payload != "identity" && payload != plan.url() { return Err("native-query.invalid-payload".into()); }
        let (req, wait) = crate::native_query_replies::reserve(&self.plugin_id, instance_id).map_err(ProgramFault::from)?;
        if !crate::native_query_replies::bind_retained_scope(&self.plugin_id, instance_id, req, &wait, self, std::sync::Arc::clone(handoff)) {
            crate::native_query_replies::discard_declined(&self.plugin_id, instance_id, req, &wait);
            return Err("native-query.invalid-owner".into());
        }
        let event = semio_framework::kernel::Event::Request { req, from: semio_framework::kernel::MessageEndpoint::Shell { instance: semio_framework::kernel::PluginInstanceId(instance_id.to_string()) }, capability: "current-byte-reference-v1".into(), payload: payload.as_bytes().to_vec() };
        let ProgramBridgeBackend::Wasm { client, .. } = &self.backend;
        match client.exchange_current_byte_query_published(instance_id, event).await? {
            Some(outcome) => Ok((wait, outcome)),
            None => {
                crate::native_query_replies::discard_declined(&self.plugin_id, instance_id, req, &wait);
                Err("kernel: query publication was not admitted".into())
            }
        }
    }

    /// 🧾 Checks typed result pages before releasing their ordered publication.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn accepts_native_query_typed(&self, instance_id: u32, outcome: &ExchangeOutcome) -> bool {
        semio_renderer_wgpu_program_exchange::native_settlements::accepts(instance_id, &outcome.typed_results)
    }

    /// 📬 Applies checked result pages after their publication commits.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn observe_native_query_typed(&self, instance_id: u32, pages: &[semio_renderer_wgpu_kernel_protocol::TypedOperationResultPage]) {
        semio_renderer_wgpu_program_exchange::native_settlements::observe(instance_id, pages);
    }

    /// 📬 Takes the pool-owned query outcome without releasing subsequent publications.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn take_native_query_publication(&self, instance_id: u32) -> Option<crate::NativeQueryPublication> {
        let ProgramBridgeBackend::Wasm { client, .. } = &self.backend;
        client.take_current_byte_query_publication(instance_id)
    }

    /// 🎫️ Returns an intact query lease only when its answer belongs to the bound live operation.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn authenticate_native_query_publication(&self, mut lease: crate::NativeQueryPublication, range: &semio_renderer_wgpu_kernel_pool::NativeRangeLease, document: crate::native_query_replies::NativeQueryDocument<'_>) -> Result<crate::NativeQueryPublication, crate::NativeQueryPublication> {
        let packet = range.packet();
        let (instance, operation, generation) = (packet.instance(), packet.operation(), packet.generation());
        let allowed = range.actor_returned() && range.fence().ready_for(instance) && lease.owns_instance(instance) && self.owns_native_custody_witness(packet.witness(), instance, operation, generation) && document.matches(packet.witness()) && lease.outcome_mut().is_some_and(|result| result.as_ref().is_ok_and(|outcome| outcome.frames.is_empty() && outcome.surfaces.is_empty() && matches!(outcome.command_ingress, semio_framework::kernel::CommandIngressStatus::Idle) && self.accepts_native_query_typed(instance, outcome) && crate::native_query_replies::exact_owned_response(&self.plugin_id, instance, &outcome.effects, self, operation, generation, document)));
        if allowed { Ok(lease) } else { Err(lease) }
    }

    /// 🪪️ Captures only an issued operation on this exact mounted bridge and app.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn capture_native_operation(&self, instance_id: u32, app_id: &str, operation: u64, generation: u64) -> Option<NativeOperationWitness> {
        if !self.native_generation_is_active() { return None; }
        let captured = semio_renderer_wgpu_kernel_pool::capture_operation_witness(instance_id, &self.native_identity, app_id, operation, generation)?;
        let witness = NativeOperationWitness { program: self.clone(), operation: captured };
        self.owns_native_operation_witness(&witness, instance_id, operation, generation).then_some(witness)
    }

    /// 🎯️ Revalidates a captured operation against this exact mounted bridge.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn owns_native_operation_witness(&self, witness: &NativeOperationWitness, instance: u32, operation: u64, generation: u64) -> bool {
        self.native_generation_is_active() && witness.program.native_generation_is_active() && witness.operation.matches(instance, &self.native_identity, operation, generation)
    }

    /// 🎫️ Rechecks an exact retained terminal page against this mounted activation.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn owns_native_retained_handoff(&self, instance: u32, handoff: &semio_renderer_wgpu_kernel_pool::RetainedTerminalPage) -> bool {
        handoff.page().lane == 9 && handoff.page().token.receiver == instance && self.has_native_generation_lease() && self.native_generation_is_active()
            && handoff.matches(&self.native_identity)
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn owns_native_custody_witness(&self, witness: &semio_renderer_wgpu_kernel_pool::OperationWitness, instance: u32, operation: u64, generation: u64) -> bool {
        self.native_generation_is_active() && witness.matches(instance, &self.native_identity, operation, generation)
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn has_live_native_window(&self, instance: u32, app: &str, window: &str, witness: &crate::NativeWindowWitness) -> bool {
        witness.matches(&self.plugin_id, instance, app, window)
            && self.has_native_generation_lease()
            && self.native_generation_is_active()
            && semio_renderer_wgpu_kernel_pool::owns_operation_activation(instance, &self.native_identity)
    }

    /// 🪟️ Binds native picker eligibility to an admitted component and mounted window.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn capture_native_picker_owner(&self, instance: u32, app: &str, window: &str, witness: crate::NativeWindowWitness) -> Option<NativePickerOwner> {
        let owner = NativePickerOwner { program: self.clone(), instance, app: app.to_owned(), window: window.to_owned(), witness };
        owner.is_live().then_some(owner)
    }

    /// 🎫️ Keeps the native Shell drain ahead of a current-document query.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn begin_native_background_checkout(&self, instance_id: u32) -> Option<semio_renderer_wgpu_kernel_pool::BackgroundCheckout> {
        #[cfg(any(test, feature = "testkit"))]
        if self.fixture_publications.is_some() { return semio_renderer_wgpu_kernel_pool::begin_background_checkout(instance_id); }
        if !semio_renderer_wgpu_kernel_pool::owns_operation_activation(instance_id, &self.native_identity) { return None; }
        semio_renderer_wgpu_kernel_pool::begin_background_checkout(instance_id)
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub fn take_native_operation_publications(&self, instance_id: u32, checkout: &semio_renderer_wgpu_kernel_pool::BackgroundCheckout) -> Vec<OperationPublication> {
        #[cfg(any(test, feature = "testkit"))]
        if let Some(publications) = self.fixture_publications { return publications(instance_id); }
        if !semio_renderer_wgpu_kernel_pool::owns_operation_activation(instance_id, &self.native_identity) { return Vec::new(); }
        let ProgramBridgeBackend::Wasm { client, .. } = &self.backend;
        wasm_program_exchange::take_published_operations(client, instance_id, checkout)
            .into_iter()
            .map(|mut operation| {
                if operation.resync || operation.fault.is_some() { crate::native_query_replies::fail_owner(&self.plugin_id, instance_id); }
                crate::native_query_replies::route(&self.plugin_id, instance_id, &mut operation.requested_effects);
                OperationPublication {
                    completed: operation.completed, operation: operation.operation, ui_scope: operation.ui_scope,
                    history_patch: operation.history_patch, fault: operation.fault, resync: operation.resync,
                    requested_effects: operation.requested_effects,
                    retained_handoffs: operation.retained_handoffs.into_iter().filter(|handoff| self.owns_native_retained_handoff(instance_id, handoff)).collect(),
                }
            })
            .collect()
    }

    #[cfg(target_arch = "wasm32")]
    pub fn take_operation_publications(&self, instance_id: u32) -> Vec<OperationPublication> {
        #[cfg(any(test, feature = "testkit"))]
        if let Some(publications) = self.fixture_publications { return publications(instance_id); }
        let ProgramBridgeBackend::Js(handle) = &self.backend;
        take_operation_publications_js(handle, instance_id)
    }

    pub async fn apply_mutations(&self, instance_id: u32, operations: &[u8]) -> Result<(), ProgramFault> {
        match &self.backend {
            #[cfg(not(target_arch = "wasm32"))]
            ProgramBridgeBackend::Wasm { client, .. } => wasm_program_exchange::apply_mutations(client, instance_id, operations).await,
            #[cfg(target_arch = "wasm32")]
            ProgramBridgeBackend::Js(handle) => call_js_bytes(handle, "applyMutations", instance_id, &[operations]).await.map_err(ProgramFault::from),
        }
    }

    /// 👥️ Native twin of the browser host's `AppChannelClient.pushPresence` (contract-freeze §C7.6).
    #[cfg(not(target_arch = "wasm32"))]
    pub async fn push_presence(&self, instance_id: u32, own_color: Option<u8>, peers: &[protocol::PresencePeer]) -> Result<(), ProgramFault> {
        match &self.backend {
            ProgramBridgeBackend::Wasm { client, .. } => wasm_program_exchange::push_presence(client, instance_id, own_color, peers).await,
            #[cfg(target_arch = "wasm32")]
            _ => Err("push_presence unavailable".into()),
        }
    }

    /// 🧾️ ticket §C5 — full history snapshot for an instance: the native exchange's `ReadHistory`
    /// (`wasm_program_exchange::read_history`), and on the browser build the JS bridge's `readHistory`, the same
    /// command through the guest's `AppChannelClient` — what a restored document archive re-reads its rows and head from.
    pub async fn read_history(&self, instance_id: u32) -> Result<semio_framework::kernel::HistoryPatch, ProgramFault> {
        #[cfg(any(test, feature = "testkit"))]
        if let Some(document) = self.fixture_document {
            return (document.history)(instance_id).map_err(ProgramFault::from);
        }
        match &self.backend {
            #[cfg(not(target_arch = "wasm32"))]
            ProgramBridgeBackend::Wasm { client, .. } => wasm_program_exchange::read_history(client, instance_id).await,
            #[cfg(target_arch = "wasm32")]
            ProgramBridgeBackend::Js(handle) => {
                let args = Array::new();
                args.push(&JsValue::from_f64(f64::from(instance_id)));
                let text = call_js(handle, "readHistory", &args).await?.as_string().ok_or_else(|| "readHistory answered no JSON".to_string())?;
                semio_framework_pack_json::from_json_str::<semio_framework::kernel::HistoryPatch>(&text, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| ProgramFault::from(error.to_string()))
            }
        }
    }
}

/// 🛠️ Reads a published [`ProgramBridgeEntry::tool_measures_section`] document back into the
/// per-TOOL measure trees the guest authored — same paged-text carrier and same canonical JSON as
/// {@link window_measures_from_section}, keyed by tool id instead of window instance id.
pub fn tool_measures_from_section(document: &UiDocumentLease) -> Result<HashMap<String, Vec<WindowMeasure>>, String> {
    let payload = document.read_paged_text().map_err(|error| format!("tool measures section unreadable: {error:?}"))?;
    serde_json::from_str(&payload).map_err(|error| format!("tool measures section parse: {error}"))
}

/// 📏️ Reads a published [`ProgramBridgeEntry::window_measures_section`] document back into the
/// per-window-instance measure trees the guest authored.
///
/// See `🧑‍🎨engine/🧫️fixtures/📏️window-measures/🔣️.json`.
pub fn window_measures_from_section(document: &UiDocumentLease) -> Result<HashMap<String, Vec<WindowMeasure>>, String> {
    let payload = document.read_paged_text().map_err(|error| format!("window measures section unreadable: {error:?}"))?;
    serde_json::from_str(&payload).map_err(|error| format!("window measures section parse: {error}"))
}

/// 🎬️ Reads the canonical per-window engagement map from its reserved retained section.
///
/// See `🧑‍🎨engine/🧫️fixtures/🎬️window-engagements/🔣️.json`.
pub fn window_engagements_from_section(document: &UiDocumentLease) -> Result<HashMap<String, WindowEngagement>, String> {
    let payload = document.read_paged_text().map_err(|error| format!("window engagements section unreadable: {error:?}"))?;
    serde_json::from_str(&payload).map_err(|error| format!("window engagements section parse: {error}"))
}


