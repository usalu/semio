//! 🔀️ Route resolution, component sources, the routing channel, the shell-routed channel and the closed channel set.

#[cfg(not(target_arch = "wasm32"))]
use std::collections::HashMap;
#[cfg(not(target_arch = "wasm32"))]
use std::path::PathBuf;
#[cfg(not(target_arch = "wasm32"))]
use std::sync::Mutex;
use semio_framework_dispatch_macros::dyn_enum_close;
use std::sync::Arc;
use semio_os_mcp_hub_remote::remote;
use semio_os_mcp_port::__semio_dispatch_ArtifactChannel;
use crate::hub_relay::{HubRelay, SessionDocumentPair};
use semio_os_mcp_capabilities::core_capabilities::catalog_from_descriptors;
use semio_os_mcp_catalog::catalog::Catalog;
use semio_os_mcp_foundation::clock::now_ms;
use semio_os_mcp_foundation::errors::GatewayError;
use semio_os_mcp_hub_remote::remote::{AuthorizedCatalogSnapshot, HubRemoteBinding};
use semio_os_mcp_port::channel_port::{HUB_REPLACEMENT_FAULT_CODE, HUB_REPLACEMENT_REMEDY, ViewRequest, ActivationScope, ActionTarget, AppCommand, AppFrame, ArtifactChannel, Fault, UnboundArtifactChannel};
use semio_os_mcp_shell_channel::shell_channel::{ChannelKind, SessionChannelBinding, ShellArtifactChannel};
#[cfg(not(target_arch = "wasm32"))]
use crate::hub_relay::{GuestChoice, HUB_RELAY_ACK_WAIT_MS, HubInboundDelivery, carries_hub_inbound, commits_with_nothing_relayed, hub_edit_refusal, hub_link_tick, plan_hub_inbound, route_session_artifact};
#[cfg(not(target_arch = "wasm32"))]
use semio_os_mcp_catalog::catalog::CapabilityOwner;
#[cfg(not(target_arch = "wasm32"))]
use semio_os_mcp_catalog::plugin_paths_and_descriptor::{find_plugin_entry, load_plugin_model_descriptor, load_plugin_registry, resolve_plugin_wasm_path};
#[cfg(not(target_arch = "wasm32"))]
use semio_os_mcp_foundation::errors::GatewayErrorCode;
#[cfg(not(target_arch = "wasm32"))]
use semio_os_mcp_hub_remote::remote::NativeHubBindingDriver;
#[cfg(not(target_arch = "wasm32"))]
use semio_os_mcp_plugin_runtime::compiled_components::{ComponentBytes, activation_fault, scoped_compiled_component, shared_plugin_runtime};
#[cfg(not(target_arch = "wasm32"))]
use semio_os_mcp_plugin_runtime::artifact_app_frames::keeps_history;
#[cfg(not(target_arch = "wasm32"))]
use semio_os_mcp_plugin_runtime::plugin_artifact_channel::PluginArtifactChannel;
#[cfg(not(target_arch = "wasm32"))]
use semio_os_mcp_plugin_runtime::plugin_artifact_channel::extension_router::ExtensionActors;
#[cfg(not(target_arch = "wasm32"))]
use semio_framework::kernel::RequestId;
#[cfg(not(target_arch = "wasm32"))]
use semio_framework::kernel::extension_routing::{ExtensionAnswer, ExtensionRoute, ExtensionTarget};
#[cfg(not(target_arch = "wasm32"))]
use semio_os_mcp_port::channel_port::{ACTIVATION_CANCELLED_FAULT_CODE, ActivationPhase, model_missing_fault};
#[cfg(any(test, feature = "testkit"))]
use semio_os_mcp_port::channel_port::MockArtifactChannel;

//#region 🔖️Routing

/// 🧭️ `plugin_id` for every catalog entry `CapabilityOwner::Plugin{..}` names, deduplicated and See [design notes](README.md).
#[cfg(not(target_arch = "wasm32"))]
pub fn distinct_plugin_ids(catalog: &Catalog) -> Vec<String> {
    let set: std::collections::BTreeSet<String> = catalog.entries.iter().filter_map(|entry| match &entry.owner { CapabilityOwner::Plugin { plugin_id, .. } => Some(plugin_id.clone()), _ => None }).collect();
    set.into_iter().collect()
}

/// 🪪️ One guest the headless lane routes to: one app of one plugin. A plugin declares several apps
/// when it owns several artifact kinds (`block`: 2d/3d/5d, `wfc`: bitmap/grid2d/grid3d/…), and a
/// guest instance hosts exactly one app, so a verb of `s.block.block3d@1/*#editor` must reach an
/// instance of THAT app. `app_id: None` is a plugin-scope capability (no app of its own), which
/// runs on the plugin's first editor app.
#[cfg(not(target_arch = "wasm32"))]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AppRoute {
    pub plugin_id: String,
    pub app_id: Option<String>,
}

/// 🧭️ Every route the catalog's plugin capabilities name plus each plugin's own default route,
/// deduplicated and sorted — the stable, catalog-derived NUMBERING [`route_slot`]/[`route_for_slot`]
/// encode `instance` with: a capability-less command (`ReadHistory`, `TransactionCommit`) must decode
/// its route from `instance` alone.
#[cfg(not(target_arch = "wasm32"))]
pub fn distinct_routes(catalog: &Catalog) -> Vec<AppRoute> {
    let set: std::collections::BTreeSet<AppRoute> = catalog
        .entries
        .iter()
        .filter_map(|entry| match &entry.owner {
            CapabilityOwner::Plugin { plugin_id, app_id, .. } => Some([AppRoute { plugin_id: plugin_id.clone(), app_id: None }, AppRoute { plugin_id: plugin_id.clone(), app_id: app_id.clone() }]),
            _ => None,
        })
        .flatten()
        .collect();
    set.into_iter().collect()
}

/// 🔢️ The slot of `plugin_id`'s default route (its first editor app).
#[cfg(not(target_arch = "wasm32"))]
pub fn plugin_instance_slot(catalog: &Catalog, plugin_id: &str) -> Option<u32> {
    route_slot(catalog, &AppRoute { plugin_id: plugin_id.to_string(), app_id: None })
}

/// 🥇️ The slot of the first route, and the slot every capability-less call falls back to: guest instance ids start at [`PluginArtifactChannel::FIRST_GUEST_INSTANCE`], because a guest refuses instance 0 in its live cleanup.
#[cfg(not(target_arch = "wasm32"))]
pub const FIRST_ROUTE_SLOT: u32 = PluginArtifactChannel::FIRST_GUEST_INSTANCE;
#[cfg(target_arch = "wasm32")]
pub const FIRST_ROUTE_SLOT: u32 = 1;

/// 🔢️ `route`'s position in [`distinct_routes`] counted from [`FIRST_ROUTE_SLOT`] — the `instance` every command of one call's sequence
/// carries, so it decodes back to the same app via [`route_for_slot`] with no shared mutable state.
#[cfg(not(target_arch = "wasm32"))]
fn route_slot(catalog: &Catalog, route: &AppRoute) -> Option<u32> {
    distinct_routes(catalog).iter().position(|candidate| candidate == route).map(|index| FIRST_ROUTE_SLOT + index as u32)
}

/// 🔢️ The instance slot of one bound artifact's own app.
#[cfg(not(target_arch = "wasm32"))]
pub fn app_instance_slot(catalog: &Catalog, plugin_id: &str, app_id: &str) -> Option<u32> {
    route_slot(catalog, &AppRoute { plugin_id: plugin_id.to_string(), app_id: Some(app_id.to_string()) })
}

/// 🎯️ The `instance` slot any caller must pass to [`ActionAdapter::prepare`]/[`ActionAdapter::invoke`] See [design notes](README.md).
#[cfg(not(target_arch = "wasm32"))]
pub fn capability_instance_slot(catalog: &Catalog, capability_id: &str) -> Option<u32> {
    route_slot(catalog, &resolve_route_for_capability_in(catalog, capability_id).ok()?)
}

/// 🔢️ The inverse of [`route_slot`] — what [`RoutingArtifactChannel::exchange`] decodes an
/// `instance` back into for any `AppCommand` that carries no capability id of its own.
#[cfg(not(target_arch = "wasm32"))]
pub fn route_for_slot(catalog: &Catalog, instance: u32) -> Option<AppRoute> {
    distinct_routes(catalog).into_iter().nth(instance.checked_sub(FIRST_ROUTE_SLOT)? as usize)
}

/// 🏛️ Whether the catalog entry `capability_id` is owned by the framework layer every plugin guest embeds.
#[cfg(not(target_arch = "wasm32"))]
fn is_framework_capability(catalog: &Catalog, capability_id: &str) -> bool {
    catalog.get(capability_id).is_some_and(|capability| matches!(capability.owner, CapabilityOwner::Framework))
}

/// 🛂️ Whether the guest selected on `route` may run `capability_id`: every verb its app publishes — a framework verb, a
/// verb of the plugin the catalog does not list, or a catalog capability that route owns.
#[cfg(not(target_arch = "wasm32"))]
pub fn admit_target_run(catalog: &Catalog, route: &AppRoute, capability_id: &str) -> Result<(), Fault> {
    if capability_id.starts_with("framework.") || is_framework_capability(catalog, capability_id) {
        return Ok(());
    }
    if catalog.get(capability_id).is_none() && capability_id.strip_prefix(route.plugin_id.as_str()).is_some_and(|rest| rest.starts_with('.')) {
        return Ok(());
    }
    let owner = resolve_route_for_capability_in(catalog, capability_id).map_err(routing_fault)?;
    if owner.plugin_id != route.plugin_id || owner.app_id.as_ref().is_some_and(|app| route.app_id.as_ref() != Some(app)) {
        return Err(Fault { code: "capability-denied".to_string(), message: "target does not own this capability".to_string() });
    }
    Ok(())
}

/// 🔎️ `capability_id` → the app its own catalog entry names, under the same refusals as
/// [`resolve_plugin_for_capability_in`].
#[cfg(not(target_arch = "wasm32"))]
fn resolve_route_for_capability_in(catalog: &Catalog, capability_id: &str) -> Result<AppRoute, GatewayError> {
    let plugin_id = resolve_plugin_for_capability_in(catalog, capability_id)?;
    let app_id = catalog.get(capability_id).and_then(|capability| match &capability.owner {
        CapabilityOwner::Plugin { app_id, .. } => app_id.clone(),
        _ => None,
    });
    Ok(AppRoute { plugin_id, app_id })
}

