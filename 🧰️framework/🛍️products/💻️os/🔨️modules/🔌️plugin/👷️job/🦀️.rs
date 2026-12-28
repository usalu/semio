extern crate semio_os_kernel as store;
pub(crate) use semio_plugin_job_receiving::original_steps::{acted,adopted,begin,born,built,built_with,forgotten,forward,funds,moved,paid,produced,replied,retired,retired_poll,settle,unbuilt};
pub use semio_plugin_host_configuration::OriginalHostConfiguration;
pub use semio_plugin_job_receiving::original_steps;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as vcs;
extern crate semio_os_kernel as pack;

#[cfg(test)]
use semio_framework_value_testing_allocator as _;
#[cfg(any(test, feature = "artifact-app-testing"))]
use semio_plugin_window_transient::window_transient::WindowTransientSnapshot;
#[cfg(any(test, feature = "artifact-app-testing"))]
use semio_plugin_decl_app::tool_contract::artifact_owned_tool_job_context_identity_digest;
#[cfg(any(test, feature = "artifact-app-testing"))]
use semio_plugin_decl_app::tool_contract::BOUNDED_FIRST_STEP_FACTORY;
#[cfg(any(test, feature = "artifact-app-testing"))]
use semio_plugin_decl_tool_records::ToolOwnerWitness;
#[cfg(any(test, feature = "artifact-app-testing"))]
use semio_plugin_decl_app::tool_contract::ArtifactBoundedFirstStepProof;
#[cfg(any(test, feature = "artifact-app-testing"))]
use semio_plugin_decl_app::tool_contract::ArtifactToolFactoryRegistry;
#[cfg(any(test, feature = "artifact-app-testing"))]
use semio_plugin_decl_app::tool_contract::ArtifactOwnedToolJobFactory;
#[cfg(any(test, feature = "artifact-app-testing"))]
use semio_plugin_ownership::bounded_ownership::PluginLifecycleStep;
#[cfg(any(test, feature = "artifact-app-testing"))]
use semio_plugin_decl_tool_records::ArtifactToolPublicationLane;
#[cfg(any(test, feature = "artifact-app-testing"))]
use semio_plugin_decl_views::tool_run_contract::ToolRunRetargetableJob;
use semio_plugin_decl_tool_records::decode_typed_operation_fault_page;
use semio_plugin_decl_tool_records::ArtifactBoundedToolFault;
use semio_plugin_decl_app::tool_contract::ArtifactToolCompletionValue;
use semio_plugin_decl_app::tool_contract::TypedOperationResultLane;
use semio_plugin_decl_app::tool_contract::ArtifactToolCompletion;
use semio_plugin_decl_app::tool_contract::ArtifactToolCompletionRejection;
use semio_plugin_decl_emission::child_emit_preparation::ChildEmitPreparationStep;
use semio_plugin_window_config::WindowConfigSnapshot;
#[cfg(any(test, feature = "artifact-app-testing"))]
use semio_plugin_window_config::WindowConfigOwner;
use semio_framework_value::DslValue;
use protocol::{OpBinary, OpText};
use semio_framework::kernel::UiDirtyScope;
use semio_framework::kernel::{Effect, HistoryPatch, InvocationResult};
use semio_framework::{Fault, FaultCode, FaultFrom, FaultOrigin};
/// 🧬️ SEMANTIC-UI-CONTRACT-AND-RENDERER-FAMILY (`sdk-flip`, 26/08/20): the choke point. Every
/// UI-bearing plugin in the fleet imports its UI vocabulary through THIS block, so flipping it
/// here redirects all 33 at once — `ui_wgpu` leaves the guest dependency graph entirely
/// (registrar-request: drop it from this crate's `Cargo.toml`, add `semio-ui-contract`
/// and `semio-ui-runtime` in its place). `Ui*Node`/`UiPresence`/`UiControlNode`/
/// `ActionDescriptor` have no drop-in replacement of the same name — see
/// `📓️recipe-plugin.md` in this ticket's folder for the variant-by-variant mechanical
/// translation (`UiNode::Text{..}` → `ui::text(..)`, `ActionDescriptor` → `ActionBinding`, …).
/// `ui::*` is the contract crate's own builder DSL (`ui::stack()`, `ui::button()`, …); the bare
/// glob brings every contract type (`Component`, `UiPatch`, `Label`, `ActionId`, …) into scope
/// too, since this module already used every one of the old wgpu-target types unqualified.
use semio_ui_contract::*;
use semio_framework_value_derive::{FromValue, ToValue};
#[cfg(any(test, feature = "artifact-app-testing"))]
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
#[cfg(any(test, feature = "artifact-app-testing"))]
use store::os_store::store_schema::ArtifactCommand;
use pack::snapshot::ArtifactPack;
use store::{Mutation, MutationDiff};
use semio_framework_value::{RetirementDemand, ValueError};
use semio_framework_value::retained_clone::{RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep};
use semio_plugin_decl_tool_records::completion_fault::ArtifactCompletionFault;
use std::mem::ManuallyDrop;
use semio_framework_value::retirement::controlled::ControlledRetirement;
#[cfg(any(test, feature = "artifact-app-testing"))]
use semio_plugin_ownership::bounded_ownership::plugin_demand_grant;
#[cfg(any(test, feature = "artifact-app-testing"))]
use semio_plugin_operation::ToolOperationKey;
#[cfg(any(test, feature = "artifact-app-testing"))]
use semio_plugin_store_lifecycle::store_lifecycle::ArtifactOwnedDisposer;
#[cfg(any(test, feature = "artifact-app-testing"))]
use semio_plugin_interaction::interaction_topology::INTERACTION_ACTION_IDS;
use semio_plugin_decl_views::child_view::MemberKey;
#[cfg(any(test, feature = "artifact-app-testing"))]
use semio_plugin_decl_emission::ActionMeta;
use semio_plugin_ownership::bounded_ownership::ARTIFACT_LIVE_OUTPUT_SLOTS;
use semio_plugin_decl_app::ArtifactApp;
use semio_plugin_decl_emission::ChildEmit;
use semio_plugin_decl_emission::Emit;
use semio_plugin_decl_app::app_emission::EphemeralEmit;
use semio_plugin_decl_views::InteractionHoverState;
use semio_plugin_decl_views::child_view::ChildContentView;
use semio_plugin_decl_views::history_view::HistoryView;
use semio_plugin_interaction::interaction_topology::is_inline_interaction_verb;
use semio_plugin_decl_views::PeerPresenceRoot;
use semio_plugin_ownership::sdk_fault::plugin_sdk_fault;
#[cfg(any(test, feature = "artifact-app-testing"))]
use semio_plugin_window_kits::AppActionRegistry;
#[cfg(any(test, feature = "artifact-app-testing"))]
use crate::reserved_jobs::QualifiedBoundedFirstStepProof;
#[cfg(any(test, feature = "artifact-app-testing"))]
use crate::lifted_full_operation_job::TypedCommandFullOperationJobFactory;

pub use crate::lifted_job::is_tool_run_action_id;

/// 🧬️ Generic wrapper turning any typed {@link ArtifactApp} into the object-safe runtime
/// {@link PluginApp}. Owns a persistent `ArtifactStore<Snapshot, Mutation>` — the single source of
/// truth for the app's document across every call — intercepts the six injected history actions into
/// `ArtifactCommand`s, dispatches `Apply` or a tool transaction's commands for typed operations, and builds an
/// `InvocationResult` whose inverses come from the just-recorded `Edit.inverse`. A snapshot+history
/// cache keyed on `(store generation, log generation, history filter)` keeps renders O(1). Holds an
/// {@link AppActionRegistry} to enforce the actions contract before/after delegating to the app.
/// Host `ArtifactSession` already mirrors opaque document/config/draft packs; typed stores here
/// remain guest-owned until `AppCommand::PureCommand` returns `AppFrame::Emit` for host apply.
/// 🔀️ Guest-side transaction membership state (contract-freeze.md §5.2/§5.6/§5.8-§5.10):
/// captured by `VcsArtifactApp::transaction_prepare` when this instance accepts a
/// `TransactionPrepare` and consumed by `transaction_commit`, which applies `ops` as exactly
/// ONE `Edit` (`group_id = txn_id`, every `MutationMeta.origin = origin`) — the
/// one-edit-per-member invariant `store::os_store::composition_coordinator::CompositionCoordinator::undo_group`'s tail-based group
/// undo depends on. `base_generation` is the store generation `transaction_prepare` observed;
/// `transaction_commit` rejects (`transaction.generation-mismatch`) if the live generation has
/// since moved.
#[doc(hidden)]
pub struct PendingTransaction<Op> {
    pub txn_id: String,
    pub ops: Vec<Op>,
    pub children: Vec<ChildEmit>,
    pub origin: protocol::MutationOrigin,
    pub transaction: Option<protocol::TransactionRef>,
    pub base_generation: u64,
}

/// 🧾️ The op packs one dispatch produced, per lane, as the channel's `AppFrame::Emit` carries them:
/// `document`/`config`/`draft` are `protocol::encode_ops_vec` packs, `children` the owned-child share
/// ([`ChildEmit::encode_groups`]), filled only by the agent preview (an applying dispatch has already
/// committed its children in-guest).
#[derive(Clone, Debug, Default, PartialEq,semio_framework_value::RetireOwned)]
#[value(crate="::semio_framework_value")]
pub struct EmitWire {
    pub document: Vec<u8>,
    pub config: Vec<u8>,
    pub draft: Vec<u8>,
    pub children: Vec<u8>,
}

