//! 📔️ Flow extension registry and contribution install surface.

use neural_engine as neural;

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::sync::{LazyLock, Mutex, OnceLock, TryLockError};

use crate::artifact::{with_node_extension, NodeExtension, Widget};
use crate::extensions::schema::{FlowDiagnosticCode, FlowExtensionDiagnostic, FlowExtensionManifest, FlowExtensionSurface};
use neural::{ColdRetire, Dictionary, EvalError, OperatorImpl};
use serde::{Deserialize, Serialize};
use semio_framework_value::{ValueError,ValueRefusalKind,RetirementDemand,retained_clone::{RetainedCloneGrant,RetainedCloneProgress,RetainedCloneStep},retirement::controlled::ControlledRetirement};



// #region 🔖️ExtensionRegistry
/// 🧩️ One installable flow extension (built-in or contributed).
#[derive(Clone, Debug)]
pub struct FlowExtensionSpec {
    pub id: String,
    pub name: String,
    pub version: String,
    pub install: fn(&mut neural::Registry),
}

/// 📋️ Installed extension metadata for host UI and debugging.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FlowExtensionInfo {
    pub id: String,
    pub name: String,
    pub version: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plugin_id: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct ContributedFlowExtension {
    plugin_id: String,
    pub manifest_json: String,
    shadowed: Vec<String>,
}

#[derive(Deserialize, semio_framework_value_derive::FromValue)]
struct FlowExtensionMetadata {
    id: String,
    name: String,
    pub version: String,
}

pub(crate) struct FlowExtensionRegistryState {
    contributed: BTreeMap<String, ContributedFlowExtension>,
    composition: FlowExtensionComposition,
    changes: VecDeque<(u64, BTreeSet<String>)>,
    pub registry: neural::SharedRegistry,
    registry_retirement: neural::RegistryRetirement,
    retired: VecDeque<neural::RegistryRetirement>,
    pub(crate) generation: u64,
}

const RETIRED_REGISTRY_CAPACITY: usize = 16;
const REMEMBERED_CHANGE_CAPACITY: usize = 32;
static FLOW_EXTENSION_STATE: OnceLock<Mutex<FlowExtensionRegistryState>> = OnceLock::new();
static FLOW_PUBLISHED_GENERATION:std::sync::atomic::AtomicU64=std::sync::atomic::AtomicU64::new(0);

/// 🔒️ Serializes every law that mutates the process-wide extension registry — the contribution
/// table, the replacement generation and the retirement queue are ONE singleton shared by the
/// whole test binary, and libtest runs laws on parallel threads by default, so a law that installs
/// a manifest and one that asserts on the generation are otherwise reading each other's state
/// (ticket 26/09/09/PROCEDURAL-3D-END-TO-END). Poisoning is ignored: a law that panicked while
/// holding it has already reported its own failure, and swallowing the poison keeps that one
/// failure from cascading into every later law.
#[cfg(any(test, feature = "protocol-laws"))]
pub static FLOW_EXTENSION_REGISTRY_TEST_LOCK: Mutex<()> = Mutex::new(());

/// 🔒️ Takes [`FLOW_EXTENSION_REGISTRY_TEST_LOCK`] for the duration of one law.
#[cfg(any(test, feature = "protocol-laws"))]
pub fn lock_flow_extension_registry_for_test() -> std::sync::MutexGuard<'static, ()> {
    FLOW_EXTENSION_REGISTRY_TEST_LOCK.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// 🧹️ Drains whatever retired registry versions an earlier law left behind and answers the depth it