/// 🔎️ `capability_id` → its owning plugin id — [`HeadlessWorkspace::resolve_plugin_for_capability`]'s See [design notes](README.md).
#[cfg(not(target_arch = "wasm32"))]
pub fn resolve_plugin_for_capability_in(catalog: &Catalog, capability_id: &str) -> Result<String, GatewayError> {
    let capability = catalog.get(capability_id).ok_or_else(|| GatewayError::new(GatewayErrorCode::NotFound, format!("unknown capability: {capability_id}")))?;
    match &capability.owner {
        CapabilityOwner::Plugin { plugin_id, .. } => Ok(plugin_id.clone()),
        CapabilityOwner::Framework => Err(GatewayError::new(GatewayErrorCode::InputInvalid, format!("framework capability `{capability_id}` acts on one artifact and runs in that artifact's own app — name it with `target.artifactRef`"))),
        owner => Err(GatewayError::new(GatewayErrorCode::PluginUnavailable, format!("capability `{capability_id}` is owned by {}, not a plugin — no artifact channel routes to it", owner.dedup_key())).retryable()),
    }
}

/// 🚧️ `GatewayError` → the `Fault` shape [`ArtifactChannel::exchange`] can actually return —
/// `"capability.not-found"` for a caller-supplied bad id (client-fault, never retryable, matches
/// `GatewayErrorCode::NotFound`'s own `map_fault` arm added alongside this ticket), `"plugin.unavailable"`
/// for everything else (the target plugin genuinely cannot be reached right now — retryable, matches
/// `GatewayErrorCode::PluginUnavailable`).
#[cfg(not(target_arch = "wasm32"))]
pub fn routing_fault(error: GatewayError) -> Fault {
    if let Some(fault) = model_missing_fault(&error) { return fault; }
    let code = match error.code {
        GatewayErrorCode::NotFound => "capability.not-found",
        GatewayErrorCode::Cancelled => ACTIVATION_CANCELLED_FAULT_CODE,
        _ => "plugin.unavailable",
    };
    Fault { code: code.to_string(), message: error.message }
}

/// 🔌️ Shared body of [`HeadlessWorkspace::open_artifact_channel`] and
/// [`RoutingArtifactChannel::exchange`]'s own lazy-open step — both need exactly this (registry entry
/// → committed descriptor → editor app → real `PluginArtifactChannel`) for a bare `plugin_id`,
/// differing only in where `repo_root`/`actor_label` come from.
#[cfg(not(target_arch = "wasm32"))]
pub fn open_plugin_artifact_channel(source: Option<&PluginComponentSource>, plugin_id: &str, app_id: Option<&str>, actor_label: &str, host_driver_policy:semio_plugin_host::GuestRelayDriverPolicy, operation_policy:semio_os_mcp_port::channel_port::HostOperationPolicy) -> Result<PluginArtifactChannel, GatewayError> {
    open_plugin_artifact_channel_scoped(source, plugin_id, app_id, actor_label, &ActivationScope::detached(), host_driver_policy, operation_policy)
}

/// 🔌️ [`open_plugin_artifact_channel`] under a caller's progress and cancel. `app_id` names the app
/// the guest instance hosts; `None` is the plugin's first editor app.
#[cfg(not(target_arch = "wasm32"))]
pub fn open_plugin_artifact_channel_scoped(source: Option<&PluginComponentSource>, plugin_id: &str, app_id: Option<&str>, actor_label: &str, scope: &ActivationScope, host_driver_policy:semio_plugin_host::GuestRelayDriverPolicy, operation_policy:semio_os_mcp_port::channel_port::HostOperationPolicy) -> Result<PluginArtifactChannel, GatewayError> {
    scope.enter(ActivationPhase::ResolvingComponent).map_err(activation_fault)?;
    let runtime = shared_plugin_runtime()?;
    let (compiled, descriptor) = match source.ok_or_else(|| {
        GatewayError::new(GatewayErrorCode::Internal, "this workspace is bound to no plugin component source — neither a repo build tree nor an authenticated hub execution target")
    })? {
        PluginComponentSource::Repo(repo_root) => {
            let registry = load_plugin_registry(repo_root)?;
            let entry = find_plugin_entry(&registry, plugin_id)?.clone();
            let descriptor = load_plugin_model_descriptor(repo_root, &entry)?;
            let wasm_path = resolve_plugin_wasm_path(repo_root, &entry)?;
            (scoped_compiled_component(runtime.as_ref(), plugin_id, ComponentBytes::File(&wasm_path), scope)?, descriptor)
        }
        PluginComponentSource::Hub(hub) => {
            let (bytes, descriptor) = hub.resolve(plugin_id)?;
            (scoped_compiled_component(runtime.as_ref(), plugin_id, ComponentBytes::Held(&bytes), scope)?, descriptor)
        }
    };
    let app = match app_id {
        Some(app_id) => descriptor.manifest.apps.iter().find(|app| app.id == app_id).ok_or_else(|| GatewayError::new(GatewayErrorCode::NotFound, format!("plugin `{plugin_id}` declares no app `{app_id}`")))?,
        None => descriptor.manifest.apps.iter().find(|app| app.role == semio_framework::AppRole::Editor).ok_or_else(|| GatewayError::new(GatewayErrorCode::NotFound, format!("plugin `{plugin_id}` declares no editor app")))?,
    };
    let app_ref = semio_framework::AppRef { plugin_id: plugin_id.to_string(), app_id: app.id.clone() };
    let mut channel = PluginArtifactChannel::from_compiled(runtime, compiled, plugin_id.to_string(), descriptor, app_ref, actor_label.to_string(), host_driver_policy, operation_policy);
    channel.bind_extension_actors(Box::new(LazyExtensionActors { source: source.cloned(), actor_label: actor_label.to_string(), host_driver_policy, operation_policy, channels: HashMap::new() }));
    Ok(channel)
}

/// 🆔️ The one guest instance every extension channel answers requests on; an extension holds no per-artifact state, so one suffices.
#[cfg(not(target_arch = "wasm32"))]
const EXTENSION_INSTANCE: u32 = 1;

/// 🎭️ Lazy extension actors remain unavailable until this channel receives an authoritative enabled-owner roster.
#[cfg(not(target_arch = "wasm32"))]
struct LazyExtensionActors {
    source: Option<PluginComponentSource>,
    actor_label: String,
    host_driver_policy: semio_plugin_host::GuestRelayDriverPolicy,
    operation_policy: semio_os_mcp_port::channel_port::HostOperationPolicy,
    channels: HashMap<String, PluginArtifactChannel>,
}

#[cfg(not(target_arch = "wasm32"))]
impl ExtensionActors for LazyExtensionActors {
    fn target(&self, _: &str) -> Option<ExtensionTarget<'_>> {
        None
    }

    fn answer(&mut self, extension_id: &str, _route: ExtensionRoute, req: RequestId, capability: &str, payload: Vec<u8>, requester: u32, scope: &ActivationScope) -> Result<ExtensionAnswer, Fault> {
        if !self.channels.contains_key(extension_id) {
            match open_plugin_artifact_channel_scoped(self.source.as_ref(), extension_id, None, &self.actor_label, scope, self.host_driver_policy, self.operation_policy) {
                Ok(channel) => { self.channels.insert(extension_id.to_string(), channel); }
                Err(error) if error.code == GatewayErrorCode::Cancelled => return Err(routing_fault(error)),
                Err(error) => return Ok(ExtensionAnswer::Failed(error.message)),
            }
        }
        let channel = self.channels.get_mut(extension_id).expect("the extension channel was just opened");
        channel.ensure_extension_instance(EXTENSION_INSTANCE, scope)?;
        Ok(channel.answer_extension_on_instance(EXTENSION_INSTANCE, req, requester, capability, payload, scope))
    }
}

/// 🧩️ Where a workspace's plugin components come from. A `--folder` workspace builds them itself and See [design notes](README.md).
#[cfg(not(target_arch = "wasm32"))]
#[derive(Clone)]
pub enum PluginComponentSource {
    Repo(PathBuf),
    Hub(Arc<HubPluginComponents>),
}

/// 🌎️ Resolves a plugin id to the component bytes and package descriptor the authenticated Hub See [design notes](README.md).
#[cfg(not(target_arch = "wasm32"))]
pub struct HubPluginComponents {
    pub binding: Arc<HubRemoteBinding>,
    pub driver: Arc<NativeHubBindingDriver>,
}

#[cfg(not(target_arch = "wasm32"))]
impl HubPluginComponents {
    pub fn new(binding: Arc<HubRemoteBinding>, driver: Arc<NativeHubBindingDriver>) -> Self {
        Self { binding, driver }
    }

    /// 🧩️ The component bytes and descriptor for `plugin_id`, fetched through the document scope the
    /// Hub itself resolved that package for. A plugin no document in this space uses is a typed
    /// refusal naming the plugins the space's own catalog does carry — never a repo-path fallback,
    /// because a hub-bound agent must run exactly the code the hub authorized or none.
    pub fn resolve(&self, plugin_id: &str) -> Result<(Vec<u8>, semio_framework::PackageDescriptor), GatewayError> {
        self.binding.await_settled(remote::HUB_AUTHORITY_SETTLE_WAIT_MS);
        let catalog = self.binding.ready_catalog_snapshot(i64::try_from(now_ms()).unwrap_or(i64::MAX))?;
        let selection = catalog.selections.iter().find(|selection| selection.lease.package.plugin_id == plugin_id).ok_or_else(|| {
            let available: Vec<&str> = catalog.selections.iter().map(|selection| selection.lease.package.plugin_id.as_str()).collect();
            GatewayError::new(
                GatewayErrorCode::NotFound,
                format!("this hub space authorizes no execution target for plugin `{plugin_id}`; its catalog selects {}", if available.is_empty() { "no plugin at all".to_string() } else { available.join(", ") }),
            )
        })?;
        let bytes = self.driver.fetch_execution_target_component(plugin_id, &selection.scope, &selection.lease.component)?;
        Ok((bytes, selection.descriptor.clone()))
    }
}