/// 🧷️ The lanes of one previewed verb that never travel as operation bytes: the previewing instance keeps them under
/// `ticket` with the caller's view state, and applies them once the verb's transaction committed (`ApplyViewOps`).
pub struct HeldViewLanes<A: ArtifactApp> {
    pub ticket: u64,
    pub view_state: Option<std::sync::Arc<semio_framework::manifest::ViewModel>>,
    pub window_config: Vec<semio_plugin_window_config::WindowConfigMutation>,
    pub interaction_writes: Vec<semio_plugin_decl_emission::InteractionWrite>,
    pub interaction_verbs: Vec<(String, Option<DslValue>)>,
    pub presence: Vec<A::PresenceMutation>,
    pub transient: Vec<A::TransientMutation>,
    pub window_transient: Vec<semio_plugin_window_transient::window_transient::EphemeralWrite>,
}

/// 🗄️ How many previewed verbs' held lanes one instance keeps; the oldest goes first.
pub const HELD_VIEW_LANES_MAXIMUM: usize = 8;

/// 🧷️ The lanes that follow a carried verb's commit instead of refusing it: its notices are reported, the other lanes are
/// held in the previewing instance ([`HeldViewLanes`]) and applied after the commit.
#[doc(hidden)]
pub const AGENT_LANE_HELD_LANES: [&str; 6] = ["a notice", "selection changes", "window configuration changes", "presence changes", "transient state changes", "window transient state changes"];

/// 🔀️ A `dispatch_emit` gesture whose `artifact_mutations` carried foreign steps (contract
/// §5.1) — stashed instead of applied, drained by `plugin_exchange` via
/// `PluginApp::take_pending_transaction_proposal` and framed as `AppFrame::TransactionProposal`.
pub struct TransactionProposalDraft {
    pub local_ops: Vec<Vec<u8>>,
    pub foreign: Vec<protocol::ForeignStep>,
}

#[doc(hidden)]
#[cfg(any(test, feature = "artifact-app-testing"))]
pub fn test_unregistered_tool_job_admission_rejected<A: ArtifactApp>(catalog: &AppActionRegistry, generated: &[&str]) -> bool {
    crate::reserved_jobs::tool_job_registration::<A>(catalog, A::APP_ID, A::DOCUMENT_SCHEMA, generated, &semio_framework::ActionBus::new(), &BTreeMap::new()).is_err()
}

/// 🧪 Executes hostile proof substitutions inside the private authority module in test builds only.
#[doc(hidden)]
#[cfg(any(test, feature = "artifact-app-testing"))]
pub fn test_retained_factory_proof_join<A, F, G, W>(mut catalog: AppActionRegistry, controller: &'static str, tool: &'static str, factory: F)
where
    A: ArtifactApp,
    F: ArtifactOwnedToolJobFactory<Owner = A>,
    G: ArtifactOwnedToolJobFactory<Owner = A>,
    W: ArtifactApp,
{
    let fixture: Value = serde_json::from_str(include_str!("../🧪️tests/🧫️fixtures/🔬️tool-factory-proof.json")).expect("language-neutral factory join fixture");
    let bus = semio_framework::ActionBus::new();
    let empty_bus = semio_framework::ActionBus::new();
    let contract = semio_framework::ToolJobFactory::execution_contract(&factory);
    let mut factories = ArtifactToolFactoryRegistry::<A>::new(&bus, controller);
    factories.register(factory).expect("exact app-owned factory");
    let registrations = factories.finish();
    let mut declaration = catalog.actions.get("noopMutation").expect("fixture action").clone();
    declaration.semantics.execution.interactive_job = semio_framework::InteractiveJobClassification::Migrated;
    catalog.actions.insert(tool.into(), declaration);
    let exact = ArtifactBoundedFirstStepProof::new::<A>(file!(), controller, "TestRetainedCommandFactory", tool, A::DOCUMENT_SCHEMA, contract).with_factory_type::<A, F>();
    for case in fixture["cases"].as_array().expect("join cases") {
        let mut row = exact.clone();
        let mut registered = registrations.clone();
        let mut live_bus = &bus;
        let change = case["change"].as_str().expect("case change");
        match change {
            "none" | "duplicate" => {}
            "missingType" => row.factory_type_id = None,
            "wrongType" => row.factory_type_id = Some(std::any::TypeId::of::<A>()),
            "sameOwnerDifferentFactory" => row = row.with_factory_type::<A, G>(),
            "wrongTypeName" => row.factory_type_name = Some(std::any::type_name::<A>()),
            "wrongFactory" => row.factory = "NotTheRegisteredFactory",
            "wrongOwner" => row.owner = ToolOwnerWitness::of::<W>(),
            "wrongController" => row.controller_id = "s.test.other@1/*#editor",
            "wrongDocumentSchema" => row.artifact_schema = "semio.test.other.v1",
            "wrongTool" => row.tool_id = "otherTool",
            "wrongContract" => row.contract = semio_framework::ToolExecutionContract::resumable(4_096, 5, 1, 4_096, 7_500, 1, 1),
            "wrongPayloadSchema" => registered.get_mut(tool).expect("registered tool").schema_id = "wrong.payload.schema".into(),
            "missingRegistration" => registered.clear(),
            "differentBus" => live_bus = &empty_bus,
            "sentinel" => {
                row.factory = BOUNDED_FIRST_STEP_FACTORY;
                row.factory_type_id = None;
                row.factory_type_name = None;
            }
            other => panic!("unknown fixture change {other}"),
        }
        let rows = if change == "duplicate" { vec![row.clone(), row] } else { vec![row] };
        let actual = crate::reserved_jobs::validate_tool_job_rows::<A>(&catalog, controller, A::DOCUMENT_SCHEMA, &[tool], live_bus, &registered, rows);
        assert_eq!(actual.is_ok(), case["accepted"].as_bool().expect("expected admission"), "{}", case["id"]);
        if let Ok((resolved_controller, generic)) = actual {
            assert_eq!(resolved_controller, controller);
            assert!(generic.is_empty(), "a registered custom factory must never construct the generic fallback");
        }
    }
    assert!(TypedCommandFullOperationJobFactory::<A>::from_proof(QualifiedBoundedFirstStepProof { owner: exact.owner, row: exact }).is_none());
    let generic = ArtifactBoundedFirstStepProof::new::<A>(file!(), controller, BOUNDED_FIRST_STEP_FACTORY, tool, A::DOCUMENT_SCHEMA, contract);
    let (_, mut generic_proofs) = crate::reserved_jobs::validate_tool_job_rows::<A>(&catalog, controller, A::DOCUMENT_SCHEMA, &[tool], &empty_bus, &BTreeMap::new(), vec![generic]).expect("unregistered exact generic reducer remains supported");
    assert_eq!(generic_proofs.len(), 1);
    assert!(TypedCommandFullOperationJobFactory::<A>::from_proof(generic_proofs.pop().expect("generic proof")).is_some());
}

/// 📏️ Largest `setContributions` raw JSON wire ONE app must admit — the host hands a receiver the
/// whole capability closure that receiver's registry `consumes` row names, in one crossing, and
/// the guest re-encodes it as `["setContributions",{"json":…}]` before
/// `admit_command_json_with_proof` prices it against the addressed tool's `max_raw_wire_bytes`.
///
/// 📐️ Measured 2026-09-16 over the built dev manifests (ticket
/// 26/08/28/DEMONSTRATOR-END-TO-END-ALL-APPS): the demonstrator consumes `cad.computer` (4
/// extensions), `process.machines` (4) and `sourcing.module` (3) — 29 909 bytes of pack JSON,
/// 38 081 bytes once escaped into the command wire. This is that, rounded to 48 KiB so it stays
/// under the 64 KiB contiguous guest-allocation ceiling with room for one more extension. An app
/// that declares the app-wide default instead refuses the real pack with
/// `typed command raw JSON exceeds its registered retained-page admission`.
pub const CONTRIBUTIONS_COMMAND_RAW_WIRE_BYTES: usize = 49_152;

pub const TYPED_OPERATION_MAXIMUM_RETRIES: u8 = 2;

/// 🏃️ Upper bound on worker pump iterations one reactor turn spends on a single mounted worker
/// session — a Worker-stage typed operation or a live artifact-envelope decode.
pub const INTERACTIVE_TURN_WORKER_PUMPS: usize = 256;

/// ⏱️ Wall-clock slice one reactor turn spends driving one mounted worker session: half of the hard eight-millisecond step ceiling (`MAINTENANCE_LANE_WALL_US` is 4 ms). Measured on the 3D translate law (ticket 26/11/22 GET-PUZZLE-PLUGIN-WORKING-END-TO-END, `p1-3d.md`): no pump run ever stopped on this wall (`pump.stop.wall` absent), only on items, phase items and stage.
pub const INTERACTIVE_TURN_WORKER_WALL_US: u64 = 4_000;

/// 🧮️ The worker wall of one turn that has `turn_remaining_us` left: [`INTERACTIVE_TURN_WORKER_WALL_US`], or the shared nested-step share of the turn (`semio_framework_trace::scaled_step_budget_us`, the remaining time clamped at `GUEST_LIFECYCLE_TURN_CEILING_US` so an unbounded deadline stays finite), so a seconds-long interpreted turn is not ended after four milliseconds of pumping. Cases: `⏱️worker-wall/🔣️.json`.
pub fn interactive_turn_worker_wall_us(turn_remaining_us: u64) -> u64 {
    semio_framework_trace::scaled_step_budget_us(INTERACTIVE_TURN_WORKER_WALL_US, turn_remaining_us.min(semio_framework_trace::GUEST_LIFECYCLE_TURN_CEILING_US))
}

