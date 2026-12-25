//! 🧱️ Flow host core: the retained `FlowHost` value, its graph editing, evaluation steps, history and close ladder, with host errors and shared payloads.

use semio_os_infinite::board::schema::dag_input::{DagNodeEvaluationStatus, DagNodeStatuses, DagSelectionDomains};
use semio_os_infinite as infinite;
use semio_os_infinite::board::ports::directed_dag as dag;
use semio_framework_canvas as canvas;
use neural_engine as neural;
use semio_os_infinite_directed_presentation::dag_host_snapshot_to_wire_literal;

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
pub use semio_framework_value_ordered::ordered::SharedOwner;
use protocol::causal::transition::HistoryFoldIndex;
use semio_framework_value_ordered::ordered::OrderedMap;
use semio_framework_value::retirement::{RetireOwned, RetirementCursor};
use semio_framework_value::{RetirementDemand, ValueError, ValueRefusalKind, retained_clone::{RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep}, retirement::controlled::ControlledRetirement};

use semio_os_infinite::board::schema::layout::DagLayoutOptions;
use dag::{adopt_camera_or_fit, begin_note_edit, derive_pointer_plan, entity_screen_json, fit_camera_to_content, fit_node_size, focus_selection_camera, hovered_node_id, note_backspace, note_delete_forward, note_insert_text, note_move_caret, refit_camera_if_content_left_view, selection_union_bounds_screen_json, set_computing_progress, set_dimmed, set_hover_channel, set_node_statuses, set_selected_channels, slider_overlay_state_json, would_create_cycle, DagHost};
use semio_os_infinite_directed_presentation::DagHostSnapshot;

use semio_os_infinite_directed_presentation::{DagNodeKind, DagNodeSpec};
use semio_framework_artifact_flow_flow::{retire_flow_mutation, widget_id_for, AddSynapse, AddWidget, ChangeLayout, ChangeSynapse, ChangeWidget, FlowLayoutEntry, FlowMutation, FlowStore, RemoveSynapse, RemoveWidget};
use semio_framework_graph_dsl::{WireEdge, WireNode};
use neural::{
    compute_dirty_set, BudgetedEval, ColdRetire, Dictionary, EvalChannels, EvalError, EvalStepBudget, Evaluator, NeuralCache, Neuron, OperatorInfo, Synapse, Tree, TreeSnapshot,
    Value as NeuralValue, INPUT_KIND, OUTPUT_KIND,
};

use semio_framework_artifact_flow_flow::{artifact::*, retained};
use semio_os_flow_operators::bridge::*;
use semio_os_flow_operators::catalogue::{node_graph_operator_record_to_operator_info, CatalogueSection};
use semio_os_flow_operators::registry::{flow_extension_changes, flow_extension_registry_generation, flow_operator_registry};
use semio_os_flow_extensions::evaluation_progress;
use semio_os_flow_geometry::{GeometryPort, GeometryPortRetirement};
use semio_os_kernel::{os_spr, os_store};
use semio_os_kernel::os_store::store_schema::ArtifactCommand;
use semio_os_flow_host_source::display::FlowDisplayCursor;
use semio_os_flow_host_source::work::FlowEvaluationWork;

#[path = "../🧹️retirement/🦀️.rs"]
mod original_retirement;
use original_retirement::FlowHostPayload;

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum FlowEvaluationStep{Working,Complete}

pub use semio_os_flow_host_vocabulary::{
    merge_catalogue_sections, port_value_types_compatible, ports, resolve_flow_shared_payload, resolve_flow_shared_payload_parts, retire_flow_shared_payloads,
    widget_node_size, widget_port_value_types, FlowAuthoringPlan, FlowAuthoringSerials, FlowCoreError, PortSide, FLOW_SHARED_PAYLOAD_PART_SEPARATOR, FLOW_SHARED_PAYLOAD_PREFIX,
};
use semio_os_flow_host_vocabulary::{deduplicated_loaded_widgets, first_input_port, first_output_port, flow_dag_snapshot, flow_seeds, flow_tree, flow_tree_from_dag, widget_has_declared_port, widget_has_input, widget_has_output};

// #region 🔖️FlowHost
#[path = "../🏠️flow-host/🦀️.rs"]
mod flow_host;
pub use flow_host::*;
#[path = "../✏️host-authoring/🦀️.rs"]
mod host_authoring;
/// 📐️ Canonical first-party layout contracts used by derived authoring reads.
pub use semio_os_infinite::board::schema::layout as authoring_layout;
#[path = "../🌳️host-evaluation-history/🦀️.rs"]
mod host_evaluation_history;

#[path = "../🏁️host-close/🦀️.rs"]
mod host_close;
pub use host_close::*;
// #endregion 🔖️FlowHost

#[path = "../🧯️error-words/🦀️.rs"]
mod error_words;
pub use error_words::flow_error_text;
#[path = "../🧾️node-facts/🏠️host-glue/🦀️.rs"]
mod node_facts;
pub use semio_os_flow_host_node_facts::{flow_distinct_names, flow_node_names, FlowNameSource};

#[cfg(test)]
#[path = "../✏️host-authoring/🧭️domain-plans/🧪️laws/🦀️.rs"]
mod domain_plan_laws;

#[cfg(any(test,feature="testkit"))]
pub mod testkit{
 pub use semio_os_flow_extensions::flow_inference_dependency_json;
}

pub use semio_os_flow_host_source::receiving::JsonField as FlowJsonField;
pub use semio_os_flow_host_source::{close_with_effect,poll_outcome};
/// 🎟️ Settles one retirement poll into a close step: a pending poll keeps its state and reports no progress, a refusal keeps its primary cause.
pub fn poll_close_step(poll:semio_framework_value::OriginalRetirementPoll)->Result<semio_framework_value::retained_clone::RetainedCloneStep,semio_framework_value::ValueError>{
 match poll{
  semio_framework_value::RetainedWorkPoll::Pending{..}=>Ok(semio_framework_value::retained_clone::RetainedCloneStep::Progress(Default::default())),
  semio_framework_value::RetainedWorkPoll::Complete(turn)=>turn.result.map_err(semio_framework_value::OriginalRetirementFailure::into_value_error),
 }
}
/// 🧊️ Runs one owner-less cold close step inside a host-pump retirement turn; `None` means its work quote was not admitted.
pub fn cold_effect<R>(grant:semio_framework_value::RetainedCloneGrant,run:impl FnOnce(&mut semio_framework_value::RetainedAllocationEffect<'_>)->R)->Result<Option<R>,semio_framework_value::ValueError>{
 semio_framework_job::OriginalRetirementPump::new().turn(1<<16,u64::MAX,||Some(0),grant)?.with_effect(run).map(|done|done.map(|(output,_)|output))
}
