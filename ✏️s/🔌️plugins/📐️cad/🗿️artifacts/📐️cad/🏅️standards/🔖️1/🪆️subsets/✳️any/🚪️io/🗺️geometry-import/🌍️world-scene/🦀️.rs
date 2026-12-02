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
pub fn instances(objects: &[CadObject], label: impl Fn(&CadObject) -> String, color: impl Fn(&CadObject) -> String, selected: impl Fn(&CadObject) -> bool, hovered: impl Fn(&CadObject) -> bool, locked_opacity: f64) -> String {
    let rows: Vec<DslValue> = objects.iter().filter(|object| object.visible).map(|object| DslValue::object([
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
    ])).collect();
    semio_framework_pack_json::to_json_string(&rows)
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
