//! 🪪️ Kernel identifiers, rights, capabilities, invocation records, broker quotas and activation events: the vocabulary every kernel contract names.

use replication::ArtifactDiff;
use replication::UndoPolicy;
use semio_framework_actor::RetainedTurnInput;
use semio_framework_value::DslValue;
use semio_framework_value::ValueError;
use semio_framework_value::ValueRefusalKind;
use semio_framework_value::retained_clone::RetainedCloneGrant;
use semio_framework_value_derive::FromValue;
use semio_framework_value_derive::ToValue;
use serde::Deserialize;
use serde::Serialize;
#[path="🔢️handles/🦀️.rs"]mod decimal_handles;

//#region 🔖️Identifiers
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[derive(semio_framework_value::RetireOwned)]
pub struct ArtifactHandle(pub u128);

/// 🌉️ Hand-written, not derived: `u128` has no `ToValue`/`FromValue` scalar impl (no JavaScript
/// number equivalent), so the mirror carries it as a decimal string — same treatment
/// `BrokerCapabilityGrant.token` gets in `🎠️kernel/🦀️.rs`'s own doc.
impl semio_framework_value::ToValue for ArtifactHandle {
    fn to_value(&self) -> DslValue {
        DslValue::String(self.0.to_string())
    }
}

impl semio_framework_value::FromValue for ArtifactHandle {
    fn from_value(value: DslValue) -> Result<Self, semio_framework_value::ValueError> {
        match value {
            DslValue::String(s) => decimal_handles::parse(&s).map(ArtifactHandle),
            _ => Err(decimal_handles::invalid()),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[derive(semio_framework_value::RetireOwned)]
pub struct WindowHandle(pub u128);

/// 🧬️ Hand-written, not derived — see [`ArtifactHandle`]'s impl doc directly above (same `u128`
/// decimal-string mirror).
impl semio_framework_value::ToValue for WindowHandle {
    fn to_value(&self) -> DslValue {
        DslValue::String(self.0.to_string())
    }
}

impl semio_framework_value::FromValue for WindowHandle {
    fn from_value(value: DslValue) -> Result<Self, semio_framework_value::ValueError> {
        match value {
            DslValue::String(s) => decimal_handles::parse(&s).map(WindowHandle),
            _ => Err(decimal_handles::invalid()),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct AssetHandle(pub u128);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct CapabilityToken(pub u128);

semio_framework_value::artifact_retire_leaf!(CapabilityToken);

/// 🌱️ Hand-written, not derived — see [`ArtifactHandle`]'s impl doc above (same `u128`
/// decimal-string mirror).
impl semio_framework_value::ToValue for CapabilityToken {
    fn to_value(&self) -> DslValue {
        DslValue::String(self.0.to_string())
    }
}

impl semio_framework_value::FromValue for CapabilityToken{fn from_value(value:DslValue)->Result<Self,ValueError>{match value{DslValue::String(text)=>decimal_handles::parse(&text).map(Self),_=>Err(decimal_handles::invalid())}}}

#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, ToValue, FromValue)]
#[serde(transparent)]
#[value(crate = "::semio_framework_value", transparent)]
#[derive(semio_framework_value::RetireOwned)]
#[derive(semio_framework_value::NativeReceive)]
pub struct PluginInstanceId(pub String);

// 🎞️ CW3 kernel cut-over: MutationId/ActorId/ArtifactId/ArtifactVersion/SchemaId moved to [Design notes](README.md#source-notes-86).
pub use ::replication::{ActorId, ArtifactId, ArtifactVersion, MutationId, SchemaId};

/// 🆔️ Identifies one dispatched invocation — of an action *or* a command; both route through the same
/// `KernelMutation`/`UndoGroup` history bookkeeping.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, ToValue, FromValue)]
#[serde(transparent)]
#[value(transparent)]
#[derive(semio_framework_value::RetireOwned)]
pub struct InvocationId(pub String);

#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, ToValue, FromValue)]
#[serde(transparent)]
#[value(transparent)]
pub struct ActionId(pub String);

#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, ToValue, FromValue)]
#[serde(transparent)]
#[value(transparent)]
pub struct CommandId(pub String);

#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, ToValue, FromValue)]
#[serde(transparent)]
#[value(transparent)]
#[derive(semio_framework_value::RetireOwned)]
#[derive(semio_framework_value::NativeReceive)]
pub struct AppInstanceId(pub String);

#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct SchemaVersion(pub String);

#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, ToValue, FromValue)]
#[serde(transparent)]
#[value(crate = "::semio_framework_value", transparent)]
#[derive(semio_framework_value::RetireOwned)]
#[derive(semio_framework_value::NativeReceive)]
pub struct WindowKindId(pub String);

//#endregion 🔖️Identifiers
//#region 🔖️HybridLogicalTimestamp

// 🎯️ W6 kernel unification: re-exports `protocol_core::HybridLogicalTimestamp` now (identical [Design notes](README.md#source-notes-137).
pub use ::replication::HybridLogicalTimestamp;

//#endregion 🔖️HybridLogicalTimestamp
//#region 🔖️Capability

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, ToValue, FromValue, semio_framework_value::RetireOwned)]
#[serde(rename_all = "camelCase")]
#[value(rename_all = "camelCase")]
pub enum Rights {
    Read,
    Write,
    Invoke,
    Open,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, ToValue, FromValue, semio_framework_value::RetireOwned)]
#[serde(rename_all = "camelCase")]
#[value(rename_all = "camelCase")]
pub enum ArtifactKind {
    Document,
    Projection,
    Window,
    Asset,
    Network,
    Backbone,
    Engine,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, ToValue, FromValue, semio_framework_value::RetireOwned)]
#[serde(rename_all = "camelCase")]
#[value(rename_all = "camelCase")]
pub enum Scope {
    Instance,
    App,
    Plugin,
    Global,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, ToValue, FromValue, semio_framework_value::RetireOwned)]
#[serde(rename_all = "camelCase")]
#[value(rename_all = "camelCase")]
pub struct CapabilityRequirement {
    pub artifact: ArtifactKind,
    pub rights: Rights,
    pub scope: Scope,
}

// 🚧️ BLOCKED (26/09/01/RUNTIME-DEPENDENCY-ELIMINATION-FOR-S-PLUGINS-AND-ARTIFACTS): `artifact: [Design notes](README.md#source-notes-192).
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, ToValue, FromValue)]
#[serde(rename_all = "camelCase")]
#[value(rename_all = "camelCase")]
pub struct Capability {
    pub subject: PluginInstanceId,
    pub artifact: ArtifactId,
    pub rights: Rights,
    pub scope: Scope,
}

