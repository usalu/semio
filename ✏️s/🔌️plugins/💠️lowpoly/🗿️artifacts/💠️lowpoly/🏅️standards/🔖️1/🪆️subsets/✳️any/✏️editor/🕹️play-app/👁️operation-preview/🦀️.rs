//! 👁️ What the model window shows while a modal operation is open: its result applied to the unchanged document. A loop cut
//! keeps the pickable base mesh and draws the cut as lines, so the pointer keeps addressing the base edges.

use semio_s_artifact_lowpoly_lowpoly_commands::operation::preview;
use semio_s_artifact_lowpoly_lowpoly_config::LowpolyConfig;
use semio_s_artifact_lowpoly_lowpoly_kit::operation::{LowpolyOperation, OperationKind, OPERATION_PARAM};
use semio_s_artifact_lowpoly_lowpoly_model::snapshot::LowpolySnapshot;
use semio_s_artifact_lowpoly_lowpoly_view::{utility_params_value, LowpolyWorldSelection};
use semio_framework_3d::mesh::{EdgeId, VertexId};
use semio_s_artifact_lowpoly_lowpoly_model::axes::to_view;

/// 👁️ The document, selection and overlay lines the model window renders.
pub struct OperationPreview {
    pub document: Option<LowpolySnapshot>,
    pub selection: LowpolyWorldSelection,
    pub lines: Option<String>,
}

fn cut_lines(base: &LowpolySnapshot, object_id: &str, cut: &LowpolySnapshot) -> Option<String> {
    let index = base.objects.iter().position(|object| object.id == object_id)?;
    let transform = &base.objects[index].transform;
    let before = semio_s_artifact_lowpoly_lowpoly_engine::cached_mesh(&base.objects[index]).ok()?.halfedge.vertex_count();
    let cut = semio_s_artifact_lowpoly_lowpoly_engine::cached_mesh(&cut.objects[index]).ok()?;
    let mesh = &cut.halfedge;
    let [x, y, z, w] = semio_s_artifact_lowpoly_lowpoly_model::axes::euler_degrees_to_quaternion(transform.rotation);
    let world = |vertex: VertexId| -> Option<[f64; 3]> {
        let position = mesh.vertex_position(vertex).ok()?;
        let v: [f64; 3] = std::array::from_fn(|axis| f64::from(position.0[axis] * transform.scale[axis]));
        let t = [2.0 * (y * v[2] - z * v[1]), 2.0 * (z * v[0] - x * v[2]), 2.0 * (x * v[1] - y * v[0])];
        let turned = [v[0] + w * t[0] + (y * t[2] - z * t[1]), v[1] + w * t[1] + (z * t[0] - x * t[2]), v[2] + w * t[2] + (x * t[1] - y * t[0])];
        Some(to_view(std::array::from_fn(|axis| turned[axis] + f64::from(transform.position[axis]))))
    };
    let mut segments = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for edge in 0..mesh.halfedge_count() as u32 {
        let Ok((from, to)) = mesh.edge_endpoints(EdgeId(edge)) else { continue };
        if (from.0 as usize) < before || (to.0 as usize) < before || !seen.insert((from.0.min(to.0), from.0.max(to.0))) {
            continue;
        }
        let (Some(from), Some(to)) = (world(from), world(to)) else { continue };
        segments.push(serde_json::json!({ "kind": "segment", "role": "preview", "from": from, "to": to }));
    }
    (!segments.is_empty()).then(|| serde_json::Value::Array(segments).to_string())
}

/// 👁️ The preview of the open operation, or the unchanged selection when none applies.
pub fn of(snapshot: &LowpolySnapshot, config: &LowpolyConfig, selection: &LowpolyWorldSelection) -> OperationPreview {
    let unchanged = || OperationPreview { document: None, selection: selection.clone(), lines: None };
    let Some(operation) = LowpolyOperation::read(&utility_params_value(config), OPERATION_PARAM) else { return unchanged() };
    if operation.kind.granularity().is_some() && operation.object_id != selection.active_object_id {
        return unchanged();
    }
    let selected: &[u32] = if operation.kind.granularity() == Some(selection.granularity.as_str()) { &selection.component_ids } else { &[] };
    let hovered = selection.hovered_component.as_ref().filter(|component| component.object_id == operation.object_id && Some(component.mode.as_str()) == operation.kind.granularity()).map(|component| component.id);
    let Some(ids) = operation.effective_ids(selected, hovered) else { return unchanged() };
    let Ok(document) = preview(snapshot, &operation, &ids) else { return unchanged() };
    if operation.kind == OperationKind::LoopCut {
        return OperationPreview { lines: cut_lines(snapshot, &operation.object_id, &document), ..unchanged() };
    }
    let mut shown = selection.clone();
    shown.component_ids = Vec::new();
    shown.object_ids = Vec::new();
    shown.hovered_component = None;
    OperationPreview { document: Some(document), selection: shown, lines: None }
}