/// could NOT free — the baseline a law that MEASURES the retirement queue must judge itself against.
///
/// 🐛️ A version another live law still reads can never be freed from here, and the queue is one
/// process-global singleton, so `retired.is_empty()` at the end of a law is an assertion about the
/// whole binary's history rather than about that law: the four laws that made it passed alone and
/// failed in suite order (ticket 26/09/09/PROCEDURAL-3D-END-TO-END). Bounded, and gives up the
/// moment the queue is empty or a faulted worker owns the cursor — neither is this helper's business
/// to report.
#[cfg(any(test, feature = "protocol-laws"))]
pub fn test_flow_registry_retirement_step(items:usize,copy:usize)->Result<RetainedCloneStep,ValueError>{
 let demand=next_flow_extension_registry_retirement_demands(copy)?;let grant=RetainedCloneGrant{maximum_items:items,maximum_copy_bytes:copy.max(demand.copy_bytes),maximum_capacity_bytes:demand.capacity_bytes,maximum_release_bytes:demand.release_bytes,maximum_depth:demand.depth};
 match cold_turn(grant,|effect|retire_flow_extension_registries_step(copy,effect)){None|Some(Err(semio_framework_value::RetirementPollExit::Pending(_)))=>Ok(RetainedCloneStep::Progress(Default::default())),Some(Ok(step))=>Ok(step),Some(Err(semio_framework_value::RetirementPollExit::Failed(failure)))=>Err(failure.into_value_error())}
}
fn cold_turn<R>(grant:RetainedCloneGrant,run:impl FnOnce(&mut semio_framework_value::RetainedAllocationEffect<'_>)->R)->Option<R>{semio_framework_job::OriginalRetirementPump::new().turn(1<<16,u64::MAX,||Some(0),grant).expect("cold registry retirement turn").with_effect(run).expect("cold registry retirement effect").map(|(output,_)|output)}
#[cfg(any(test, feature = "protocol-laws"))]
pub fn drain_flow_extension_registry_retirements()->usize{for _ in 0..1_000_000{match test_flow_registry_retirement_step(1,4096){Ok(RetainedCloneStep::Complete(_))=>break,Ok(step)if step.progress()==Default::default()=>break,Err(_)=>break,_=>{}}}FLOW_EXTENSION_STATE.get().map_or(0,|state|state.lock().map_or(0,|state|state.retired.len()))}

pub(crate) fn flow_extension_state() -> &'static Mutex<FlowExtensionRegistryState> {
    FLOW_EXTENSION_STATE.get_or_init(|| {
        let composed = build_flow_extension_registry(&BTreeMap::new());
        let (registry, registry_retirement) = neural::SharedRegistry::new(composed.registry);
        Mutex::new(FlowExtensionRegistryState { contributed: BTreeMap::new(), composition: composed.composition, changes: VecDeque::with_capacity(REMEMBERED_CHANGE_CAPACITY), registry, registry_retirement, retired: VecDeque::with_capacity(RETIRED_REGISTRY_CAPACITY), generation: 0 })
    })
}

/// 🔗 Host-linked extension installers — real `OperatorImpl`s compiled into the consuming plugin
/// (procedural/flow). Preferred over `ContributedExtensionStub` until extension-world WIT invoke is wired.
type LinkedFlowExtensionInstall = fn(&mut neural::Registry);

static LINKED_FLOW_EXTENSION_INSTALLERS: LazyLock<Mutex<BTreeMap<String, LinkedFlowExtensionInstall>>> = LazyLock::new(|| Mutex::new(BTreeMap::new()));

/// 🔗 Registers an in-process installer for `extension_id` (e.g. `"brep"`, `"math"`).
pub fn register_linked_flow_extension_installer(extension_id: impl Into<String>, install: LinkedFlowExtensionInstall) {
    LINKED_FLOW_EXTENSION_INSTALLERS.lock().expect("linked flow extension installers").insert(extension_id.into(), install);
}

/// 🔗 Retires the in-process installer registered for `extension_id`, answering the installer that
/// was removed. Registration is not one-way: a process that LINKS an extension pack is a different
/// process from one that only ever receives it as a host contribution, and a law about the second
/// one has no other way to reach that state from inside the first — the served guest links nothing
/// (ticket 26/09/09/PROCEDURAL-3D-END-TO-END). Takes effect on the next registry replacement, the
/// same way [`register_linked_flow_extension_installer`] does.
pub fn unregister_linked_flow_extension_installer(extension_id: &str) -> Option<LinkedFlowExtensionInstall> {
    LINKED_FLOW_EXTENSION_INSTALLERS.lock().expect("linked flow extension installers").remove(extension_id)
}

/// 📮️ A contributed operator whose real implementation lives in another plugin's actor.
///
/// `invocation_address` is the id the HOST resolves an extension actor by, which is the contributing
/// plugin's own `pluginId` (`flow-extension-math`) — NOT the flow manifest's `id` (`math`). The
/// framework's invocation contract addresses extensions by plugin id
/// (`🏛️ShellHost/🧫️fixtures/🔣️extension-invocation.json`, `dispatchInvokeExtensionEffect`), so the
/// translation from the flow domain's own extension id has to happen here, where the owning plugin
/// id is known — raising `manifest.id` instead made every browser evaluation fault
/// `extension.missing` and stall the tick chain (ticket 26/09/09/PROCEDURAL-3D-END-TO-END).
struct ContributedExtensionStub {
    metadata:Option<semio_framework_value_ordered::ordered::SharedOwner<neural::PendingOperatorMetadata>>,
    retirement:semio_framework_value::retirement::controlled::RetainedOwnerGate<Option<ControlledRetirement<ContributedStubSource>>>,
}
#[derive(semio_framework_value::RetireOwned)]
struct ContributedStubSource{metadata:Option<semio_framework_value_ordered::ordered::SharedOwner<neural::PendingOperatorMetadata>>}

impl neural::Operator for ContributedExtensionStub {
    fn receives_lists_whole(&self) -> bool { true }
    /// 🧊️ Keeps synchronous diagnostics on the same declared contribution closure.
    fn retire_cold(mut self:Box<Self>){let mut values=neural::ValueRetirement::default();for _ in 0..1000000{if self.retirement_is_empty(){return}let copy=self.next_retire_copy_byte_demand().unwrap().max(4096);let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:copy,maximum_capacity_bytes:self.next_retire_capacity_byte_demand(copy).unwrap(),maximum_release_bytes:self.next_retire_release_byte_demand().unwrap(),maximum_depth:self.next_retire_depth_demand().unwrap()};if let Some(Err(semio_framework_value::RetirementPollExit::Failed(failure)))=cold_turn(grant,|effect|self.retire_step(effect,&mut values)){panic!("original cold contribution closure failed: {}",failure.into_value_error())}}assert!(self.retirement_is_empty(),"original cold contribution closure did not reach terminal ownership");}
    fn evaluate(&self, input: &Dictionary) -> Result<Dictionary, EvalError> {
        let node_hash = neural::node_hash(&self.metadata.as_ref().unwrap().operator_id, input);
        Err(EvalError::PendingExtension { extension_id: self.metadata.as_ref().unwrap().extension_id.clone(), operator_id: self.metadata.as_ref().unwrap().operator_id.clone(), node_hash })
    }

    fn step_plan(&self,input:Dictionary,grant:RetainedCloneGrant)->Result<(neural::OperatorPlanAdmission,RetainedCloneProgress),(EvalError,Dictionary)>{let Some(metadata)=self.metadata.as_ref()else{return Err((ValueError::literal(ValueRefusalKind::Canceled,"original contribution metadata is closing").into(),input))};neural::OperatorPlanAdmission::pending(metadata,input,grant)}
    fn next_plan_copy_byte_demand(&self,_input:&Dictionary)->Result<usize,ValueError>{Ok(0)}
    fn next_plan_capacity_byte_demand(&self,_input:&Dictionary,_copy:usize)->Result<usize,ValueError>{Ok(0)}
    fn next_plan_release_byte_demand(&self,_input:&Dictionary)->Result<usize,ValueError>{Ok(0)}
    fn next_plan_depth_demand(&self,_input:&Dictionary)->Result<usize,ValueError>{Ok(1)}
    fn retirement_is_empty(&self)->bool{self.metadata.is_none()&&self.retirement.try_lock().is_ok_and(|owner|owner.is_none())}
    fn next_retire_copy_byte_demand(&self)->Result<usize,ValueError>{let owner=self.retirement.try_lock().map_err(|_|ValueError::literal(ValueRefusalKind::WorkLimit,"original contributed retirement gate is occupied"))?;owner.as_ref().map_or(Ok(0),ControlledRetirement::next_copy_byte_demand)}
    fn next_retire_capacity_byte_demand(&self,copy:usize)->Result<usize,ValueError>{let owner=self.retirement.try_lock().map_err(|_|ValueError::literal(ValueRefusalKind::WorkLimit,"original contributed retirement gate is occupied"))?;owner.as_ref().map_or(Ok(0),|owner|owner.next_capacity_byte_demand(copy))}
    fn next_retire_release_byte_demand(&self)->Result<usize,ValueError>{let owner=self.retirement.try_lock().map_err(|_|ValueError::literal(ValueRefusalKind::WorkLimit,"original contributed retirement gate is occupied"))?;owner.as_ref().map_or(Ok(0),ControlledRetirement::next_release_byte_demand)}
    fn next_retire_depth_demand(&self)->Result<usize,ValueError>{let owner=self.retirement.try_lock().map_err(|_|ValueError::literal(ValueRefusalKind::WorkLimit,"original contributed retirement gate is occupied"))?;owner.as_ref().map_or(Ok(usize::from(self.metadata.is_some())),ControlledRetirement::next_depth_demand)}
    fn next_retire_work_demand(&self,body:usize)->Result<u64,ValueError>{let owner=self.retirement.try_lock().map_err(|_|ValueError::literal(ValueRefusalKind::WorkLimit,"original contributed retirement gate is occupied"))?;match owner.as_ref(){Some(owner)=>owner.next_computational_work(body),None=>Ok(2)}}
    fn retire_step(&mut self,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>,_values:&mut neural::ValueRetirement)->Result<RetainedCloneStep,semio_framework_value::RetirementPollExit>{
        let grant=effect.grant();
        if self.retirement_is_empty(){return Ok(RetainedCloneStep::Complete(Default::default()))}if grant.maximum_items==0{return Ok(RetainedCloneStep::Progress(Default::default()))}
        let retirement=self.retirement.get_mut();
        if let Some(owner)=retirement.as_mut(){let step=semio_framework_value::RetirementPollExit::resume(owner.step(grant.maximum_copy_bytes,effect))?;if owner.terminal_is_empty(){*retirement=None}return Ok(if self.metadata.is_none()&&retirement.is_none(){RetainedCloneStep::Complete(step.progress())}else{RetainedCloneStep::Progress(step.progress())})}
        if grant.maximum_depth==0{return Err(ValueError::literal(ValueRefusalKind::DepthLimit,"original contributed stub handoff requires depth").into())}
        *retirement=Some(ControlledRetirement::retain(ContributedStubSource{metadata:self.metadata.take()}));Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,..Default::default()}))
    }
}