// 🤝️ Keeps pace with `Capability` above, exactly as that type's own note prescribes: both of this
// struct's field types now carry `ToValue`/`FromValue` (`Capability` by derive, `CapabilityToken` by
// the hand-written u128 decimal-string mirror at `🔖️Capability`'s head), so the blocker the previous
// note described is discharged and the derive follows.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, ToValue, FromValue)]
#[serde(rename_all = "camelCase")]
#[value(rename_all = "camelCase")]
pub struct CapabilityGrant {
    pub token: CapabilityToken,
    pub capability: Capability,
}

//#endregion 🔖️Capability
//#region 🔖️Invocation

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ActionDef {
    pub id: ActionId,
    pub input_schema: SchemaId,
    pub output_schema: SchemaId,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub required_capabilities: Vec<CapabilityRequirement>,
    pub deterministic: bool,
    pub produces_operations: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, ToValue, FromValue)]
#[serde(rename_all = "camelCase")]
#[value(rename_all = "camelCase")]
pub struct ActionInvocation {
    pub id: InvocationId,
    pub app: AppInstanceId,
    pub action: ActionId,
    pub input: DslValue,
    pub actor: ActorId,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[value(default, skip_serializing_if = "Vec::is_empty")]
    pub causal_context: Vec<MutationId>,
}

