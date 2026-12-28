//! 🌍️ Shared CAD mesh and instance lanes for read-only and editing views.

use semio_framework_value::DslValue;
use semio_s_artifact_cad_cad_inferences::{object_mesh_data_with, object_scale_json, resolve_object_mesh_url};
use semio_s_artifact_cad_cad_model::geometry::{CadGeometry, CadHostImport, CadObject};
use semio_s_artifact_cad_cad_model::snapshot::{CadPaneId, CadSnapshot};
use semio_plugin::{mesh_from_kind, world3d_mesh_id_from_url};
use semio_plugin::{World3dAnnotation, World3dMarker, World3dMarkerShape, World3dText, World3dTone};

fn array(values: &[f64]) -> DslValue {
    DslValue::Array(values.iter().map(|value| DslValue::float(*value)).collect())
}

/// 🌫️ The opacity of an object the running tool is about to replace.
const FADED_OPACITY: f64 = 0.35;

/// 🧱️ The shared world instance representation, parameterized by view-specific labels and interaction state.
pub fn instances(objects: &[CadObject], geometry: Option<&CadGeometry>, label: impl Fn(&CadObject) -> String, color: impl Fn(&CadObject) -> String, selected: impl Fn(&CadObject) -> bool, hovered: impl Fn(&CadObject) -> bool, faded: impl Fn(&CadObject) -> bool, tint: impl Fn(&CadObject) -> Option<String>, locked_opacity: f64) -> String {
    let rows: Vec<DslValue> = objects.iter().filter(|object| object.visible).map(|object| with_component_source(object, geometry, with_tint(tint(object), DslValue::object([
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
        ("opacity".into(), DslValue::float(if object.locked { locked_opacity } else if faded(object) { FADED_OPACITY } else { 1.0 })),
        ("pickKind".into(), DslValue::String(pick_kind(object).into())),
    ])))).collect();
    semio_framework_pack_json::to_json_string(&rows)
}

/// 🖍️ `row` with the colour a running tool paints the instance in, where it has one.
fn with_tint(tint: Option<String>, row: DslValue) -> DslValue {
    match (tint, row) {
        (Some(tint), DslValue::Object(mut fields)) => {
            fields.push(("tint".into(), DslValue::String(tint)));
            DslValue::Object(fields)
        }
        (_, row) => row,
    }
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

/// 🏷️ The owned topology of `object` whose tessellation carries persistent component labels.
pub fn labelled_topology<'a>(object: &'a CadObject, geometry: Option<&'a CadGeometry>) -> Option<(&'a str, &'a semio_plugin::MeshData)> {
    let handle = object.solid_handle.as_ref()?;
    let mesh = geometry?.owned_meshes.get(handle)?.0.as_deref()?;
    ["vertex", "edge", "face"].iter().any(|kind| mesh.component_references.get(kind).is_some_and(|labels| !labels.is_empty())).then_some((handle.as_str(), mesh))
}

/// 🪪️ The shared persistent handle and tessellation revision for component picks.
pub fn component_source(handle: &str, mesh: &semio_plugin::MeshData) -> (String, String) {
    let mut content: Vec<u8> = mesh.positions.iter().flat_map(|value| value.to_le_bytes()).collect();
    for kind in ["vertex", "edge", "face"] {
        for label in mesh.component_references.get(kind).into_iter().flatten() {
            content.extend_from_slice(label.as_bytes());
            content.push(0);
        }
    }
    let hex = |bytes: &[u8]| semio_framework_hash::Sha256::digest(bytes).iter().map(|byte| format!("{byte:02x}")).collect::<String>();
    (hex(handle.as_bytes()), hex(&content))
}

fn with_component_source(object: &CadObject, geometry: Option<&CadGeometry>, row: DslValue) -> DslValue {
    let Some((handle, mesh)) = labelled_topology(object, geometry) else { return row };
    let DslValue::Object(mut fields) = row else { return row };
    let (handle, revision) = component_source(handle, mesh);
    fields.push(("componentSource".into(), DslValue::object([("handle".into(), DslValue::String(handle)), ("revision".into(), DslValue::String(revision))])));
    DslValue::Object(fields)
}

/// 🥽️ The shared mesh roster, with URL assets deduplicated and solid geometry tessellated by object.
pub fn meshes(objects: &[CadObject], geometry: Option<&CadGeometry>, fallback: &str) -> String {
    let mut host = CadHostImport::default();
    mesh_roster(objects, fallback, |object| mesh_entry(&object.id, "data", &mesh_text(object, geometry, &mut host)))
}

