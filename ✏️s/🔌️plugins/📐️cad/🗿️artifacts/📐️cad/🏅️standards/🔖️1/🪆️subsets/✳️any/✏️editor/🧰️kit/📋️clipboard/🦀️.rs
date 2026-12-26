//! 📋️ The CAD clipboard: the fragment copy and cut put on the workspace clipboard, and the entries a paste lands in this or
//! another document. A fragment carries each object as its model holds it and in portable form with the topology it needs.

use super::*;
use semio_framework::kernel::{ClipboardError, ClipboardFragment, PastePlacement, CLIPBOARD_TEXT_MAX_BYTES};
use semio_framework_value::{DslValue, FromValue, ToValue};
use semio_s_artifact_cad_cad_model::snapshot::{cad_pane_model, cad_pane_topology_child_id, CadLayer, CadNode};
use semio_s_artifact_cad_cad_io::spatial::SpatialModelspace;
use semio_s_artifact_stdio_semio_brep::schema::snapshot::SemioBrepSnapshot;
use semio_s_artifact_stdio_semio_model::schema::snapshot::GeometryRef;

/// 🏷️ The schema a CAD fragment names.
pub const CAD_CLIPBOARD_SCHEMA: &str = "cad.clipboard";

/// 🧺️ The entries one paste lands and the fresh ids of the objects they create, in fragment order.
#[derive(Clone, Debug, PartialEq)]
pub struct CadPaste {
    pub entries: Vec<CadToolEntry>,
    pub ids: Vec<String>,
    /// 🫂️ The new node of every group the fragment took whole, created with the pasted objects.
    pub groups: Vec<CadNode>,
}

/// 🔌️ The media type CAD copies and accepts.
pub fn cad_clipboard_media_type() -> MediaType {
    MediaType { class: MediaClass::ThreeD, form: MediaForm::Value }
}

fn refused(code: &'static str, message: &str) -> ClipboardError {
    ClipboardError::Refused(Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new(code), message.to_string()))
}

fn unreadable() -> ClipboardError {
    ClipboardError::ParseFailed("the CAD fragment is malformed".into())
}

fn unportable() -> ClipboardError {
    refused("cad.clipboard.unportable", "an object's geometry cannot be carried on the clipboard")
}

fn field<T: FromValue>(value: &DslValue, key: &str) -> Result<T, ClipboardError> {
    value.get(key).and_then(|value| T::from_value(value.clone()).ok()).ok_or_else(unreadable)
}

fn rows<'a>(value: &'a DslValue, key: &str) -> Result<&'a [DslValue], ClipboardError> {
    value.get(key).and_then(DslValue::as_array).ok_or_else(unreadable)
}

/// 🎯️ The ids among `ids` a pane model holds, in pane order; `editable` leaves out what is locked by itself or by its layer.
pub fn cad_clipboard_ids(models: &CadPaneModels, layers: &[CadLayer], ids: &[String], editable: bool) -> Vec<String> {
    let objects: Vec<CadObject> = models.0.iter().flat_map(|(_, _, model)| &model.elements).filter(|element| ids.contains(&element.id)).map(cad_object_from_model_element).collect();
    cad_presented_objects(&objects, layers).into_iter().filter(|object| !(editable && object.locked)).map(|object| object.id).collect()
}