/// 🎛️ A dispatched invocation of a `CommandDefinition` — the command mirror of `ActionInvocation`.
/// No `causal_context`: commands are not chained off a prior operation the way an action's follow-up can be.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, ToValue, FromValue)]
#[serde(rename_all = "camelCase")]
#[value(rename_all = "camelCase")]
pub struct CommandInvocation {
    pub id: InvocationId,
    pub app: AppInstanceId,
    pub command: CommandId,
    pub input: DslValue,
    pub actor: ActorId,
}

//#endregion 🔖️Invocation
//#region 🔖️Effect

/// 🎫️ Correlates an `Effect` that expects a completion with the `Event::Completed` (or
/// `Event::HttpChunk`/`JobProgress`/`JobCompleted`) that answers it — `request-id = u64` in
/// `📜️wit/📜️types.wit`. Minted host-side per pending request; the guest SDK's request registry
/// (`📓️design-abi.md` §4) parks a future on it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, ToValue, FromValue)]
#[serde(transparent)]
#[value(crate = "::semio_framework_value", transparent)]
#[derive(semio_framework_value::RetireOwned)]
#[derive(semio_framework_value::NativeReceive)]
pub struct RequestId(pub u64);

//#endregion 🔖️Effect

#[derive(Clone, Debug, PartialEq, ToValue, FromValue)]
#[value(rename_all = "camelCase")]
#[derive(semio_framework_value::RetireOwned)]
pub struct AppEvent {
    pub kind: String,
    pub payload: DslValue,
}

#[derive(Clone, Debug, PartialEq, ToValue, FromValue)]
#[value(rename_all = "camelCase")]
#[derive(semio_framework_value::RetireOwned)]
pub struct InverseMutation {
    pub target_mutation: MutationId,
    pub inverse_diff: ArtifactDiff,
    pub base_version: ArtifactVersion,
    #[value(default, skip_serializing_if = "Vec::is_empty")]
    pub dependencies: Vec<MutationId>,
    pub undo_policy: UndoPolicy,
}

#[derive(Clone, Debug, PartialEq, ToValue, FromValue)]
#[value(rename_all = "camelCase")]
#[derive(semio_framework_value::RetireOwned)]
pub struct KernelMutation {
    pub id: MutationId,
    pub document: ArtifactHandle,
    pub base_version: ArtifactVersion,
    pub invocation_id: InvocationId,
    pub diff: ArtifactDiff,
    pub inverse: InverseMutation,
    #[value(default, skip_serializing_if = "Vec::is_empty")]
    pub dependencies: Vec<MutationId>,
    pub author: ActorId,
    pub timestamp: HybridLogicalTimestamp,
}

/// 🧩️ One member edit folded into a group undo — pairs the owning document handle with the edit
/// id inside it, so `UndoGroup.member_edits` can name edits that live on documents other than the
/// group's own `invocation_id` target (composite/child-document dispatch, ticket
/// 26/08/12/UNIFIED-COMPOSABLE-ARTIFACT-SYSTEM `📓️design-full-plan.md` section "1. Kernel
/// primitives" — grouping). Additive only: nothing in this wave constructs one yet.
#[derive(Clone, Debug, PartialEq, Eq, Hash, ToValue, FromValue)]
#[value(rename_all = "camelCase")]
#[derive(semio_framework_value::RetireOwned)]
pub struct EditRef {
    pub document: ArtifactHandle,
    pub edit_id: String,
}

#[derive(Clone, Debug, PartialEq, ToValue, FromValue)]
#[value(rename_all = "camelCase")]
#[derive(semio_framework_value::RetireOwned)]
pub struct UndoGroup {
    pub invocation_id: InvocationId,
    pub mutations: Vec<MutationId>,
    pub inverse_mutations: Vec<InverseMutation>,
    /// ✏️ Cross-document member edits folded into this group's undo (composite dispatch across
    /// parent + child documents) — additive, empty for every group that isn't composite.
    #[value(default, skip_serializing_if = "Vec::is_empty")]
    pub member_edits: Vec<EditRef>,
}