/// 🕳️ How many steps in a row may make no progress while the pool still runs jobs, before the visit ends.
pub const WORKER_VISIT_IDLE_STEPS: u32 = 3;

/// 🔂️ Whether one visit steps its mounted worker again: the last step made progress, or the pool ran a job and fewer than
/// [`WORKER_VISIT_IDLE_STEPS`] steps in a row made none, and neither the turn's items nor its time is spent.
pub fn worker_visit_continues(idle: u32, pumped: bool, items_left: usize, expired: bool) -> bool {
    (idle == 0 || pumped && idle < WORKER_VISIT_IDLE_STEPS) && items_left != 0 && !expired
}

#[cfg(test)]
mod worker_visit_laws {
    use super::worker_visit_continues;

    #[test]
    fn a_visit_goes_on_while_steps_or_pool_jobs_move_and_stops_at_every_bound() {
        assert!(worker_visit_continues(0, false, 1, false));
        assert!(worker_visit_continues(1, true, 1, false), "a submitted step whose job just ran is consumed in the same visit");
        assert!(!worker_visit_continues(1, false, 1, false), "nothing moved");
        assert!(!worker_visit_continues(3, true, 1, false), "other queued work never holds a visit that gets nowhere");
        assert!(!worker_visit_continues(0, true, 0, false), "items spent");
        assert!(!worker_visit_continues(0, true, 1, true), "time spent");
    }
}

/// 🛎️ Whether a worker pump that began at `started_us` has used its scaled wall at `now_us`, against the turn's `deadline_us`.
pub fn interactive_turn_worker_wall_reached(deadline_us: u64, started_us: u64, now_us: u64) -> bool {
    now_us.saturating_sub(started_us) >= interactive_turn_worker_wall_us(deadline_us.saturating_sub(started_us))
}

#[cfg(test)]
mod worker_wall_laws {
    use super::*;
    #[test]
    fn the_worker_wall_matches_the_language_agnostic_rows() {
        let rows: serde_json::Value = serde_json::from_str(include_str!("⏱️worker-wall/🔣️.json")).expect("worker wall rows");
        for row in rows["wall"].as_array().expect("wall rows") {
            assert_eq!(interactive_turn_worker_wall_us(row["turnRemainingUs"].as_u64().unwrap()), row["wallUs"].as_u64().unwrap(), "{}", row["name"]);
        }
        for row in rows["reached"].as_array().expect("reached rows") {
            assert_eq!(interactive_turn_worker_wall_reached(row["deadlineUs"].as_u64().unwrap(), row["startedUs"].as_u64().unwrap(), row["nowUs"].as_u64().unwrap()), row["reached"].as_bool().unwrap(), "{}", row["name"]);
        }
    }
}

/// 🏃️ Publication units one continuation unit may run before it hands its turn back, the exact twin of
/// [`INTERACTIVE_TURN_WORKER_PUMPS`] for the publication ladder.
pub const TYPED_OPERATION_PUBLICATION_PUMPS: usize = 256;

/// 🩺️ Consecutive unchanged publication units before one stalled typed operation is named on the
/// diagnostic channel — far above any legitimate multi-unit ladder step, so a healthy operation
/// never prints.
#[doc(hidden)]
pub const TYPED_OPERATION_STALL_WITNESS_FLOOR: u64 = 64;

/// 🛑️ Unchanged `Publishing`-stage units before the operation is terminated with
/// `interactive-job.publication-stalled` rather than left spinning. A power of two so the stall
/// trace's own streak rule names it on the way past.
#[doc(hidden)]
pub const TYPED_OPERATION_STALL_FAULT_CEILING: u64 = 4_096;

/// 🏗️ Consecutive non-yielding `Worker` turns in which an operation's producer build spends nothing before it is terminated with `interactive-job.producer-unfunded`: a preparation grant below the construction floor can never fund the build, and an unbuilt producer is not a running job that may legitimately stay silent.
#[doc(hidden)]
pub const WORKER_PRODUCER_UNFUNDED_CEILING: u64 = 256;

#[doc(hidden)]
pub const TYPED_OPERATION_HOST_OUTBOX_SLOTS: usize = 64;

pub use semio_framework_actor::typed_operation_page::{TypedOperationResultToken,TypedOperationResultPage,TYPED_OPERATION_RESULT_PAGE_BYTES};

/// 🏁️ One mounted typed operation's terminal witness, captured the instant its Terminal result
/// page is minted and drained exactly once by `advance_typed_operation_output` into an
/// unsolicited `AppFrame::OperationCompleted`. The command that started the operation resolved
/// long before this — its "started" `InvocationResult` carries no outcome — so this is the ONLY
/// carrier of the operation's final `UiDirtyScope`, command-log delta and content revision.
pub struct TypedOperationCompletion {
    pub operation: u64,
    pub revision: u64,
    pub ui_scope: UiDirtyScope,
    pub history_patch: Option<HistoryPatch>,
}

/// 🎞️ One mounted typed operation's `Ui` progress unit as the host receives it: the emit's
/// `UiDirtyScope` (widened by every interaction verb folded inline, ticket
/// 26/09/16/INPUT-CAUSALITY-LEDGER §2 C) and, when such a verb was folded, the last verb's
/// leftover `InteractionView` — published as the `output` of the unsolicited `Invocation`
/// frame that carries the scope (`advance_typed_operation_output`), the typed ladder's twin of
/// the `Invocation.output.interactionView` lane a host-dispatched verb answers on.
#[derive(Clone, Debug, PartialEq)]
pub struct TypedOperationUiProgress {
    pub ui_scope: UiDirtyScope,
    pub leftover: Option<TypedOperationLeftover>,
    /// ⏪️ The history delta a driver turn owes the hosts (history-edit stage and replay progress), riding the same
    /// unsolicited frame as the scope so the band moves without a dispatch.
    pub history_patch: Option<HistoryPatch>,
}

/// 🕹️ The leftover `InteractionView` envelope (`{ "interactionView": … }`, exactly what
/// `leftover_interaction_view_from` builds for a host-dispatched verb) a mounted typed operation's
/// inline-folded interaction verb owes the host, tagged with the operation that folded it so
/// `plugin_exchange` can merge it into THAT command's own `Invocation` reply (`output` =
/// `{ operationId, generation, interactionView }`) when the fold landed inside the admitting
/// exchange — the one lane `applyLeftoverInteractionView` (`🏛️ShellHost`) already reads for a
/// typed command. It also rides the `Ui` progress frame's `output` for a fold that lands on a
/// later turn.
#[derive(Clone, Debug, PartialEq,semio_framework_value::RetireOwned)]
#[value(crate="::semio_framework_value")]
pub struct TypedOperationLeftover {
    pub operation: u64,
    pub view: DslValue,
}

/// 🏁️ The terminal witness before its command-log delta and revision are resolved — the queue
/// entry itself, minted inside the publication step that has no `&mut self` history authority.
#[doc(hidden)]
pub struct TypedOperationCompletionWitness {
    pub operation: u64,
    pub ui_scope: UiDirtyScope,
}

/// 📦️ The Download lane's wire shape is a flat 4-element JSON array — matching what
/// `serde_json` produced for the ad hoc `(&str, &str, Option<&str>, usize)` tuple this
/// replaces. `ToValue`'s tuple impls (`🧰️framework/🔨️modules/🌱️value/🔁️codec/🦀️.rs`) stop at
/// 3 elements, and a `#[derive(ToValue)]` struct encodes as an object, not an array, so this
/// hand-written impl is the local (no shared-file edit) way to keep the array shape exact.
#[doc(hidden)]
pub struct DownloadResultPayload<'a> {
    pub filename: &'a str,
    pub mime_type: &'a str,
    pub encoding: Option<&'a str>,
    pub bytes: usize,
}

impl semio_framework_value::ToValue for DownloadResultPayload<'_> {
    fn to_value(&self) -> DslValue {
        DslValue::Array(vec![semio_framework_value::ToValue::to_value(&self.filename), semio_framework_value::ToValue::to_value(&self.mime_type), semio_framework_value::ToValue::to_value(&self.encoding), semio_framework_value::ToValue::to_value(&self.bytes)])
    }
}

/// 📸️ Every root one typed command is reduced against — see `VcsArtifactApp::capture_typed_command_roots`.
#[doc(hidden)]
pub struct TypedCommandRoots<A: ArtifactApp> {
    pub snapshot: std::sync::Arc<A::Snapshot>,
    pub config: std::sync::Arc<A::Config>,
    pub history: std::sync::Arc<HistoryView>,
    pub children: std::sync::Arc<ChildContentView>,
    pub draft_snapshot: std::sync::Arc<A::Draft>,
    pub interaction_state: std::sync::Arc<protocol::InteractionState>,
    pub interaction_hover: InteractionHoverState,
    pub presence_peers: std::sync::Arc<store::os_store::presence::PresencePeersRoot<A::Presence>>,
    pub transient: std::sync::Arc<A::Transient>,
    pub peer_presence: std::sync::Arc<PeerPresenceRoot>,
    pub canonical_base_revision: [u8; 32],
    pub base_revision: semio_framework_job::RevisionId,
    pub generation: semio_framework_job::Generation,
    pub config_generation: u64,
    pub draft_generation: u64,
    pub presence_generation: u64,
    pub transient_generation: u64,
    pub window_config_authority: Option<semio_plugin_window_config::WindowConfigAuthority>,
    pub window_transient_authority: Option<semio_plugin_window_transient::window_transient::WindowTransientAuthority>,
}

