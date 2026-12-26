//! 🗺️ Inserts a spatial modelspace file, the editor's JSON export, into the open document as one step. Nothing the document
//! holds is changed: every part of the file arrives under a free id with the references between the parts kept, a layer of a
//! name the document already has is joined, and what cannot be taken over is counted into one notice.

use semio_plugin::{app::ChildEmitGenesis, app::ChildEmitPreparation, ArtifactView, Emit, Fault, FaultCode, FaultOrigin};
use semio_s_artifact_cad_cad_config::CadConfigMutation;
use semio_s_artifact_cad_cad_io::import_admission::{CadImportFormat, CadImportRefusal};
use semio_s_artifact_cad_cad_io::spatial::{decode_modelspace, foreign_revision, SpatialModelspace};
use semio_s_artifact_cad_cad_kit::clipboard::cad_modelspace_paste;
use semio_s_artifact_cad_cad_inferences::next_cad_id;
use semio_s_artifact_cad_cad_kit::{cad_element_keep_name, cad_element_set_layer, cad_element_set_node};
use semio_s_artifact_cad_cad_model::geometry::cad_object_from_model_element;
use semio_s_artifact_cad_cad_model::snapshot::{cad_color, cad_material, cad_pane_model_slot, CadLayer, CadNode, CadSnapshot, CAD_DRAWINGS_SLOT};
use semio_s_artifact_cad_cad_mutations::CadMutation;
use semio_s_artifact_cad_cad_transform::{cad_pane_models, cad_tool_entries_emit};
use semio_s_artifact_stdio_semio_drawing::schema::{mutations::SemioDrawingMutation, snapshot::SemioDrawingSnapshot};
use semio_ui_locale::{LocalizedLabel, Locale, Terminology};
use std::collections::{HashMap, HashSet};

/// 🔖️ The notice code of a modelspace file another version of the editor wrote.
pub const CAD_IMPORT_UNKNOWN_VERSION: &str = "cad.import.unknown-version";
/// 🈳️ The notice code of a modelspace file without any part.
pub const CAD_IMPORT_NOTHING: &str = "cad.import.nothing";

/// 🧾️ What one import could not take over, by count.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CadImportLeftovers {
    pub joined_layers: usize,
    pub lost_anchors: usize,
    pub cleared_references: usize,
    pub spatial_structure: usize,
}

impl CadImportLeftovers {
    /// 📣️ The one notice that states every count above zero, in the viewer's language; none when everything arrived.
    pub fn notice(&self, locale: Locale, terminology: Terminology) -> Option<String> {
        let parts = [
            (self.joined_layers, "layer(s) joined a layer of the same name and keep this document's settings", "Ebene(n) wurden mit einer gleichnamigen Ebene zusammengeführt und behalten die Einstellungen dieses Dokuments"),
            (self.lost_anchors, "annotation point(s) lost the object they were attached to", "Anmerkungspunkt(e) haben das Objekt verloren, an dem sie hingen"),
            (self.cleared_references, "reference(s) to a layer or group that the file does not hold were cleared", "Verweis(e) auf eine Ebene oder Gruppe, die die Datei nicht enthält, wurden entfernt"),
            (self.spatial_structure, "spatial containers or relations were not taken over", "räumliche Gliederungen oder Beziehungen wurden nicht übernommen"),
        ];
        let listed = |pick: fn(&(usize, &'static str, &'static str)) -> &'static str| parts.iter().filter(|part| part.0 > 0).map(|part| format!("{} {}", part.0, pick(part))).collect::<Vec<_>>().join("; ");
        parts.iter().any(|part| part.0 > 0).then(|| {
            let en = format!("Imported with differences: {}.", listed(|part| part.1));
            let de = format!("Mit Abweichungen importiert: {}.", listed(|part| part.2));
            LocalizedLabel::native(&en, &de).resolve(terminology, locale).to_string()
        })
    }
}

fn refused(code: &'static str, message: &str) -> Fault {
    Fault::new(FaultOrigin::App, FaultCode::new(code), message.to_string())
}

fn unreadable() -> Fault {
    CadImportRefusal::Unreadable(CadImportFormat::Scene).fault()
}

/// 🆔️ `id` when nothing holds it yet, else a fresh one; either way it is taken from now on.
fn free_id(taken: &mut HashSet<String>, id: &str, prefix: &str) -> String {
    let free = if taken.contains(id) { next_cad_id(prefix) } else { id.to_string() };
    taken.insert(free.clone());
    free
}

