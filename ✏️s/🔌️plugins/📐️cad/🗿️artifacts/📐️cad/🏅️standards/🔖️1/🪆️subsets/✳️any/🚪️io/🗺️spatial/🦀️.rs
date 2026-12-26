//! 🗺️ Exact typed members of a spatial modelspace retain their authored child identities and topology.
use semio_framework_value::{DslValue, FromValue};
use semio_s_artifact_cad_cad_model::snapshot::{cad_pane_from_model_definition_id, CadAnnotation, CadConstructionPlane, CadLayer, CadNode, CadPaneId, CadReference};
use semio_s_artifact_stdio_semio_brep::schema::snapshot::{SemioBrepSnapshot, STDIO_SEMIOBREP_DOCUMENT_SCHEMA};
use semio_s_artifact_stdio_semio_drawing::schema::snapshot::{SemioDrawingSnapshot, STDIO_SEMIODRAWING_DOCUMENT_SCHEMA};
use semio_s_artifact_stdio_semio_model::schema::snapshot::{GeometryRef, SemioModelSnapshot, STDIO_SEMIOMODEL_DOCUMENT_SCHEMA};
use std::collections::HashSet;

#[path = "🎬️producer/🦀️.rs"]
pub mod producer;

/// 📨️ Schema-exact owned JSON input for the funded original-source receiver.
#[derive(Clone, Debug, PartialEq)]
pub struct SpatialModelMember { pub pane: CadPaneId, pub child_id: String, pub model: SemioModelSnapshot }

/// 🧊️ One exact topology member addressed by a model element.
#[derive(Clone, Debug, PartialEq)]
pub struct SpatialBrepMember { pub child_id: String, pub snapshot: SemioBrepSnapshot }

/// 🖊️ One drawing the document composes, with its whole content.
#[derive(Clone, Debug, PartialEq)]
pub struct SpatialDrawingMember { pub child_id: String, pub snapshot: SemioDrawingSnapshot }

/// 📦️ A typed spatial import owns every part of a document before any of it can be published. References are listed per model definition id.
#[derive(Clone, Debug, PartialEq)]
pub struct SpatialModelspace { pub models: Vec<SpatialModelMember>, pub breps: Vec<SpatialBrepMember>, pub drawings: Vec<SpatialDrawingMember>, pub layers: Vec<CadLayer>, pub nodes: Vec<CadNode>, pub construction_planes: Vec<CadConstructionPlane>, pub annotations: Vec<CadAnnotation>, pub references: Vec<(String, Vec<CadReference>)> }

/// 🔖️ The revision of the modelspace file this editor writes and reads.
pub const SPATIAL_MODELSPACE_REVISION: u64 = 2;

/// 📚️ Whether a modelspace of this many panes and topologies fits the members one document archive holds.
pub fn archive_member_count_allowed(models: usize, breps: usize) -> bool {
    models.checked_add(breps).is_some_and(|count| count <= semio_os_kernel::os_spr::DOCUMENT_ARCHIVE_MAXIMUM_MEMBERS)
}

fn topology_primitive_ids(topology: &SemioBrepSnapshot) -> HashSet<&str> {
    topology.vertices.iter().map(|row| row.id.as_str())
        .chain(topology.edges.iter().map(|row| row.id.as_str()))
        .chain(topology.loops.iter().map(|row| row.id.as_str()))
        .chain(topology.faces.iter().map(|row| row.id.as_str()))
        .chain(topology.shells.iter().map(|row| row.id.as_str()))
        .chain(topology.solids.iter().map(|row| row.id.as_str()))
        .collect()
}