#[doc(hidden)]
#[cfg(any(test, feature = "artifact-app-testing"))]
pub fn test_artifact_owned_tool_job_context_identity_digest(app_instance_id: u32, canonical_base_revision: [u8; 32], draft_generation: u64, transient_generation: u64, children_digest: u64) -> u64 {
    artifact_owned_tool_job_context_identity_digest(app_instance_id, None, canonical_base_revision, draft_generation, transient_generation, children_digest, (None, None))
}

#[doc(hidden)]
#[cfg(any(test, feature = "artifact-app-testing"))]
pub fn test_window_transient_context_identity(snapshot: Option<&WindowTransientSnapshot>) -> u64 {
    artifact_owned_tool_job_context_identity_digest(7, None, [17; 32], 0, 0, 0, (None, snapshot))
}

#[doc(hidden)]
#[cfg(any(test, feature = "artifact-app-testing"))]
pub fn test_window_config_context_identity(snapshot: Option<&WindowConfigSnapshot>) -> u64 {
    artifact_owned_tool_job_context_identity_digest(7, None, [17; 32], 0, 0, 0, (snapshot, None))
}

/// 🪙️ Admits one child frame under fixed host limits independent of a producer demand.
#[doc(hidden)]
pub fn artifact_owned_tool_birth_grant() -> RetainedCloneGrant {
    RetainedCloneGrant { maximum_items: 1, maximum_capacity_bytes: store::os_store::owned_schema_decode::ARTIFACT_ENVELOPE_DECODE_MAXIMUM_BYTES, maximum_depth: 1, ..Default::default() }
}

/// 📨️ Funds one zero-heap terminal ownership transfer independently of frame birth: one item, one level and the copy of one sealed shared alias handle.
#[doc(hidden)]
pub fn artifact_owned_tool_handoff_grant() -> RetainedCloneGrant {
    RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: ARTIFACT_OWNED_TOOL_HANDOFF_COPY_BYTES, maximum_depth: 1, ..Default::default() }
}

/// 🔗️ Copy bytes one sealed shared alias handle costs when ownership of a captured root moves; a handle is one pointer wide.
const ARTIFACT_OWNED_TOOL_HANDOFF_COPY_BYTES: usize = 64;

/// ⏱️ The whole-run wall budget of one agent-lane preview. A preview answers an agent's `action_prepare` inside one
/// guest call, so a job still running past it is refused by name (`interactive-job.preview-budget`) instead of
/// holding the gateway; its human runs it from the shell, where the job keeps its progress and cancellation.
#[doc(hidden)]
pub const AGENT_LANE_PREVIEW_WALL_US: u64 = 2_000_000;

/// 🔢️ The turn budget of one agent-lane preview — the same refusal on a host whose clock cannot be read, and the
/// bound of every close loop the preview runs.
#[doc(hidden)]
pub const AGENT_LANE_PREVIEW_TURNS: u64 = 65_536;

/// 🧭️ The refusal for a verb whose previewed result publishes `lanes` an agent transaction cannot carry.
#[doc(hidden)]
pub fn agent_lane_uncarried_fault(verb: &str, lanes: &str) -> Fault {
    Fault::new(FaultOrigin::Framework, FaultCode::new("interactive-job.agent-lane-uncarried"), format!("action '{verb}' publishes {lanes} that an agent transaction cannot carry; it runs only from the shell"))
}

/// 🪟️ The answer for a verb that publishes no document operation and only view lanes a transaction cannot carry: a host
/// holding a view session runs it statefully there, every other host refuses it.
#[doc(hidden)]
pub fn agent_lane_view_only_fault(verb: &str, lanes: &str) -> Fault {
    Fault::new(FaultOrigin::Framework, FaultCode::new("interactive-job.agent-lane-view-only"), format!("action '{verb}' changes only view state ({lanes}); it runs in a view session and commits no transaction"))
}

/// 🫥️ The refusal for a verb whose previewed result carries no operation and only presents something to the human who
/// ran it (a notice, a selection): in this state the command changes nothing. Each notice the app would have shown
/// rides the fault as its own structured cause (`app.notice`), never concatenated into the message, so a host renders
/// the app's own words beside its localized text for `app.command.no-effect`.
#[doc(hidden)]
pub fn agent_lane_no_effect_fault(verb: &str, effects: &[Effect]) -> Fault {
    let mut fault = Fault::new(FaultOrigin::App, FaultCode::new("app.command.no-effect"), format!("action '{verb}' changes nothing here"));
    fault.causes = effects.iter().filter_map(|effect| if let Effect::Notify { message } = effect { Some(semio_framework::FaultCause { retained_progress:None, message: message.clone(), code: Some(FaultCode::new("app.notice")) }) } else { None }).collect();
    fault
}

/// ⚖️ What the agent lane answers for one previewed publication ([`agent_lane_carriage`]).
#[doc(hidden)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AgentLaneCarriage {
    /// ✅️ Everything it publishes rides the transaction; presentation beside carried operations is omitted.
    Carried,
    /// 🫥️ It carries no operation and only presents something to the human who ran it — refused `app.command.no-effect`.
    NoEffect,
    /// 🪟️ No document operation or owned child, and every uncarried lane is one of [`AGENT_LANE_VIEW_LANES`] — answered
    /// `interactive-job.agent-lane-view-only`.
    ViewOnly(Vec<&'static str>),
    /// 🚧️ It publishes these lanes the transaction cannot carry — refused `interactive-job.agent-lane-uncarried`.
    Uncarried(Vec<&'static str>),
}

/// ⚖️ The agent lane's verdict on one previewed publication: carried when [`agent_lane_uncarried_lanes`] names nothing,
/// no effect when it names only [`AGENT_LANE_PRESENTATION_LANES`] and nothing is carried, uncarried otherwise.
#[doc(hidden)]
pub fn agent_lane_carriage(publication: &AgentLanePublication<'_>) -> AgentLaneCarriage {
    let lanes = agent_lane_uncarried_lanes(publication);
    if lanes.is_empty() {
        AgentLaneCarriage::Carried
    } else if !publication.carries() && lanes.iter().all(|lane| AGENT_LANE_PRESENTATION_LANES.contains(lane)) {
        AgentLaneCarriage::NoEffect
    } else if publication.document_ops == 0 && !publication.replaces_document() && lanes.iter().all(|lane| AGENT_LANE_VIEW_LANES.contains(lane)) {
        AgentLaneCarriage::ViewOnly(lanes)
    } else {
        AgentLaneCarriage::Uncarried(lanes)
    }
}

/// 📦️ What one previewed command publishes: how many operations an agent transaction carries (its document, config
/// and draft ops and owned-child groups), its host effects and the size of every other lane — the shape
/// [`agent_lane_uncarried_lanes`] judges.
#[doc(hidden)]
pub struct AgentLanePublication<'a> {
    pub carried_ops: usize,
    pub document_ops: usize,
    pub effects: &'a [Effect],
    pub window_config_ops: usize,
    pub extension_calls: usize,
    pub events: usize,
    pub selection_writes: usize,
    pub tasks: usize,
    pub presence: usize,
    pub transient: usize,
    pub window_transient: usize,
}

/// 🪞️ The lanes that only present a command's result to the human who ran it — a notice, a selection of what it made.
/// Beside operations the transaction carries they are not refusals (see [`AGENT_LANE_HELD_LANES`]); on their own they are the command's whole effect, and the agent lane refuses them like any
/// other uncarried lane.
#[doc(hidden)]
pub const AGENT_LANE_PRESENTATION_LANES: [&str; 2] = ["a notice", "selection changes"];

/// 🔭️ The uncarried lanes that change nothing durable or outside the instance: a stateful run in a view session may
/// publish them. A document replacement, a follow-up, a host request, an extension call and an app event are not among
/// them, because each can change a document outside its transaction.
#[doc(hidden)]
pub const AGENT_LANE_VIEW_LANES: [&str; 9] = ["a file download", "a dialog", "a notice", "a shell change", "selection changes", "window configuration changes", "presence changes", "transient state changes", "window transient state changes"];

/// 🏷️ Every lane an agent transaction cannot carry, in the order a refusal names them.
#[doc(hidden)]
pub const AGENT_LANE_UNCARRIED_LANES: [&str; 16] = [
    "a whole-document replacement",
    "a file download",
    "a file request",
    "a follow-up dispatch",
    "a dialog",
    "a notice",
    "a shell change",
    "a host request",
    "extension calls",
    "app events",
    "selection changes",
    "window configuration changes",
    "follow-up tasks",
    "presence changes",
    "transient state changes",
    "window transient state changes",
];

impl AgentLanePublication<'_> {
    /// 📄️ Whether the run's document change is exactly one whole-document replacement, which the agent lane carries to a
    /// human approval. A replacement beside document operations, or a second one, stays uncarried.
    pub fn replaces_document(&self) -> bool {
        self.document_ops == 0 && self.effects.iter().filter(|effect| matches!(effect, Effect::LoadDocument { .. })).count() == 1
    }

    /// 🚚️ Whether anything of the run reaches the caller: operations or a replacement riding the gateway's commit, or a
    /// clipboard fragment riding the result.
    pub fn carries(&self) -> bool {
        self.carried_ops != 0 || self.replaces_document() || self.effects.iter().any(|effect| matches!(effect, Effect::ClipboardWrite { .. }))
    }
}

