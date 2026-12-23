//! ✒️ Flow host edits: the graph editing use-cases of the retained `FlowHost`, as its extension traits.

use semio_os_flow_host_core::*;
use semio_os_infinite::board::ports::directed_dag as dag;
use semio_framework_canvas as canvas;
use neural_engine as neural;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use protocol::causal::transition::HistoryFoldIndex;
use semio_framework_value_ordered::ordered::OrderedMap;
use semio_os_infinite::board::schema::layout::DagLayoutOptions;
use dag::{fit_node_size, would_create_cycle, DagHost};
use semio_framework_artifact_flow_flow::{widget_id_for, AddSynapse, AddWidget, ChangeLayout, ChangeSynapse, FlowLayoutEntry, FlowMutation, RemoveSynapse, RemoveWidget};
use neural::{ColdRetire, Dictionary, Neuron, Synapse, Tree, INPUT_KIND, OUTPUT_KIND};
use semio_framework_artifact_flow_flow::{artifact::*, retained};
use semio_os_flow_operators::bridge::*;

#[path = "../✏️host-authoring/🪄️ghost-widget-and-widget-editing/🦀️.rs"]
mod ghost_widgets;
pub use ghost_widgets::FlowHostGhostWidgets;
#[path = "../✏️host-authoring/🔗️synapse-and-port-editing/🦀️.rs"]
mod ports_editing;
pub use ports_editing::FlowHostPorts;
#[path = "../✏️host-authoring/🧲️gumball-editing/🦀️.rs"]
mod gumball;
pub use gumball::FlowHostGumball;
#[path = "../✏️host-authoring/🖱️reorganize-and-screen-pointer/🦀️.rs"]
mod screen_pointer;
pub use screen_pointer::FlowHostScreenPointer;
#[path = "../🌳️host-evaluation-history/🗜️clusters/🦀️.rs"]
mod clusters;
pub use clusters::FlowHostClusters;
