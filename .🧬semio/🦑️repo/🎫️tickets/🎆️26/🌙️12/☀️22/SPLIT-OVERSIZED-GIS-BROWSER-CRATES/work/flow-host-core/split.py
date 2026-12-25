"""Applies the vocabulary split to the staged copies; run once, on fresh copies of the files in bases.txt."""
import pathlib
W = pathlib.Path(__file__).resolve().parent
H = W / "tree/🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host"
def read(p): return (H / p).read_text()
def write(p, s):
    (H / p).parent.mkdir(parents=True, exist_ok=True); (H / p).write_text(s)
def sub(p, old, new, count=1):
    s = read(p); assert s.count(old) == count, (p, old, s.count(old)); write(p, s.replace(old, new))
def cut(p, start, end, new=""):
    s = read(p); a = s.index(start); b = s.index(end, a); write(p, s[:a] + new + s[b:]); return s[a:b]
def free(block): return "\n".join(l[4:] if l.startswith("    ") else l for l in block.split("\n")).rstrip() + "\n"

PORTS = "🔌️ports/🦀️.rs"
assert read(PORTS).count("pub(super) fn ") == 8
sub(PORTS, "pub(super) fn ", "pub fn ", 8)
sub(PORTS, "pub(super) struct NodePorts", "pub struct NodePorts")
sub(PORTS, "    pub fn of(node", "    /// 🧮️ Indexes the ports of one projected node.\n    pub fn of(node")
for name, doc in [("widget_has_declared_port", "🔎️ Whether the widget declares exactly this port on this side."),
                  ("widget_has_output", "📤️ Whether the widget declares any output port."),
                  ("first_output_port", "🥇️ The first output port of a widget, empty when it has none."),
                  ("first_input_port", "🚪️ The first input port of a widget, empty for sinks and unknown widgets."),
                  ("widget_has_input", "📥️ Whether the widget can take an incoming wire.")]:
    sub(PORTS, f"pub fn {name}(", f"/// {doc}\npub fn {name}(")

SYNC = "🌳️host-evaluation-history/📝️dag-sync-widget-properties-and-canvas-settings/🦀️.rs"
raw = cut(SYNC, "    pub(in super::super) fn raw_dag_snapshot(", "    /// 📝️ Borrows the canonical Flow graph")
sub(SYNC, "Self::raw_dag_snapshot(", "flow_dag_snapshot(", 3)

SEEDS = "🌳️host-evaluation-history/🔄️seeds-outputs-and-dag-sync/🦀️.rs"
seeds = cut(SEEDS, "    /// 🌱️ Borrows input widgets", "    pub(in super::super) fn apply_preview_outputs",
    "    /// 🌱️ Borrows input widgets to construct exactly the evaluator seed rows.\n"
    "    pub fn project_seeds(host_snapshot:&dyn FlowSnapshotSource)->HashMap<String,Dictionary>{flow_seeds(host_snapshot)}\n\n")

STEPS = "🌳️host-evaluation-history/🧮️evaluation-steps-and-tree-building/🦀️.rs"
tree = cut(STEPS, "    /// 🌳️ Compiles the same semantic tree", "    // #endregion 🌳️TreeBuilding",
    "    /// 🌳️ Compiles the same semantic tree directly from an immutable Flow document.\n"
    "    pub fn project_tree(host_snapshot:&dyn FlowSnapshotSource,kind_infos:&HistoryFoldIndex<String,OperatorInfo>)->Tree{flow_tree(host_snapshot,kind_infos)}\n\n"
    "    /// 🔗️ Converts the execution rows of a DAG into the neural tree.\n"
    "    pub fn tree_from_dag(nodes: &[WireNode], edges: &[WireEdge]) -> Tree { flow_tree_from_dag(nodes, edges) }\n")

tree = free(tree)
for old, new in [("pub fn project_tree(", "pub fn flow_tree("), ("Self::raw_dag_snapshot(", "flow_dag_snapshot("),
                 ("Self::tree_from_dag(", "flow_tree_from_dag("), ("pub fn tree_from_dag(", "/// 🔗️ Converts the execution rows of a DAG into the neural tree.\npub fn flow_tree_from_dag("),
                 ("Self::", "")]:
    assert old in tree, old; tree = tree.replace(old, new)
tree = "\n".join(l for l in tree.split("\n") if "DagTreeConversion" not in l).rstrip() + "\n"
seeds = free(seeds).replace("pub fn project_seeds(", "pub fn flow_seeds(")
raw = free(raw).replace("pub(in super::super) fn raw_dag_snapshot(",
    "/// 🪞️ Projects a document into DAG nodes and acyclic edges with resolved ports, before any node is measured to fit.\npub fn flow_dag_snapshot(")