/// 🚧️ The agent lane fails closed: the lanes of one previewed command its transaction cannot carry, each once, in
/// [`AGENT_LANE_UNCARRIED_LANES`] order. The carried set is enumerated, not inferred — only document, config, draft and
/// owned-child ops ride an agent transaction, a clipboard write rides the preview's result as its `clipboard` payload (no
/// clipboard is written), and the [`AGENT_LANE_HELD_LANES`] follow its commit — so every host effect is named by an exhaustive match (a new [`Effect`]
/// variant does not compile until it is classified; a guest-emitted interaction verb, [`is_inline_interaction_verb`], is
/// a selection change whichever effect carries it) and every other non-empty lane is named too, except the
/// [`AGENT_LANE_HELD_LANES`] beside carried operations. The preview settles only on an empty answer; anything
/// else is refused `interactive-job.agent-lane-uncarried`, so an agent is never told "done" for a verb whose shell run
/// acts where its transaction would do nothing. Language-agnostic fixture: `🧫️fixtures/🤖️agent-lane-carriage.json`.
#[doc(hidden)]
pub fn agent_lane_uncarried_lanes(publication: &AgentLanePublication<'_>) -> Vec<&'static str> {
    let effect_lanes = publication.effects.iter().filter(|effect| !matches!(effect, Effect::ClipboardWrite { .. }) && !(publication.replaces_document() && matches!(effect, Effect::LoadDocument { .. }))).map(|effect| match effect {
        _ if is_inline_interaction_verb(effect) => "selection changes",
        Effect::LoadDocument { .. } => "a whole-document replacement",
        Effect::LoadOperationDocument { .. } => "a whole-document replacement",
        Effect::DownloadMediaExport { .. } | Effect::IconRenderExport { .. } | Effect::VideoRenderExport { .. } => "a file download",
        Effect::RequestFileOpen { .. } | Effect::RequestMediaFrames { .. } => "a file request",
        Effect::DispatchAction { .. } => "a follow-up dispatch",
        Effect::OpenDialog { .. } => "a dialog",
        Effect::Notify { .. } => "a notice",
        Effect::OpenWindow { .. }
        | Effect::CloseWindow { .. }
        | Effect::SetPanel { .. }
        | Effect::Navigate { .. }
        | Effect::OpenExternalUrl { .. }
        | Effect::SpawnPluginInstance { .. }
        | Effect::OpenPluginInstance { .. }
        | Effect::SetActiveUtility { .. }
        | Effect::SetActiveTool { .. }
        | Effect::ReplayShellCommand { .. } => "a shell change",
        Effect::RequestSync
        | Effect::SendMessage { .. }
        | Effect::PublishEvent { .. }
        | Effect::BlobWrite { .. }
        | Effect::BlobLoad { .. }
        | Effect::HttpRequest { .. }
        | Effect::DocumentRead { .. }
        | Effect::DocumentWrite { .. }
        | Effect::LinkResolve { .. }
        | Effect::HostRequestCompletionAck { .. }
        | Effect::DocumentOriginalOpen { .. }
        | Effect::DocumentOriginalPoll { .. }
        | Effect::DocumentOriginalRead { .. }
        | Effect::DocumentOriginalClose { .. }
        | Effect::DocumentOriginalAbandon { .. }
        | Effect::DocumentOriginalUploadOpen { .. }
        | Effect::DocumentOriginalUploadPoll { .. }
        | Effect::DocumentOriginalUploadPage { .. }
        | Effect::DocumentOriginalUploadCommit { .. }
        | Effect::DocumentOriginalUploadCancel { .. }
        | Effect::RegistryQuery { .. }
        | Effect::IoCompose { .. }
        | Effect::IoRun { .. }
        | Effect::CacheDerive { .. }
        | Effect::CacheRead { .. }
        | Effect::SetTimer { .. }
        | Effect::SpawnJob { .. }
        | Effect::CancelJob { .. }
        | Effect::Respond { .. }
        | Effect::StorageRead { .. }
        | Effect::StorageWrite { .. }
        | Effect::StorageDelete { .. }
        | Effect::RequestCapability { .. }
        | Effect::ReleaseCapability { .. }
        | Effect::Subscribe { .. }
        | Effect::Unsubscribe { .. }
        | Effect::ClipboardWrite { .. }
        | Effect::RequestServiceOperation { .. } => "a host request",
        Effect::InvokeExtension { .. } => "extension calls",
    });
    let counted = [
        ("extension calls", publication.extension_calls),
        ("app events", publication.events),
        ("selection changes", publication.selection_writes),
        ("window configuration changes", publication.window_config_ops),
        ("follow-up tasks", publication.tasks),
        ("presence changes", publication.presence),
        ("transient state changes", publication.transient),
        ("window transient state changes", publication.window_transient),
    ]
    .into_iter()
    .filter(|(_, count)| *count != 0)
    .map(|(lane, _)| lane);
    let found = effect_lanes.chain(counted).collect::<BTreeSet<_>>();
    AGENT_LANE_UNCARRIED_LANES.into_iter().filter(|lane| found.contains(lane) && (!publication.carries() || !AGENT_LANE_HELD_LANES.contains(lane))).collect()
}

/// 🏃️ Drives one previewed job on the calling turn through the SAME [`semio_framework_job_worker::BatchJobSession`] step,
/// checkpoint and close protocol a worker runs: every step is bounded by the job's own contract (`params.config`),
/// the run by [`AGENT_LANE_PREVIEW_WALL_US`], [`AGENT_LANE_PREVIEW_TURNS`] and `params.cancel`, and every progress,
/// checkpoint or yield payload is released before the next step. Answers how many outcomes the job reported up to
/// and including its completion. A job fault answers what the shell's fault page carries
/// ([`decode_typed_operation_fault_page`] over the job's bounded detail), except that a retained reducer refusal
/// answers the reducer's own code ([`crate::retained_command::reducer_fault_of_detail`]); a cancellation, an
/// exhausted budget or a lost step is refused by name. The session is closed on every path: to terminal-empty, or
/// handed to the worker-session retirement pump when its close stalls.
#[doc(hidden)]
pub struct ChildEmissionPreviewJob<A:ArtifactApp>{
    pub emit:Option<Emit<A::Mutation,A::ConfigMutation,A::DraftMutation>>,
    pub ephemeral:Option<EphemeralEmit<A>>,
    pub completion:Option<ArtifactToolCompletion<A>>,
    pub retirement:Option<Box<dyn semio_framework_value::ErasedSnapshotRetirement>>,
    pub retirement_payload:Option<ArtifactToolCompletionValue<A>>,
    pub retirement_fault:Option<Fault>,
    pub rejection:Option<ArtifactToolCompletionRejection<A>>,
    pub completion_retirement:Option<ControlledRetirement<ArtifactToolCompletion<A>>>,
    pub maximum_bytes:usize,
    pub wire_mode:bool,
    pub fault_publication:semio_framework_job_fault_publication::RetainedFaultPublication,
    pub closing:bool,
}

impl<A:ArtifactApp> semio_framework_job::InteractiveJob for ChildEmissionPreviewJob<A>{
    fn step<'a>(&'a mut self, cx: &mut semio_framework_job::StepContext<'_>, _: &mut semio_framework_job::OriginalJobReturnClaim<'_>) -> semio_framework_job::InteractiveJobStep<'a> {
        semio_framework_job::InteractiveJobStep::from_callback(self.step_original(cx))
    }
    fn borrow_outcome<'a>(&'a self,descriptor:&'a semio_framework_job::JobOutcomeDescriptor)->Result<semio_framework_job::JobOutcomeView<'a>,ValueError>{
        match descriptor.kind(){
            semio_framework_job::JobOutcomeKind::Yield=>descriptor.yielded(),
            semio_framework_job::JobOutcomeKind::Cancelled=>descriptor.cancelled(),
            semio_framework_job::JobOutcomeKind::Complete if self.emit.is_none()&&self.rejection.is_none()&&self.retirement_fault.is_none()=>descriptor.complete(None,None),
            semio_framework_job::JobOutcomeKind::Fault=>self.fault_publication.borrow_outcome(descriptor),
            _=>Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"child preview descriptor requires its original semantic result")),
        }
    }
    fn begin_close(&mut self){self.closing=true;}
    fn close_step(&mut self,cx:&mut semio_framework_job::StepContext<'_>)->Result<semio_framework_job::InteractiveJobCloseStep,semio_framework_job::OriginalTurnFailure>{
        use semio_framework_job::InteractiveJobCloseStep as Step;
        if !self.closing||cx.should_yield(){return Ok(Step::Blocked);}
        let demand=self.close_owned_demands(cx.retained_grant().maximum_copy_bytes)?;
        let step=semio_framework_job::close_original_effect_step(cx,demand,|effect|self.close_owned_turn(effect))?;
        let progress=step.progress();Ok(if self.terminal_is_empty(){Step::Complete{progress}}else{Step::Pending{progress}})
    }
    fn next_close_copy_byte_demand(&self)->Result<usize,ValueError>{Ok(self.close_owned_demands(0)?.copy_bytes)}
    fn next_close_capacity_byte_demand(&self,copy:usize)->Result<usize,ValueError>{Ok(self.close_owned_demands(copy)?.capacity_bytes)}
    fn next_close_release_byte_demand(&self)->Result<usize,ValueError>{Ok(self.close_owned_demands(0)?.release_bytes)}
    fn next_close_depth_demand(&self)->Result<usize,ValueError>{Ok(self.close_owned_demands(0)?.depth)}
    fn terminal_is_empty(&self)->bool{self.closing&&self.fault_publication.terminal_is_empty()&&self.emit.is_none()&&self.ephemeral.is_none()&&self.completion.is_none()&&self.retirement.is_none()&&self.retirement_payload.is_none()&&self.retirement_fault.is_none()&&self.rejection.is_none()&&self.completion_retirement.is_none()}
}