fn validate(input: &SpatialModelspace) -> Result<(), &'static str> {
    if input.models.len() > 4 { return Err("spatial modelspace has too many panes"); }
    let mut ids = HashSet::new();
    for member in &input.breps {
        if member.child_id.is_empty() || !ids.insert(member.child_id.as_str()) || member.snapshot.schema != STDIO_SEMIOBREP_DOCUMENT_SCHEMA { return Err("spatial topology identity or schema is invalid"); }
    }
    let mut drawings = HashSet::new();
    for member in &input.drawings {
        if member.child_id.is_empty() || !drawings.insert(member.child_id.as_str()) || member.snapshot.schema != STDIO_SEMIODRAWING_DOCUMENT_SCHEMA { return Err("spatial drawing identity or schema is invalid"); }
    }
    if !unique_ids(input.layers.iter().map(|row| row.id.as_str())) || !unique_ids(input.nodes.iter().map(|row| row.id.as_str())) || !unique_ids(input.construction_planes.iter().map(|row| row.id.as_str())) || !unique_ids(input.annotations.iter().map(|row| row.id.as_str())) {
        return Err("spatial document part identity is empty or duplicated");
    }
    if !unique_ids(input.references.iter().map(|(definition, _)| definition.as_str())) || input.references.iter().any(|(_, rows)| !unique_ids(rows.iter().map(|row| row.id.as_str()))) {
        return Err("spatial reference identity is empty or duplicated");
    }
    if !unique_ids(input.models.iter().flat_map(|member| member.model.elements.iter().map(|element| element.id.as_str()))) { return Err("spatial object identity is empty or duplicated"); }
    let mut panes = HashSet::new(); let mut children = HashSet::new();
    for member in &input.models {
        if member.child_id.is_empty() || !panes.insert(member.pane.model_definition_id()) || !children.insert(member.child_id.as_str()) || member.model.schema != STDIO_SEMIOMODEL_DOCUMENT_SCHEMA { return Err("spatial model identity or schema is invalid"); }
        let mut indexed = None;
        for element in &member.model.elements {
            match &element.geometry {
                GeometryRef::None => {
                    let mut primitives = semio_s_artifact_cad_cad_model::geometry::authored_cad_primitive_slots(element).peekable();
                    if primitives.peek().is_none() { continue; }
                    if indexed.is_none() {
                        let topology_id = semio_s_artifact_cad_cad_model::snapshot::cad_pane_topology_child_id(&member.child_id);
                        let topology = input.breps.iter().find(|row| row.child_id == topology_id).ok_or("spatial pane primitive topology is absent")?;
                        indexed = Some(topology_primitive_ids(&topology.snapshot));
                    }
                    let entries = indexed.as_ref().expect("the pane referenced topology above");
                    if primitives.any(|(_, id, _)| !entries.contains(id)) {
                        return Err("spatial pane primitive is absent from its topology");
                    }
                }
                GeometryRef::Brep { brep_id } if ids.contains(brep_id.as_str()) => {},
                _ => return Err("spatial model references unavailable topology"),
            }
        }
    }
    Ok(())
}

fn unique_ids<'a>(mut ids: impl Iterator<Item = &'a str>) -> bool {
    let mut seen = HashSet::new();
    ids.all(|id| !id.is_empty() && seen.insert(id))
}

fn archive_reference(reference: &semio_framework_artifact_reference::ArtifactRef) -> semio_os_kernel::os_spr::DocumentArchiveArtifactRef {
    semio_os_kernel::os_spr::DocumentArchiveArtifactRef { artifact_id: reference.artifact_id.clone(), artifact_kind: reference.dialect.artifact_kind.clone(), standard: reference.dialect.standard.clone(), subset: reference.dialect.subset.clone() }
}