/// 🪪️ Why a contributed `flow.extension` manifest could not be admitted, naming the contributing
/// plugin and the decode that refused it.
///
/// A manifest that does not decode contributes ZERO operators and ZERO schemas. Answering `()` for
/// that — `let Ok(manifest) = … else { return }` — let one contributor's malformed `manifestJson`
/// empty a whole extension pack out of the registry while `sync_host_flow_extension_contributions`
/// still returned `Ok` and the installing command still reported success; the surface's only
/// symptom was `unknown kind: <operator>` on every node that needed it, arriving a tick later and
/// nowhere near the contributor that caused it (ticket 26/09/09/PROCEDURAL-3D-END-TO-END,
/// `📓️audit-unknown-kind-2026-09-12.md` §2). A rejection is a fault, never a silent zero.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FlowExtensionManifestRejection {
    pub plugin_id: String,
    pub reason: String,
}

impl FlowExtensionManifestRejection {
    /// 🏷️ The one wire code every surface projects this rejection under — the same code
    /// [`fold_host_flow_extension_contributions`] and [`install_flow_extension_manifest`] raise
    /// when the manifest's own metadata is unreadable, because it is the same fault one decode
    /// earlier.
    pub const CODE: &'static str = "flow.extension-manifest-invalid";

    /// 🌍 English and German, with no default language — surfaces carry both.
    pub fn labels(&self) -> (String, String) {
        (
            format!("Plugin {:?} contributed a flow extension manifest that cannot be read: {}", self.plugin_id, self.reason),
            format!("Plugin {:?} hat ein nicht lesbares Flow-Erweiterungsmanifest beigesteuert: {}", self.plugin_id, self.reason),
        )
    }
}

