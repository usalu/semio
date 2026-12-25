//! 🪆️ Rewriting's composed `workingGraph` child (design §20.15 of ticket 26/09/30/NON-DESTRUCTIVE-HISTORY-EDITING): readers compose
//! the parent with the exact member-store child, and every working-graph edit is ONE child-lane edit of the shared
//! `s.stdio.semio@v1/graph` vocabulary — no parent leaf reads the child.
use crate::standards::v1::subsets::any::schema::snapshot::RewritingSnapshot;
use semio_framework_diagnostic::Severity;
use semio_plugin::app::{ChildContentView,ChildEmitPreparation};
use semio_plugin::{Emit, Fault};
use semio_s_artifact_stdio_semio_graph::schema::mutations::SemioGraphMutation;
use semio_s_artifact_stdio_semio_graph::schema::snapshot::SemioGraphSnapshot;
use semio_s_artifact_trinity_jack::standards::v1::subsets::any::schema::content::{JackContentOwner, jack_content_for_handle};
use semio_s_artifact_trinity_jack::standards::v1::subsets::any::schema::snapshot::{JackSnapshot, empty_trinity_graph_snapshot};
use semio_s_artifact_trinity_jack_semio_content::{SemioJackContent, SemioJackContentOwner, jack_content_handle, jack_content_snapshot_from_working};

pub use semio_s_artifact_trinity_rewriting_schema::standards::v1::subsets::any::content::read;
pub use read::{read, WORKING_CHILD_SLOT};

/// 🖼️ The working graphs of the shipped examples, by child id.
pub const EXAMPLE_GRAPHS: &[(&str, &str)] = &[
    ("nakagin-jack-demo-content", include_str!("../🖼️assets/🎬️demo/🪆️working-graph/🔣️.json")),
    ("rewriting-prune-stubs-content", include_str!("../🖼️assets/✂️prune-stubs/🪆️working-graph/🔣️.json")),
    ("rewriting-cap-open-ports-content", include_str!("../🖼️assets/🧢️cap-open-ports/🪆️working-graph/🔣️.json")),
    ("rewriting-grow-chain-content", include_str!("../🖼️assets/🌱️grow-chain/🪆️working-graph/🔣️.json")),
    ("rewriting-oscillating-content", include_str!("../🖼️assets/🔁️oscillating/🪆️working-graph/🔣️.json")),
];

/// 🆕️ Creates a blank rule with an admitted empty member for its working graph.
pub fn empty_rule_state() -> RewritingSnapshot {
    let working_graph = JackSnapshot { name: String::new(), ..empty_trinity_graph_snapshot::<SemioJackContent>() };
    RewritingSnapshot { working_graph, ..RewritingSnapshot::default() }
}

/// 🧩️ The rule as its readers see it: the parent's fields composed on read with the exact published `workingGraph` member — the
/// working graph's single truth, never the parent's genesis owner, which goes stale after a child-lane edit. A root the child no
/// longer holds reads as no root.
pub fn composed(parent: &RewritingSnapshot, children: &ChildContentView) -> Result<RewritingSnapshot, Fault> {
    let child = read(parent, children)?;
    let mut view = parent.clone();
    if view.working_graph.root_node_id.as_ref().is_some_and(|root| !child.nodes.iter().any(|node| &node.id.value == root)) {
        view.working_graph.root_node_id = None;
    }
    semio_s_artifact_trinity_jack_semio_content::materialize_jack_snapshot(&mut view.working_graph.content, SemioGraphSnapshot::clone(&child));
    Ok(view)
}

/// 🌱️ The genesis pack of the rule's own `workingGraph` child, derived from the parent the document was created or loaded with.
pub fn genesis_working_child_pack(parent: &RewritingSnapshot, slot: &str, child_id: &str) -> Result<Option<Vec<u8>>, semio_framework_value::ValueError> {
    use pack::snapshot::ArtifactPack;
    use store::os_store::artifact_child::ArtifactChildMaterializationError;

    let handle = &parent.working_graph.content;
    if slot != WORKING_CHILD_SLOT || child_id != handle.child_id {
        return Ok(None);
    }
    match handle.require_local_owner::<JackContentOwner>() {
        Ok(_) => return jack_content_for_handle(handle).map(|owner| Some(owner.snapshot().encode_pack())),
        Err(ArtifactChildMaterializationError::Absent) => {}
        Err(error) => return Err(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, error.to_string())),
    }
    let empty = jack_content_snapshot_from_working(&[], &[]);
    if *handle == jack_content_handle(&empty) {
        return Ok(Some(empty.encode_pack()));
    }
    let dialect = &handle.target.dialect;
    let shipped = EXAMPLE_GRAPHS.iter().find(|(id, _)| *id == child_id);
    if let Some((_, graph)) = shipped.filter(|_| handle.target.artifact_id == child_id && dialect.artifact_kind == "s.stdio.semio" && dialect.standard == "v1" && dialect.subset == "graph") {
        let child = semio_s_artifact_stdio_semio_graph::io::text::snapshot::decode_semio_graph_snapshot_json(graph)?;
        return Ok(Some(child.encode_pack()));
    }
    Ok(None)
}