/// 📦️ Frames one already-decoded modelspace as the exact parent and member archive of the live document.
pub fn modelspace_archive(input: &SpatialModelspace, parent: &semio_framework_artifact_reference::ArtifactRef, parent_owner: Option<&semio_os_kernel::os_store::OwnerRef>) -> Result<semio_os_kernel::os_spr::DocumentArchivePack, String> {
    use semio_framework_artifact_reference::{ArtifactDialect, ArtifactRef};
    use semio_os_kernel::{os_spr::{DocumentArchiveOwnerRef, DocumentArchivePack, OwnedDocumentMemberPackEntry}, os_store::{OwnerRef, text_format}};
    validate(input).map_err(str::to_string)?;
    if parent.artifact_id.is_empty() || parent.dialect.artifact_kind != "s.cad.cad" || parent.dialect.standard != "1" || parent.dialect.subset != "*" { return Err("spatial archive requires its exact live CAD parent identity".into()); }
    let mut scene = semio_s_artifact_cad_cad_model::snapshot::empty_cad_snapshot(); scene.id = parent.artifact_id.clone();
    let mut members = Vec::new();
    let mut append = |slot: &str, child_id: &str, subset: &str, pack: Vec<u8>| -> Result<ArtifactRef, String> {
        let target = ArtifactRef { artifact_id: child_id.into(), dialect: ArtifactDialect { artifact_kind: "s.stdio.semio".into(), standard: "v1".into(), subset: subset.into() } };
        let owner = OwnerRef { parent: parent.clone(), slot: slot.into(), child_id: child_id.into() };
        let envelope_pack = semio_framework_async::poll::resolve_ready(text_format::genesis_member_envelope_pack("stdio.semio", &target, &owner, &pack)).map_err(|error| error.to_string())?;
        let ordinal = u32::try_from(members.len()).map_err(|_| "spatial archive has too many members")?;
        members.push(OwnedDocumentMemberPackEntry { ordinal, reference: archive_reference(&target), owner: DocumentArchiveOwnerRef { parent: archive_reference(parent), slot: slot.into(), child_id: child_id.into() }, envelope_pack });
        Ok(target)
    };
    for member in &input.models {
        let slot = semio_s_artifact_cad_cad_model::snapshot::cad_pane_model_slot(member.pane);
        let target = append(slot, &member.child_id, "model", <SemioModelSnapshot as pack::snapshot::ArtifactPack>::encode_pack(&member.model))?;
        let child = semio_s_artifact_cad_cad_model::snapshot::cad_model_child(&member.child_id, &target).map_err(|error| error.to_string())?;
        match member.pane { CadPaneId::Shape => scene.shape_model = Some(child), CadPaneId::Building => scene.building_model = Some(child), CadPaneId::Energy => scene.energy_model = Some(child), CadPaneId::StructureClassic => scene.structure_classic_model = Some(child) }
    }
    for member in &input.breps {
        let target = append("breps", &member.child_id, "brep", <SemioBrepSnapshot as pack::snapshot::ArtifactPack>::encode_pack(&member.snapshot))?;
        scene.breps.push(semio_s_artifact_cad_cad_model::snapshot::cad_brep_child(&member.child_id, &target).map_err(|error| error.to_string())?);
    }
    for member in &input.drawings {
        let target = append(semio_s_artifact_cad_cad_model::snapshot::CAD_DRAWINGS_SLOT, &member.child_id, "drawing", <SemioDrawingSnapshot as pack::snapshot::ArtifactPack>::encode_pack(&member.snapshot))?;
        scene.drawings.push(semio_s_artifact_cad_cad_model::snapshot::cad_drawing_child(&member.child_id, &target).map_err(|error| error.to_string())?);
    }
    scene.layers = input.layers.clone();
    scene.nodes = input.nodes.clone();
    scene.construction_planes = input.construction_planes.clone();
    scene.annotations = input.annotations.clone();
    for (definition, rows) in &input.references { scene.references_by_model_definition_id.insert(definition.clone(), rows.clone()); }
    let parent_pack = <semio_s_artifact_cad_cad_model::snapshot::CadSnapshot as pack::snapshot::ArtifactPack>::encode_pack(&scene);
    let schema = semio_s_artifact_cad_cad_model::snapshot::CAD_DOCUMENT_SCHEMA;
    let empty = semio_framework_async::poll::resolve_ready(text_format::empty_document_spr(&parent.artifact_id, schema));
    let parent_spr = semio_framework_async::poll::resolve_ready(text_format::stamp_document_spr_identity(&empty, &parent.artifact_id, schema, &parent.dialect, parent_owner)).map_err(|error| error.to_string())?;
    Ok(DocumentArchivePack { parent_pack, parent_spr, members })
}