fn decode_contributed_manifest(plugin_id: &str, manifest_json: &str) -> Result<FlowExtensionManifest, FlowExtensionManifestRejection> {
    semio_framework_pack_json::from_json_str::<FlowExtensionManifest>(manifest_json, semio_framework_pack_json::JsonMemberPolicy::Reject)
        .map_err(|reason| FlowExtensionManifestRejection { plugin_id: plugin_id.to_string(), reason: reason.to_string() })
}

#[cfg(test)]
fn register_contributed_manifest(registry: &mut neural::Registry, plugin_id: &str, manifest_json: &str) -> Result<(), FlowExtensionManifestRejection> {
    let manifest = decode_contributed_manifest(plugin_id, manifest_json)?;
    FlowAdmissionLedger::default().admit(registry, plugin_id, manifest);
    registry.finalize();
    Ok(())
}

/// 📦️ One composed registry and everything known about the contributions in it.
pub(crate) struct FlowComposedRegistry {
    pub registry: neural::Registry,
    pub composition: FlowExtensionComposition,
}

/// 🏗️ Composes one whole registry out of every linked installer and every contributed manifest, each admitted on its own:
/// an unreadable manifest is left out with a diagnostic and the others load.
fn build_flow_extension_registry(contributed: &BTreeMap<String, ContributedFlowExtension>) -> FlowComposedRegistry {
    let mut registry = neural::ColdOwner::new(neural::Registry::new());
    semio_os_flow_artifact_nodes::operators::register(&mut registry);
    let mut ledger = FlowAdmissionLedger::default();
    ledger.reserve(registry.operator_infos().map(|info| info.id.clone()));
    let linked = LINKED_FLOW_EXTENSION_INSTALLERS.lock().expect("linked flow extension installers").clone();
    for install in linked.values() {
        install(&mut registry);
    }
    for (id, entry) in contributed {
        for shadowed in &entry.shadowed {
            ledger.refuse(id, shadowed, FlowDiagnosticCode::DuplicateExtension, "id", id, Some(&entry.plugin_id));
        }
        match decode_contributed_manifest(&entry.plugin_id, &entry.manifest_json) {
            Ok(manifest) => ledger.admit(&mut registry, &entry.plugin_id, manifest),
            Err(rejection) => ledger.refuse(id, &entry.plugin_id, FlowDiagnosticCode::Unreadable, "manifest", &rejection.reason, None),
        }
    }
    registry.finalize();
    FlowComposedRegistry { registry: registry.into_inner(), composition: ledger.finish() }
}

pub(crate) struct FlowRegistryReplacement<'a> { state: &'a mut FlowExtensionRegistryState, generation: u64 }

/// 🎟️ Admits a replacement before constructing any new registry or changing contribution metadata.
pub(crate) fn begin_flow_registry_replacement(state: &mut FlowExtensionRegistryState) -> Result<FlowRegistryReplacement<'_>, &'static str> {
    let generation = state.generation.checked_add(1).ok_or("flow.registry-generation-exhausted")?;
    if state.retired.len() >= RETIRED_REGISTRY_CAPACITY { return Err("flow.registry-retirement-full"); }
    Ok(FlowRegistryReplacement { state, generation })
}

impl FlowRegistryReplacement<'_> {
    pub(crate) fn publish(self, replacement: neural::Registry) {
        let (registry, retirement) = neural::SharedRegistry::new(replacement);
        self.state.retired.push_back(std::mem::replace(&mut self.state.registry_retirement, retirement));
        self.state.registry = registry;
        self.state.generation = self.generation;
        FLOW_PUBLISHED_GENERATION.store(self.generation,std::sync::atomic::Ordering::Release);
    }

    /// 📣️ Publishes one composed registry together with the contribution table it came from and remembers which operators changed.
    fn publish_composed(self, contributed: BTreeMap<String, ContributedFlowExtension>, composed: FlowComposedRegistry) {
        let operators = {
            let before = &self.state.contributed;
            let changed: BTreeSet<&String> = before.keys().chain(contributed.keys()).filter(|id| before.get(*id) != contributed.get(*id)).collect();
            changed_operators(&changed, &self.state.composition, &composed.composition)
        };
        if self.state.changes.len() == REMEMBERED_CHANGE_CAPACITY {
            self.state.changes.pop_front();
        }
        self.state.changes.push_back((self.generation, operators));
        self.state.contributed = contributed;
        self.state.composition = composed.composition;
        self.publish(composed.registry);
    }
}

/// 🪙️ Quotes the same original front registry owner without granting authority.
pub fn next_flow_extension_registry_retirement_demands(copy:usize)->Result<RetirementDemand,ValueError>{
 let Some(state)=FLOW_EXTENSION_STATE.get()else{return Ok(Default::default())};let state=state.try_lock().map_err(|_|ValueError::literal(ValueRefusalKind::WorkLimit,"original registry retirement owner is busy"))?;let Some(owner)=state.retired.front()else{return Ok(Default::default())};if owner.terminal_is_empty(){return Ok(RetirementDemand{depth:1,..Default::default()})}Ok(RetirementDemand{copy_bytes:owner.next_copy_byte_demand()?,capacity_bytes:owner.next_capacity_byte_demand(copy)?,release_bytes:owner.next_release_byte_demand()?,depth:owner.next_depth_demand()?})
}
/// 🧹️ Advances one actual front owner or transfers one empty slot under the incoming full wallet.
pub fn retire_flow_extension_registries_step(body:usize,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,semio_framework_value::RetirementPollExit>{
 let grant=effect.grant();let empty=RetainedCloneProgress::default();if grant.maximum_items==0{return Ok(RetainedCloneStep::Progress(empty))}let Some(state)=FLOW_EXTENSION_STATE.get()else{return Ok(RetainedCloneStep::Complete(empty))};
 let mut state=match state.try_lock(){Ok(state)=>state,Err(TryLockError::WouldBlock)=>return Ok(RetainedCloneStep::Progress(empty)),Err(TryLockError::Poisoned(_))=>return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"original registry retirement is poisoned").into())};
 let Some(owner)=state.retired.front_mut()else{return Ok(RetainedCloneStep::Complete(empty))};
 if owner.terminal_is_empty(){if grant.maximum_depth==0{return Err(ValueError::literal(ValueRefusalKind::DepthLimit,"original registry empty slot requires depth").into())}drop(state.retired.pop_front());let progress=RetainedCloneProgress{copied_items:1,..empty};return Ok(if state.retired.is_empty(){RetainedCloneStep::Complete(progress)}else{RetainedCloneStep::Progress(progress)})}
 let step=semio_framework_value::RetirementPollExit::resume(owner.close_step(body,effect))?;Ok(RetainedCloneStep::Progress(step.progress()))
}