/// 🗂️ The id every layer of the file has in the document, and the layers to create.
fn land_layers(document: &CadSnapshot, layers: &[CadLayer], leftovers: &mut CadImportLeftovers) -> Result<(HashMap<String, String>, Vec<CadLayer>), Fault> {
    let mut taken: HashSet<String> = document.layers.iter().map(|layer| layer.id.clone()).collect();
    let mut ids = HashMap::new();
    let mut born = Vec::new();
    for layer in layers {
        let id = match document.layers.iter().find(|known| known.name == layer.name) {
            Some(known) => {
                if (&known.color, &known.material, known.hidden, known.locked) != (&layer.color, &layer.material, layer.hidden, layer.locked) {
                    leftovers.joined_layers += 1;
                }
                known.id.clone()
            }
            None => {
                if !layer.color.as_ref().is_none_or(|color| cad_color(color).as_ref() == Some(color)) || !layer.material.as_deref().is_none_or(|material| cad_material(material).is_some()) {
                    return Err(unreadable());
                }
                let id = free_id(&mut taken, &layer.id, "layer");
                born.push(CadLayer { id: id.clone(), ..layer.clone() });
                id
            }
        };
        ids.insert(layer.id.clone(), id);
    }
    Ok((ids, born))
}

/// 🔗️ `id` mapped by `ids`; a reference to something the file does not hold is cleared and counted.
fn mapped(ids: &HashMap<String, String>, id: &str, leftovers: &mut CadImportLeftovers) -> Option<String> {
    let found = ids.get(id).cloned();
    if found.is_none() && !id.is_empty() {
        leftovers.cleared_references += 1;
    }
    found
}

/// 🗺️ The one step that inserts `value`, and what it had to leave out.
pub fn modelspace_import(value: &semio_framework_value::DslValue, doc: &ArtifactView<'_, CadSnapshot>) -> Result<(Emit<CadMutation, CadConfigMutation>, CadImportLeftovers), Fault> {
    if let Some(revision) = foreign_revision(value) {
        return Err(refused(CAD_IMPORT_UNKNOWN_VERSION, "the modelspace file states a revision this editor does not read").with_param("revision", revision));
    }
    let mut space = decode_modelspace(value).map_err(|_| unreadable())?;
    let mut leftovers = CadImportLeftovers::default();
    let document = doc.snapshot;
    let (layer_ids, born_layers) = land_layers(document, &space.layers, &mut leftovers)?;
    let groups: Vec<(String, CadNode)> = space.nodes.iter().map(|node| (node.id.clone(), CadNode { id: next_cad_id("node"), ..node.clone() })).collect();
    let node_ids: HashMap<String, String> = groups.iter().map(|(old, node)| (old.clone(), node.id.clone())).collect();
    let held = cad_pane_models(document, &doc.children);
    let mut old_ids = Vec::new();
    for member in &mut space.models {
        let standing: HashSet<&str> = held.model(member.pane).map_or_else(HashSet::new, |model| model.spatial.iter().map(|node| node.id.as_str()).collect());
        leftovers.spatial_structure += member.model.spatial.iter().filter(|node| !standing.contains(node.id.as_str())).count();
        leftovers.spatial_structure += member.model.relations.iter().filter(|relation| !held.model(member.pane).is_some_and(|model| model.relations.contains(relation))).count();
        for element in &mut member.model.elements {
            old_ids.push(element.id.clone());
            cad_element_keep_name(element);
            element.spatial_id = element.spatial_id.take().filter(|id| standing.contains(id.as_str()));
            let styling = cad_object_from_model_element(element).styling;
            if let Some(layer) = styling.layer {
                cad_element_set_layer(element, mapped(&layer_ids, &layer, &mut leftovers).as_deref());
            }
            if let Some(node) = styling.node.filter(|node| !node_ids.contains_key(node)) {
                mapped(&node_ids, &node, &mut leftovers);
                cad_element_set_node(element, None);
            }
        }
    }
    let paste = cad_modelspace_paste(document, &doc.children, &space, groups).map_err(|error| match error {
        semio_framework::kernel::ClipboardError::Refused(_) => refused("cad.import.object-refused", "an addressed pane composes no model child"),
        _ => unreadable(),
    })?;
    let object_ids: HashMap<String, String> = old_ids.into_iter().zip(paste.ids).collect();
    let mut emit = if paste.entries.is_empty() { Emit::default() } else { cad_tool_entries_emit(doc, "importCadFile", paste.entries)? };
    if !object_ids.is_empty() && emit.child_preparations.is_empty() {
        return Err(refused("cad.import.object-refused", "an addressed pane composes no model child"));
    }
    let mut parts: Vec<CadMutation> = born_layers.into_iter().map(|layer| CadMutation::CreateLayer(semio_s_artifact_cad_cad_mut_layers::create_layer::CreateLayer { layer, index: None })).collect();
    parts.extend(paste.groups.into_iter().map(|node| CadMutation::CreateNode(semio_s_artifact_cad_cad_mut_nodes::create_node::CreateNode { node, index: None })));
    land_document_parts(document, &space, &layer_ids, &object_ids, &mut leftovers, &mut parts)?;
    for member in &space.drawings {
        let child_id = next_cad_id("drawing");
        let target = semio_framework_artifact_reference::ArtifactRef { artifact_id: child_id.clone(), dialect: semio_framework_artifact_reference::ArtifactDialect { artifact_kind: "s.stdio.semio".into(), standard: "v1".into(), subset: "drawing".into() } };
        let genesis = ChildEmitGenesis { reference: target.clone(), initial_pack: <SemioDrawingSnapshot as pack::snapshot::ArtifactPack>::encode_pack(&member.snapshot) };
        parts.push(CadMutation::CreateDrawing(semio_s_artifact_cad_cad_mut_documents::create_drawing::CreateDrawing { child_id: child_id.clone(), target, index: None }));
        emit.child_preparations.push_back(ChildEmitPreparation::with_genesis::<SemioDrawingSnapshot, SemioDrawingMutation>(CAD_DRAWINGS_SLOT, child_id, genesis, Vec::new()));
    }
    parts.append(&mut emit.artifact_mutations);
    emit.artifact_mutations = parts;
    if emit.artifact_mutations.is_empty() && emit.child_preparations.is_empty() {
        return Err(refused(CAD_IMPORT_NOTHING, "the modelspace file holds no part"));
    }
    Ok((emit, leftovers))
}