fn fields(value: &DslValue, expected: &[&str]) -> Result<(), &'static str> {
    let rows = value.as_object().ok_or("spatial member must be an object")?;
    if rows.len() != expected.len() || expected.iter().any(|key| rows.iter().filter(|(name, _)| name.as_str() == *key).count() != 1) { return Err("spatial member fields differ from the declared schema"); }
    Ok(())
}
fn text<'a>(value: &'a DslValue, key: &str) -> Result<&'a str, &'static str> {
    value.get(key).and_then(DslValue::as_str).filter(|text| !text.is_empty()).ok_or("spatial member requires a nonempty identity")
}

fn rows<'a>(value: &'a DslValue, key: &str) -> Result<&'a [DslValue], &'static str> {
    value.get(key).and_then(DslValue::as_array).ok_or("spatial document parts must be arrays")
}
fn parts<T: FromValue>(rows: &[DslValue]) -> Result<Vec<T>, &'static str> {
    rows.iter().map(|row| T::from_value(row.clone()).map_err(|_| "spatial document part is invalid")).collect()
}

/// 🔖️ The revision a modelspace file states, when it is not the one this editor reads.
pub fn foreign_revision(value: &DslValue) -> Option<String> {
    if value.get("schema").and_then(DslValue::as_str) != Some("spatial.modelspace") { return None; }
    let revision = value.get("revision");
    (revision.and_then(DslValue::as_u64) != Some(SPATIAL_MODELSPACE_REVISION)).then(|| revision.map_or_else(|| "?".to_string(), |revision| revision.as_u64().map_or_else(|| "?".to_string(), |number| number.to_string())))
}