impl<A:ArtifactApp> ChildEmissionPreviewJob<A>{
    fn step_original<'a>(&'a mut self,cx:&mut semio_framework_job::StepContext<'_>)->Result<Option<semio_framework_job::JobOutcomeBorrow<'a>>,semio_framework_job::OriginalTurnFailure>{
        use semio_framework_job::JobOutcomeBorrow;
        if cx.is_cancelled(){return JobOutcomeBorrow::admit_cancelled(cx).map_err(semio_framework_job::OriginalTurnFailure::from)}
        if cx.should_yield(){return Ok(None)}
        if let Some(fault)=self.retirement_fault.as_ref().or_else(||self.rejection.as_ref().map(|original|&original.fault)){return self.fault_publication.advance_from_fault(fault,cx).map_err(semio_framework_job::OriginalTurnFailure::from)}
        let Some(emit)=self.emit.as_mut()else{return JobOutcomeBorrow::admit_complete(cx,None,None).map_err(semio_framework_job::OriginalTurnFailure::from)};
        cx.set_stage("agent-child-emission-preparation");
        let grant=cx.retained_grant();
        let demand=if self.wire_mode{emit.child_preview_preparation_demands(grant.maximum_copy_bytes)?}else{emit.child_preparation_demands(grant.maximum_copy_bytes)?};
        if demand.capacity_bytes>self.maximum_bytes{
            if grant.maximum_items==0||grant.maximum_depth==0{return Ok(None)}
            cx.consume_retained(RetainedCloneProgress{copied_items:1,..Default::default()})?;
            self.retirement_fault=Some(plugin_sdk_fault("child emission exceeds its captured preview output allocation authority"));
            return Ok(None);
        }
        let outcome=if self.wire_mode{emit.prepare_child_preview_original(cx)}else{emit.prepare_child_original(cx)};
        let step=outcome.map_err(|failure|semio_framework_job::OriginalTurnFailure::from(failure.debit_original(cx)))?;
        let progress=step.progress();
        cx.consume_retained(progress)?;
        match step{
            ChildEmitPreparationStep::Pending(_)=>Ok(None),
            ChildEmitPreparationStep::Ready(progress)=>{
                if progress!=RetainedCloneProgress::default(){return Ok(None)}
                if cx.retained_grant().maximum_items==0||cx.retained_grant().maximum_depth==0{return Ok(None)}
                let completion=self.completion.as_ref().ok_or_else(||ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"original child preview completion owner is absent"))?;
                if self.ephemeral.is_none(){return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"original child preview ephemeral owner is absent").into())}
                cx.consume_retained(RetainedCloneProgress{copied_items:1,..Default::default()})?;
                let ephemeral=self.ephemeral.take().expect("original ephemeral owner was borrowed before transfer");
                let emit=self.emit.take().expect("ready preview retains its original complete emission");
                if let Err(original)=completion.complete(Ok(emit),ephemeral){self.rejection=Some(original)}
                Ok(None)
            }
            ChildEmitPreparationStep::Refused(fault,_)=>{self.retirement_fault=Some(fault);Ok(None)}
        }
    }
}