/// 🔌️ Installs a built-in extension spec (idempotent on `id`).
pub fn install_flow_extension(spec: FlowExtensionSpec) -> Result<(), &'static str> {
    let mut state = flow_extension_state().lock().expect("flow extension registry");
    if state.contributed.contains_key(&spec.id) {
        return Ok(());
    }
    let admission = begin_flow_registry_replacement(&mut state)?;
    let mut contributed = admission.state.contributed.clone();
    contributed.insert(
        spec.id.clone(),
        ContributedFlowExtension {
            plugin_id: format!("spec:{}", spec.id),
            manifest_json: serde_json::json!({
                "schema": "flow.extension",
                "id": spec.id,
                "name": spec.name,
                "version": spec.version,
                "activationEvents": ["onStartup"],
                "contributes": { "schemas": [], "operators": [] }
            })
            .to_string(),
            shadowed: Vec::new(),
        },
    );
    let mut composed = build_flow_extension_registry(&contributed);
    (spec.install)(&mut composed.registry);
    composed.registry.finalize();
    admission.publish_composed(contributed, composed);
    Ok(())
}

/// 🗂️ `flow.extension` topic payload shape carried by the open `TopicContribution`.
#[derive(Clone, Debug, semio_framework_value_derive::FromValue)]
#[value(rename_all = "camelCase")]
struct FlowExtensionTopicPayload {
    pub manifest_json: String,
}

const FLOW_EXTENSION_TOPIC: &str = "flow.extension";

/// 📥️ Merges a contributed `flow.extension` manifest from a hot-swapped plugin.
/// 🔌️ Installs or refreshes contributed flow.extension manifests from host-pushed contributionsJson.
/// 🗂️ Reads the open `TopicContribution` (`"flow.extension"` topic) shape per entry.
/// 🪶️ Takes the payload BY VALUE and folds it into the typed map, then drops it before a registry is
/// built: the guest runs in one fixed linear memory
/// ([`semio_framework_trace::GUEST_LINEAR_MEMORY_MAXIMUM_BYTES`]), so the assembled JSON, the parsed
/// manifests and a new registry must never be resident at the same time.
///
/// 🪶️ De-duplication is on the FOLDED map, not on a retained copy of the JSON. An earlier witness
/// held the whole `contributionsJson` in a process-wide `static` for the life of the guest — 293 642
/// bytes of a payload whose parsed form the registry already owns — and it was never even exact for
/// a re-ordered push. The typed map is exact and costs nothing extra, because it is the state the
/// registry is rebuilt from anyway (ticket 26/09/09/PROCEDURAL-3D-END-TO-END).
pub fn sync_host_flow_extension_contributions(contributions_json: String) -> Result<(), &'static str> {
    let contributed = fold_host_flow_extension_contributions(contributions_json);
    let mut state = flow_extension_state().lock().expect("flow extension registry");
    if state.contributed == contributed {
        return Ok(());
    }
    let admission = begin_flow_registry_replacement(&mut state)?;
    let composed = build_flow_extension_registry(&contributed);
    admission.publish_composed(contributed, composed);
    Ok(())
}

/// 🍂️ Folds one assembled `contributionsJson` into the typed contribution map and releases every
/// byte of the JSON that is not part of it — the payload itself, and each entry's non-manifest
/// fields. The manifest text a fold KEEPS is the one copy the registry is rebuilt from; nothing
/// else survives this call.
fn fold_host_flow_extension_contributions(contributions_json: String) -> BTreeMap<String, ContributedFlowExtension> {
    let entries = semio_framework::parse_contributions(&contributions_json);
    drop(contributions_json);
    let mut contributed: BTreeMap<String, ContributedFlowExtension> = BTreeMap::new();
    for entry in entries {
        let Some(topic) = entry.topic_contribution.filter(|topic| topic.topic == FLOW_EXTENSION_TOPIC) else { continue; };
        let mut manifest_json = topic.decode::<FlowExtensionTopicPayload>().map(|payload| payload.manifest_json).unwrap_or_default();
        manifest_json.shrink_to_fit();
        let id = semio_framework_pack_json::from_json_str::<FlowExtensionMetadata>(&manifest_json, semio_framework_pack_json::JsonMemberPolicy::Reject).map_or_else(|_| entry.plugin_id.clone(), |metadata| metadata.id);
        let mut offered = ContributedFlowExtension { plugin_id: entry.plugin_id, manifest_json, shadowed: Vec::new() };
        if let Some(mut held) = contributed.remove(&id) {
            if held.plugin_id < offered.plugin_id {
                std::mem::swap(&mut held, &mut offered);
            }
            offered.shadowed = std::mem::take(&mut held.shadowed);
            if held.plugin_id != offered.plugin_id {
                offered.shadowed.push(held.plugin_id);
                offered.shadowed.sort();
            }
        }
        contributed.insert(id, offered);
    }
    contributed
}

