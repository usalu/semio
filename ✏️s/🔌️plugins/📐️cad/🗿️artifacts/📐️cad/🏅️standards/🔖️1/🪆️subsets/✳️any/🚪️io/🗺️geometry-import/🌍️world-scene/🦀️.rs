//! 🌍️ Shared CAD mesh and instance lanes for read-only and editing views.

use semio_framework_value::DslValue;
use semio_s_artifact_cad_cad_inferences::{object_mesh_data, object_scale_json, resolve_object_mesh_url};
use semio_s_artifact_cad_cad_model::geometry::{CadGeometry, CadObject};
use semio_s_artifact_cad_cad_model::snapshot::{CadPaneId, CadSnapshot};
use semio_plugin::{mesh_from_kind, world3d_mesh_id_from_url};

fn array(values: &[f64]) -> DslValue {
    DslValue::Array(values.iter().map(|value| DslValue::float(*value)).collect())
}

/// 🧱️ The shared world instance representation, parameterized by view-specific labels and interaction state.
pub fn instances(objects: &[CadObject], geometry: Option<&CadGeometry>, label: impl Fn(&CadObject) -> String, color: impl Fn(&CadObject) -> String, selected: impl Fn(&CadObject) -> bool, hovered: impl Fn(&CadObject) -> bool, locked_opacity: f64) -> String {
    let rows: Vec<DslValue> = objects.iter().filter(|object| object.visible).map(|object| with_component_source(object, geometry, DslValue::object([
        ("id".into(), DslValue::String(object.id.clone())),
        ("meshId".into(), DslValue::String(resolve_object_mesh_url(object).map_or_else(|| object.id.clone(), |url| world3d_mesh_id_from_url(&url)))),
        ("position".into(), array(&object.origin)),
        ("rotation".into(), array(&object.orientation.unwrap_or([0.0, 0.0, 0.0, 1.0]))),
        ("scale".into(), array(&object_scale_json(object))),
        ("label".into(), DslValue::String(label(object))),
        ("color".into(), DslValue::String(color(object))),
        ("selected".into(), DslValue::Bool(selected(object))),
        ("hovered".into(), DslValue::Bool(hovered(object))),
        ("disabled".into(), DslValue::Bool(object.locked)),
        ("opacity".into(), DslValue::float(if object.locked { locked_opacity } else { 1.0 })),
        ("pickKind".into(), DslValue::String(pick_kind(object).into())),
    ]))).collect();
    semio_framework_pack_json::to_json_string(&rows)
}

/// 🎯️ The operand kind a whole object is to a tool.
fn pick_kind(object: &CadObject) -> &'static str {
    if object.typology.starts_with("spatial.shape.curve.") {
        "wire"
    } else if object.typology.starts_with("spatial.shape.surface.") {
        "face"
    } else {
        "solid"
    }
}

/// 🪪️ `row` with the source its persistent component labels belong to: a handle naming the owned topology and a revision
/// of its labelled tessellation. An object without labelled topology keeps tessellation indices.
fn with_component_source(object: &CadObject, geometry: Option<&CadGeometry>, row: DslValue) -> DslValue {
    let Some(handle) = object.solid_handle.as_ref() else { return row };
    let Some(mesh) = geometry.and_then(|geometry| geometry.owned_meshes.get(handle)).and_then(|lease| lease.0.as_deref()) else { return row };
    let mut content: Vec<u8> = mesh.positions.iter().flat_map(|value| value.to_le_bytes()).collect();
    let mut labelled = false;
    for kind in ["vertex", "edge", "face"] {
        for label in mesh.component_references.get(kind).into_iter().flatten() {
            labelled = true;
            content.extend_from_slice(label.as_bytes());
            content.push(0);
        }
    }
    let DslValue::Object(mut fields) = row else { return row };
    if labelled {
        let hex = |bytes: &[u8]| semio_framework_hash::Sha256::digest(bytes).iter().map(|byte| format!("{byte:02x}")).collect::<String>();
        fields.push(("componentSource".into(), DslValue::object([("handle".to_string(), DslValue::String(hex(handle.as_bytes()))), ("revision".to_string(), DslValue::String(hex(&content)))])));
    }
    DslValue::Object(fields)
}

/// 🥽️ The shared mesh roster, with URL assets deduplicated and solid geometry tessellated by object.
pub fn meshes(objects: &[CadObject], geometry: Option<&CadGeometry>, fallback: &str) -> String {
    let mut meshes = Vec::new();
    let mut url_ids = Vec::new();
    for object in objects.iter().filter(|object| object.visible) {
        match resolve_object_mesh_url(object) {
            Some(url) => {
                let id = world3d_mesh_id_from_url(&url);
                if url_ids.contains(&id) { continue; }
                meshes.push(DslValue::object([("id".into(), DslValue::String(id.clone())), ("url".into(), DslValue::String(url))]));
                url_ids.push(id);
            }
            None => {
                let data = object_mesh_data(object, geometry);
                meshes.push(DslValue::object([("id".into(), DslValue::String(object.id.clone())), ("data".into(), semio_framework_pack_json::to_dsl_value(&semio_framework_pack_json::Value::from(data)))]));
            }
        }
    }
    if meshes.is_empty() {
        let data = mesh_from_kind(fallback);
        meshes.push(DslValue::object([("id".into(), DslValue::String(fallback.into())), ("data".into(), semio_framework_pack_json::to_dsl_value(&semio_framework_pack_json::Value::from(data)))]));
    }
    semio_framework_pack_json::to_json_string(&meshes)
}

/// 🖼️ Visible reference planes for a single CAD pane.
pub fn references(document: &CadSnapshot, pane: CadPaneId) -> Option<String> {
    let references = document.references_by_model_definition_id.get(pane.model_definition_id())?;
    if references.is_empty() { return None; }
    let rows: Vec<DslValue> = references.iter().filter(|reference| !reference.hidden).map(|reference| DslValue::object([
        ("id".into(), DslValue::String(reference.id.clone())),
        ("url".into(), DslValue::String(reference.source_url.clone())),
        ("origin".into(), array(&reference.origin)),
        ("widthWorld".into(), DslValue::float(if reference.width_world > 0.0 { reference.width_world } else { 1.0 })),
        ("locked".into(), DslValue::Bool(reference.locked)),
        ("hidden".into(), DslValue::Bool(reference.hidden)),
        ("opacity".into(), DslValue::float(reference.opacity.unwrap_or(1.0))),
    ])).collect();
    Some(semio_framework_pack_json::to_json_string(&rows))
}