//#region 🔖️Window

#[derive(Clone, Debug, PartialEq, ToValue, FromValue)]
#[value(rename_all = "camelCase")]
pub struct PhysicalSize {
    pub width: u32,
    pub height: u32,
}

#[derive(Clone, Debug, PartialEq, ToValue, FromValue)]
#[value(rename_all = "camelCase")]
pub struct Appearance {
    pub mode: String,
}

#[derive(Clone, Debug, PartialEq, ToValue, FromValue)]
#[value(rename_all = "camelCase")]
pub struct WindowEvent {
    pub kind: String,
    pub payload: DslValue,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WindowKindDef {
    pub id: WindowKindId,
    pub params_schema: SchemaId,
    pub artifact_snapshot_schema: SchemaId,
    pub input_event_schema: SchemaId,
    pub output_schema: SchemaId,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub capabilities: Vec<CapabilityRequirement>,
}

#[derive(Clone, Debug, PartialEq, ToValue, FromValue)]
#[value(rename_all = "camelCase")]
pub struct WindowInput {
    pub window: WindowHandle,
    pub params: DslValue,
    pub document_snapshot: DslValue,
    #[value(default, skip_serializing_if = "Vec::is_empty")]
    pub events: Vec<WindowEvent>,
    pub size: PhysicalSize,
    pub scale_factor: f64,
    pub appearance: Appearance,
}

//#endregion 🔖️Window
//#region 🔖️Event
/// ✅️ The shared `result<pack, fault-bytes>` shape from `📜️wit/📜️types.wit`, carried by
/// `Event::Completed`/`Event::JobCompleted` and `Effect::Respond`. `Err` bytes are an encoded
/// fault the SDK decodes by originating request kind — the host never interprets it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, ToValue, FromValue)]
#[serde(rename_all = "camelCase")]
#[value(crate = "::semio_framework_value", rename_all = "camelCase")]
#[derive(semio_framework_value::RetireOwned)]
#[derive(semio_framework_value::NativeReceive)]
pub enum RequestOutcome {
    Ok(Vec<u8>),
    Err(Vec<u8>),
}

//#endregion 🔖️Event
//#region 🔖️ActivationEvent

/// 🚀️ Why an instance was activated — `📓️design-abi.md` §2's activation-event list, matched
/// against a `manifest::PackageDescriptor.activation_events` declaration at install time.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, ToValue, FromValue)]
#[serde(rename_all = "camelCase", rename_all_fields = "camelCase")]
#[value(rename_all = "camelCase", rename_all_fields = "camelCase")]
#[derive(semio_framework_value::RetireOwned)]
#[derive(semio_framework_value::NativeReceive)]
pub enum ActivationEvent {
    OnCommand { id: String },
    OnViewVisible { id: String },
    OnFileType { ext: String },
    OnArtifactKind { kind: String },
    OnExtensionRequest { point: String },
    OnStartupFinished,
}

//#endregion 🔖️ActivationEvent
//#region 🔖️Budget

/// ⛽️ Caller-requested ceilings contain no Source identity or authority.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize, Serialize, semio_framework_value::NativeReceive, semio_framework_value::RetireOwned)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[value(crate="::semio_framework_value",rename_all = "camelCase", deny_unknown_fields)]
pub struct PollRequestLimits {
    pub retained_policy: semio_framework_value::RetainedCloneGrant,
    pub work_fuel: u64,
    pub fuel: u64,
    pub deadline_us: u64,
    pub max_effects: u32,
    pub max_patch_bytes: u32,
    pub max_frames: u32,
}
impl PollRequestLimits {
    /// 🔒️ Narrows requested data against the actual authenticated scalar loan.
    pub fn narrow(self, authority: semio_framework_actor::OriginalJobBudget) -> Budget {
        let requested = self.retained_policy;
        let granted = authority.retained_policy;
        Budget {
            retained: authority.input,
            retained_policy: semio_framework_value::RetainedCloneGrant {
                maximum_items: requested.maximum_items.min(granted.maximum_items),
                maximum_copy_bytes: requested.maximum_copy_bytes.min(granted.maximum_copy_bytes),
                maximum_capacity_bytes: requested.maximum_capacity_bytes.min(granted.maximum_capacity_bytes),
                maximum_release_bytes: requested.maximum_release_bytes.min(granted.maximum_release_bytes),
                maximum_depth: requested.maximum_depth.min(granted.maximum_depth),
            },
            work_fuel: self.work_fuel.min(authority.fuel),
            fuel: self.fuel.min(authority.fuel),
            deadline_us: self.deadline_us.min(authority.deadline_us),
            max_effects: self.max_effects, max_patch_bytes: self.max_patch_bytes, max_frames: self.max_frames,
        }
    }
}

/** 🧮️ Fixed positional ceilings carried by the owned Core Poll input. */
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize, semio_framework_value::NativeReceive, semio_framework_value::RetireOwned)]
#[value(crate="::semio_framework_value")]
pub struct OwnedCorePollLimits(u32, u32, u32, u32, u32, u64, u64, u64, u32, u32, u32);