/// 📏️ Largest assembled contributions payload the page assembler will hold. The generation3d
/// closure's nine flow extension manifests are 293 642 characters today (`flow-extension-brep`
/// alone is 190 656), so this is real headroom for a growing closure and not a rubber stamp — it is
/// also the ONLY unbounded quantity in the paged route, every page itself being bounded by
/// `semio_framework::PUBLIC_INVOCATION_STRING_BYTES`.
pub const FLOW_EXTENSION_CONTRIBUTIONS_MAXIMUM_BYTES: usize = 4 * 1024 * 1024;

/// 📄️ Largest page run one contributions payload may claim — the maximum payload divided by the
/// smallest page a producer can usefully send, so a malformed `pageCount` is refused before any
/// buffer is reserved.
pub const FLOW_EXTENSION_CONTRIBUTIONS_MAXIMUM_PAGES: u32 = 4_096;

/// 🧺️ The one in-flight page run. Process-wide exactly like [`FLOW_EXTENSION_STATE`] and
/// `sync_host_flow_extension_contributions`'s own de-duplication witness, because the registry the
/// run installs into is itself process-wide: every app in a plugin component shares it.
static CONTRIBUTIONS_ASSEMBLY: Mutex<FlowContributionsAssembly> = Mutex::new(FlowContributionsAssembly { buffer: String::new(), next_page: 0, page_count: 0 });

struct FlowContributionsAssembly {
    pub buffer: String,
    next_page: u32,
    page_count: u32,
}

impl FlowContributionsAssembly {
    pub fn reset(&mut self) {
        self.buffer.clear();
        self.buffer.shrink_to_fit();
        self.next_page = 0;
        self.page_count = 0;
    }
}

/// 📄️ Admits ONE page of a host-pushed `contributionsJson` and installs the assembled payload the
/// moment its last page lands.
///
/// The host cannot push the payload whole: `validate_public_json_envelope` caps every string in a
/// public command invocation at `semio_framework::PUBLIC_INVOCATION_STRING_BYTES` (4 KiB) before the
/// addressed tool's own wire contract is consulted, so a 293 KiB closure crosses as a 72-page run.
/// Pages are strictly ordered — page 0 restarts the run, any gap discards it — and only the final
/// page reaches [`sync_host_flow_extension_contributions`], which then de-duplicates the whole
/// payload against the last one installed, so a boot that re-pushes an unchanged closure rebuilds
/// no registry and burns no replacement generation.
pub fn sync_host_flow_extension_contributions_page(page: u32, page_count: u32, chunk: &str) -> Result<(), &'static str> {
    if page_count == 0 || page_count > FLOW_EXTENSION_CONTRIBUTIONS_MAXIMUM_PAGES || page >= page_count {
        return Err("flow.contributions-page-address-invalid");
    }
    let mut assembly = CONTRIBUTIONS_ASSEMBLY.lock().map_err(|_| "flow.contributions-assembly-poisoned")?;
    if page == 0 {
        assembly.reset();
        assembly.page_count = page_count;
    } else if assembly.page_count != page_count || assembly.next_page != page {
        assembly.reset();
        return Err("flow.contributions-page-out-of-order");
    }
    if assembly.buffer.len().saturating_add(chunk.len()) > FLOW_EXTENSION_CONTRIBUTIONS_MAXIMUM_BYTES {
        assembly.reset();
        return Err("flow.contributions-payload-envelope");
    }
    assembly.buffer.push_str(chunk);
    assembly.next_page = page + 1;
    if assembly.next_page < page_count {
        return Ok(());
    }
    let payload = std::mem::take(&mut assembly.buffer);
    assembly.reset();
    drop(assembly);
    sync_host_flow_extension_contributions(payload)
}

/// 🧹️ Discards any half-assembled page run — the retirement the app instance owning the paged route
/// calls when it closes, so a run abandoned mid-flight holds no bytes past its owner's lifetime.
pub fn reset_host_flow_extension_contributions_pages() {
    if let Ok(mut assembly) = CONTRIBUTIONS_ASSEMBLY.lock() {
        assembly.reset();
    }
}

/// 📏️ Bytes a half-assembled page run currently retains — the witness the close ladder and the
/// paging law read instead of guessing at the private buffer.
pub fn host_flow_extension_contributions_pending_bytes() -> usize {
    CONTRIBUTIONS_ASSEMBLY.lock().map(|assembly| assembly.buffer.len()).unwrap_or(0)
}

/// 📥️ Installs or replaces the manifest of one extension, refusing it when it cannot be read.
pub fn install_flow_extension_manifest(plugin_id: &str, manifest_json: &str) -> Result<(), &'static str> {
    let manifest = semio_framework_pack_json::from_json_str::<FlowExtensionMetadata>(manifest_json, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|_| FlowExtensionManifestRejection::CODE)?;
    let mut state = flow_extension_state().lock().expect("flow extension registry");
    let admission = begin_flow_registry_replacement(&mut state)?;
    let mut contributed = admission.state.contributed.clone();
    contributed.insert(manifest.id.clone(), ContributedFlowExtension { plugin_id: plugin_id.to_string(), manifest_json: manifest_json.to_string(), shadowed: Vec::new() });
    let composed = build_flow_extension_registry(&contributed);
    if composed.composition.diagnostics.iter().any(|diagnostic| diagnostic.extension_id == manifest.id && matches!(diagnostic.code, FlowDiagnosticCode::Unreadable | FlowDiagnosticCode::InvalidVersion)) {
        composed.registry.retire_cold();
        return Err(FlowExtensionManifestRejection::CODE);
    }
    admission.publish_composed(contributed, composed);
    Ok(())
}