/// 📋️ The fragment of the selected objects; `cut` takes exactly the objects [`cad_clipboard_cut_leaves`] removes. An object that cannot be carried refuses the whole fragment, so a cut never loses one.
pub fn cad_clipboard_fragment(snapshot: &CadSnapshot, children: &ChildContentView, ids: &[String], cut: bool) -> Result<ClipboardFragment, ClipboardError> {
    let models = semio_s_artifact_cad_cad_transform::cad_pane_models(snapshot, children);
    let chosen = cad_clipboard_ids(&models, &snapshot.layers, ids, cut);
    if chosen.is_empty() {
        return Err(ClipboardError::EmptySelection);
    }
    let view = CadPlayView::of(snapshot, children, CadPlayRuntime::default(), CadInteractionSnapshot { ids: chosen.clone(), ..CadInteractionSnapshot::default() });
    let mut items = Vec::new();
    let mut breps: Vec<DslValue> = Vec::new();
    for (pane, child_id, model) in &models.0 {
        let elements: Vec<&SemioModelElement> = model.elements.iter().filter(|element| chosen.contains(&element.id)).collect();
        if elements.is_empty() {
            continue;
        }
        let export = export_spatial_json(&view, children, "selected", Some(*pane)).map_err(ClipboardError::Refused)?;
        let portable: SemioModelSnapshot = field(rows(&export, "models")?.first().ok_or_else(unportable)?, "semioModel")?;
        for element in elements {
            let carried = portable.elements.iter().find(|candidate| candidate.id == element.id).ok_or_else(unportable)?;
            items.push(DslValue::object([
                ("modelDefinitionId".to_string(), DslValue::String(pane.model_definition_id().to_string())),
                ("modelChildId".to_string(), DslValue::String(child_id.clone())),
                ("element".to_string(), element.to_value()),
                ("portable".to_string(), carried.to_value()),
            ]));
        }
        for row in rows(&export, "breps")? {
            if !breps.iter().any(|held| held.get("childId") == row.get("childId")) {
                breps.push(row.clone());
            }
        }
    }
    let groups = cad_whole_groups(&snapshot.nodes, &models, &chosen).into_iter().map(|node| DslValue::object([("id".to_string(), DslValue::String(node.id)), ("label".to_string(), DslValue::String(node.label))])).collect();
    let value = DslValue::object([("schema".to_string(), DslValue::String(CAD_CLIPBOARD_SCHEMA.to_string())), ("items".to_string(), DslValue::Array(items)), ("breps".to_string(), DslValue::Array(breps)), ("groups".to_string(), DslValue::Array(groups))]);
    let dsl_text = semio_framework_pack_json::to_json_string(&value);
    if dsl_text.len() > CLIPBOARD_TEXT_MAX_BYTES {
        return Err(refused("cad.clipboard.too-large", "the selection is too large for the clipboard"));
    }
    Ok(ClipboardFragment { schema: CAD_CLIPBOARD_SCHEMA.into(), media_type: cad_clipboard_media_type(), dsl_text, pack_bytes: None, source_app: CAD_PLAY_APP_ID.into(), label: format!("CAD × {}", chosen.len()) })
}

/// ✂️ One `remove-element` per selected unlocked object.
pub fn cad_clipboard_cut_leaves(models: &CadPaneModels, layers: &[CadLayer], ids: &[String]) -> Vec<CadToolLeaf> {
    cad_clipboard_ids(models, layers, ids, true).iter().flat_map(|id| delete_object_leaves(models, id)).collect()
}

/// 📌️ The entries that paste `fragment` under fresh ids into `target`, or into each object's own pane without one. Objects
/// land in place, offset like a duplicate where their source still stands, or where `placement` says.
pub fn cad_clipboard_paste(snapshot: &CadSnapshot, children: &ChildContentView, fragment: &ClipboardFragment, placement: &PastePlacement, target: Option<CadPaneId>) -> Result<CadPaste, ClipboardError> {
    if fragment.schema != CAD_CLIPBOARD_SCHEMA {
        return Err(ClipboardError::IncompatibleMediaType(fragment.media_type.clone()));
    }
    let value: DslValue = semio_framework_pack_json::from_json_str(&fragment.dsl_text, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|_| unreadable())?;
    let mut breps: HashMap<String, SemioBrepSnapshot> = HashMap::new();
    for row in rows(&value, "breps")? {
        breps.insert(field(row, "childId")?, field(row, "snapshot")?);
    }
    let mut items: Vec<(CadPaneId, String, SemioModelElement, SemioModelElement)> = Vec::new();
    for row in rows(&value, "items")? {
        let definition: String = field(row, "modelDefinitionId")?;
        let source = CadPaneId::all().into_iter().find(|pane| pane.model_definition_id() == definition).ok_or_else(unreadable)?;
        items.push((target.unwrap_or(source), field(row, "modelChildId")?, field(row, "element")?, field(row, "portable")?));
    }
    let groups_of = |row: &DslValue| Ok::<_, ClipboardError>((field::<String>(row, "id")?, CadNode { id: next_cad_id("node"), label: field(row, "label")?, kind: "group".into() }));
    let groups = rows(&value, "groups")?.iter().map(groups_of).collect::<Result<Vec<_>, _>>()?;
    land(snapshot, children, items, &breps, groups, Some(placement))
}

/// 🗺️ The entries that insert every object of a model space file, each into its own pane, where the file places it. `groups`
/// pairs each node id of the file with the node that takes its place. `ids` follows the file's object order.
pub fn cad_modelspace_paste(snapshot: &CadSnapshot, children: &ChildContentView, space: &SpatialModelspace, groups: Vec<(String, CadNode)>) -> Result<CadPaste, ClipboardError> {
    let breps: HashMap<String, SemioBrepSnapshot> = space.breps.iter().map(|member| (member.child_id.clone(), member.snapshot.clone())).collect();
    let items = space.models.iter().flat_map(|member| member.model.elements.iter().map(move |element| (member.pane, member.child_id.clone(), element.clone(), element.clone()))).collect();
    land(snapshot, children, items, &breps, groups, None)
}