/// 🛂️ Decodes the declared typed wire and refuses duplicate, foreign or unresolved child references.
pub fn decode_modelspace(value: &DslValue) -> Result<SpatialModelspace, &'static str> {
    fields(value, &["schema", "revision", "models", "breps", "drawings", "layers", "nodes", "constructionPlanes", "annotations", "references"])?;
    if value.get("schema").and_then(DslValue::as_str) != Some("spatial.modelspace") || value.get("revision").and_then(DslValue::as_u64) != Some(SPATIAL_MODELSPACE_REVISION) { return Err("spatial modelspace schema or revision differs"); }
    let model_rows = value.get("models").and_then(DslValue::as_array).ok_or("spatial models must be an array")?;
    let brep_rows = value.get("breps").and_then(DslValue::as_array).ok_or("spatial topology must be an array")?;
    if model_rows.len() > 4 { return Err("spatial modelspace has too many panes"); }
    let drawing_rows = rows(value, "drawings")?;
    if !archive_member_count_allowed(model_rows.len(), brep_rows.len().saturating_add(drawing_rows.len())) { return Err("spatial input exceeds its archive member limit"); }
    let mut ids = HashSet::new(); let mut breps = Vec::with_capacity(brep_rows.len());
    for row in brep_rows {
        fields(row, &["childId", "snapshot"])?;
        let child_id = text(row, "childId")?;
        if !ids.insert(child_id.to_owned()) { return Err("spatial topology child identity is duplicated"); }
        let snapshot = SemioBrepSnapshot::from_value(row.get("snapshot").ok_or("spatial topology snapshot is absent")?.clone()).map_err(|_| "spatial topology snapshot is invalid")?;
        if snapshot.schema != STDIO_SEMIOBREP_DOCUMENT_SCHEMA { return Err("spatial topology snapshot schema differs"); }
        breps.push(SpatialBrepMember { child_id: child_id.into(), snapshot });
    }
    let mut panes = HashSet::new(); let mut children = HashSet::new(); let mut models = Vec::with_capacity(model_rows.len());
    for row in model_rows {
        fields(row, &["id", "childId", "semioModel"])?;
        let id = text(row, "id")?; let child_id = text(row, "childId")?;
        let pane = cad_pane_from_model_definition_id(id).ok_or("spatial pane identity is unknown")?;
        if !panes.insert(id.to_owned()) || !children.insert(child_id.to_owned()) { return Err("spatial pane or model child identity is duplicated"); }
        let model = SemioModelSnapshot::from_value(row.get("semioModel").ok_or("spatial model snapshot is absent")?.clone()).map_err(|_| "spatial model snapshot is invalid")?;
        if model.schema != STDIO_SEMIOMODEL_DOCUMENT_SCHEMA { return Err("spatial model snapshot schema differs"); }
        for element in &model.elements {
            match &element.geometry {
                GeometryRef::None => {},
                GeometryRef::Brep { brep_id } if ids.contains(brep_id) => {},
                _ => return Err("spatial model references unavailable topology"),
            }
        }
        models.push(SpatialModelMember { pane, child_id: child_id.into(), model });
    }
    let mut drawings = Vec::with_capacity(drawing_rows.len());
    for row in drawing_rows {
        fields(row, &["childId", "snapshot"])?;
        let snapshot = SemioDrawingSnapshot::from_value(row.get("snapshot").ok_or("spatial drawing snapshot is absent")?.clone()).map_err(|_| "spatial drawing snapshot is invalid")?;
        drawings.push(SpatialDrawingMember { child_id: text(row, "childId")?.into(), snapshot });
    }
    let mut references: Vec<(String, Vec<CadReference>)> = Vec::new();
    for (definition, list) in value.get("references").and_then(DslValue::as_object).ok_or("spatial references must be an object")? {
        references.push((definition.as_str().to_string(), parts(list.as_array().ok_or("spatial references must be arrays")?)?));
    }
    let input = SpatialModelspace {
        models,
        breps,
        drawings,
        layers: parts(rows(value, "layers")?)?,
        nodes: parts(rows(value, "nodes")?)?,
        construction_planes: parts(rows(value, "constructionPlanes")?)?,
        annotations: parts(rows(value, "annotations")?)?,
        references,
    };
    validate(&input)?;
    Ok(input)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn typed_members_retain_pane_and_topology_and_refuse_missing_children() {
        let json = include_str!("🧪️tests/🧫️fixtures/🔣️.json");
        let value = semio_framework_pack_json::from_json_str(json, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let decoded = decode_modelspace(&value).unwrap();
        assert_eq!(decoded.models.len(), 1);
        assert_eq!(decoded.models[0].pane, CadPaneId::Shape);
        assert_eq!(decoded.models[0].child_id, "shape-original");
        assert_eq!(decoded.models[0].model.elements[0].id, "object-a");
        assert_eq!(decoded.breps[0].child_id, "topology-a");
        let third_party: serde_json::Value = serde_json::from_str(json).unwrap();
        assert_eq!(decoded.layers[0].name, third_party["layers"][0]["name"].as_str().unwrap());
        assert_eq!(decoded.nodes[0].id, third_party["nodes"][0]["id"].as_str().unwrap());
        assert_eq!(decoded.construction_planes[0].label, third_party["constructionPlanes"][0]["label"].as_str().unwrap());
        assert_eq!(decoded.annotations[0].text, third_party["annotations"][0]["text"].as_str().unwrap());
        assert_eq!(decoded.references[0].1[0].source_url, third_party["references"]["spatial.shape"][0]["sourceUrl"].as_str().unwrap());
        assert_eq!(decoded.drawings[0].child_id, third_party["drawings"][0]["childId"].as_str().unwrap());
        let older = semio_framework_pack_json::from_json_str(&json.replacen("\"revision\": 2", "\"revision\": 3", 1), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        assert_eq!((foreign_revision(&older).as_deref(), foreign_revision(&value)), (Some("3"), None));
        assert!(decode_modelspace(&older).is_err());
        let missing = semio_framework_pack_json::from_json_str(&json.replace("\"topology-a\"", "\"missing\"").replacen("\"missing\"", "\"topology-a\"", 1), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        assert!(decode_modelspace(&missing).is_err());
    }

    #[test]
    fn archive_roster_limit_matches_portable_vectors_and_refuses_before_index() {
        let parse = |text: &str| semio_framework_pack_json::from_json_str::<DslValue>(text, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let law = parse(include_str!("🧪️tests/🧫️fixtures/🔢️roster-limits.json"));
        let count = |row: &DslValue, key: &str| row.get(key).and_then(DslValue::as_u64).unwrap() as usize;
        assert_eq!(count(&law, "limit"), semio_os_kernel::os_spr::DOCUMENT_ARCHIVE_MAXIMUM_MEMBERS);
        for row in law.get("cases").and_then(DslValue::as_array).unwrap() {
            assert_eq!(archive_member_count_allowed(count(row, "models"), count(row, "breps")), row.get("accepted").and_then(DslValue::as_bool).unwrap(), "{row:?}");
        }
        assert!(!archive_member_count_allowed(usize::MAX, 1));
        let mut source = parse(include_str!("🧪️tests/🧫️fixtures/🔣️.json"));
        let DslValue::Object(rows) = &mut source else { panic!("a modelspace is an object") };
        let (_, breps) = rows.iter_mut().find(|(key, _)| key.as_str() == "breps").unwrap();
        let entry = breps.as_array().unwrap()[0].clone();
        *breps = DslValue::Array(vec![entry; semio_os_kernel::os_spr::DOCUMENT_ARCHIVE_MAXIMUM_MEMBERS + 1]);
        assert_eq!(decode_modelspace(&source), Err("spatial input exceeds its archive member limit"));
    }

    #[test]
    fn archive_contains_parent_and_each_exact_typed_child() {
        use semio_framework_artifact_reference::{ArtifactDialect, ArtifactRef};
        use pack::snapshot::ArtifactPack;
        let value = semio_framework_pack_json::from_json_str(include_str!("🧪️tests/🧫️fixtures/🔣️.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let source = decode_modelspace(&value).unwrap();
        let parent = ArtifactRef { artifact_id: "cad-live".into(), dialect: ArtifactDialect { artifact_kind: "s.cad.cad".into(), standard: "1".into(), subset: "*".into() } };
        let archive = modelspace_archive(&source, &parent, None).unwrap();
        let scene = semio_s_artifact_cad_cad_model::snapshot::CadSnapshot::decode_pack(&archive.parent_pack).unwrap();
        assert_eq!(scene.id, parent.artifact_id);
        assert_eq!(scene.shape_model.as_ref().unwrap().child_id, "shape-original");
        assert_eq!(scene.breps[0].child_id, "topology-a");
        assert_eq!(scene.layers, source.layers);
        assert_eq!(scene.nodes, source.nodes);
        assert_eq!(scene.annotations, source.annotations);
        assert_eq!(scene.construction_planes, source.construction_planes);
        assert_eq!(scene.references_by_model_definition_id["spatial.shape"], source.references[0].1);
        assert_eq!(scene.drawings[0].child_id, source.drawings[0].child_id);
        assert_eq!(archive.members.len(), 3);
        for member in &archive.members {
            assert_eq!(member.owner.parent.artifact_id, parent.artifact_id);
            let (pack, _) = semio_framework_async::poll::resolve_ready(semio_os_kernel::os_store::serialization::decode_document_pack_bytes(&member.envelope_pack)).unwrap();
            if member.owner.slot == "shapeModel" { assert_eq!(SemioModelSnapshot::decode_pack(&pack).unwrap(), source.models[0].model); }
            else if member.owner.slot == "breps" { assert_eq!(SemioBrepSnapshot::decode_pack(&pack).unwrap(), source.breps[0].snapshot); }
            else { assert_eq!(SemioDrawingSnapshot::decode_pack(&pack).unwrap(), source.drawings[0].snapshot); }
        }
    }
}