/// 🗑️ Removes a contributed extension and rebuilds the composed registry.
pub fn uninstall_flow_extension(id: &str) -> Result<(), &'static str> {
    let mut state = flow_extension_state().lock().expect("flow extension registry");
    if !state.contributed.contains_key(id) { return Ok(()); }
    let admission = begin_flow_registry_replacement(&mut state)?;
    let mut contributed = admission.state.contributed.clone();
    contributed.remove(id);
    let composed = build_flow_extension_registry(&contributed);
    admission.publish_composed(contributed, composed);
    Ok(())
}

/// 📜️ Lists installed contributed extensions (built-ins are implicit).
pub fn installed_flow_extensions() -> Vec<FlowExtensionInfo> {
    installed_flow_extensions_shared().as_ref().clone()
}

/// 📜️ The same installed-extension projection, SHARED: built once per registry replacement, because
/// [`flow_extension_invocation_address`] is on the preview evaluation hot path
/// (ticket 26/09/09/PROCEDURAL-3D-END-TO-END).
pub fn installed_flow_extensions_shared() -> std::sync::Arc<Vec<FlowExtensionInfo>> {
    flow_extension_state().lock().expect("flow extension registry").composition.installed.clone()
}

/// 🪟️ What every admitted extension contributes besides operators and schemas, in extension id order.
pub fn flow_extension_surfaces() -> std::sync::Arc<Vec<FlowExtensionSurface>> {
    flow_extension_state().lock().expect("flow extension registry").composition.surfaces.clone()
}

/// 🚨️ Every manifest and manifest member the current registry left out.
pub fn flow_extension_diagnostics() -> std::sync::Arc<Vec<FlowExtensionDiagnostic>> {
    flow_extension_state().lock().expect("flow extension registry").composition.diagnostics.clone()
}

/// 🔀️ The operator Flow evaluates on a wire joining two channels whose value types differ: one direct step, never a chain.
pub fn flow_conversion_between(output: &neural::ChannelSpec, input: &neural::ChannelSpec) -> Option<String> {
    if neural::Registry::channel_compatible(output, input) {
        return None;
    }
    flow_conversion_for_types(&output.value_types, &input.value_types)
}

/// 🔌️ The declared converter from one of the `source` value types to one of the `target` ones: what lets a person wire two
/// operators whose types differ.
pub fn flow_conversion_for_types(source: &[String], target: &[String]) -> Option<String> {
    let state = flow_extension_state().lock().expect("flow extension registry");
    source.iter().flat_map(|from| target.iter().map(move |to| (from.clone(), to.clone()))).find_map(|pair| state.composition.conversions.get(&pair).cloned())
}

/// 🔀️ [`flow_conversion_for_types`] for a wire between two operator nodes; evaluation converts nothing that any other node feeds or takes.
pub fn flow_conversion_between_nodes(widgets: &[Widget], from: &str, to: &str, source: &[String], target: &[String]) -> Option<String> {
    let operator = |id: &str| widgets.iter().any(|widget| matches!(widget, Widget::Neuron { id: held, .. } if held == id));
    if operator(from) && operator(to) { flow_conversion_for_types(source, target) } else { None }
}

/// 🪪️ The extension, version and label a node of `operator_id` records in its document.
pub fn flow_node_extension(operator_id: &str) -> Option<NodeExtension> {
    let state = flow_extension_state().lock().expect("flow extension registry");
    let id = state.composition.origins.get(operator_id)?.clone();
    let version = state.composition.surfaces.iter().find(|surface| surface.id == id)?.version.clone();
    let label = state.registry.operator_info(operator_id).map(|info| info.name.clone()).unwrap_or_default();
    Some(NodeExtension { id, version, label })
}

/// 🖊️ Records on a freshly authored neuron widget which extension its operator comes from.
pub fn stamp_flow_node_extension(widget: &mut Widget) {
    if let Widget::Neuron { neuron_kind, params, .. } = widget {
        if let Some(extension) = flow_node_extension(neuron_kind) {
            *params = with_node_extension(std::mem::take(params), &extension);
        }
    }
}

/// 🔁️ Operator ids added, removed or re-declared since `generation`, or `None` when that lies too far back to tell.
pub fn flow_extension_changes(generation: u64) -> Option<BTreeSet<String>> {
    let state = flow_extension_state().lock().expect("flow extension registry");
    let later: Vec<_> = state.changes.iter().filter(|(published, _)| *published > generation).collect();
    if u64::try_from(later.len()).ok() != state.generation.checked_sub(generation) {
        return None;
    }
    Some(later.into_iter().flat_map(|(_, operators)| operators.iter().cloned()).collect())
}

/// 🧠️ Shared composed operator registry for evaluation and catalogue derivation.
pub fn flow_extension_registry() -> neural::SharedRegistry {
    flow_extension_state().lock().expect("flow extension registry").registry.clone()
}