/// 🧬️ Publishes `leaves` as ONE edit of the exact composed `workingGraph` child; no leaf is the empty emit.
pub fn working_child_emit<M, C, D>(parent: &RewritingSnapshot, leaves: Vec<SemioGraphMutation>) -> Emit<M, C, D> {
    if leaves.is_empty() {
        return Emit::default();
    }
    Emit { child_preparations: std::collections::VecDeque::from([ChildEmitPreparation::of_owned::<SemioGraphSnapshot, _>(WORKING_CHILD_SLOT, &parent.working_graph.content.child_id, leaves)]), ..Default::default() }
}

/// 🛂️ Applies `leaf` to the running working child when the graph vocabulary admits it there; a refused leaf leaves it untouched.
pub fn admit(work: &mut SemioGraphSnapshot, leaf: &SemioGraphMutation) -> bool {
    let refused = |messages: &[protocol::MutationMessage]| messages.iter().any(|message| matches!(message.level, Severity::Error | Severity::Fatal));
    let outcome = <SemioGraphMutation as protocol::ColdMutation<SemioGraphSnapshot>>::diff(leaf, work);
    if refused(outcome.messages()) {
        return false;
    }
    match protocol::apply_diff_cold(outcome.diff(), work) {
        Ok(next) => {
            *work = next;
            true
        }
        Err(_) => false,
    }
}

/// 📢️ The localized notices of rewriting's own refusal codes (design §20.12).
pub fn rewriting_fault_notices() -> &'static [(&'static str, semio_ui_locale::LocalizedLabel)] {
    use semio_ui_locale::LocalizedLabel;
    static NOTICES: std::sync::LazyLock<[(&str, LocalizedLabel); 12]> = std::sync::LazyLock::new(|| {
        [
            ("trinity.rewriting.child-refused", LocalizedLabel::native("The example graph of this rule is not loaded as a Semio graph.", "Der Beispielgraph dieser Regel ist nicht als Semio-Graph geladen.")),
            ("trinity.rewriting.child-changed", LocalizedLabel::native("The graph changed while this edit was prepared. Try the edit again.", "Der Graph hat sich geändert, während diese Änderung vorbereitet wurde. Bitte die Änderung wiederholen.")),
            ("trinity.rewriting.child-projection", LocalizedLabel::native("The example graph of this rule cannot be restored.", "Der Beispielgraph dieser Regel lässt sich nicht wiederherstellen.")),
            ("trinity.rewriting.window-required", LocalizedLabel::native("This view change needs an open window.", "Diese Ansichtsänderung braucht ein offenes Fenster.")),
            ("trinity.rewriting.graph-window-required", LocalizedLabel::native("This view change needs a graph window.", "Diese Ansichtsänderung braucht ein Graphfenster.")),
            ("trinity.rewriting.lod", LocalizedLabel::native("This level-of-detail name is too long.", "Dieser Detailstufen-Name ist zu lang.")),
            ("trinity.rewriting.viewport", LocalizedLabel::native("This viewport is not valid.", "Dieser Ausschnitt ist ungültig.")),
            ("trinity.rewriting.node-graph.row", LocalizedLabel::native("This graph edit is not possible on this canvas.", "Diese Graphänderung ist auf dieser Fläche nicht möglich.")),
            ("trinity.rewriting.exchange-format", LocalizedLabel::native("This graph file format is not supported.", "Dieses Graphdateiformat wird nicht unterstützt.")),
            ("trinity.rewriting.exchange-unreadable", LocalizedLabel::native("This graph file cannot be read.", "Diese Graphdatei lässt sich nicht lesen.")),
            ("trinity.rewriting.exchange-unwritable", LocalizedLabel::native("This graph cannot be written in the chosen format.", "Dieser Graph lässt sich im gewählten Format nicht schreiben.")),
            ("trinity.rewriting.retained-capacity", LocalizedLabel::native("This edit is too large to apply in one step.", "Diese Änderung ist zu groß, um sie in einem Schritt anzuwenden.")),
        ]
    });
    NOTICES.as_slice()
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