write("📚️vocabulary/🪞️projections/🦀️.rs",
    "//! 🪞️ Pure projections of a borrowed Flow document: the DAG snapshot with resolved ports, the evaluation seeds and the semantic tree.\n\n"
    "use super::*;\n\n" + raw + "\n" + seeds + "\n" + tree)

PLANS = "✏️host-authoring/🧭️domain-plans/🦀️.rs"
sub(PLANS, "FlowHost::raw_dag_snapshot(", "flow_dag_snapshot(")
sub(PLANS, " pub(super) fn apply(", " /// 🧾️ Applies authoring leaves to a detached snapshot, so a law can compare them with the genuine host.\n pub fn apply(")
sub(PLANS, '\n#[cfg(test)]\n#[path="🧪️laws/🦀️.rs"]\nmod laws;\n', "")

sub("✏️host-authoring/🦀️.rs", '\n#[path = "🧭️domain-plans/🦀️.rs"]\nmod domain_plans;\npub use domain_plans::*;\n', "")

ROOT = "🧱️flow-host-model/🦀️.rs"
sub(ROOT, '#[path = "../⚠️errors/🦀️.rs"]\nmod errors;\npub use errors::*;\n',
    "pub use semio_os_flow_host_vocabulary::{\n"
    "    merge_catalogue_sections, port_value_types_compatible, ports, resolve_flow_shared_payload, resolve_flow_shared_payload_parts, retire_flow_shared_payloads,\n"
    "    widget_node_size, widget_port_value_types, FlowAuthoringPlan, FlowAuthoringSerials, FlowCoreError, PortSide, FLOW_SHARED_PAYLOAD_PART_SEPARATOR, FLOW_SHARED_PAYLOAD_PREFIX,\n"
    "};\n"
    "use semio_os_flow_host_vocabulary::{deduplicated_loaded_widgets, first_input_port, first_output_port, flow_dag_snapshot, flow_seeds, flow_tree, flow_tree_from_dag, widget_has_declared_port, widget_has_input, widget_has_output};\n")
sub(ROOT, "pub use host_authoring::{FlowAuthoringPlan,FlowAuthoringSerials};\n", "")
sub(ROOT, '#[path = "../🛍️host-catalogue/🦀️.rs"]\nmod host_catalogue;\npub use host_catalogue::*;\n\n#[path = "../🔌️ports/🦀️.rs"]\npub mod ports;\npub use ports::*;\n', "")
sub(ROOT, '#[path = "../📐️widget-size/🦀️.rs"]\nmod widget_size;\npub use widget_size::*;\n\n', "")
sub(ROOT, "#[cfg(any(test,feature=\"testkit\"))]\npub mod testkit{",
    '#[cfg(test)]\n#[path = "../✏️host-authoring/🧭️domain-plans/🧪️laws/🦀️.rs"]\nmod domain_plan_laws;\n\n#[cfg(any(test,feature="testkit"))]\npub mod testkit{')

# imports the moved code took with it
sub(ROOT, "use semio_os_infinite_directed_presentation::{dag_host_snapshot_execution_rows, DagHostSnapshot, DagHostSnapshotEdge};", "use semio_os_infinite_directed_presentation::DagHostSnapshot;")
sub(ROOT, "use semio_os_infinite_directed_presentation::{DagNodeKind, DagNodeSpec, EdgeRouteStyle, IoPortSpec};", "use semio_os_infinite_directed_presentation::{DagNodeKind, DagNodeSpec};")
sub(ROOT, "use semio_framework_graph_manifest::{PropertyBag, PropertyValue};\n", "")
sub(ROOT, "    channel_output, compute_dirty_set, Atom, BudgetedEval,", "    compute_dirty_set, BudgetedEval,")
sub(ROOT, "Value as NeuralValue, CLUSTER_KIND, INPUT_KIND, OUTPUT_KIND,", "Value as NeuralValue, INPUT_KIND, OUTPUT_KIND,")
sub(ROOT, "node_graph_operator_record_to_operator_info, static_catalogue_sections, CatalogueSection}", "node_graph_operator_record_to_operator_info, CatalogueSection}")

# old manifest: depend on the new crate; drop what only the moved code used
M = "🧱️flow-host-model/📦️packages/🦀️rust/Cargo.toml"
source = 'semio-os-flow-host-source = { path = "../../../📥️evaluation-source/📦️packages/🦀️rust" }\n'
sub(M, source, source + 'semio-os-flow-host-vocabulary = { path = "../../../📚️vocabulary/📦️packages/🦀️rust" }\n')
for name in ["semio-framework-graph-manifest = {", "semio-framework-value-clone-source-testing = {", "semio-framework-trace = {", "serde_json = {"]:
    lines = read(M).split("\n"); hit = [l for l in lines if l.startswith(name)]; assert len(hit) == 1, name
    sub(M, hit[0] + "\n", "")
