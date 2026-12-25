//! 📚️ Flow host vocabulary, below the retained host: typed errors and shared payloads, port rules, widget size, the palette merge, domain authoring plans and the pure projections of a Flow document.

use neural_engine as neural;
use semio_os_infinite::board::ports::directed_dag as dag;

use std::collections::{BTreeMap, BTreeSet, HashMap};

use dag::{would_create_cycle, DagHost};
use neural::{channel_output, Atom, Dictionary, Neuron, OperatorInfo, Synapse, Tree, Value as NeuralValue, CLUSTER_KIND};
use protocol::causal::transition::HistoryFoldIndex;
use semio_framework_artifact_flow_flow::artifact::{
    cluster_io_layout, cluster_tree_from_property, dag_preview_content_from_dict, default_neuron_input_ports, default_neuron_output_ports, descriptor_explicit_id, generated_widget_id, neuron_io_layout, variable_io_ports,
    widget_display_meta, widget_from_descriptor, widget_io_ports, widget_label, widget_to_dag_node, FlowHostSnapshot, FlowSnapshotSource, SynapseSpec, Widget, WidgetDescriptor, WidgetLayout,
};
use semio_framework_artifact_flow_flow::{widget_id_for, AddSynapse, AddWidget, ChangeLayout, ChangeSynapse, ChangeWidget, FlowLayoutEntry, FlowMutation, RemoveSynapse, RemoveWidget};
use semio_framework_graph_dsl::{WireEdge, WireNode};
use semio_framework_graph_manifest::{PropertyBag, PropertyValue};
use semio_framework_value::ValueError;
use semio_os_flow_operators::catalogue::{static_catalogue_sections, CatalogueSection};
use semio_os_infinite::board::schema::layout::DagLayoutOptions;
use semio_os_infinite_directed_presentation::{dag_host_snapshot_execution_rows, DagHostSnapshot, DagHostSnapshotEdge, DagNodeKind, DagNodeSpec, EdgeRouteStyle, IoPortSpec};

#[path = "../⚠️errors/🦀️.rs"]
mod errors;
pub use errors::*;

#[path = "../🔌️ports/🦀️.rs"]
pub mod ports;
pub use ports::*;

#[path = "../📐️widget-size/🦀️.rs"]
mod widget_size;
pub use widget_size::*;

#[path = "../🛍️host-catalogue/🦀️.rs"]
mod host_catalogue;
pub use host_catalogue::*;

#[path = "🪞️projections/🦀️.rs"]
mod projections;
pub use projections::*;

#[path = "../✏️host-authoring/🧭️domain-plans/🦀️.rs"]
mod domain_plans;
pub use domain_plans::*;