impl OwnedCorePollLimits {
    pub const ARITY: usize = 11;

    /// 🔢️ Validates the fixed unsigned scalars in canonical wire order.
    pub fn from_scalars(scalars: [u64; Self::ARITY]) -> Option<Self> {
        let [items, copy, capacity, release, depth, work_fuel, fuel, deadline_us, effects, patch, frames] = scalars;
        let extent = |value| u32::try_from(value).ok();
        Some(Self(extent(items)?, extent(copy)?, extent(capacity)?, extent(release)?, extent(depth)?,
            work_fuel, fuel, deadline_us, extent(effects)?, extent(patch)?, extent(frames)?))
    }

    /// 🔢️ Reads one unsigned scalar in canonical wire order for the streamed JSON writer.
    pub fn scalar_at(&self, index: usize) -> Option<u64> {
        Some(match index {
            0 => self.0.into(),
            1 => self.1.into(),
            2 => self.2.into(),
            3 => self.3.into(),
            4 => self.4.into(),
            5 => self.5,
            6 => self.6,
            7 => self.7,
            8 => self.8.into(),
            9 => self.9.into(),
            10 => self.10.into(),
            _ => return None,
        })
    }

    /// 🪪️ Applies the decoded ceilings to the live authenticated Poll authority.
    pub fn narrow(self, authority: semio_framework_actor::OriginalJobBudget) -> Budget {
        PollRequestLimits::from(self).narrow(authority)
    }
}

impl TryFrom<PollRequestLimits> for OwnedCorePollLimits {
    type Error = semio_framework_value::ValueError;

    fn try_from(request: PollRequestLimits) -> Result<Self, Self::Error> {
        let retained = request.retained_policy;
        let extent = |value| u32::try_from(value).map_err(|_| semio_framework_value::ValueError::literal(
            semio_framework_value::ValueRefusalKind::OwnershipLimit, "owned Core Poll limit exceeds the wasm32 extent",
        ));
        Ok(Self(
            extent(retained.maximum_items)?,
            extent(retained.maximum_copy_bytes)?,
            extent(retained.maximum_capacity_bytes)?,
            extent(retained.maximum_release_bytes)?,
            extent(retained.maximum_depth)?,
            request.work_fuel,
            request.fuel,
            request.deadline_us,
            request.max_effects,
            request.max_patch_bytes,
            request.max_frames,
        ))
    }
}

