//! 🕸️ `s.stdio.semio/v1/graph` → `drawing`: a node-link diagram. Node positions are centres and are kept; a graph whose
//! nodes all share one position is laid out in columns by the longest path from its sources, rows in node order.

use semio_framework_diagnostic::notice::{Notice, Noticed};
use semio_s_artifact_stdio_semio_drawing::io::{diagram_drawing, SemioDiagram, SemioDiagramLink, SemioDiagramNode, SemioDiagramShape};
use semio_s_artifact_stdio_semio_drawing::schema::snapshot::SemioDrawingSnapshot;
use semio_s_artifact_stdio_semio_graph_snapshot::schema::snapshot::SemioGraphSnapshot;

pub const NODE_WIDTH: f64 = 120.0;
pub const NODE_HEIGHT: f64 = 40.0;
const COLUMN_STEP: f64 = 180.0;
const ROW_STEP: f64 = 80.0;

/// 📶️ The column of each node: the longest path from a source, bounded so that cycles end.
fn columns(graph: &SemioGraphSnapshot) -> Vec<usize> {
    let at = |id: &str| graph.nodes.iter().position(|node| node.id.value == id);
    let links: Vec<(usize, usize)> = graph.edges.iter().filter_map(|edge| Some((at(&edge.source.value)?, at(&edge.target.value)?))).filter(|(from, to)| from != to).collect();
    let mut column = vec![0; graph.nodes.len()];
    for _ in 1..graph.nodes.len() {
        let mut moved = false;
        for &(from, to) in &links {
            if column[to] <= column[from] && column[from] + 1 < graph.nodes.len() {
                column[to] = column[from] + 1;
                moved = true;
            }
        }
        if !moved {
            break;
        }
    }
    column
}

/// 📐️ The diagram of `graph`.
pub fn graph_to_drawing(graph: &SemioGraphSnapshot) -> Noticed<SemioDrawingSnapshot> {
    let unplaced = graph.nodes.len() > 1 && graph.nodes.windows(2).all(|pair| pair[0].position == pair[1].position);
    let column = if unplaced { columns(graph) } else { Vec::new() };
    let mut rows = vec![0usize; graph.nodes.len()];
    let nodes = graph.nodes.iter().enumerate().map(|(index, node)| {
        let (x, y) = if unplaced {
            let row = rows[column[index]];
            rows[column[index]] += 1;
            (column[index] as f64 * COLUMN_STEP, row as f64 * ROW_STEP)
        } else {
            (node.position.x, node.position.y)
        };
        let shape = SemioDiagramShape::Rectangle { width: if node.width > 0.0 { node.width } else { NODE_WIDTH }, height: if node.height > 0.0 { node.height } else { NODE_HEIGHT } };
        let label = if node.label.is_empty() { &node.id.value } else { &node.label };
        SemioDiagramNode { id: node.id.value.clone(), x, y, shape, label: Some(label.clone()) }
    }).collect();
    let links = graph.edges.iter().map(|edge| SemioDiagramLink { from: edge.source.value.clone(), to: edge.target.value.clone(), label: (!edge.label.is_empty()).then(|| edge.label.clone()) }).collect();
    let mut notices = vec![Notice::new("convert.topologyDrawn", &[], "edge directions, kinds, ports and properties are not drawn", "Kantenrichtungen, Arten, Anschlüsse und Eigenschaften werden nicht gezeichnet")];
    if unplaced {
        notices.push(Notice::new("convert.layoutComputed", &[], "the nodes had no positions and were laid out in columns", "die Knoten hatten keine Positionen und wurden in Spalten angeordnet"));
    }
    let dangling = graph.edges.iter().filter(|edge| [&edge.source, &edge.target].iter().any(|end| !graph.nodes.iter().any(|node| node.id == **end))).count();
    if dangling > 0 {
        notices.push(Notice::new("convert.edgesSkipped", &[("count", dangling.to_string())], "edges to unknown nodes are left out", "Kanten zu unbekannten Knoten werden weggelassen"));
    }
    Noticed { value: diagram_drawing(&SemioDiagram { nodes, links, frames: Vec::new() }), notices }
}