impl<A:ArtifactApp> ChildEmissionPreviewJob<A>{
    pub fn close_owned_demands(&self,copy:usize)->Result<RetirementDemand,ValueError>{
        if !self.fault_publication.terminal_is_empty(){return self.fault_publication.retirement_demands();}
        if let Some(ticket)=self.retirement.as_ref(){return semio_framework_value::factory_ticket_demands(ticket,copy);}
        if let Some(original)=self.retirement_payload.as_ref(){return A::completion_retirement_demand(original);}
        if self.retirement_fault.is_some(){return Ok(RetirementDemand{capacity_bytes:semio_framework_value::retirement::owned_retirement_birth_bytes::<Fault>(),depth:1,..Default::default()});}
        if self.rejection.is_some(){return Ok(RetirementDemand{copy_bytes:0,depth:1,..Default::default()});}
        if self.emit.is_some()||self.ephemeral.is_some(){return Ok(RetirementDemand{copy_bytes:0,depth:1,..Default::default()});}
        if let Some(owner)=self.completion_retirement.as_ref(){return Ok(owner.next_demand(copy)?);}
        Ok(RetirementDemand{depth:usize::from(self.completion.is_some()),..Default::default()})
    }
    pub fn close_owned_turn(&mut self,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->semio_framework_value::OriginalRetirementPoll{
        use semio_framework_value::{RetainedWorkOutcome as Turn,RetainedWorkPoll as Poll};
        let grant=effect.grant();let body=grant.maximum_copy_bytes;
        let done=|result:Result<RetainedCloneProgress,semio_framework_value::OriginalRetirementFailure>,work:u128|Poll::Complete(Turn{result:result.map(RetainedCloneStep::Progress),work});
        let item=RetainedCloneProgress{copied_items:1,..Default::default()};
        let demand=match self.close_owned_demands(body){Ok(demand)=>demand,Err(error)=>return done(Err(error.into()),0)};
        if grant.maximum_items==0||grant.maximum_copy_bytes<demand.copy_bytes||grant.maximum_capacity_bytes<demand.capacity_bytes||grant.maximum_release_bytes<demand.release_bytes||grant.maximum_depth<demand.depth{return done(Ok(Default::default()),0);}
        if !self.fault_publication.terminal_is_empty(){let turn=self.fault_publication.close_step(effect);return Poll::Complete(Turn{result:turn.result.map_err(Into::into),work:turn.work});}
        if self.retirement.is_some(){return semio_framework_value::close_factory_ticket(&mut self.retirement,body,effect);}
        if self.retirement_payload.is_some(){let turn=A::admit_completion_retirement(&mut self.retirement_payload,effect);return done(match turn.result{Ok(Some((ticket,progress)))=>{self.retirement=Some(ticket);Ok(progress)},Ok(None)=>Ok(Default::default()),Err(error)=>Err(error.into())},turn.work);}
        if self.retirement_fault.is_some(){let turn=semio_framework_value::retirement::admit_owned_retirement(&mut self.retirement_fault,effect);return done(match turn.result{Ok(Some((ticket,progress)))=>{self.retirement=Some(ticket);Ok(progress)},Ok(None)=>Ok(Default::default()),Err(error)=>Err(error.into())},turn.work);}
        if let Some(original)=self.rejection.take(){self.retirement_payload=Some(ArtifactToolCompletionValue::Emit(original.emit.map_err(ArtifactCompletionFault::new),original.ephemeral));self.retirement_fault=Some(original.fault);return done(Ok(item),1);}
        if self.emit.is_some()||self.ephemeral.is_some(){self.retirement_payload=Some(ArtifactToolCompletionValue::Emit(Ok(self.emit.take().unwrap_or_default()),self.ephemeral.take().unwrap_or_default()));return done(Ok(item),1);}
        if let Some(owner)=self.completion_retirement.as_mut(){
            if owner.terminal_is_empty(){self.completion_retirement.take();return done(Ok(item),1);}
            return owner.step(body,effect);
        }
        if let Some(original)=self.completion.take(){return match ControlledRetirement::new(original){Ok(owner)=>{self.completion_retirement=Some(owner);done(Ok(item),1)},Err((error,original))=>{self.completion=Some(original);done(Err(error.into()),1)}};}
        done(Ok(Default::default()),0)
    }
}

#[doc(hidden)]
pub struct AgentLanePreview<A:ArtifactApp>{
    pub key:Option<semio_plugin_operation::ToolOperationKey>,
    pub caller:std::mem::ManuallyDrop<Option<semio_framework_job::OriginalCallerSourceLoan>>,
    pub starting:bool,
    pub producer_request:Option<semio_plugin_decl_app::tool_contract::ArtifactOwnedToolJobRequest<A>>,
    pub producer_request_retirement:Option<semio_framework_value::retirement::controlled::ControlledRetirement<semio_plugin_decl_app::tool_contract::ArtifactOwnedToolJobRequest<A>>>,
    pub producer_construction:semio_framework_job::OriginalConstructionAdmission,
    pub producer:Option<OriginalPreviewDrive<semio_framework::ErasedToolJob>>,
    pub children:Option<OriginalPreviewDrive<ChildEmissionPreviewJob<A>>>,
    pub completion:Option<ArtifactToolCompletion<A>>,
    pub completion_close:Option<semio_framework_value::retirement::controlled::ControlledRetirement<ArtifactToolCompletion<A>>>,
    pub lease:Option<semio_plugin_operation::ToolCancellationLease>,
    pub lease_close:Option<Box<semio_plugin_operation::ToolCancellationLeaseRetirement>>,
    pub config:semio_framework_job_worker_authority::BatchDriveConfig,
    pub maximum_bytes:usize,
    pub steps:u64,
    pub publication:Option<ArtifactToolCompletionValue<A>>,
    pub complete:bool,
    pub closing:bool,
    pub publication_close:Option<semio_framework_value::retirement::controlled::ControlledRetirement<ArtifactToolCompletionValue<A>>>,
}
impl<A:ArtifactApp> AgentLanePreview<A>{
    pub fn retirement_demands(&self,body:usize,canonical:Option<&semio_plugin_operation::ToolCancellationHandle>)->Result<semio_framework_value::RetirementDemand,semio_framework_value::ValueError>{
        if let Some(request)=self.producer_request.as_ref(){if let Some(demand)=request.construction_retirement_demands(body)?{return Ok(demand)}}
        if self.producer_request.is_some()||self.producer_request_retirement.is_some(){return semio_plugin_ownership::bounded_ownership::plugin_typed_owner_demand(&self.producer_request,&self.producer_request_retirement,body)}
        if !self.producer_construction.terminal_is_empty(){return Ok(semio_framework_value::RetirementDemand{copy_bytes:std::mem::size_of::<semio_framework_job::OriginalConstructionAdmission>(),depth:1,..Default::default()})}
        if let Some(owner)=self.producer.as_ref(){return owner.retirement_demands(body).map(|demand|if demand==Default::default(){semio_framework_value::RetirementDemand{depth:1,..Default::default()}}else{demand})}
        if let Some(owner)=self.children.as_ref(){return owner.retirement_demands(body).map(|demand|if demand==Default::default(){semio_framework_value::RetirementDemand{depth:1,..Default::default()}}else{demand})}
        if self.completion.is_some()||self.completion_close.is_some(){return semio_plugin_ownership::bounded_ownership::plugin_typed_owner_demand(&self.completion,&self.completion_close,body)}
        if self.publication.is_some()||self.publication_close.is_some(){return semio_plugin_ownership::bounded_ownership::plugin_typed_owner_demand(&self.publication,&self.publication_close,body)}
        if let Some(owner)=self.lease_close.as_ref(){return if owner.terminal_is_empty(){Ok(semio_framework_value::RetirementDemand{release_bytes:std::mem::size_of_val(owner.as_ref()),depth:1,..Default::default()})}else{owner.retirement_demands(canonical.ok_or_else(||semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"admitted preview lease lost its original cancellation handle"))?,body)}}
        if self.lease.is_some(){return Ok(semio_framework_value::RetirementDemand{capacity_bytes:std::mem::size_of::<semio_plugin_operation::ToolCancellationLeaseRetirement>(),copy_bytes:std::mem::size_of::<semio_plugin_operation::ToolCancellationLease>(),depth:1,..Default::default()})}
        Ok(self.caller.as_ref().map_or(semio_framework_value::RetirementDemand{depth:1,..Default::default()},|caller|caller.retirement_demands()))
    }
    pub fn terminal_is_empty(&self)->bool{self.key.is_none()&&self.caller.is_none()&&self.producer_request.is_none()&&self.producer_request_retirement.is_none()&&self.producer_construction.terminal_is_empty()&&self.producer.is_none()&&self.children.is_none()&&self.completion.is_none()&&self.completion_close.is_none()&&self.publication.is_none()&&self.publication_close.is_none()&&self.lease.is_none()&&self.lease_close.is_none()}
    pub fn close_step(&mut self,cx:&mut semio_framework_job::StepContext<'_>,canonical:Option<&semio_plugin_operation::ToolCancellationHandle>)->Result<semio_plugin_ownership::bounded_ownership::PluginLifecycleStep,semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure>{
        use semio_framework_job::InteractiveJobCloseStep as Close;
        self.closing=true;if cx.should_yield(){return Ok(semio_plugin_ownership::bounded_ownership::PluginLifecycleStep::Progress(Default::default()))}
        if let Some(request)=self.producer_request.as_mut(){
            if request.construction_retirement_demands(cx.retained_grant().maximum_copy_bytes)?.is_some(){
                let before=cx.retained_progress();
                request.retire_construction(cx)?;
                let progress=semio_plugin_ownership::bounded_ownership::original_lifecycle_delta(before,cx.retained_progress())?;
                return Ok(semio_plugin_ownership::bounded_ownership::PluginLifecycleStep::Progress(progress));
            }
        }
        if self.producer_request.is_some()||self.producer_request_retirement.is_some(){let body=cx.retained_grant().maximum_copy_bytes;let demand=semio_plugin_ownership::bounded_ownership::plugin_typed_owner_demand(&self.producer_request,&self.producer_request_retirement,body)?;let step=semio_framework_job::close_original_effect_step(cx,demand,|effect|semio_plugin_ownership::bounded_ownership::plugin_typed_owner_original(&mut self.producer_request,&mut self.producer_request_retirement,effect))?;return Ok(semio_plugin_ownership::bounded_ownership::PluginLifecycleStep::Progress(step.progress()))}
        if !self.producer_construction.terminal_is_empty(){let step=self.producer_construction.retire_step(cx)?;return Ok(semio_plugin_ownership::bounded_ownership::PluginLifecycleStep::Progress(step.progress()))}
        if let Some(owner)=self.producer.as_mut(){let step=owner.cancel_step(cx)?;if owner.cancellation_terminal_is_empty(){self.producer.take();}return Ok(match step{Close::Pending{progress}|Close::Complete{progress}=>semio_plugin_ownership::bounded_ownership::PluginLifecycleStep::Progress(progress),Close::Blocked=>semio_plugin_ownership::bounded_ownership::PluginLifecycleStep::Blocked{reason:"original preview producer awaits paid closure"}})}
        if let Some(owner)=self.children.as_mut(){let step=owner.cancel_step(cx)?;if owner.cancellation_terminal_is_empty(){self.children.take();}return Ok(match step{Close::Pending{progress}|Close::Complete{progress}=>semio_plugin_ownership::bounded_ownership::PluginLifecycleStep::Progress(progress),Close::Blocked=>semio_plugin_ownership::bounded_ownership::PluginLifecycleStep::Blocked{reason:"original preview child producer awaits paid closure"}})}
        if self.completion.is_some()||self.completion_close.is_some(){let body=cx.retained_grant().maximum_copy_bytes;let demand=semio_plugin_ownership::bounded_ownership::plugin_typed_owner_demand(&self.completion,&self.completion_close,body)?;let step=semio_framework_job::close_original_effect_step(cx,demand,|effect|semio_plugin_ownership::bounded_ownership::plugin_typed_owner_original(&mut self.completion,&mut self.completion_close,effect))?;return Ok(semio_plugin_ownership::bounded_ownership::PluginLifecycleStep::Progress(step.progress()))}
        if self.publication.is_some()||self.publication_close.is_some(){let body=cx.retained_grant().maximum_copy_bytes;let demand=semio_plugin_ownership::bounded_ownership::plugin_typed_owner_demand(&self.publication,&self.publication_close,body)?;let step=semio_framework_job::close_original_effect_step(cx,demand,|effect|semio_plugin_ownership::bounded_ownership::plugin_typed_owner_original(&mut self.publication,&mut self.publication_close,effect))?;return Ok(semio_plugin_ownership::bounded_ownership::PluginLifecycleStep::Progress(step.progress()))}
        if let Some(owner)=self.lease_close.as_mut(){if !owner.terminal_is_empty(){let canonical=canonical.ok_or_else(||semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"admitted preview lease lost its original cancellation handle"))?;let body=cx.retained_grant().maximum_copy_bytes;let demand=owner.retirement_demands(canonical,body)?;let step=semio_framework_job::close_original_effect_step(cx,demand,|effect|owner.close_step(canonical,effect))?;return Ok(semio_plugin_ownership::bounded_ownership::PluginLifecycleStep::Progress(step.progress()))}}
        let grant=cx.retained_grant();
        let step=if self.lease_close.is_some(){semio_plugin_operation::original_lease_cursor_release(&mut self.lease_close,grant).map(RetainedCloneStep::Progress)?}
        else if self.lease.is_some(){let(owner,progress)=semio_plugin_operation::original_lease_cursor_admit(&mut self.lease,grant)?;self.lease_close=owner;RetainedCloneStep::Progress(progress)}else if self.key.is_some(){if grant.maximum_items==0||grant.maximum_depth==0{return Ok(semio_plugin_ownership::bounded_ownership::PluginLifecycleStep::Progress(Default::default()))}self.key.take();RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,..Default::default()})}else if let Some(caller)=self.caller.as_mut(){let step=caller.close_step(cx.original_source_parent()?,cx)?;if caller.terminal_is_empty(){self.caller.take();}return Ok(semio_plugin_ownership::bounded_ownership::PluginLifecycleStep::Progress(step.progress()))}else{return Ok(semio_plugin_ownership::bounded_ownership::PluginLifecycleStep::Complete(Default::default()))};
        cx.consume_retained(step.progress())?;Ok(semio_plugin_ownership::bounded_ownership::PluginLifecycleStep::Progress(step.progress()))
    }
}
#[doc(hidden)]
pub struct OriginalPreviewDrive<J:semio_framework_job::InteractiveJob+'static>{
    pub pending:Option<semio_plugin_ownership::reserved_job_session::RefusedWorkerSource<J>>,
    pub session:Option<semio_framework_job_worker::BatchJobSession<J>>,
    pub config:semio_framework_job_worker_authority::BatchDriveConfig,
    pub source:(semio_framework_job::OperationId,semio_framework_job::Generation),
    pub steps:u64,
    acknowledgement_pending:bool,
    pub resume_pending:bool,
    pub closing:bool,
    pub verdict:Option<Result<u64,semio_framework_job::OriginalTurnFailure>>,
    verdict_close:Option<semio_framework_value::retirement::controlled::ControlledRetirement<Result<u64,semio_framework_job::OriginalTurnFailure>>>,
}
impl<J:semio_framework_job::InteractiveJob+'static> OriginalPreviewDrive<J>{
    pub fn new(job:J,config:semio_framework_job_worker_authority::BatchDriveConfig,cx:&semio_framework_job::StepContext<'_>)->Self{Self{pending:Some(semio_plugin_ownership::reserved_job_session::RefusedWorkerSource::pending(job,(cx.operation(),cx.generation()))),session:None,config,source:(cx.operation(),cx.generation()),steps:0,acknowledgement_pending:false,resume_pending:false,closing:false,verdict:None,verdict_close:None}}
    pub fn retirement_demands(&self,body:usize)->Result<semio_framework_value::RetirementDemand,semio_framework_value::ValueError>{
        if let Some(owner)=self.pending.as_ref(){return owner.retirement_demands(body)}
        if let Some(owner)=self.session.as_ref(){return owner.retirement_demands(body).map_err(|source|match source{semio_framework_job_worker::WorkerJobDemandError::Refused(source)=>source,semio_framework_job_worker::WorkerJobDemandError::Contention(_)=>semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::UnsupportedOwner,"original preview producer remains checked out")})}
        semio_plugin_ownership::bounded_ownership::plugin_typed_owner_demand(&self.verdict,&self.verdict_close,body)
    }
    pub fn begin_close(&mut self){self.closing=true;if let Some(session)=self.session.as_mut(){session.begin_close()}}
    pub fn terminal_is_empty(&self)->bool{self.pending.is_none()&&self.session.is_none()}
    pub(crate) fn cancellation_terminal_is_empty(&self)->bool{self.terminal_is_empty()&&self.verdict.is_none()&&self.verdict_close.is_none()}
    pub(crate) fn cancel_step(&mut self,cx:&mut semio_framework_job::StepContext<'_>)->Result<semio_framework_job::InteractiveJobCloseStep,semio_framework_job::OriginalTurnFailure>{
        if !self.terminal_is_empty(){return self.close_step(cx)}
        let body=cx.retained_grant().maximum_copy_bytes;let demand=semio_plugin_ownership::bounded_ownership::plugin_typed_owner_demand(&self.verdict,&self.verdict_close,body)?;let step=semio_framework_job::close_original_effect_step(cx,demand,|effect|semio_plugin_ownership::bounded_ownership::plugin_typed_owner_original(&mut self.verdict,&mut self.verdict_close,effect))?;
        Ok(if self.cancellation_terminal_is_empty(){semio_framework_job::InteractiveJobCloseStep::Complete{progress:step.progress()}}else{semio_framework_job::InteractiveJobCloseStep::Pending{progress:step.progress()}})
    }
    pub fn close_step(&mut self,cx:&mut semio_framework_job::StepContext<'_>)->Result<semio_framework_job::InteractiveJobCloseStep,semio_framework_job::OriginalTurnFailure>{
        use semio_framework_job::{InteractiveJobCloseStep as Close};
use semio_framework_job_worker_authority::{WorkerJobCloseStep as Worker};
        if self.source!=(cx.operation(),cx.generation()){return Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"preview close requires its original initiating source").into())}
        if cx.should_yield(){return Ok(Close::Pending{progress:Default::default()})}
        self.begin_close();
        if let Some(owner)=self.pending.as_mut(){let step=owner.close_step(cx)?;if owner.terminal_is_empty(){self.pending.take();}return Ok(step)}
        if let Some(owner)=self.session.as_mut(){let step=owner.close_step(cx)?;if owner.terminal_is_empty(){self.session.take();}return Ok(match step{Worker::Pending{progress}=>Close::Pending{progress},Worker::Complete{progress}=>Close::Complete{progress},Worker::Blocked=>Close::Blocked})}
        Ok(Close::Complete{progress:Default::default()})
    }
}
/// ⏯️ Whether a preview continuation returns its producer in the turn that acknowledged its outcome; every other acknowledged continuation returns it on its next turn. Language-agnostic truth table: `🧪️tests/🧫️fixtures/preview-ack-resume.json`.
#[doc(hidden)]
pub fn preview_resume_after_ack(acknowledged:bool,funded:bool,yielding:bool,cancelled:bool)->bool{acknowledged&&funded&&!yielding&&!cancelled}