/// 📥️ Lands `(pane, source model, held element, portable element)` items under fresh ids: a paste offsets them by `placement`;
/// without one they are the objects of a file, land in place and take their geometry from the file.
fn land(snapshot: &CadSnapshot, children: &ChildContentView, items: Vec<(CadPaneId, String, SemioModelElement, SemioModelElement)>, breps: &HashMap<String, SemioBrepSnapshot>, groups: Vec<(String, CadNode)>, placement: Option<&PastePlacement>) -> Result<CadPaste, ClipboardError> {
    let models = semio_s_artifact_cad_cad_transform::cad_pane_models(snapshot, children);
    let offset = placement.map_or([0.0; 3], |placement| {
        let stands = items.iter().any(|(pane, _, element, _)| models.model(*pane).is_some_and(|model| model.elements.iter().any(|held| held.id == element.id)));
        let origins: Vec<[f64; 3]> = items.iter().map(|(_, _, element, _)| cad_object_from_model_element(element).origin).collect();
        placement.point_translation(origins, if stands { [CAD_DUPLICATE_OFFSET, 0.0, 0.0] } else { [0.0; 3] })
    });
    let owned = |id: &str| snapshot.breps.iter().any(|child| child.child_id == id);
    let mut paste = CadPaste { entries: Vec::new(), ids: Vec::new(), groups: Vec::new() };
    for (pane, child_id, raw, portable) in items {
        let Some(handle) = cad_pane_model(snapshot, pane).filter(|_| models.model(pane).is_some()) else {
            return Err(refused("cad.clipboard.uncomposed", "the addressed pane holds no model"));
        };
        let same_pane = handle.child_id == child_id;
        let reusable = same_pane
            && match &raw.geometry {
                GeometryRef::Brep { brep_id } => !breps.contains_key(brep_id) || (placement.is_some() && owned(brep_id)),
                _ => placement.is_some() || stands_on_the_same_topology(children, &raw, &cad_pane_topology_child_id(&child_id), breps),
            };
        let (mut element, geometry) = if reusable {
            (raw, None)
        } else {
            let geometry = match &portable.geometry {
                GeometryRef::Brep { brep_id } if placement.is_some() && owned(brep_id) => None,
                GeometryRef::Brep { brep_id } if breps.contains_key(brep_id) => breps.get(brep_id).cloned(),
                _ => {
                    let roots: std::collections::HashSet<String> = cad_object_from_model_element(&portable).primitives.into_iter().map(|primitive| primitive.primitive_id).collect();
                    match breps.get(&cad_pane_topology_child_id(&child_id)).filter(|_| !roots.is_empty()) {
                        Some(topology) => Some(selected_spatial_topology(topology.clone(), &roots).ok_or_else(unportable)?),
                        None if matches!(portable.geometry, GeometryRef::Brep { .. }) => return Err(unportable()),
                        None => None,
                    }
                }
            };
            (portable, geometry)
        };
        if geometry.is_some() {
            element.psets.retain(|set| set.name != CAD_PRIMITIVE_PSET);
        }
        if !same_pane && placement.is_some() {
            element.spatial_id = None;
        }
        if let Some(node) = cad_element_node(&element) {
            match groups.iter().find(|(held, _)| *held == node) {
                Some((_, group)) => cad_element_set_node(&mut element, Some(&group.id)),
                None if snapshot.nodes.iter().all(|held| held.id != node) => cad_element_set_node(&mut element, None),
                None => {}
            }
        }
        element.id = next_cad_id("object");
        element.placement.translation.x += offset[0];
        element.placement.translation.y += offset[1];
        element.placement.translation.z += offset[2];
        paste.ids.push(element.id.clone());
        paste.entries.push(match geometry {
            Some(geometry) => CadToolEntry::CreateDerived { pane, element, geometry },
            None => CadToolEntry::Create { pane, element },
        });
    }
    if paste.entries.is_empty() && placement.is_some() {
        return Err(ClipboardError::EmptySelection);
    }
    paste.groups = groups.into_iter().map(|(_, group)| group).collect();
    Ok(paste)
}

/// 🧊️ Whether the pane topology the document holds under `element`'s primitives is the one the file carries for them.
fn stands_on_the_same_topology(children: &ChildContentView, element: &SemioModelElement, topology_id: &str, carried: &HashMap<String, SemioBrepSnapshot>) -> bool {
    let roots: std::collections::HashSet<String> = cad_object_from_model_element(element).primitives.into_iter().map(|primitive| primitive.primitive_id).collect();
    if roots.is_empty() {
        return true;
    }
    let (Some(carried), Ok(held)) = (carried.get(topology_id), children.typed_read::<SemioBrepSnapshot>("breps", topology_id)) else { return false };
    selected_spatial_topology(carried.clone(), &roots).is_some_and(|carried| selected_spatial_topology((*held).clone(), &roots) == Some(carried))
}
