//! 📋️ Copy, cut and paste of graph nodes and the wires between them: the selection becomes a graph fragment (the same JSON the
//! `paste` authoring row reads), a cut and a paste land as the id-keyed leaves of one edit, and a large paste is handed to the
//! stepped `nodeGraphEdit` route.

use super::authoring::{author, fragment_corner, is_cluster_port, level_at, path_of, Authored, COPY_STEP};
use semio_framework::kernel::{PastePlacement, CLIPBOARD_TEXT_MAX_BYTES};
use semio_framework_artifact_flow_flow::{FlowHostSnapshot, SynapseSpec, Widget};
use semio_framework_tool_machine::{NodeGraphAuthoringRow, NodeGraphEditRow};
use semio_framework_value::DslValue;
use semio_s_artifact_procedural_2d_model::widget_id;
use semio_s_artifact_procedural_2d_mutations::Generation2dMutation;
use std::collections::BTreeSet;

/// 🪜️ Separates the clusters a selected target sits in from each other and from its own id; the twin of `FLOW_LEVEL_SEPARATOR`.
const LEVEL_SEPARATOR: &str = "::";
/// 🏷️ The schema of a copied generation2d graph fragment.
pub const GENERATION2D_CLIPBOARD_SCHEMA: &str = "procedural.2d.graph-fragment";
/// 📏️ Longer pasted texts are placed by the stepped route, which reports progress and can be cancelled.
pub const PASTE_INLINE_BYTES: usize = 8_192;
/// 📏️ The longest text the stepped route takes, as one public action body; a longer one is placed in one step.
pub const PASTE_STEPPED_BYTES: usize = 163_840;
/// 📏️ The most bytes of one page of a stepped paste, below the public action string bound.
pub const PASTE_PAGE_BYTES: usize = 4_000;

/// 🧺️ The text of one copy and how many nodes it holds.
pub struct Copied {
    pub text: String,
    pub nodes: usize,
}

/// 🚚️ How one paste lands: placed now, or handed to the stepped route in pages.
pub enum Pasted {
    Now(Authored),
    Stepped { pages: Vec<String>, at: (f64, f64) },
}

/// 🎯️ The cluster path of the level a selection lives in and the selected ids there, without handle suffixes: a target picked
/// inside a cluster names its level (`cluster::inner`), a bare id is looked for in the graph.
fn selection_of(document: &FlowHostSnapshot, selected: &[String]) -> (Vec<String>, BTreeSet<String>) {
    let targets: Vec<(&str, &str)> = selected
        .iter()
        .map(|id| {
            let target = id.split(['#', '@']).next().unwrap_or(id);
            target.rsplit_once(LEVEL_SEPARATOR).unwrap_or(("", target))
        })
        .collect();
    let level = targets.iter().map(|(level, _)| *level).find(|level| !level.is_empty()).unwrap_or("");
    let ids: BTreeSet<String> = targets.iter().filter(|(held, _)| *held == level).map(|(_, id)| id.to_string()).collect();
    let path = if level.is_empty() { path_of(document, &|id| ids.contains(id)) } else { level.split(LEVEL_SEPARATOR).map(str::to_string).collect() };
    (path, ids)
}

/// 📄️ The fragment of the selected nodes and the wires between them; `None` when no node is selected.
pub fn copy(document: &FlowHostSnapshot, selected: &[String]) -> Option<Copied> {
    let (path, ids) = selection_of(document, selected);
    let level = level_at(document, &path)?;
    let chosen: Vec<Widget> = level.widgets.iter().filter(|widget| ids.contains(widget_id(widget)) && !is_cluster_port(widget)).cloned().collect();
    if chosen.is_empty() {
        level.retire_cold();
        return None;
    }
    let held: BTreeSet<String> = chosen.iter().map(|widget| widget_id(widget).to_string()).collect();
    let nodes = held.len();
    let mut fragment = FlowHostSnapshot::default();
    fragment.synapses = level.synapses.iter().filter(|wire| held.contains(&wire.from) && held.contains(&wire.to)).cloned().collect::<Vec<SynapseSpec>>();
    for id in &held {
        if let Some(layout) = level.layout.get(id.as_str()) {
            fragment.layout.insert(id.clone(), layout.clone());
        }
    }
    fragment.replace_widgets(chosen);
    let text = semio_framework_pack_json::to_json_string(&fragment);
    fragment.retire_cold();
    level.retire_cold();
    Some(Copied { text, nodes })
}

/// 🧱️ Whether a copied text fits the clipboard.
pub fn fits_clipboard(copied: &Copied) -> bool {
    copied.text.len() <= CLIPBOARD_TEXT_MAX_BYTES
}

/// ✂️ The leaves that remove the selected nodes, with their wires, and the selected wires.
pub fn cut(document: &FlowHostSnapshot, selected: &[String]) -> Result<Vec<Generation2dMutation>, String> {
    let (path, ids) = selection_of(document, selected);
    let Some(level) = level_at(document, &path) else { return Ok(Vec::new()) };
    let node_ids: Vec<String> = level.widgets.iter().filter(|widget| ids.contains(widget_id(widget)) && !is_cluster_port(widget)).map(|widget| widget_id(widget).to_string()).collect();
    let synapse_ids: Vec<String> = level.synapses.iter().filter(|wire| ids.contains(&wire.id)).map(|wire| wire.id.clone()).collect();
    level.retire_cold();
    Ok(author(document, &path, &[NodeGraphEditRow::Delete { node_ids, synapse_ids }])?.leaves)
}

/// 📍️ Where the corner of a pasted text goes: the placement's anchoring of its nodes, else one step beside the originals.
fn target(text: &str, placement: &PastePlacement) -> Result<(f64, f64), String> {
    let corner = fragment_corner(text)?.unwrap_or_default();
    let shift = placement.point_translation([[corner.0, corner.1, 0.0]], [COPY_STEP, COPY_STEP, 0.0]);
    Ok((corner.0 + shift[0], corner.1 + shift[1]))
}

/// ✂️ `text` cut at character boundaries into pages of at most [`PASTE_PAGE_BYTES`].
pub fn pages(text: &str) -> Vec<String> {
    let mut rest = text;
    let mut pages = Vec::new();
    while !rest.is_empty() {
        let mut end = rest.len().min(PASTE_PAGE_BYTES);
        while !rest.is_char_boundary(end) {
            end -= 1;
        }
        let (page, tail) = rest.split_at(end);
        pages.push(page.to_string());
        rest = tail;
    }
    pages
}

/// 📥️ Pastes `text` onto the top level of `document`; a text without graph nodes is refused.
pub fn paste(document: &FlowHostSnapshot, text: &str, placement: &PastePlacement) -> Result<Pasted, String> {
    let at = target(text, placement)?;
    if text.len() > PASTE_INLINE_BYTES && text.len() <= PASTE_STEPPED_BYTES {
        return Ok(Pasted::Stepped { pages: pages(text), at });
    }
    let row = NodeGraphEditRow::Author(NodeGraphAuthoringRow::Paste { text: text.to_string(), x: at.0, y: at.1 });
    Ok(Pasted::Now(author(document, &[], &[row])?))
}

/// 📨️ The `nodeGraphEdit` arguments of one stepped paste.
pub fn stepped_arguments(pages: Vec<String>, at: (f64, f64)) -> DslValue {
    DslValue::object([
        ("pastePages".to_string(), DslValue::Array(pages.into_iter().map(DslValue::String).collect())),
        ("x".to_string(), DslValue::float(at.0)),
        ("y".to_string(), DslValue::float(at.1)),
    ])
}