#[doc(hidden)]
pub fn drive_agent_lane_preview<J:semio_framework_job::InteractiveJob+'static>(owner:&mut OriginalPreviewDrive<J>,verb:&str,cx:&mut semio_framework_job::StepContext<'_>)->Result<Option<u64>,semio_framework_job::OriginalTurnFailure>{
    use semio_framework_job_worker::{WorkerJobPoll as Poll};
    if owner.source!=(cx.operation(),cx.generation()){return Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"preview continuation requires its initiating source").into())}
    if cx.should_yield(){return Ok(None)}
    if owner.closing{
        owner.close_step(cx)?;
        if !owner.terminal_is_empty()||cx.should_yield()||cx.retained_grant().maximum_items==0||cx.retained_grant().maximum_depth==0{return Ok(None)}cx.consume_retained(RetainedCloneProgress{copied_items:1,..Default::default()})?;return owner.verdict.take().unwrap_or(Ok(owner.steps)).map(Some)
    }
    if owner.pending.as_ref().is_some_and(|pending|pending.terminal_is_empty()){semio_plugin_ownership::reserved_job_session::RefusedWorkerSource::retire_empty(&mut owner.pending,cx)?;return Ok(None)}
    if owner.pending.is_some()&&cx.is_cancelled(){owner.verdict=Some(Err(Fault::new(FaultOrigin::Framework,FaultCode::new("interactive-job.cancelled"),format!("the preview of action '{verb}' was cancelled")).into()));owner.begin_close();return Ok(None)}
    if let Some(pending)=owner.pending.as_mut(){pending.admit_pending_batch(owner.config,&mut owner.session,cx)?;return Ok(None)}
    let session=owner.session.as_mut().ok_or_else(||semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"preview continuation lost its admitted producer"))?;
    if owner.acknowledgement_pending{
        let acknowledged=session.acknowledge_outcome(cx)?;let grant=cx.retained_grant();let funded=!cx.retirement_should_yield()&&grant.maximum_items>0&&grant.maximum_depth>0;
        if !acknowledged||!funded{return Ok(None)}
        owner.acknowledgement_pending=false;owner.resume_pending=true;semio_framework_job::receive_original_retained_work(cx,semio_framework_value::RetainedWorkOutcome::<_,semio_framework_value::ValueError>{result:Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,..Default::default()})),work:1})?;
        if !preview_resume_after_ack(acknowledged,funded,cx.should_yield(),cx.is_cancelled()){return Ok(None)}
    }
    if owner.resume_pending{session.resume().map_err(|_|semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"preview continuation could not return its original outcome"))?;owner.resume_pending=false;return Ok(None)}
    let terminal=match session.step_on_original_caller(cx){Ok(Poll::Outcome)=>false,Ok(Poll::Terminal)=>true,Ok(_)=>return Ok(None),Err(failure)=>{owner.begin_close();return Err(failure)}};
    if !session.checkout_outcome(){return Ok(None)}
    let Some((issued,receipt))=session.take_checked_out_retained_step_receipt()else{return Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"original preview callback receipt is absent").into())};
    if !receipt.fits(issued){return Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"original preview callback exceeded its issued receipt").into())}
    let Some(outcome)=session.checked_out_outcome()? else {
        let refused:Option<semio_framework_job::OriginalTurnFailure>=session.checked_out_refusal().and_then(|failure|match failure.primary_fault(){Some(fault)=>Some(fault.clone().into()),None=>failure.primary_value().map(|error|error.clone().into())});
        if let Some(refused)=refused{owner.verdict=Some(Err(refused));owner.begin_close();return Ok(None)}
        if terminal{return Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"original preview terminal outcome is absent").into())}
        owner.acknowledgement_pending=true;
        return Ok(None);
    };
    owner.steps=owner.steps.saturating_add(1);
    let verdict=match outcome{
        semio_framework_job::JobOutcomeView::Complete{..}=>Some(Ok(owner.steps)),
        semio_framework_job::JobOutcomeView::Cancelled{..}=>Some(Err(Fault::new(FaultOrigin::Framework,FaultCode::new("interactive-job.cancelled"),format!("the preview of action '{verb}' was cancelled")).into())),
        semio_framework_job::JobOutcomeView::Fault{detail,..}=>{let original=ArtifactBoundedToolFault::from_payload(detail);Some(Err(semio_plugin_decl_tool_records::reducer_fault_of_detail(original.as_bytes()).unwrap_or_else(||decode_typed_operation_fault_page(original.as_bytes())).into()))},
        _=>None,
    };
    if let Some(verdict)=verdict{owner.verdict=Some(verdict);owner.begin_close()}else{owner.acknowledgement_pending=true}
    Ok(None)
}

#[path = "🧾️bytes/🦀️.rs"]
pub mod reserved_job_bytes;
#[path = "📤️outcomes/🦀️.rs"]
pub mod reserved_job_outcomes;
#[path = "🏛️reserved/🦀️.rs"]
pub mod reserved_jobs;
#[path = "🛬️lifted/⏯️tool-run/🦀️.rs"]
pub mod lifted_job;
#[path = "🛬️lifted/🔄️full-operation/🦀️.rs"]
pub mod lifted_full_operation_job;

#[path="📨️emission/🎟️capture/🦀️.rs"]
pub mod original_emission;

#[path="🏛️registration/🦀️.rs"]
pub mod original_declared_tools;