/// 🗂️ The capability catalog a workspace routes, prepares and searches by. A folder workspace's is the one it opened
/// with; a hub workspace's follows the hub's descriptor authority — recompiled whenever the set of selected package
/// descriptors changes (a package installed, removed or upgraded on the hub), reused while that set is unchanged.
pub struct WorkspaceCatalog {
    pub hub: Option<Arc<HubRemoteBinding>>,
    pub(super) compiled: std::sync::RwLock<(String, Arc<Catalog>)>,
}

impl WorkspaceCatalog {
    pub fn fixed(catalog: Arc<Catalog>) -> Self {
        Self { hub: None, compiled: std::sync::RwLock::new((String::new(), catalog)) }
    }

    /// 🌎️ The catalog of `hub`'s live descriptor authority, compiled from its selected packages now.
    pub fn following(hub: Arc<HubRemoteBinding>) -> Result<Self, GatewayError> {
        let snapshot = hub.ready_catalog_snapshot(i64::try_from(now_ms()).unwrap_or(i64::MAX))?;
        let compiled = (selected_package_key(&snapshot), Arc::new(catalog_from_descriptors(snapshot.selections.iter().map(|selection| selection.descriptor.clone()).collect())?));
        Ok(Self { hub: Some(hub), compiled: std::sync::RwLock::new(compiled) })
    }

    /// 🔒️ The catalog of the live authority, or its unavailability while it refreshes or after it was revoked — never a
    /// set the hub no longer selects. What discovery lists.
    pub fn authoritative(&self) -> Result<Arc<Catalog>, GatewayError> {
        let Some(hub) = &self.hub else { return Ok(Arc::clone(&self.compiled.read().unwrap_or_else(std::sync::PoisonError::into_inner).1)) };
        let snapshot = hub.ready_catalog_snapshot(i64::try_from(now_ms()).unwrap_or(i64::MAX))?;
        let key = selected_package_key(&snapshot);
        let cached = {
            let compiled = self.compiled.read().unwrap_or_else(std::sync::PoisonError::into_inner);
            (compiled.0 == key).then(|| Arc::clone(&compiled.1))
        };
        if let Some(catalog) = cached {
            return Ok(catalog);
        }
        let catalog = Arc::new(catalog_from_descriptors(snapshot.selections.iter().map(|selection| selection.descriptor.clone()).collect())?);
        *self.compiled.write().unwrap_or_else(std::sync::PoisonError::into_inner) = (key, Arc::clone(&catalog));
        Ok(catalog)
    }

    /// 🧭️ The catalog a command routes by: the live authority's, or the last compiled one while it refreshes.
    pub fn current(&self) -> Arc<Catalog> {
        self.authoritative().unwrap_or_else(|_| Arc::clone(&self.compiled.read().unwrap_or_else(std::sync::PoisonError::into_inner).1))
    }
}

/// 🔑️ Which package descriptors a catalog snapshot selects, order-free: each plugin with the byte hash of its descriptor.
fn selected_package_key(snapshot: &AuthorizedCatalogSnapshot) -> String {
    let mut packages: Vec<String> = snapshot.selections.iter().map(|selection| format!("{}@{}", selection.lease.package.plugin_id, selection.lease.package.descriptor_byte_sha256)).collect();
    packages.sort_unstable();
    packages.dedup();
    packages.join(",")
}

/// 🚦️ `crate::actions::ArtifactChannel` implementor that picks the plugin from the CALL instead of See [design notes](README.md).
#[cfg(not(target_arch = "wasm32"))]
pub struct RoutingArtifactChannel {
    pub host_driver_policy:semio_plugin_host::GuestRelayDriverPolicy,
    pub operation_policy:semio_os_mcp_port::channel_port::HostOperationPolicy,
    pub catalog: Arc<WorkspaceCatalog>,
    pub components: Option<PluginComponentSource>,
    pub actor_label: String,
    /// 🗝️ Keyed by the RESOLVED route (`app_id` always `Some`), so a plugin-scope capability and the
    /// first editor app it runs on share one guest instead of splitting its state across two.
    pub channels: Arc<Mutex<HashMap<AppRoute, PluginArtifactChannel>>>,
    /// 📇️ The history heads that are due, read between commands.
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) heads: Arc<head_courier::HeadCourier>,
    /// 🚧️ The documents whose load failed, so that a broken one cannot occupy the gateway again and again.
    #[cfg(not(target_arch = "wasm32"))]
    loads: Mutex<load_breaker::LoadBreaker>,
    /// 🧭️ Each plugin's first editor app, learnt when a plugin-scope route first opened it.
    default_apps: Mutex<HashMap<String, String>>,
    /// 🗿️ The owning workspace's own `artifact_id` → binding map, shared by `Arc`. Read INVERSELY
    /// here — plugin id → the artifact this workspace bound to it — so every stamp a command answers
    /// with names the artifact a client can address, not the plugin that happens to host it.
    pub plugin_artifacts: Arc<Mutex<HashMap<String, PluginArtifactBinding>>>,
    selected: Mutex<HashMap<u32, (AppRoute, Option<String>)>>,
    folder: Option<PathBuf>,
    seeded: Mutex<HashMap<u32, (Arc<SessionDocumentPair>, Option<Arc<Vec<u8>>>)>>,
    hub_guests: Mutex<HashMap<(AppRoute, u32), (Arc<SessionDocumentPair>, u64)>>,
    /// 🌎️ The hub's descriptor authority for this session — present exactly when the workspace is hub-bound. Every
    /// edit reads the principal's space role from it before any guest runs ([`hub_edit_refusal`]).
    pub hub: Option<Arc<HubRemoteBinding>>,
}

/// ✍️ Whether `command` can author an edit, which a read-only hub member is refused before the guest runs. No view, config,
/// draft or history read is one.
pub fn authors_edit(command: &AppCommand) -> bool {
    matches!(command, AppCommand::ReplaceDocument { .. } | AppCommand::FrameworkHistory { .. } | AppCommand::HistoryVerb { .. } | AppCommand::ResolveConflict { .. } | AppCommand::PureCommand { .. } | AppCommand::View(ViewRequest::Run { .. }) | AppCommand::TransactionPrepare { .. } | AppCommand::TransactionRedo { .. })
}

/// 🔬️ What a law observes of the head courier, and the guest trap it provokes in its next head reads.
#[cfg(all(not(target_arch = "wasm32"), feature = "testkit"))]
#[derive(Default)]
pub struct HeadProbe {
    reads: std::sync::atomic::AtomicU64,
    drops: std::sync::atomic::AtomicU64,
    traps: std::sync::atomic::AtomicU64,
}

#[cfg(all(not(target_arch = "wasm32"), feature = "testkit"))]
impl HeadProbe {
    /// 🪤️ Makes the next `count` head reads trap.
    pub fn trap_next_reads(&self, count: u64) {
        self.traps.store(count, std::sync::atomic::Ordering::SeqCst);
    }

    /// 🔢️ The head reads the courier started.
    pub fn reads(&self) -> u64 {
        self.reads.load(std::sync::atomic::Ordering::SeqCst)
    }

    /// 🔢️ The guests the courier dropped after a failed read.
    pub fn drops(&self) -> u64 {
        self.drops.load(std::sync::atomic::Ordering::SeqCst)
    }

    fn trapped(&self) -> bool {
        self.reads.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        self.traps.fetch_update(std::sync::atomic::Ordering::SeqCst, std::sync::atomic::Ordering::SeqCst, |left| left.checked_sub(1)).is_ok()
    }
}

#[cfg(not(target_arch = "wasm32"))]
#[path = "../📇️head-schedule/🦀️.rs"]
pub mod head_schedule;

/// 🚧️ The failed document loads of one gateway.
#[cfg(not(target_arch = "wasm32"))]
#[path = "../🚧️load-breaker/🦀️.rs"]
pub mod load_breaker;