impl From<OwnedCorePollLimits> for PollRequestLimits {
    fn from(limits: OwnedCorePollLimits) -> Self {
        let OwnedCorePollLimits(items, copy, capacity, release, depth, work_fuel, fuel, deadline_us, max_effects, max_patch_bytes, max_frames) = limits;
        Self {
            retained_policy: semio_framework_value::RetainedCloneGrant {
                maximum_items: items as usize,
                maximum_copy_bytes: copy as usize,
                maximum_capacity_bytes: capacity as usize,
                maximum_release_bytes: release as usize,
                maximum_depth: depth as usize,
            },
            work_fuel,
            fuel,
            deadline_us,
            max_effects,
            max_patch_bytes,
            max_frames,
        }
    }
}

/// ⛽️ Per-turn resource ceiling handed to `reactor::poll` — `📜️wit/📜️reactor.wit`'s `budget`
/// record.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(semio_framework_value::NativeReceive)]
#[value(crate="::semio_framework_value",rename_all="camelCase")]
#[derive(semio_framework_value::RetireOwned)]
pub struct Budget {
    pub retained: RetainedTurnInput,
    pub retained_policy:semio_framework_value::RetainedCloneGrant,
    pub work_fuel:u64,
    pub fuel: u64,
    pub deadline_us: u64,
    pub max_effects: u32,
    pub max_patch_bytes: u32,
    pub max_frames: u32,
}

impl Budget {
    /// 🎟️ One original first turn whose policy and work fuel equal the supplied grant and fuel and whose absolute deadline is `deadline_ms` after `now_us`.
    pub fn original(grant: RetainedCloneGrant, fuel: u64, now_us: u64, deadline_ms: u32, max_effects: u32, max_patch_bytes: u32, max_frames: u32) -> Self {
        let deadline_us = now_us.saturating_add(u64::from(deadline_ms) * 1_000);
        let work = semio_framework_actor::OriginalActorTurnWork { clock_binding: 1, absolute_deadline_us: deadline_us, fuel };
        Self { retained: RetainedTurnInput { operation: 1, generation: 1, epoch: 1, work, grant }, retained_policy: grant, work_fuel: fuel, fuel, deadline_us, max_effects, max_patch_bytes, max_frames }
    }

    /// 📥️ One turn under the supplied original retained input: its grant is the policy, its work carries the absolute deadline, and `fuel` bounds the guest and the work.
    pub fn from_retained(retained: RetainedTurnInput, fuel: u64, max_effects: u32, max_patch_bytes: u32, max_frames: u32) -> Self {
        Self { retained, retained_policy: retained.grant, work_fuel: fuel, fuel, deadline_us: retained.work.absolute_deadline_us, max_effects, max_patch_bytes, max_frames }
    }
}

//#endregion 🔖️Budget
//#region 🔖️TurnResult

/// 🏁️ Outcome of one `reactor::poll` — `📜️wit/📜️reactor.wit`'s `turn-status` variant.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", rename_all_fields = "camelCase")]
#[derive(semio_framework_value::RetireOwned)]
#[derive(semio_framework_value::NativeReceive)]
#[value(crate = "::semio_framework_value", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum TurnStatus {
    Idle,
    MoreWork,
    CheckpointReady { checkpoint: semio_framework_actor::JobCheckpoint },
    Faulted(Vec<u8>),
}

/// 📈️ What a turn actually cost — fed to `BrokerHooks::on_turn_finished` for quota accounting
/// against `QuotaSchema`'s per-turn fields.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Usage {
    pub fuel_used: u64,
    pub effects_emitted: u32,
    pub patch_bytes: u32,
    pub turn_ms: u32,
}

//#endregion 🔖️TurnResult
//#region 🔖️Broker

/// 🔑️ A capability's identity — dotted/colon-scoped strings (`storage.read`, `http:<origin>`, [Design notes](README.md#source-notes-491).
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, ToValue, FromValue)]
#[serde(transparent)]
#[value(crate = "::semio_framework_value", transparent)]
#[derive(semio_framework_value::RetireOwned)]
#[derive(semio_framework_value::NativeReceive)]
pub struct CapabilityId(pub String);