/// 🧱️ The mesh of one object that renders its own geometry, as the JSON text a roster entry carries; `host` imports the raw
/// geometry once for all objects.
pub fn mesh_text(object: &CadObject, geometry: Option<&CadGeometry>, host: &mut CadHostImport) -> String {
    let mut data = object_mesh_data_with(object, geometry, host);
    if labelled_topology(object, geometry).is_none() {
        data.component_references = Default::default();
    }
    semio_framework_pack_json::to_json_string(&semio_framework_pack_json::to_dsl_value(&semio_framework_pack_json::Value::from(data)))
}

/// 📇️ The roster entry `{"id":…,"<member>":…}` of `id` over `value`, already JSON text.
pub fn mesh_entry(id: &str, member: &str, value: &str) -> String {
    format!("{{\"id\":{},\"{member}\":{value}}}", semio_framework_pack_json::to_json_string(&DslValue::String(id.into())))
}

/// 🗂️ The roster over `objects`: one entry per distinct URL asset and `row` for every other visible object, or the
/// `fallback` mesh when nothing is visible.
pub fn mesh_roster<R: AsRef<str>>(objects: &[CadObject], fallback: &str, mut row: impl FnMut(&CadObject) -> R) -> String {
    let mut roster = String::from("[");
    let mut url_ids = std::collections::HashSet::new();
    fn push(roster: &mut String, entry: &str) {
        if roster.len() > 1 {
            roster.push(',');
        }
        roster.push_str(entry);
    }
    for object in objects.iter().filter(|object| object.visible) {
        match resolve_object_mesh_url(object) {
            Some(url) => {
                let id = world3d_mesh_id_from_url(&url);
                if url_ids.insert(id.clone()) {
                    push(&mut roster, &semio_framework_pack_json::to_json_string(&DslValue::object([("id".into(), DslValue::String(id)), ("url".into(), DslValue::String(url))])));
                }
            }
            None => push(&mut roster, row(object).as_ref()),
        }
    }
    if roster.len() == 1 {
        let data = mesh_from_kind(fallback);
        push(&mut roster, &semio_framework_pack_json::to_json_string(&DslValue::object([("id".into(), DslValue::String(fallback.into())), ("data".into(), semio_framework_pack_json::to_dsl_value(&semio_framework_pack_json::Value::from(data)))])));
    }
    roster.push(']');
    roster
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

/// 👥️ What another person working on the document shows here: who they are, what they selected and what they point at.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CadPeer {
    pub name: String,
    pub selected: Vec<String>,
    pub hovered: Vec<String>,
}

/// 👥️ The peers of the interaction `domain` as the framework's presence reports them, in actor order.
pub fn peers(interaction: &semio_plugin::app::InteractionView<'_>, domain: &str) -> Vec<CadPeer> {
    interaction
        .peers
        .iter()
        .filter_map(|(actor, presence)| {
            let held = presence.interaction.as_ref()?.domains.iter().find(|held| held.domain == domain)?;
            Some(CadPeer { name: presence.label.clone().unwrap_or_else(|| actor.to_string()), selected: held.selected.clone(), hovered: held.hovered.clone() })
        })
        .collect()
}

/// 👥️ A named ring on every object a peer selected and a named cross on the one they point at.
pub fn peer_annotations(objects: &[CadObject], peers: &[CadPeer]) -> Vec<World3dAnnotation> {
    let mark = |key: String, object: &CadObject, shape: World3dMarkerShape, name: &str| World3dAnnotation::Marker(World3dMarker { id: key, position: object.origin, shape, axis: None, text: World3dText::new(name.to_string(), name.to_string()), tone: World3dTone::Neutral, color: None });
    let mut marks = Vec::new();
    for (index, peer) in peers.iter().enumerate() {
        for object in objects.iter().filter(|object| object.visible) {
            if peer.selected.contains(&object.id) {
                marks.push(mark(format!("cad-peer-{index}-selected-{}", object.id), object, World3dMarkerShape::Ring, &peer.name));
            } else if peer.hovered.contains(&object.id) {
                marks.push(mark(format!("cad-peer-{index}-hovered-{}", object.id), object, World3dMarkerShape::Cross, &peer.name));
            }
        }
    }
    marks
}
