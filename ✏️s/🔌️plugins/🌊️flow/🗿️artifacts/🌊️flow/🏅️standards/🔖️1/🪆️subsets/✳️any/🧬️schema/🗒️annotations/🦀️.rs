//! 🗒️ Canvas comments and frames: flow content nodes that are drawn and edited but never evaluated. The contract is `🔣️.json` beside this file.

use semio_s_artifact_stdio_semio_flow::schema::snapshot::{FlowNode, SemioFlowSnapshot};

/// 💬️ The content node kind of a free text on the canvas.
pub const FLOW_COMMENT_KIND: &str = "canvasComment";
/// 🖼️ The content node kind of a titled, coloured area around nodes.
pub const FLOW_FRAME_KIND: &str = "canvasFrame";
/// 🎨️ The theme colour names an annotation can take, the first one the default.
pub const FLOW_ANNOTATION_COLORS: [&str; 7] = ["neutral", "red", "orange", "yellow", "green", "blue", "purple"];
const SIZE_RANGE: std::ops::RangeInclusive<f64> = 40.0..=20000.0;

#[path = "🧹️tidy/🦀️.rs"]
pub mod tidy;

/// 🔎️ Whether `node` is a comment or a frame rather than part of the graph.
pub fn is_annotation_node(node: &FlowNode) -> bool {
    node.kind == FLOW_COMMENT_KIND || node.kind == FLOW_FRAME_KIND
}

/// ✅️ Whether an annotation can hold `value` under the param `key`.
pub fn annotation_param_admits(key: &str, value: &str) -> bool {
    match key {
        "width" | "height" => value.parse::<f64>().is_ok_and(|size| SIZE_RANGE.contains(&size)),
        "color" => FLOW_ANNOTATION_COLORS.contains(&value),
        _ => false,
    }
}

/// 📐️ The width and height of the annotation `node`: its own where it holds admitted ones, else the default of its kind.
pub fn annotation_size(node: &FlowNode) -> (f64, f64) {
    let size = |key: &str, fallback: f64| node.params.iter().find(|param| param.key == key && annotation_param_admits(key, &param.value)).and_then(|param| param.value.parse::<f64>().ok()).unwrap_or(fallback);
    let (width, height) = if node.kind == FLOW_FRAME_KIND { (320.0, 200.0) } else { (240.0, 80.0) };
    (size("width", width), size("height", height))
}

/// 📤️ The comments and frames of `content` in document order, as the JSON array every renderer draws.
pub fn annotations_json(content: &SemioFlowSnapshot) -> String {
    let text = |value: &str| semio_framework_pack_json::to_json_string(&value.to_string());
    let finite = |value: f64| if value.is_finite() { value } else { 0.0 };
    let rows: Vec<String> = content
        .nodes
        .iter()
        .filter(|node| is_annotation_node(node))
        .map(|node| {
            let held = |key: &str| node.params.iter().find(|param| param.key == key && annotation_param_admits(key, &param.value)).map(|param| param.value.as_str());
            let (width, height) = annotation_size(node);
            format!(
                "{{\"id\":{},\"kind\":{},\"x\":{},\"y\":{},\"width\":{},\"height\":{},\"text\":{},\"color\":{}}}",
                text(&node.id),
                text(&node.kind),
                finite(node.position.x),
                finite(node.position.y),
                width,
                height,
                text(&node.label),
                text(held("color").unwrap_or(FLOW_ANNOTATION_COLORS[0])),
            )
        })
        .collect();
    format!("[{}]", rows.join(","))
}