/// 📐️ The construction planes, annotations and references of the file, under free ids, their references following the other parts.
fn land_document_parts(document: &CadSnapshot, space: &SpatialModelspace, layer_ids: &HashMap<String, String>, object_ids: &HashMap<String, String>, leftovers: &mut CadImportLeftovers, parts: &mut Vec<CadMutation>) -> Result<(), Fault> {
    for plane in &space.construction_planes {
        let mut plane = plane.clone();
        plane.id = next_cad_id("plane");
        plane.layer = mapped(layer_ids, &plane.layer, leftovers).unwrap_or_default();
        if semio_s_artifact_cad_cad_mut_documents::create_construction_plane::refusal(&plane).is_some() {
            return Err(unreadable());
        }
        parts.push(CadMutation::CreateConstructionPlane(semio_s_artifact_cad_cad_mut_documents::create_construction_plane::CreateConstructionPlane { plane, index: None }));
    }
    for annotation in &space.annotations {
        let mut annotation = annotation.clone();
        annotation.id = next_cad_id("annotation");
        annotation.layer = mapped(layer_ids, &annotation.layer, leftovers).unwrap_or_default();
        for anchor in annotation.anchors.iter_mut().filter(|anchor| !anchor.object_id.is_empty()) {
            anchor.object_id = object_ids.get(&anchor.object_id).cloned().unwrap_or_default();
            if anchor.object_id.is_empty() {
                leftovers.lost_anchors += 1;
            }
        }
        if semio_s_artifact_cad_cad_mut_documents::create_annotation::refusal(&annotation).is_some() {
            return Err(unreadable());
        }
        parts.push(CadMutation::CreateAnnotation(semio_s_artifact_cad_cad_mut_documents::create_annotation::CreateAnnotation { annotation, index: None }));
    }
    for (model_definition_id, rows) in space.references.iter().filter(|(_, rows)| !rows.is_empty()) {
        let mut references = document.references_by_model_definition_id.get(model_definition_id).cloned().unwrap_or_default();
        references.extend(rows.iter().map(|row| {
            let mut row = row.clone();
            row.id = next_cad_id("reference");
            row
        }));
        parts.push(CadMutation::ReplaceReferences(semio_s_artifact_cad_cad_mut_references::replace_references::ReplaceReferences { model_definition_id: model_definition_id.clone(), references }));
    }
    Ok(())
}
