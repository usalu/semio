//! 🧹️ What a tidied layout means for comments and frames: a frame keeps its room around its nodes, a comment stays by its
//! nearest node, nothing ends up on top of anything else. The geometry is `♾️infinite/🧹️annotation-tidy`, shared with the native canvas; its React twin is
//! `🕸️NodeGraph/🗒️annotations/🧹️tidy/🟦️.ts` and both follow `🧫️cases.json`.

use super::{annotation_size, is_annotation_node, FLOW_FRAME_KIND};
use semio_s_artifact_stdio_semio_base::schema::geometry::SemioPoint2;
use semio_s_artifact_stdio_semio_flow::schema::mutations::{set_node_param::SetNodeParam, set_node_position::SetNodePosition, SemioFlowMutation};
use semio_s_artifact_stdio_semio_flow::schema::snapshot::SemioFlowSnapshot;
use infinite_canvas::annotation_tidy::{tidy_annotations, TidyAnnotation, TidyNode, TidyRect};
use std::collections::HashMap;

/// 📐️ The size a node is taken to have where only the content is at hand, which holds positions but no sizes.
pub const TIDY_NODE_SIZE: (f64, f64) = (200.0, 120.0);

/// ✉️ Adds to the position `leaves` of a tidy over `content` what carries comments and frames along and pushes apart what
/// would overlap, so one edit and one undo step hold both.
pub fn follow_tidy_leaves(content: &SemioFlowSnapshot, leaves: &mut Vec<SemioFlowMutation>) {
    let mut sent: HashMap<String, usize> = HashMap::new();
    let mut moves: HashMap<String, (f64, f64)> = HashMap::new();
    for (index, leaf) in leaves.iter().enumerate() {
        if let SemioFlowMutation::SetNodePosition(row) = leaf {
            sent.insert(row.id.clone(), index);
            moves.insert(row.id.clone(), (row.position.x, row.position.y));
        }
    }
    let annotations: Vec<TidyAnnotation> = content
        .nodes
        .iter()
        .filter(|node| is_annotation_node(node))
        .map(|node| {
            let (width, height) = annotation_size(node);
            TidyAnnotation { id: node.id.clone(), frame: node.kind == FLOW_FRAME_KIND, rect: TidyRect { left: node.position.x, top: node.position.y, width, height } }
        })
        .collect();
    let nodes: Vec<TidyNode> = content.nodes.iter().filter(|node| !is_annotation_node(node)).map(|node| TidyNode { id: node.id.clone(), x: node.position.x, y: node.position.y, width: TIDY_NODE_SIZE.0, height: TIDY_NODE_SIZE.1 }).collect();
    let Some((at, placed)) = tidy_annotations(&nodes, &annotations, &moves) else { return };
    let set = |id: &str, x: f64, y: f64| SemioFlowMutation::SetNodePosition(SetNodePosition { id: id.to_string(), position: SemioPoint2 { x, y } });
    for (node, (x, y)) in nodes.iter().zip(at) {
        if moves.get(&node.id).copied().unwrap_or((node.x, node.y)) == (x, y) {
            continue;
        }
        match sent.get(&node.id) {
            Some(&index) => leaves[index] = set(&node.id, x, y),
            None => leaves.push(set(&node.id, x, y)),
        }
    }
    for (id, rect) in placed {
        let Some(before) = annotations.iter().find(|annotation| annotation.id == id) else { continue };
        if (before.rect.left, before.rect.top) != (rect.left, rect.top) {
            leaves.push(set(&id, rect.left, rect.top));
        }
        for (key, old, new) in [("width", before.rect.width, rect.width), ("height", before.rect.height, rect.height)] {
            if old != new {
                leaves.push(SemioFlowMutation::SetNodeParam(SetNodeParam { id: id.clone(), key: key.to_string(), value: new.round().to_string(), at: None }));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tidy_carries_annotations_as_the_shared_cases_say() {
        let data: serde_json::Value = serde_json::from_str(include_str!("🧫️cases.json")).unwrap();
        let number = |value: &serde_json::Value| value.as_f64().unwrap();
        let text = |value: &serde_json::Value| value.as_str().unwrap().to_string();
        let nodes: Vec<TidyNode> = data["nodes"].as_array().unwrap().iter().map(|node| TidyNode { id: text(&node["id"]), x: number(&node["x"]), y: number(&node["y"]), width: number(&node["width"]), height: number(&node["height"]) }).collect();
        for row in data["cases"].as_array().unwrap() {
            let annotations: Vec<TidyAnnotation> = row["annotations"].as_array().unwrap().iter().map(|held| TidyAnnotation { id: text(&held["id"]), frame: held["kind"] == "canvasFrame", rect: TidyRect { left: number(&held["x"]), top: number(&held["y"]), width: number(&held["width"]), height: number(&held["height"]) } }).collect();
            let moves: HashMap<String, (f64, f64)> = row["moves"].as_object().unwrap().iter().map(|(id, to)| (id.clone(), (number(&to[0]), number(&to[1])))).collect();
            let (at, placed) = tidy_annotations(&nodes, &annotations, &moves).map_or_else(|| (Vec::new(), Vec::new()), |found| found);
            let expected_nodes = row["expected"]["nodes"].as_object().unwrap();
            assert_eq!(at.len(), expected_nodes.len(), "{row}");
            for (node, (x, y)) in nodes.iter().zip(at) {
                assert_eq!((x, y), (number(&expected_nodes[&node.id][0]), number(&expected_nodes[&node.id][1])), "{} {row}", node.id);
            }
            let expected = row["expected"]["annotations"].as_object().unwrap();
            assert_eq!(placed.len(), expected.len(), "{row}");
            for (id, rect) in placed {
                let want: Vec<f64> = expected[&id].as_array().unwrap().iter().map(number).collect();
                assert_eq!([rect.left, rect.top, rect.width, rect.height].to_vec(), want, "{id} {row}");
            }
        }
    }
}