/// 🧲️ What moving the frame `frame_id` carries: itself, the nodes and comments whose centre it holds and the frames
/// wholly inside it, the rule of the canvases' `annotationMembers`; nothing when `frame_id` names no frame.
pub fn frame_members(content: &SemioFlowSnapshot, frame_id: &str) -> Vec<String> {
    let Some(frame) = content.nodes.iter().find(|node| node.id == frame_id && node.kind == FLOW_FRAME_KIND) else { return Vec::new() };
    let (width, height) = annotation_size(frame);
    let (left, top) = (frame.position.x, frame.position.y);
    let holds = |x: f64, y: f64| x >= left && x <= left + width && y >= top && y <= top + height;
    let inside = |node: &FlowNode| {
        let (x, y) = (node.position.x, node.position.y);
        if node.kind == FLOW_COMMENT_KIND {
            let size = annotation_size(node);
            holds(x + size.0 / 2.0, y + size.1 / 2.0)
        } else if node.kind == FLOW_FRAME_KIND {
            let size = annotation_size(node);
            holds(x, y) && holds(x + size.0, y + size.1) && size.0 * size.1 < width * height
        } else {
            holds(x, y)
        }
    };
    let others = content.nodes.iter().filter(|node| node.id != frame_id && inside(node));
    std::iter::once(frame).chain(others.clone().filter(|node| !is_annotation_node(node))).chain(others.filter(|node| is_annotation_node(node))).map(|node| node.id.clone()).collect()
}

/// 📎️ `capabilities` also carrying the document's comments and frames.
pub fn with_annotations(capabilities: String, annotations: &str) -> String {
    match capabilities.strip_suffix('}') {
        Some(open) if annotations != "[]" => format!(r#"{open},"annotations":{annotations}}}"#),
        _ => capabilities,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn annotations_project_and_stay_out_of_the_graph() {
        let cases: serde_json::Value = serde_json::from_str(include_str!("🧫️cases.json")).unwrap();
        let content: SemioFlowSnapshot = semio_framework_pack_json::from_json_str(&cases["content"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let produced: serde_json::Value = serde_json::from_str(&annotations_json(&content)).unwrap();
        assert_eq!(produced, cases["annotations"]);
        let ids: Vec<&str> = content.nodes.iter().filter(|node| !is_annotation_node(node)).map(|node| node.id.as_str()).collect();
        assert_eq!(serde_json::json!(ids), cases["widgetIds"]);
        for row in cases["params"].as_array().unwrap() {
            assert_eq!(annotation_param_admits(row["key"].as_str().unwrap(), row["value"].as_str().unwrap()), row["admitted"].as_bool().unwrap(), "{row}");
        }
    }

    #[test]
    fn a_frame_moves_what_the_shared_cases_say() {
        let cases: serde_json::Value = serde_json::from_str(include_str!("🧫️cases.json")).unwrap();
        let content: SemioFlowSnapshot = semio_framework_pack_json::from_json_str(&cases["content"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        for (frame, members) in cases["members"].as_object().unwrap() {
            assert_eq!(serde_json::json!(frame_members(&content, frame)), *members, "{frame}");
        }
    }

    #[test]
    fn annotations_survive_every_child_codec_and_leave_generated_code_alone() {
        use pack::snapshot::{ArtifactDsl, ArtifactPack};
        let cases: serde_json::Value = serde_json::from_str(include_str!("🧫️cases.json")).unwrap();
        let mut content: SemioFlowSnapshot = semio_framework_pack_json::from_json_str(&cases["content"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let mut cluster = content.nodes[0].clone();
        cluster.id = "cluster-a".into();
        cluster.kind = "cluster".into();
        content.nodes.push(cluster);
        let text = <SemioFlowSnapshot as ArtifactDsl>::parse_dsl(&<SemioFlowSnapshot as ArtifactDsl>::print_dsl(&content)).unwrap();
        let binary = <SemioFlowSnapshot as ArtifactPack>::decode_pack(&<SemioFlowSnapshot as ArtifactPack>::encode_pack(&content)).unwrap();
        let json: SemioFlowSnapshot = semio_framework_pack_json::from_json_str(&semio_framework_pack_json::to_json_string(&content), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        for restored in [&text, &binary, &json] {
            assert_eq!(restored, &content);
            assert_eq!(annotations_json(restored), annotations_json(&content));
        }
        let mut graph = content.clone();
        graph.nodes.retain(|node| !is_annotation_node(node));
        let scene = |content: &SemioFlowSnapshot| {
            let (widgets, synapses, layout) = crate::working_from_flow_content_snapshot(content);
            crate::FlowWorkingScene { widgets, synapses, layout }
        };
        let (with, without) = (scene(&content), scene(&graph));
        assert_eq!(with.widgets, without.widgets);
        assert_eq!(with.synapses, without.synapses);
    }
}