/// 📬️ Reads due history heads from the guests on one thread of its own, giving way to every command.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) mod head_courier {
    use super::head_schedule::{HEAD_CLOSE_LIMIT_MILLISECONDS, HeadSchedule};
    use super::*;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicBool, Ordering};

    /// 📇️ One due head: whose guest holds the document, and the counts the stored log holds.
    #[derive(Clone, PartialEq)]
    pub(crate) struct DueHead {
        folder: PathBuf,
        route: AppRoute,
        instance: u32,
        edits: u64,
        transitions: u64,
    }

    /// 📬️ The schedule and its reading thread.
    #[derive(Default)]
    pub(crate) struct HeadCourier {
        schedule: Mutex<HeadSchedule<DueHead>>,
        running: AtomicBool,
        #[cfg(feature = "testkit")]
        pub(super) probe: Arc<HeadProbe>,
    }

    /// ▶️ A command's claim on the guests, released when it ends.
    pub(crate) struct CommandClaim(Arc<HeadCourier>);

    impl Drop for CommandClaim {
        fn drop(&mut self) {
            self.0.schedule().leave(now());
        }
    }

    fn now() -> u64 {
        u64::try_from(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_millis()).unwrap_or(u64::MAX)
    }

    impl HeadCourier {
        fn schedule(&self) -> std::sync::MutexGuard<'_, HeadSchedule<DueHead>> {
            self.schedule.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
        }

        /// ▶️ Claims the guests for a command: a running head read gives way at its next piece.
        pub(crate) fn command(courier: &Arc<Self>) -> CommandClaim {
            courier.schedule().enter();
            CommandClaim(Arc::clone(courier))
        }

        /// 🏗️ Builds one due head and appends it, giving way between pieces; never in a guest holding a prepared action or an open transaction.
        /// A moved history settles it. Any other failure may be a trap, so the content is remembered as refused and the guest is dropped: the next
        /// command opens a fresh one and seeds it from the stored pair, which holds every acknowledged edit.
        fn build(&self, channels: &mut HashMap<AppRoute, PluginArtifactChannel>, document: &str, head: &DueHead, given_way: &dyn Fn() -> bool) {
            let Some(channel) = channels.get_mut(&head.route) else { return self.schedule().settle(document, head, None) };
            if channel.head_build_forbidden() {
                return;
            }
            let started = now();
            match self.read(channel, head, given_way) {
                Ok(None) => {}
                Ok(Some(state)) => {
                    let took = now().saturating_sub(started);
                    let _ = store::sync::FolderEventLogStorage::new(head.folder.clone()).append_history_head_state(document, &state, head.edits, head.transitions);
                    self.schedule().settle(document, head, Some(took));
                }
                Err(fault) if fault.code == "history.head-moved" => self.schedule().settle(document, head, None),
                Err(_) => {
                    self.schedule().refuse(document, head);
                    channels.remove(&head.route);
                    #[cfg(feature = "testkit")]
                    self.probe.drops.fetch_add(1, Ordering::SeqCst);
                }
            }
        }

        fn read(&self, channel: &mut PluginArtifactChannel, head: &DueHead, given_way: &dyn Fn() -> bool) -> Result<Option<Vec<u8>>, Fault> {
            #[cfg(feature = "testkit")]
            if self.probe.trapped() {
                return Err(Fault { code: "guest.trapped".into(), message: "the guest trapped while it built a history head".into() });
            }
            channel.read_history_head(head.instance, head.edits, head.transitions, given_way)
        }

        /// 🚪️ Builds the due heads of a closing gateway at once, each within the close limit; ending the process cancels them, and the stored
        /// documents are complete without them.
        pub(crate) fn close(&self, channels: &Arc<Mutex<HashMap<AppRoute, PluginArtifactChannel>>>) {
            let due = self.schedule().closing();
            let Ok(mut channels) = channels.lock() else { return };
            for (document, head) in due {
                let started = now();
                self.build(&mut channels, &document, &head, &|| now().saturating_sub(started) > HEAD_CLOSE_LIMIT_MILLISECONDS);
            }
        }

        /// 📝️ Asks for a head once the saved `(pack, spr)` is due one.
        pub(crate) fn saved(courier: &Arc<Self>, channels: &Arc<Mutex<HashMap<AppRoute, PluginArtifactChannel>>>, folder: &std::path::Path, route: &AppRoute, instance: u32, artifact_id: &str, pack: &[u8], spr: &[u8], call_limit: u64) {
            let Ok(Some((edits, transitions))) = semio_framework_async::block_on(store::os_spr::history_head_due(spr)) else { return };
            let later = match semio_framework_async::block_on(store::os_spr::history_head(spr)) {
                Ok(store::os_spr::HistoryHead::Current { later_edits, .. }) => later_edits as u64,
                _ => edits,
            };
            courier.schedule().record(artifact_id.to_string(), DueHead { folder: folder.to_path_buf(), route: route.clone(), instance, edits, transitions }, (pack.len() + spr.len()) as u64, later, call_limit);
            if courier.running.swap(true, Ordering::SeqCst) {
                return;
            }
            let (courier, channels) = (Arc::downgrade(courier), Arc::downgrade(channels));
            std::thread::spawn(move || {
                loop {
                    std::thread::sleep(std::time::Duration::from_millis(50));
                    let (Some(courier), Some(channels)) = (courier.upgrade(), channels.upgrade()) else { return };
                    let next = courier.schedule().next(now());
                    let Some((document, head)) = next else { continue };
                    let Ok(mut channels) = channels.try_lock() else { continue };
                    courier.build(&mut channels, &document, &head, &|| courier.schedule().busy());
                }
            });
        }
    }
}

/// 🛟️ Keeps a guest's pair that may not replace the stored document beside it, durably, and answers where it lies.
#[cfg(not(target_arch = "wasm32"))]
fn keep_recovery_copy(folder: &std::path::Path, instance: u32, pack: &[u8], spr: &[u8]) -> Result<String, Fault> {
    let failed = |error: std::io::Error| Fault { code: "folder.persistence".into(), message: format!("the recovery copy of a mismatching document was not written: {error}") };
    let directory = folder.join(".semio").join("recovery");
    std::fs::create_dir_all(&directory).map_err(failed)?;
    let name = format!("{}-{instance}", std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_micros());
    for (extension, bytes) in [("pack", pack), ("spr", spr)] {
        let mut file = std::fs::File::create(directory.join(format!("{name}.{extension}"))).map_err(failed)?;
        std::io::Write::write_all(&mut file, bytes).and_then(|()| file.sync_all()).map_err(failed)?;
    }
    Ok(format!(".semio/recovery/{name}"))
}

