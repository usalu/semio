//! 🗺️ Exact typed members of a spatial modelspace retain their authored child identities and topology.
use semio_framework_value::{DslValue, FromValue};
use semio_s_artifact_cad_cad_model::snapshot::{cad_pane_from_model_definition_id, CadPaneId};
use semio_s_artifact_stdio_semio_brep::schema::snapshot::{SemioBrepSnapshot, STDIO_SEMIOBREP_DOCUMENT_SCHEMA};
use semio_s_artifact_stdio_semio_model::schema::snapshot::{GeometryRef, SemioModelSnapshot, STDIO_SEMIOMODEL_DOCUMENT_SCHEMA};
use std::collections::HashSet;

#[path = "📥️receiving/🦀️.rs"]
pub mod receiving;
#[path = "🎬️input/🦀️.rs"]
pub mod input;
#[path = "🔎️probe/🦀️.rs"]
pub mod probe;
#[path = "🎬️producer/🦀️.rs"]
pub mod producer;
#[path = "📦️member-pack/🦀️.rs"]
pub mod member_pack;
#[path = "🌱️member-envelope/🦀️.rs"]
pub mod member_envelope;
#[path = "📚️member-append/🦀️.rs"]
pub mod member_append;
#[path = "🧱️member-entry/🦀️.rs"]
pub mod member_entry;
#[path = "📝️text-copy/🦀️.rs"]
pub mod text_copy;
#[path = "🪪️reference/🦀️.rs"]
pub mod reference;
#[path = "🪆️owner/🦀️.rs"]
pub mod owner;
#[path = "📃️document-spr/🦀️.rs"]
pub mod document_spr;
#[path = "🏠️parent-output/🦀️.rs"]
pub mod parent_output;
#[path = "📄️pages-copy/🦀️.rs"]
pub mod pages_copy;
#[path = "🧭️validation/🦀️.rs"]
pub mod validation;
#[path = "🗃️archive-assembly/🦀️.rs"]
pub mod archive_assembly;

/// 📨️ Schema-exact owned JSON input for the funded original-source receiver.
#[derive(Debug, PartialEq, semio_framework_value::NativeReceive, semio_framework_value::RetireOwned)]
#[value(crate = "::semio_framework_value", rename_all = "camelCase", deny_unknown_fields)]
pub struct SpatialModelspaceWire { pub schema: String, pub revision: u64, pub models: Vec<SpatialModelWire>, pub breps: Vec<SpatialBrepWire> }

/// 🧱️ The wire retains the pane and actual model child identity together.
#[derive(Debug, PartialEq, semio_framework_value::NativeReceive, semio_framework_value::RetireOwned)]
#[value(crate = "::semio_framework_value", rename_all = "camelCase", deny_unknown_fields)]
pub struct SpatialModelWire { pub id: String, pub child_id: String, pub semio_model: SemioModelSnapshot }

/// 🧊️ The wire retains the topology child identity and typed content together.
#[derive(Debug, PartialEq, semio_framework_value::NativeReceive, semio_framework_value::RetireOwned)]
#[value(crate = "::semio_framework_value", rename_all = "camelCase", deny_unknown_fields)]
pub struct SpatialBrepWire { pub child_id: String, pub snapshot: SemioBrepSnapshot }

/// 🧱️ One pane and the exact source member from which its authored model was read.
#[derive(Clone, Debug, PartialEq)]
pub struct SpatialModelMember { pub pane: CadPaneId, pub child_id: String, pub model: SemioModelSnapshot }

/// 🧊️ One exact topology member addressed by a model element.
#[derive(Clone, Debug, PartialEq)]
pub struct SpatialBrepMember { pub child_id: String, pub snapshot: SemioBrepSnapshot }

/// 📦️ A typed spatial import owns both model and topology, before either can be published.
#[derive(Clone, Debug, PartialEq)]
pub struct SpatialModelspace { pub models: Vec<SpatialModelMember>, pub breps: Vec<SpatialBrepMember> }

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

/// 🛂️ Decodes the declared typed wire and refuses duplicate, foreign or unresolved child references.
pub fn decode_modelspace(value: &DslValue) -> Result<SpatialModelspace, &'static str> {
    fields(value, &["schema", "revision", "models", "breps"])?;
    if value.get("schema").and_then(DslValue::as_str) != Some("spatial.modelspace") || value.get("revision").and_then(DslValue::as_u64) != Some(1) { return Err("spatial modelspace schema or revision differs"); }
    let model_rows = value.get("models").and_then(DslValue::as_array).ok_or("spatial models must be an array")?;
    let brep_rows = value.get("breps").and_then(DslValue::as_array).ok_or("spatial topology must be an array")?;
    if model_rows.len() > 4 { return Err("spatial modelspace has too many panes"); }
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
    let input = SpatialModelspace { models, breps }; validate(&input)?; Ok(input)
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
        let missing = semio_framework_pack_json::from_json_str(&json.replace("\"topology-a\"", "\"missing\"").replacen("\"missing\"", "\"topology-a\"", 1), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        assert!(decode_modelspace(&missing).is_err());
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
        assert_eq!(archive.members.len(), 2);
        for member in &archive.members {
            assert_eq!(member.owner.parent.artifact_id, parent.artifact_id);
            let (pack, _) = semio_framework_async::poll::resolve_ready(semio_os_kernel::os_store::serialization::decode_document_pack_bytes(&member.envelope_pack)).unwrap();
            if member.owner.slot == "shapeModel" { assert_eq!(SemioModelSnapshot::decode_pack(&pack).unwrap(), source.models[0].model); }
            else { assert_eq!(SemioBrepSnapshot::decode_pack(&pack).unwrap(), source.breps[0].snapshot); }
        }
    }
}