/// 🪢️ Captures the exact preborn registry lease and its installed generation under one existing state lock.
pub fn bootstrap_flow_operator_registry_source()->(neural::SharedRegistry,u64){let state=flow_extension_state().lock().expect("flow extension registry");(state.registry.clone(),state.generation)}
/// 📏️ Quotes only the existing immutable registry lease and installed generation headers.
pub fn flow_operator_registry_source_demands()->RetirementDemand{RetirementDemand{copy_bytes:2*std::mem::size_of::<neural::SharedRegistry>()+std::mem::size_of::<u64>(),depth:1,..Default::default()}}
/// 🪢️ One admitted nonblocking capture never initializes the process registry or rebuilds its catalogue.
pub struct FlowRegistrySourceAdvance{pub source:Option<(neural::SharedRegistry,u64)>,pub progress:RetainedCloneProgress}
pub fn flow_operator_registry_source(effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->Result<FlowRegistrySourceAdvance,ValueError>{
 let d=flow_operator_registry_source_demands();let none=||Ok(FlowRegistrySourceAdvance{source:None,progress:Default::default()});
 if !semio_framework_value::retained_clone::retained_clone_grant_admits(effect.grant(),d)||effect.remaining_work_units()?<1{return none()}
 let Some(original)=FLOW_EXTENSION_STATE.get()else{return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"original Flow registry must be born at bootstrap before job capture"))};
 let state=match original.try_lock(){Ok(state)=>state,Err(TryLockError::WouldBlock)=>return none(),Err(TryLockError::Poisoned(_))=>return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"original Flow registry source is poisoned"))};
 if !effect.performed(1)?{return none()}
 Ok(FlowRegistrySourceAdvance{source:Some((state.registry.clone(),state.generation)),progress:RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()}})
}

/// 🔢 Which replacement of the flow extension registry is installed right now. Bumped exactly once
/// per `FlowRegistryReplacement::commit`, so a derived projection of the registry (the operator
/// catalogue a `FlowHost` indexes) can be cached against it instead of rebuilt per evaluation tick.
pub fn flow_extension_registry_generation() -> u64 {
    FLOW_PUBLISHED_GENERATION.load(std::sync::atomic::Ordering::Acquire)
}

/// 📔️ Reads the neutral contribution registry for hosts using the shared contribution composition.
pub fn flow_operator_registry() -> neural::SharedRegistry {
    flow_extension_registry()
}

/// 🪪️ Why a flow-domain extension id could not be turned into an invocation address, naming BOTH
/// sides of the translation: the flow manifest id that was asked for, and every
/// `<manifest id> → <owning plugin id>` pair the live contribution table actually carries. A
/// producer that drops this on the floor (the old `flowTessellate skipped: …` `eprintln!`) turns a
/// missing contribution into console noise the surface never learns about
/// (ticket 26/09/09/PROCEDURAL-3D-END-TO-END).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FlowExtensionAddressMiss {
    pub extension_id: String,
    pub contributed: Vec<(String, String)>,
}

impl FlowExtensionAddressMiss {
    /// 🏷️ The one wire code every surface projects this miss under.
    pub const CODE: &'static str = "flow.extension-not-contributed";

    /// 🌍 English and German, with no default language — surfaces carry both.
    pub fn labels(&self) -> (String, String) {
        (
            format!("No loaded plugin contributes the flow extension {:?}", self.extension_id),
            format!("Kein geladenes Plugin steuert die Flow-Erweiterung {:?} bei", self.extension_id),
        )
    }
}

/// 🪪️ The ONE flow-manifest-id → owning-plugin-id translation in the repository.
///
/// `Effect::InvokeExtension.extension_id` is resolved by the host against a loaded program's
/// `pluginId` (`flow-extension-brep`), never against the flow manifest's own id (`brep`), so every
/// producer of an invocation — the contributed operator stub's `EvalError::PendingExtension`, the
/// preview tessellate producer, and any status projection that reports on them — must translate
/// here and nowhere else. Unresolvable is a typed [`FlowExtensionAddressMiss`], not an `Option`:
/// the caller owes its surface a fault naming both ids.
pub fn flow_extension_invocation_address(extension_id: &str) -> Result<String, FlowExtensionAddressMiss> {
    let installed = installed_flow_extensions_shared();
    if let Some(address) = installed.iter().find(|info| info.id == extension_id).and_then(|info| info.plugin_id.clone()) {
        return Ok(address);
    }
    Err(FlowExtensionAddressMiss {
        extension_id: extension_id.to_string(),
        contributed: installed.iter().filter_map(|info| info.plugin_id.as_ref().map(|plugin_id| (info.id.clone(), plugin_id.clone()))).collect(),
    })
}


#[cfg(test)]
#[path = "🧪️tests/🧬️contribution/🦀️.rs"]
mod contribution_tests;

#[path = "🧮️composition/🦀️.rs"]
mod composition;
#[cfg(test)]
#[path = "🧪️tests/🧮️composition/🦀️.rs"]
mod composition_tests;
use composition::{changed_operators, FlowAdmissionLedger, FlowExtensionComposition};

#[path = "🌱️seed/🦀️.rs"]
pub mod seed;
pub use seed::seed_flow_eval_node_cache;

#[cfg(test)]
#[path = "🧪️tests/📔️registry/🦀️.rs"]
mod tests;

#[path="📇️catalogue-work/🦀️.rs"]
pub mod catalogue_work;
pub use catalogue_work::{FlowOperatorCatalogue,FlowOperatorCatalogueWork,FlowOperatorInfoMap};

#[path="📇️catalogue-owner/🦀️.rs"]
pub mod catalogue_owner;
pub use catalogue_owner::FlowOperatorCatalogueOwner;