#[cfg(not(target_arch = "wasm32"))]
impl Drop for RoutingArtifactChannel {
    fn drop(&mut self) {
        self.heads.close(&self.channels);
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl RoutingArtifactChannel {
    pub fn new(catalog: Arc<WorkspaceCatalog>, components: Option<PluginComponentSource>, actor_label: String, plugin_artifacts: Arc<Mutex<HashMap<String, PluginArtifactBinding>>>, hub: Option<Arc<HubRemoteBinding>>, host_driver_policy:semio_plugin_host::GuestRelayDriverPolicy, operation_policy:semio_os_mcp_port::channel_port::HostOperationPolicy) -> Self {
        Self { catalog, components, actor_label, host_driver_policy, operation_policy, channels: Arc::new(Mutex::new(HashMap::new())), #[cfg(not(target_arch = "wasm32"))] heads: Arc::default(), #[cfg(not(target_arch = "wasm32"))] loads: Mutex::default(), default_apps: Mutex::new(HashMap::new()), plugin_artifacts, hub, selected: Mutex::new(HashMap::new()), folder: None, seeded: Mutex::new(HashMap::new()), hub_guests: Mutex::new(HashMap::new()) }
    }


    /// 🔬️ The head courier's probe, shared with a law before the channel moves into its adapter.
    #[cfg(feature = "testkit")]
    pub fn head_probe(&self) -> Arc<HeadProbe> {
        Arc::clone(&self.heads.probe)
    }

    /// 📂️ Carries the actual workspace origin into local snapshot custody.
    pub fn with_folder(mut self, folder: Option<PathBuf>) -> Self { self.folder = folder; self }

    fn persist_folder_guest(&self, route: &AppRoute, instance: u32, artifact_id: &str, channel: &mut PluginArtifactChannel, may_drop_history: bool) -> Result<(), Fault> {
        let Some(folder) = &self.folder else { return Ok(()) };
        let held = self.plugin_artifacts.lock().unwrap_or_else(std::sync::PoisonError::into_inner).get(artifact_id).and_then(|binding| binding.document.clone());
        let since = match held.as_ref().filter(|_| !may_drop_history) {
            Some(held) => channel.read_history_since(instance, &held.spr)?.map(|spr| (held.pack.clone(), spr)),
            None => None,
        };
        let (pack, spr) = match since {
            Some(pair) => pair,
            None => {
                let (pack, spr) = channel.read_artifact_pair(instance)?;
                if held.as_ref().is_some_and(|held| !may_drop_history && !keeps_history(&held.spr, &spr)) {
                    let kept = keep_recovery_copy(folder, instance, &pack, &spr)?;
                    return Err(Fault { code: semio_os_mcp_port::channel_port::HISTORY_MISMATCH_FAULT_CODE.into(), message: format!("document.history-mismatch: the editor holds another history than the saved document; the saved document is unchanged, this edit is not saved and the editor's version is kept as {kept} / Der Editor hat eine andere Geschichte als das gespeicherte Dokument; dieses bleibt unverändert, diese Änderung ist nicht gespeichert, die Fassung des Editors liegt unter {kept}") });
                }
                (pack, spr)
            }
        };
        let mut bindings = self.plugin_artifacts.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        let binding = bindings.get_mut(artifact_id).ok_or_else(|| Fault { code: "folder.persistence".into(), message: "artifact binding disappeared".into() })?;
        let previous = binding.document.as_ref().ok_or_else(|| Fault { code: "folder.persistence".into(), message: "artifact baseline disappeared".into() })?;
        if previous.pack == pack && previous.spr == spr { return Ok(()) }
        let storage = store::sync::FolderEventLogStorage::new(folder.clone());
        let persistence = |message: String| Fault { code: if message.contains(semio_os_mcp_port::channel_port::HISTORY_SHORTENED_FAULT_CODE) { semio_os_mcp_port::channel_port::HISTORY_SHORTENED_FAULT_CODE } else { "folder.persistence" }.into(), message };
        let published = match semio_framework_async::block_on(storage.write_snapshot_if_current(artifact_id, &binding.schema, (&previous.pack, &previous.spr), binding.archive.as_deref().map(Vec::as_slice), &pack, &spr)) {
            Err(error) if may_drop_history && error.to_string().contains(semio_os_mcp_port::channel_port::HISTORY_SHORTENED_FAULT_CODE) => semio_framework_async::block_on(storage.write_if_current(artifact_id, &binding.schema, Some((&previous.pack, &previous.spr)), &pack, &spr)).map(|written| written.then_some(None)).map_err(|error| persistence(error.to_string()))?,
            result => result.map_err(|error| persistence(error.to_string()))?,
        };
        let Some(archive) = published else { return Err(Fault { code: "folder.persistence".into(), message: "persisted artifact changed; reopen the exact artifact before retrying".into() }); };
        binding.archive = archive.map(Arc::new);
        let pair = Arc::new(SessionDocumentPair { pack, spr });
        binding.document = Some(Arc::clone(&pair));
        head_courier::HeadCourier::saved(&self.heads, &self.channels, folder, route, instance, artifact_id, &pair.pack, &pair.spr, channel.head_call_limit_milliseconds());
        self.seeded.lock().expect("seeded document lock poisoned").insert(instance, (pair, binding.archive.clone()));
        Ok(())
    }

    /// 🎯️ The route `capability_id` runs on: a plugin capability's own catalog owner, a framework capability's
    /// target artifact binding — the framework layer of that artifact's own guest executes it, so it needs the artifact named.
    fn owner_route(&self, capability_id: &str, target: &ActionTarget) -> Result<AppRoute, Fault> {
        let catalog = self.catalog.current();
        if !is_framework_capability(&catalog, capability_id) && (catalog.get(capability_id).is_some() || target.artifact_ref.is_none()) {
            return resolve_route_for_capability_in(&catalog, capability_id).map_err(routing_fault);
        }
        let artifact_ref = target.artifact_ref.as_deref().ok_or_else(|| routing_fault(resolve_plugin_for_capability_in(&catalog, capability_id).expect_err("framework capabilities have no plugin owner")))?;
        let bound = self.plugin_artifacts.lock().expect("artifact bindings lock poisoned");
        let binding = bound.get(artifact_ref).ok_or_else(|| Fault { code: "plugin.unavailable".to_string(), message: format!("framework capability `{capability_id}` targets `{artifact_ref}`, which is no artifact this workspace has bound; open it first") })?;
        Ok(AppRoute { plugin_id: binding.plugin_id.clone(), app_id: Some(binding.app_id.clone()) })
    }

    /// 🧭️ `route` with its app named: a plugin-scope route resolves to the plugin's first editor app,
    /// opening that app's channel the first time so the answer comes from the descriptor itself.
    fn resolved_route(&self, route: AppRoute, scope: &ActivationScope) -> Result<AppRoute, Fault> {
        if route.app_id.is_some() {
            return Ok(route);
        }
        if let Some(app_id) = self.default_apps.lock().unwrap_or_else(std::sync::PoisonError::into_inner).get(&route.plugin_id).cloned() {
            return Ok(AppRoute { plugin_id: route.plugin_id, app_id: Some(app_id) });
        }
        let channel = open_plugin_artifact_channel_scoped(self.components.as_ref(), &route.plugin_id, None, &self.actor_label, scope, self.host_driver_policy, self.operation_policy).map_err(routing_fault)?;
        scope.checkpoint()?;
        let resolved = AppRoute { plugin_id: route.plugin_id.clone(), app_id: Some(channel.app_ref.app_id.clone()) };
        self.default_apps.lock().unwrap_or_else(std::sync::PoisonError::into_inner).insert(route.plugin_id, channel.app_ref.app_id.clone());
        self.channels.lock().expect("routing channel cache lock poisoned").entry(resolved.clone()).or_insert(channel);
        Ok(resolved)
    }

    /// 🗿️ The artifact `route`'s live session document IS ([`route_session_artifact`]): the hub document of that app
    /// the agent opened or edited last, or the one artifact a folder session bound to it — `None` when there is none, or
    /// two folder artifacts, which no single stamp could name truthfully.
    pub fn session_artifact_for(&self, route: &AppRoute) -> Option<String> {
        self.artifact_for(None, route)
    }

    fn artifact_for(&self, instance: Option<u32>, route: &AppRoute) -> Option<String> {
        if let Some(selected) = instance.and_then(|instance| self.selected.lock().expect("target routing lock poisoned").get(&instance).cloned()) {
            return selected.1;
        }
        let bound = self.plugin_artifacts.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        route_session_artifact(
            bound
                .iter()
                .filter(|(_, binding)| binding.plugin_id == route.plugin_id && route.app_id.as_deref().is_none_or(|app_id| binding.app_id == app_id))
                .map(|(artifact_id, binding)| (artifact_id.as_str(), binding.surface_id.is_some(), binding.used)),
        )
        .map(str::to_string)
    }

    /// 📥️ The canonical pair `plugin_id`'s single bound artifact carries, when it has one — a hub
    /// document, whose bytes live on the hub and nowhere a guest could reach on its own. Keyed off
    /// exactly the binding [`Self::session_artifact_for`] names, so a plugin with two bound
    /// artifacts (which no single session document could be) seeds none.
    fn session_document_for(&self, instance: u32, route: &AppRoute) -> Option<(String, Arc<SessionDocumentPair>)> {
        let artifact_id = self.artifact_for(Some(instance), route)?;
        let bound = self.plugin_artifacts.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        let document = bound.get(&artifact_id)?.document.clone()?;
        Some((artifact_id, document))
    }

    /// 📖️ The stored pair answers a read of a guest that does not hold it (`holds`). A folder workspace persists the guest's pair after every commit
    /// ([`Self::persist_folder_guest`]), so the stored pair IS the live document, and reading it needs neither a guest nor a document load.
    pub fn unloaded_read(&self, commands: &[AppCommand], session_document: Option<&(String, Arc<SessionDocumentPair>)>, holds: bool) -> Option<AppFrame> {
        let ([AppCommand::ReadArtifact], Some((_, document)), Some(_), false) = (commands, session_document, self.folder.as_ref(), holds) else { return None };
        Some(AppFrame::Artifact { pack: document.pack.clone(), spr: document.spr.clone() })
    }

    /// 🚫️ The refusal a NEW edit on a hub session gets before its guest runs ([`hub_edit_refusal`]); `None` in a
    /// folder workspace and for every command that authors no edit. A commit or rollback of a transaction already in
    /// flight and an undo still run: they only settle or revert local state.
    fn edit_refusal(&self, instance: u32, route: &AppRoute, commands: &[AppCommand]) -> Option<Fault> {
        if !commands.iter().any(authors_edit) {
            return None;
        }
        let hub = self.hub.as_ref()?;
        hub.await_settled(remote::HUB_AUTHORITY_SETTLE_WAIT_MS);
        let role = hub.ready_snapshot(i64::try_from(now_ms()).unwrap_or(i64::MAX)).map(|snapshot| snapshot.space.role).map_err(|error| error.message);
        let artifact_id = self.artifact_for(Some(instance), route);
        let mut bound = self.plugin_artifacts.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        let refusal = hub_edit_refusal(role, &route.plugin_id, artifact_id.as_deref().and_then(|artifact_id| bound.get(artifact_id).map(|binding| (artifact_id, binding))));
        if let Some(binding) = artifact_id.as_deref().and_then(|artifact_id| bound.get_mut(artifact_id)).filter(|_| refusal.is_none()) {
            binding.used = hub_link_tick();
        }
        refusal
    }

    /// 📥️ Plans what `route`'s guest `instance` has not taken yet from its bound hub document ([`plan_hub_inbound`]), from the start of
    /// the journal for a guest that holds no document (`held` false) or an outdated baseline; a new baseline replaces the binding's pair
    /// here, before the guest is (re)loaded from it. `None` for a route with no bound document.
    fn take_hub_inbound(&self, instance: u32, route: &AppRoute, held: bool) -> Result<Option<HubInboundDelivery>, Fault> {
        let Some(artifact_id) = self.artifact_for(Some(instance), route) else { return Ok(None) };
        let mut bound = self.plugin_artifacts.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        let Some(binding) = bound.get_mut(&artifact_id) else { return Ok(None) };
        let Some(seeded) = binding.document.clone() else { return Ok(None) };
        let loaded = held.then(|| self.hub_guests.lock().expect("hub guest positions lock poisoned").get(&(route.clone(), instance)).cloned()).flatten();
        let cursor = loaded.as_ref().map_or(0, |(_, cursor)| *cursor);
        let (items, mut end) = binding.relay.inbound_since(cursor);
        let plan = plan_hub_inbound(items, &seeded)?;
        let replaced = plan.reseed.is_some();
        let document = plan.reseed.map_or(seeded, Arc::new);
        binding.document = Some(Arc::clone(&document));
        let reseeded = match &loaded {
            Some((loaded, _)) if self.folder.is_none() => !Arc::ptr_eq(loaded, &document),
            _ => held && replaced,
        };
        let (mut backbone, mut choices) = (plan.backbone, plan.choices);
        if reseeded && cursor > 0 {
            let (items, all) = binding.relay.inbound_since(0);
            let replay = plan_hub_inbound(items, &document)?;
            (backbone, choices) = (replay.backbone, replay.choices);
            end = all;
        }
        Ok(Some(HubInboundDelivery { document, reseeded, backbone, choices, end }))
    }

    /// 🪪️ The actor the hub assigned this session for `artifact_id`, when it is a live hub document.
    fn hub_actor(&self, artifact_id: &str) -> Option<String> {
        self.plugin_artifacts.lock().unwrap_or_else(std::sync::PoisonError::into_inner).get(artifact_id).and_then(|binding| binding.relay.actor())
    }

    /// 📥️ Seeds `channel`'s guest for `instance` with the bound hub document and, when `take` allows it, brings it up to what the
    /// document's actor delivered and what this session's other guests authored: reseeded first from a new baseline when there is one,
    /// loaded (the stepped archive load, reporting to and cancellable by `scope`), backbone bound, then every mutation batch it has not
    /// taken, oldest first. A batch the guest refuses is the typed fault it is; the refusal discards the guest, so the next command
    /// replays the journal into a fresh one.
    #[allow(clippy::too_many_arguments)]
    fn seed_session_guest(&self, channel: &mut PluginArtifactChannel, route: &AppRoute, instance: u32, artifact_id: &str, document: &SessionDocumentPair, take: bool, scope: &ActivationScope) -> Result<(), Fault> {
        let held = channel.holds_session_document(instance, artifact_id);
        let key = (route.clone(), instance);
        if !held {
            self.hub_guests.lock().expect("hub guest positions lock poisoned").remove(&key);
        }
        let inbound = if take { self.take_hub_inbound(instance, route, held)? } else { None };
        let document = inbound.as_ref().map_or(document, |delivery| delivery.document.as_ref());
        let archive = if self.folder.is_some() { self.plugin_artifacts.lock().unwrap_or_else(std::sync::PoisonError::into_inner).get(artifact_id).and_then(|binding| binding.archive.clone()) } else { None };
        let changed = self.folder.is_some() && self.seeded.lock().expect("seeded document lock poisoned").get(&instance).is_some_and(|previous| previous.0.pack != document.pack || previous.0.spr != document.spr || previous.1 != archive);
        if changed || inbound.as_ref().is_some_and(|delivery| delivery.reseeded) {
            channel.reseed_session_document(instance);
        }
        let content = {
            let mut hasher = std::collections::hash_map::DefaultHasher::new();
            std::hash::Hash::hash(&(&document.pack, &document.spr), &mut hasher);
            std::hash::Hasher::finish(&hasher)
        };
        let loading = !channel.holds_session_document(instance, artifact_id);
        if loading {
            self.loads.lock().unwrap_or_else(std::sync::PoisonError::into_inner).admit(artifact_id, content, semio_os_mcp_foundation::clock::now_ms()).map_err(|blocked| Fault { code: semio_os_mcp_port::channel_port::DOCUMENT_NOT_LOADABLE_FAULT_CODE.into(), message: format!("`{artifact_id}` is not loadable for another {} s: {}", blocked.retry_after_milliseconds.div_ceil(1_000), blocked.reason) })?;
        }
        let loaded = channel.load_session_document(instance, artifact_id, &document.pack, &document.spr, archive.as_deref().map(Vec::as_slice), scope).and_then(|()| if self.folder.is_some() && !held { require_reopened_history(channel, instance, &document.spr, scope) } else { Ok(()) });
        if loading {
            let mut loads = self.loads.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
            match &loaded {
                Ok(()) => loads.succeeded(artifact_id),
                Err(fault) if fault.code != ACTIVATION_CANCELLED_FAULT_CODE => loads.failed(artifact_id, content, semio_os_mcp_foundation::clock::now_ms(), fault.message.clone()),
                Err(_) => {}
            }
        }
        loaded?;
        channel.ensure_document_backbone(instance, scope)?;
        if self.folder.is_some() { self.seeded.lock().expect("seeded document lock poisoned").insert(instance, (Arc::new(SessionDocumentPair { pack: document.pack.clone(), spr: document.spr.clone() }), archive)); }
        let Some(delivery) = inbound else { return Ok(()) };
        let relay = self.plugin_artifacts.lock().unwrap_or_else(std::sync::PoisonError::into_inner).get(artifact_id).map(|binding| Arc::clone(&binding.relay));
        let choices = match &relay {
            Some(relay) if changed && held => relay.choices().into_iter().map(|choice| (0, choice)).collect(),
            _ => delivery.choices,
        };
        let mut choices = choices.into_iter().peekable();
        let mut deferred = Vec::new();
        for (position, message) in delivery.backbone.into_iter().map(Some).chain(std::iter::once(None)).enumerate() {
            while let Some((_, choice)) = choices.next_if(|(after, _)| *after <= position) {
                scope.checkpoint()?;
                if channel.replay_merge_choice(instance, choice.command(), scope).is_err() {
                    deferred.push(choice);
                }
            }
            let Some(message) = message else { break };
            scope.checkpoint()?;
            if let Err(fault) = channel.receive_document_backbone(instance, message) {
                return Err(Fault { code: fault.code, message: format!("the guest refused a batch its hub document delivered: {}", fault.message) });
            }
        }
        for choice in deferred {
            scope.checkpoint()?;
            let _ = channel.replay_merge_choice(instance, choice.command(), scope);
        }
        let mut document = delivery.document;
        if let Some(relay) = relay.filter(|relay| self.folder.is_none() && relay.journal_overflowed(delivery.end)) {
            let (pack, spr) = channel.read_artifact_pair(instance)?;
            document = Arc::new(SessionDocumentPair { pack, spr });
            if let Some(binding) = self.plugin_artifacts.lock().unwrap_or_else(std::sync::PoisonError::into_inner).get_mut(artifact_id) {
                binding.document = Some(Arc::clone(&document));
            }
            relay.fold_journal(delivery.end);
        }
        self.hub_guests.lock().expect("hub guest positions lock poisoned").insert(key, (document, delivery.end));
        Ok(())
    }

    /// 🗳️ Keeps the merge choices `instance`'s guest just applied to `artifact_id`, so every later guest of the document takes them again.
    fn record_guest_choices(&self, instance: u32, route: &AppRoute, artifact_id: &str, choices: Vec<GuestChoice>) {
        let relay = self.plugin_artifacts.lock().unwrap_or_else(std::sync::PoisonError::into_inner).get(artifact_id).map(|binding| Arc::clone(&binding.relay));
        let Some(relay) = relay else { return };
        for choice in choices {
            let position = relay.record_choice(choice);
            let mut guests = self.hub_guests.lock().expect("hub guest positions lock poisoned");
            if let Some((_, cursor)) = guests.get_mut(&(route.clone(), instance)).filter(|(_, cursor)| *cursor == position) {
                *cursor += 1;
            }
        }
    }

    /// 🧵️ Hands `plugin_id`'s bound document actor every backbone message its guest just published. See [design notes](README.md).
    pub fn relay_backbone_egress(&self, route: &AppRoute, egress: Vec<Vec<u8>>) -> Result<(Arc<HubRelay>, u64), Fault> {
        self.relay_target_egress(None, route, egress)
    }

    fn relay_target_egress(&self, instance: Option<u32>, route: &AppRoute, egress: Vec<Vec<u8>>) -> Result<(Arc<HubRelay>, u64), Fault> {
        let plugin_id = route.plugin_id.as_str();
        let artifact_id = self.artifact_for(instance, route);
        let binding = {
            let bound = self.plugin_artifacts.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
            artifact_id.and_then(|artifact_id| bound.get(&artifact_id).map(|binding| (artifact_id, binding.backbone.clone(), binding.backbone_blocked_by.clone(), Arc::clone(&binding.relayed), Arc::clone(&binding.relay))))
        };
        let Some((artifact_id, backbone, blocked_by, relayed, relay)) = binding else {
            return Err(Fault {
                code: "channel.not-wired".to_string(),
                message: format!("plugin `{plugin_id}` published {} document-backbone message(s) but this workspace has bound no document to it", egress.len()),
            });
        };
        let Some(backbone) = backbone else {
            return Err(Fault {
                code: "channel.not-wired".to_string(),
                message: format!(
                    "`{artifact_id}` accepted {} committed document-backbone message(s) that cannot reach the hub: {}",
                    egress.len(),
                    blocked_by.unwrap_or_else(|| "this document has no open document actor".to_string())
                ),
            });
        };
        let since = relay.version();
        for message in egress {
            match store::os_store::backbone::decode_hot_backbone_message_exact(&message) {
                Ok(store::os_store::backbone::BackboneMessage::Mutations { .. }) => {}
                Ok(store::os_store::backbone::BackboneMessage::Ack { .. }) => continue,
                Ok(store::os_store::backbone::BackboneMessage::Genesis { .. } | store::os_store::backbone::BackboneMessage::Member { .. } | store::os_store::backbone::BackboneMessage::Retract { .. }) => {
                    return Err(Fault { code: "channel.not-wired".to_string(), message: format!("`{artifact_id}`'s guest published a genesis, member or retraction message on its hot document backbone") });
                }
                Err(error) => return Err(Fault { code: "channel.not-wired".to_string(), message: format!("`{artifact_id}`'s guest published an undecodable document-backbone message: {error}") }),
            }
            backbone
                .send(store::sync::ArtifactActorMsg::DocumentBackbone { message: message.clone() })
                .map_err(|_| Fault { code: "channel.not-wired".to_string(), message: format!("`{artifact_id}`'s document actor mailbox refused a committed document-backbone message") })?;
            let position = relay.record_authored(message);
            let mut guests = self.hub_guests.lock().expect("hub guest positions lock poisoned");
            if let Some((_, cursor)) = instance.and_then(|instance| guests.get_mut(&(route.clone(), instance))).filter(|(_, cursor)| *cursor == position) {
                *cursor += 1;
            }
            relayed.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        }
        Ok((relay, since))
    }

    fn plugin_id_for(&self, instance: u32, commands: &[AppCommand]) -> Result<String, Fault> {
        self.route_for(instance, commands).map(|route| route.plugin_id)
    }

    /// 💡️ An inference carries no capability id, but it DOES name its own route owner
    /// (the declared row's contributor) — so it routes directly, never through the
    /// `instance` slot encoding `prepare_action` mints for the mutation protocol.
    fn route_for(&self, instance: u32, commands: &[AppCommand]) -> Result<AppRoute, Fault> {
        if let Some((route, artifact)) = self.selected.lock().expect("target routing lock poisoned").get(&instance).cloned() {
            if let Some(artifact) = artifact {
                let bindings = self.plugin_artifacts.lock().expect("artifact bindings lock poisoned");
                if !bindings.get(&artifact).is_some_and(|binding| binding.plugin_id == route.plugin_id && route.app_id.as_ref() == Some(&binding.app_id) && binding.document.is_some()) {
                    return Err(Fault { code: "plugin.unavailable".to_string(), message: "the prepared target lost its owned canonical artifact binding".to_string() });
                }
            }
            for command in commands {
                if let AppCommand::PureCommand { capability_id, .. } | AppCommand::View(ViewRequest::Run { capability_id, .. }) = command {
                    admit_target_run(&self.catalog.current(), &route, capability_id)?;
                }
            }
            return Ok(route);
        }
        let catalog = self.catalog.current();
        for command in commands {
            match command {
                AppCommand::PureCommand { capability_id, .. } => return resolve_route_for_capability_in(&catalog, capability_id).map_err(routing_fault),
                AppCommand::Infer(infer) if !infer.plugin_id.is_empty() => return Ok(AppRoute { plugin_id: infer.plugin_id.clone(), app_id: None }),
                _ => {}
            }
        }
        route_for_slot(&catalog, instance).ok_or_else(|| {
            Fault {
                code: "plugin.unavailable".to_string(),
                message: format!(
                    "instance {instance} names no plugin — this workspace's catalog owns {} plugin(s); route a PureCommand for a specific capability on this instance first",
                    distinct_plugin_ids(&catalog).len()
                ),
            }
        })
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl ArtifactChannel for RoutingArtifactChannel {
    fn select_target(&mut self, instance: u32, capability_id: &str, target: &ActionTarget) -> Result<ActionTarget, Fault> {
        self.select_target_scoped(instance, capability_id, target, &ActivationScope::detached())
    }

    fn select_target_scoped(&mut self, instance: u32, capability_id: &str, target: &ActionTarget, scope: &ActivationScope) -> Result<ActionTarget, Fault> {
        scope.checkpoint()?;
        if target.instance_id.is_some() {
            return Err(Fault { code: "plugin.unavailable".to_string(), message: "live instance IDs require an attached shell".to_string() });
        }
        let owner = self.owner_route(capability_id, target)?;
        if target.plugin_id.as_ref().is_some_and(|id| id != &owner.plugin_id) || target.app_id.as_ref().is_some_and(|id| owner.app_id.as_ref().is_some_and(|app| app != id)) {
            return Err(Fault { code: "capability-denied".to_string(), message: "target plugin/app does not own this capability".to_string() });
        }
        let route = self.resolved_route(AppRoute { plugin_id: owner.plugin_id, app_id: target.app_id.clone().or(owner.app_id) }, scope)?;
        let bound = self.plugin_artifacts.lock().expect("artifact bindings lock poisoned");
        let candidates: Vec<_> = bound.iter().filter(|(id, binding)| binding.plugin_id == route.plugin_id && route.app_id.as_ref().is_none_or(|app| &binding.app_id == app) && target.artifact_ref.as_ref().is_none_or(|requested| *id == requested)).collect();
        if candidates.len() > 1 || (target.artifact_ref.is_some() && candidates.is_empty()) {
            return Err(Fault { code: "plugin.unavailable".to_string(), message: format!("target names {} registered artifacts; open the exact artifact first", candidates.len()) });
        }
        if candidates.first().is_some_and(|(_, binding)| binding.document.is_none()) {
            return Err(Fault { code: "plugin.unavailable".to_string(), message: "target artifact has no owned canonical document binding; refusing to run against a genesis guest".to_string() });
        }
        let artifact = candidates.first().map(|(id, _)| (*id).clone());
        let resolved = ActionTarget {
            instance_id: None,
            plugin_id: Some(route.plugin_id.clone()),
            app_id: route.app_id.clone(),
            artifact_ref: artifact.clone(),
            window_id: target.window_id.clone(),
            mode_id: target.mode_id.clone(),
        };
        let selected = (route, artifact);
        scope.checkpoint()?;
        let mut targets = self.selected.lock().expect("target routing lock poisoned");
        if targets.get(&instance).is_some_and(|existing| existing != &selected) {
            return Err(Fault { code: "capability-denied".to_string(), message: "a prepared target cannot change artifact ownership".to_string() });
        }
        targets.insert(instance, selected);
        Ok(resolved)
    }


    /// 🗿️ Re-read on every exchange, never once at open: `artifact_create` binds the artifact See [design notes](README.md).
    async fn exchange(&mut self, instance: u32, commands: Vec<AppCommand>) -> Result<Vec<AppFrame>, Fault> {
        let inference = match commands.first() { Some(AppCommand::Infer(command)) => Some(command.cancel.clone()), _ => None };
        let detached = ActivationScope::detached();
        let scope = inference.as_ref().map_or(&detached, |cancel| cancel.activation());
        Box::pin(self.exchange_scoped(instance, commands, scope)).await
    }

    async fn exchange_scoped(&mut self, instance: u32, commands: Vec<AppCommand>, scope: &ActivationScope) -> Result<Vec<AppFrame>, Fault> {
        scope.checkpoint()?;
        let route = self.resolved_route(self.route_for(instance, &commands)?, scope)?;
        let session_artifact_id = self.artifact_for(Some(instance), &route);
        if let Some(refusal) = self.edit_refusal(instance, &route, &commands) {
            return Err(refusal);
        }
        let take = carries_hub_inbound(&commands);
        let session_document = self.session_document_for(instance, &route);
        let hub_bound = self.hub.is_some() && session_document.is_some();
        #[cfg(not(target_arch = "wasm32"))]
        let _claim = head_courier::HeadCourier::command(&self.heads);
        let mut channels = self.channels.lock().expect("routing channel cache lock poisoned");
        let holds = session_document.as_ref().is_some_and(|(artifact_id, _)| channels.get(&route).is_some_and(|channel| channel.holds_session_document(instance, artifact_id)));
        if let Some(frame) = self.unloaded_read(&commands, session_document.as_ref(), holds) {
            return Ok(vec![frame]);
        }
        if !channels.contains_key(&route) {
            let channel = open_plugin_artifact_channel_scoped(self.components.as_ref(), &route.plugin_id, route.app_id.as_deref(), &self.actor_label, scope, self.host_driver_policy, self.operation_policy).map_err(routing_fault)?;
            channels.insert(route.clone(), channel);
        }
        let channel = channels.get_mut(&route).expect("just inserted above");
        if let Some(actor) = session_artifact_id.as_deref().and_then(|artifact_id| self.hub_actor(artifact_id)) {
            channel.rebind_actor(&actor);
        }
        channel.bind_session_artifact(session_artifact_id.clone());
        let seeded = match session_document.filter(|_| !matches!(commands.first(), Some(AppCommand::Infer(_)))) {
            Some((artifact_id, document)) => self.seed_session_guest(channel, &route, instance, &artifact_id, &document, take, scope),
            None => Ok(()),
        };
        let replaces = commands.iter().any(|command| matches!(command, AppCommand::ReplaceDocument { .. }));
        if replaces && hub_bound {
            return Err(Fault { code: HUB_REPLACEMENT_FAULT_CODE.into(), message: HUB_REPLACEMENT_REMEDY.0.into() });
        }
        let mutates = commands.iter().any(|command| matches!(command, AppCommand::View(ViewRequest::Run { .. }) | AppCommand::ReplaceDocument { .. } | AppCommand::FrameworkHistory { .. } | AppCommand::HistoryVerb { .. } | AppCommand::ResolveConflict { .. } | AppCommand::SetMergePolicy { .. } | AppCommand::TransactionCommit { .. } | AppCommand::TransactionUndo { .. } | AppCommand::TransactionRedo { .. }));
        let choices: Vec<GuestChoice> = commands.iter().filter_map(GuestChoice::of).collect();
        let moves_history = commands.iter().any(|command| matches!(command, AppCommand::HistoryVerb { .. } | AppCommand::FrameworkHistory { .. }));
        let seeding_succeeded = seeded.is_ok();
        let frames = match seeded {
            Ok(()) => Box::pin(channel.exchange_scoped(instance, commands, scope)).await,
            Err(fault) => Err(fault),
        };
        if let Some(artifact_id) = session_artifact_id.as_deref().filter(|_| frames.is_ok()) {
            self.record_guest_choices(instance, &route, artifact_id, choices);
        }
        let egress = channel.drain_backbone_egress();
        if self.folder.is_some() {
            if let Some(artifact_id) = session_artifact_id.filter(|artifact_id| (mutates || !egress.is_empty()) && may_save(seeding_succeeded, channel.holds_session_document(instance, artifact_id))) {
                if let Err(fault) = self.persist_folder_guest(&route, instance, &artifact_id, channel, replaces || moves_history) {
                    if replaces || fault.code == semio_os_mcp_port::channel_port::HISTORY_MISMATCH_FAULT_CODE {
                        channel.reseed_session_document(instance);
                    }
                    return match frames {
                        Ok(frames) if frames.iter().any(|frame| matches!(frame, AppFrame::TransactionCommitted { .. })) => Ok(frames.into_iter().map(|frame| match frame {
                            AppFrame::TransactionCommitted { txn_id, edit_id, output, follow_up, .. } => AppFrame::TransactionCommitted { txn_id, edit_id, follow_up, output, relay: Some(semio_os_mcp_port::channel_port::HubRelayOutcome { acknowledged: false, detail: fault.message.clone(), refused: Some(fault.code.clone()) }) },
                            other => other,
                        }).collect()),
                        _ => Err(fault),
                    };
                }
            }
            return frames;
        }
        drop(channels);
        if egress.is_empty() {
            return if hub_bound { frames.map(commits_with_nothing_relayed) } else { frames };
        }
        let (relay, since) = self.relay_target_egress(Some(instance), &route, egress)?;
        let frames = frames?;
        if !moves_history && !frames.iter().any(|frame| matches!(frame, AppFrame::TransactionCommitted { .. })) {
            return Ok(frames);
        }
        let outcome = relay.await_acknowledged(since, HUB_RELAY_ACK_WAIT_MS);
        if let Some(fault) = history_relay_fault(moves_history, &outcome) {
            return Err(fault);
        }
        Ok(frames
            .into_iter()
            .map(|frame| match frame {
                AppFrame::TransactionCommitted { txn_id, edit_id, output, follow_up, .. } => AppFrame::TransactionCommitted { txn_id, edit_id, follow_up, relay: Some(outcome.clone()), output },
                other => other,
            })
            .collect())
    }

    /// 🔌️ Everything [`Self::exchange`] would open before its first command, and nothing else: the
    /// plugin's channel (component resolved, read, hashed, compiled), its guest, and — for a bound
    /// hub document — that document loaded and its backbone bound, in the same order.
    fn activate(&mut self, instance: u32, scope: &ActivationScope) -> Result<(), Fault> {
        let route = self.resolved_route(self.route_for(instance, &[])?, scope)?;
        let session_artifact_id = self.artifact_for(Some(instance), &route);
        let session_document = self.session_document_for(instance, &route);
        #[cfg(not(target_arch = "wasm32"))]
        let _claim = head_courier::HeadCourier::command(&self.heads);
        let mut channels = self.channels.lock().expect("routing channel cache lock poisoned");
        if !channels.contains_key(&route) {
            let channel = open_plugin_artifact_channel_scoped(self.components.as_ref(), &route.plugin_id, route.app_id.as_deref(), &self.actor_label, scope, self.host_driver_policy, self.operation_policy).map_err(routing_fault)?;
            channels.insert(route.clone(), channel);
        }
        let channel = channels.get_mut(&route).expect("just inserted above");
        if let Some(actor) = session_artifact_id.as_deref().and_then(|artifact_id| self.hub_actor(artifact_id)) {
            channel.rebind_actor(&actor);
        }
        channel.bind_session_artifact(session_artifact_id.clone());
        let activated = match (channel.activate(instance, scope), session_document) {
            (Ok(()), Some((artifact_id, document))) => self.seed_session_guest(channel, &route, instance, &artifact_id, &document, true, scope),
            (activated, _) => activated,
        };
        let egress = channel.drain_backbone_egress();
        if self.folder.is_some() {
            if let Some(artifact_id) = session_artifact_id.filter(|artifact_id| !egress.is_empty() && may_save(activated.is_ok(), channel.holds_session_document(instance, artifact_id))) { self.persist_folder_guest(&route, instance, &artifact_id, channel, false)?; }
            return activated;
        }
        drop(channels);
        if !egress.is_empty() {
            self.relay_target_egress(Some(instance), &route, egress)?;
        }
        activated
    }
}

//#endregion 🔖️Routing

// 🔀️ dedyn-fw-os-misc, O1/R11: closes `crate::actions::ArtifactChannel`'s implementor set [Design notes](README.md#source-notes-674).
#[cfg(not(any(test, feature = "testkit")))]
dyn_enum_close! {
    pub enum ArtifactChannels: ArtifactChannel {
        Unbound(UnboundArtifactChannel),
        Plugin(PluginArtifactChannel),
        Routing(RoutingArtifactChannel),
        Shell(ShellRoutedArtifactChannel),
        ShellDirect(ShellArtifactChannel),
    }
}

#[cfg(any(test, feature = "testkit"))]
dyn_enum_close! {
    pub enum ArtifactChannels: ArtifactChannel {
        Unbound(UnboundArtifactChannel),
        Mock(MockArtifactChannel),
        Plugin(PluginArtifactChannel),
        Routing(RoutingArtifactChannel),
        Shell(ShellRoutedArtifactChannel),
        ShellDirect(ShellArtifactChannel),
    }
}

//#region 🔖️ShellRouted

/// 🔀️ The channel a `--folder`/`--hub`-bound gateway that can ALSO reach a live shell runs on: one See [design notes](README.md).
pub struct ShellRoutedArtifactChannel {
    pub binding: Arc<SessionChannelBinding>,
    pub(super) shell: ShellArtifactChannel,
    headless: RoutingArtifactChannel,
}

impl ShellRoutedArtifactChannel {
    pub fn new(binding: Arc<SessionChannelBinding>, catalog: Arc<Catalog>, headless: RoutingArtifactChannel) -> Self {
        let shell = ShellArtifactChannel::new(Arc::clone(&binding), catalog);
        Self { binding, shell, headless }
    }
}

impl ArtifactChannel for ShellRoutedArtifactChannel {
    fn select_target(&mut self, instance: u32, capability_id: &str, target: &ActionTarget) -> Result<ActionTarget, Fault> {
        match self.binding.resolve() {
            ChannelKind::Shell => self.shell.select_target(instance, capability_id, target),
            ChannelKind::Headless => self.headless.select_target(instance, capability_id, target),
        }
    }


    fn select_target_scoped(&mut self, instance: u32, capability_id: &str, target: &ActionTarget, scope: &ActivationScope) -> Result<ActionTarget, Fault> {
        match self.binding.resolve() {
            ChannelKind::Shell => self.shell.select_target_scoped(instance, capability_id, target, scope),
            ChannelKind::Headless => self.headless.select_target_scoped(instance, capability_id, target, scope),
        }
    }

    /// 💡️ An inference is not a shell command and never was: `ShellArtifactChannel` refuses See [design notes](README.md).
    async fn exchange(&mut self, instance: u32, commands: Vec<AppCommand>) -> Result<Vec<AppFrame>, Fault> {
        if matches!(commands.first(), Some(AppCommand::Infer(_) | AppCommand::View(_))) {
            return Box::pin(self.headless.exchange(instance, commands)).await;
        }
        match self.binding.resolve() {
            ChannelKind::Shell => {
                self.shell.pin_plugin(self.headless.plugin_id_for(instance, &commands).ok());
                Box::pin(self.shell.exchange(instance, commands)).await
            }
            ChannelKind::Headless => Box::pin(self.headless.exchange(instance, commands)).await,
        }
    }

    async fn exchange_scoped(&mut self, instance: u32, commands: Vec<AppCommand>, scope: &ActivationScope) -> Result<Vec<AppFrame>, Fault> {
        if matches!(commands.first(), Some(AppCommand::Infer(_) | AppCommand::View(_))) {
            return Box::pin(self.headless.exchange_scoped(instance, commands, scope)).await;
        }
        match self.binding.resolve() {
            ChannelKind::Shell => {
                self.shell.pin_plugin(self.headless.plugin_id_for(instance, &commands).ok());
                Box::pin(ArtifactChannel::exchange_scoped(&mut self.shell, instance, commands, scope)).await
            }
            ChannelKind::Headless => Box::pin(self.headless.exchange_scoped(instance, commands, scope)).await,
        }
    }

    fn activate(&mut self, instance: u32, scope: &ActivationScope) -> Result<(), Fault> {
        match self.binding.resolve() {
            ChannelKind::Shell => self.shell.activate(instance, scope),
            ChannelKind::Headless => self.headless.activate(instance, scope),
        }
    }
}

//#endregion 🔖️ShellRouted

//#region 🔖️HeadlessWorkspace

#[derive(Clone)]
pub struct PluginArtifactBinding {
    pub schema: String,
    pub artifact_kind: String,
    pub plugin_id: String,
    pub app_id: String,
    pub surface_id: Option<String>,
    pub document: Option<Arc<SessionDocumentPair>>,
    pub archive: Option<Arc<Vec<u8>>>,
    /// 🧵️ The hub document actor's own mailbox, when this binding opened one. Every
    /// `MessageEndpoint::Backbone` message the plugin's guest publishes for this document is handed
    /// to it as `ArtifactActorMsg::DocumentBackbone`, which is the actor path that persists the
    /// envelopes and relays them to the hub as `ClientFrame::Commands` — the SAME route the wgpu
    /// shell's `route_document_backbone_effects` drives for a human's edit.
    #[cfg(not(target_arch = "wasm32"))]
    pub backbone: Option<store::sync::ArtifactMailboxSender>,
    /// 🚧️ Why this binding opened no document actor, when it did not. A hub document whose artifact See [design notes](README.md).
    pub backbone_blocked_by: Option<String>,
    /// 🧾️ How many document-backbone messages this binding has handed to its document actor. The
    /// ONE fact that separates "the guest published nothing" from "the actor has it and the socket
    /// has not flushed yet", and the agent is owed it: `action_invoke` answers `SUCCEEDED` for a
    /// transaction the guest committed, which is true and is not the same as "anyone else can see
    /// it". Published by `artifact_open`'s `sessionDocument.relayedBatches`.
    pub relayed: Arc<std::sync::atomic::AtomicU64>,
    /// 🚦️ The document actor's own sync reports, for a binding that opened one.
    pub relay: Arc<HubRelay>,
    /// 🕰️ When the agent last opened or edited this hub document ([`hub_link_tick`]; 0 for a folder artifact): its app's
    /// session document is the one with the latest, and the least recent live link closes first past the bound.
    pub used: u64,
}

impl std::fmt::Debug for PluginArtifactBinding {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("PluginArtifactBinding")
            .field("schema", &self.schema)
            .field("artifact_kind", &self.artifact_kind)
            .field("plugin_id", &self.plugin_id)
            .field("app_id", &self.app_id)
            .field("surface_id", &self.surface_id)
            .field("document_bytes", &self.document.as_ref().map(|pair| pair.pack.len() + pair.spr.len()))
            .field("backbone_blocked_by", &self.backbone_blocked_by)
            .field("relayed", &self.relayed.load(std::sync::atomic::Ordering::Relaxed))
            .field("used", &self.used)
            .finish()
    }
}

//#endregion 🔖️HeadlessWorkspace

#[cfg(all(test, not(target_arch = "wasm32")))]
mod extension_authority_laws {
    use super::*;

    #[test]
    fn lazy_actors_without_an_enabled_owner_refuse_every_target() {
        let actors = LazyExtensionActors {
            source: None,
            actor_label: "test".into(),
            host_driver_policy: serde_json::from_str(include_str!("../../🧪️tests/🧫️fixtures/host-driver-policy.json")).unwrap(),
            operation_policy: serde_json::from_str(include_str!("../../🧪️tests/🧫️fixtures/host-operation-policy.json")).unwrap(),
            channels: HashMap::new(),
        };
        let rows: serde_json::Value = serde_json::from_str(include_str!("extension-authority-cases.json")).unwrap();
        for row in rows.as_array().unwrap() {
            let target = actors.target(row["extension"].as_str().unwrap());
            assert_eq!(target.is_some(), row["available"].as_bool().unwrap());
        }
    }
}

/// 💾️ Only a guest that was seeded with the stored document and still holds it may be saved: a fresh instance left by a
/// failed or abandoned load holds its genesis document, and saving that would replace the stored history.
fn may_save(seeding_succeeded: bool, holds_document: bool) -> bool {
    seeding_succeeded && holds_document
}

/// 🧾️ The edits and history transitions of one stored log, in its order.
fn history_identity(spr: &[u8]) -> Result<(Vec<String>, Vec<String>), Fault> {
    let log = semio_framework_async::block_on(store::os_spr::decode_history(spr, &store::os_spr::DecodeOptions::default()))
        .map_err(|error| Fault { code: semio_os_mcp_port::channel_port::DOCUMENT_REOPEN_FAULT_CODE.into(), message: format!("the history log cannot be read: {error}") })?;
    Ok((log.edits.iter().map(|edit| edit.id.to_string()).collect(), log.transitions.iter().map(|record| record.id.to_string()).collect()))
}

/// 🔁️ A guest that was just seeded answers exactly the stored history, or it is thrown away before any command runs.
fn require_reopened_history(channel: &mut PluginArtifactChannel, instance: u32, stored: &[u8], scope: &ActivationScope) -> Result<(), Fault> {
    let (_, reopened) = channel.read_artifact_pair_scoped(instance, scope)?;
    if history_identity(&reopened)? == history_identity(stored)? {
        return Ok(());
    }
    channel.reseed_session_document(instance);
    Err(Fault { code: semio_os_mcp_port::channel_port::DOCUMENT_REOPEN_FAULT_CODE.into(), message: "the reopened editor does not hold the last saved history; nothing was run or written".to_string() })
}

/// 📮️ A history verb commits nothing the caller could read a relay outcome from, so a hub that did not acknowledge
/// its envelopes fails the exchange instead of answering as if the hub held the new history.
fn history_relay_fault(moves_history: bool, outcome: &semio_os_mcp_port::channel_port::HubRelayOutcome) -> Option<Fault> {
    (moves_history && !outcome.acknowledged).then(|| Fault {
        code: semio_os_mcp_port::channel_port::HUB_RELAY_UNACKNOWLEDGED_FAULT_CODE.to_string(),
        message: format!("this session moved its history, but the hub has not acknowledged it ({}); read history_get before doing anything else", outcome.detail),
    })
}

#[cfg(test)]
mod save_guard_tests {
    #[test]
    fn only_a_seeded_guest_holding_the_document_is_saved() {
        for (seeded, holds, saves) in [(true, true, true), (false, true, false), (true, false, false), (false, false, false)] {
            assert_eq!(super::may_save(seeded, holds), saves);
        }
    }
}

#[cfg(test)]
mod history_relay_tests {
    #[test]
    fn only_an_unacknowledged_history_move_fails() {
        for (moves_history, acknowledged, fails) in [(true, false, true), (true, true, false), (false, false, false)] {
            let outcome = semio_os_mcp_port::channel_port::HubRelayOutcome { acknowledged, detail: "link down".into(), refused: None };
            assert_eq!(super::history_relay_fault(moves_history, &outcome).is_some(), fails);
        }
    }
}