/// 🙏️ A guest's ask for a capability — `📓️design-abi.md` §5. Replaces `CapabilityRequirement`
/// for the plugin/extension actor runtime. The kernel-level `CapabilityRequirement`/`Rights`/
/// `Scope` action-dispatch model (above, `🔖️Capability` region) stays as-is: it has live
/// consumers outside this packet's owned paths (`🔌️plugin/🏗️builder`, `🔌️plugin/🖥️host`,
/// `🔌️plugin/🦀️.rs`) — see this packet's report for the full consumer list.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, ToValue, FromValue)]
#[serde(rename_all = "camelCase")]
#[value(crate = "::semio_framework_value", rename_all = "camelCase")]
#[derive(semio_framework_value::RetireOwned)]
#[derive(semio_framework_value::NativeReceive)]
pub struct CapabilityRequest {
    pub id: CapabilityId,
    pub scope: String,
    pub reason: String,
    #[serde(default)]
    #[value(default)]
    pub optional: bool,
}

/// 📬️ A broker-issued grant answering a `CapabilityRequest` — `📓️design-abi.md` §5. [Design notes](README.md#source-notes-523).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(semio_framework_value::RetireOwned)]
#[derive(semio_framework_value::NativeReceive)]
#[value(crate="::semio_framework_value",rename_all="camelCase")]
pub struct BrokerCapabilityGrant {
    /// 🔢️ `u128` has no JavaScript number equivalent, so the mirror carries it as a decimal string —
    /// same treatment `PluginDependency.version` gets in `🛂️manifest`.
    pub token: CapabilityToken,
    pub id: CapabilityId,
    pub scope: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[value(default,skip_serializing_if="Option::is_none")]
    pub expires_ms: Option<u64>,
}

/// 🔔️ A grant's lifecycle change, delivered as `Event::CapabilityChanged` — revocation
/// invalidates the guest's handle table so its next await on that capability returns
/// `Fault(capability-revoked)`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", rename_all_fields = "camelCase")]
#[derive(semio_framework_value::RetireOwned)]
#[derive(semio_framework_value::NativeReceive)]
#[value(crate="::semio_framework_value",rename_all="camelCase",rename_all_fields="camelCase")]
pub enum CapabilityChange {
    Granted { id: CapabilityId, grant: BrokerCapabilityGrant },
    Revoked { id: CapabilityId },
    Narrowed { id: CapabilityId, grant: BrokerCapabilityGrant },
}

/// 📏️ One scope's resource ceiling — `📓️design-abi.md` §5. Every field is `Option`: `None`
/// inherits from the next scope up in a `QuotaTree` (os → plugin → extension → instance,
/// min-down). A plugin can sit inside its `memory_bytes` limit and still exhaust the host through
/// timers/UI nodes/requests/GPU allocations, which is why the schema is this wide.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize, ToValue, FromValue)]
#[serde(rename_all = "camelCase")]
#[value(rename_all = "camelCase")]
#[derive(semio_framework_value::RetireOwned)]
#[derive(semio_framework_value::NativeReceive)]
pub struct QuotaSchema {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub memory_bytes: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub minimum_memory_bytes: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub fuel_per_turn: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub turn_deadline_ms: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub tables: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub mailbox_len: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub message_bytes: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub outstanding_requests: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub timers: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub storage_bytes: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub network_bytes_per_min: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub ui_nodes: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub patch_bytes: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub patch_hz: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub blob_resident_bytes: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub gpu_ms_per_frame: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub background_ms_per_min: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub log_bytes_per_min: Option<u64>,
}

/// 🌳️ Resolves a `QuotaSchema` for an instance by walking os → plugin → extension → instance,
/// min-down (`None` at any level defers to the next).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QuotaTree {
    pub os: QuotaSchema,
    pub plugin: QuotaSchema,
    pub extension: QuotaSchema,
    pub instance: QuotaSchema,
}

/// 💥️ One quota exceeded, fed to `BrokerHooks::on_breach`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QuotaBreach {
    pub quota: String,
    pub limit: u64,
    pub actual: u64,
}

/// ⚖️ What the scheduler does about a `QuotaBreach` — `BrokerHooks::on_breach`'s return.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum FailureAction {
    Ignore,
    Throttle { after_ms: u64 },
    Suspend,
    Kill,
}

//#endregion 🔖️Broker
//#region 🔖️ExtensionActivation

/// 🔌️ Canonical installed-extension descriptor the host queries at plugin-activation time — [Design notes](README.md#source-notes-655).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExtensionDescriptor {
    pub extension_id: String,
    /// 🔗️ The plugin id this extension extends — contract freeze §4's `extends`.
    pub extends: String,
    pub version: String,
    pub content_hash: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub capabilities: Vec<CapabilityId>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub capability_requests: Vec<CapabilityRequest>,
}

/// 🔍️ Data-driven extends-query: every descriptor whose `extends` names `plugin_id`, order
/// preserved — the ONE call a plugin activation makes, whether zero, one, or the scale fixture's
/// 2,500 synthetic extensions are installed. No branch on `installed.len()` anywhere in this
/// function — the whole point of routing the scale fixture through identical code.
pub async fn extensions_extending<'a>(plugin_id: &str, installed: &'a [ExtensionDescriptor]) -> Vec<&'a ExtensionDescriptor> {
    installed.iter().filter(|descriptor| descriptor.extends == plugin_id).collect()
}

/// 🔒️ "capabilities scoped to the parent" — intersects an extension's own capability asks with
/// its parent plugin's already-effective set, so an extension actor can never end up holding a
/// capability its host plugin does not itself hold (`📓️design-abi.md` §5's admission formula,
/// the same intersection `BrokerHooks`'s own module doc names: "effective permissions = extension
/// requests ∩ the host plugin's extension-point allowance ∩ ..."). Order follows `requested`.
pub async fn scope_capabilities_to_parent(parent_effective: &[CapabilityId], requested: &[CapabilityId]) -> Vec<CapabilityId> {
    requested.iter().filter(|id| parent_effective.contains(id)).cloned().collect()
}

//#endregion 🔖️ExtensionActivation

#[cfg(test)]
use replication::wire::command_ingress::COMMAND_BATCH_MAXIMUM_ITEMS;
#[cfg(test)]
use replication::wire::command_ingress::COMMAND_PAGE_MAXIMUM_BYTES;
#[cfg(test)]
use replication::wire::command_ingress::CommandBatch;
#[cfg(test)]
use replication::wire::command_ingress::CommandBatchDriver;
#[cfg(test)]
use replication::wire::command_ingress::CommandBatchProgress;
#[cfg(test)]
use replication::wire::command_ingress::CommandDriverRegistry;
#[cfg(test)]
use replication::wire::command_ingress::CommandEnvelope;
#[cfg(test)]
use replication::wire::command_ingress::CommandEnvelopeSet;
#[cfg(test)]
use replication::wire::command_ingress::CommandIngressStatus;
#[cfg(test)]
use replication::wire::command_ingress::CommandPageSet;
#[cfg(test)]
use replication::wire::command_ingress::FixedCommandPage;
#[cfg(test)]
use replication::wire::command_ingress::PagedCommand;
#[cfg(test)]
use replication::wire::command_ingress::RejectedCommandBuild;
#[cfg(test)]
use replication::wire::command_ingress::RejectedCommandBuildRegistry;
#[cfg(test)]
use semio_framework_diagnostic::Fault;

//#region 🔖️ExtensionActivation
#[cfg(test)]
#[path = "../🧪️tests/🔬️extension-activation/🦀️.rs"]
mod extension_activation_tests;
//#endregion 🔖️ExtensionActivation
