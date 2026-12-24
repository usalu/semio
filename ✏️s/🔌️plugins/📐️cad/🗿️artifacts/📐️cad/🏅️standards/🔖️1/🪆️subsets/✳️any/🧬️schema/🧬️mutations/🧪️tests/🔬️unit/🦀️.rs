use super::*;
use semio_framework_test_fixtures::fixture_path;
use semio_s_artifact_cad_cad_mut_references::{change_reference_hidden::ChangeReferenceHidden, change_reference_locked::ChangeReferenceLocked, change_reference_width::ChangeReferenceWidth, move_reference::MoveReference, replace_reference_media::ReplaceReferenceMedia, replace_references::ReplaceReferences};
use semio_s_artifact_cad_cad_mut_slots::{create_building_model::CreateBuildingModel, create_energy_model::CreateEnergyModel, create_shape_model::CreateShapeModel, create_structure_classic_model::CreateStructureClassicModel, delete_building_model::DeleteBuildingModel, delete_energy_model::DeleteEnergyModel, delete_shape_model::DeleteShapeModel, delete_structure_classic_model::DeleteStructureClassicModel};
use semio_s_artifact_cad_cad_mut_documents::{create_drawing::CreateDrawing, delete_drawing::DeleteDrawing};
use semio_s_artifact_cad_cad_mut_nodes::{create_node::CreateNode, delete_node::DeleteNode, rename_node::RenameNode};
use semio_s_artifact_cad_cad_testing::{sample_model_child, sample_reference, sample_scene};
use protocol::{ColdMutation, Mutation};

/// 🗒️ One aligned dimension between two free points.
fn sample_annotation(id: &str) -> semio_s_artifact_cad_cad_model::snapshot::CadAnnotation {
    let anchor = |point: [f64; 3]| semio_s_artifact_cad_cad_model::snapshot::CadAnnotationAnchor { object_id: String::new(), fraction: [0.0; 3], point };
    semio_s_artifact_cad_cad_model::snapshot::CadAnnotation { id: id.into(), model_definition_id: "spatial.shape".into(), kind: "aligned".into(), anchors: vec![anchor([0.0; 3]), anchor([3.0, 4.0, 0.0])], offset: [0.0, 0.3, 0.0], axis: [0.0; 3], text: String::new(), layer: String::new() }
}

/// ⚖️ One value per `CadMutation` variant — the closed set every wire law below iterates.
pub fn every_mutation() -> Vec<CadMutation> {
    let sample = sample_model_child("fresh-model-1");
    vec![
        CadMutation::CreateShapeModel(CreateShapeModel { child_id: sample.child_id.clone(), target: sample.target.clone() }),
        CadMutation::DeleteShapeModel(DeleteShapeModel {}),
        CadMutation::CreateBuildingModel(CreateBuildingModel { child_id: sample.child_id.clone(), target: sample.target.clone() }),
        CadMutation::DeleteBuildingModel(DeleteBuildingModel {}),
        CadMutation::CreateEnergyModel(CreateEnergyModel { child_id: sample.child_id.clone(), target: sample.target.clone() }),
        CadMutation::DeleteEnergyModel(DeleteEnergyModel {}),
        CadMutation::CreateStructureClassicModel(CreateStructureClassicModel { child_id: sample.child_id.clone(), target: sample.target.clone() }),
        CadMutation::DeleteStructureClassicModel(DeleteStructureClassicModel {}),
        CadMutation::CreateDrawing(CreateDrawing { child_id: "drawing-fresh".into(), target: sample.target.clone() , index: None }),
        CadMutation::DeleteDrawing(DeleteDrawing { child_id: "drawing-fresh".into() }),
        CadMutation::CreateBrep(semio_s_artifact_cad_cad_mut_documents::create_brep::CreateBrep { child_id: "brep-fresh".into(), target: semio_framework_artifact_reference::ArtifactRef { artifact_id: "topology-fresh".into(), dialect: semio_framework_artifact_reference::ArtifactDialect { artifact_kind: "s.stdio.semio".into(), standard: "v1".into(), subset: "brep".into() } }, index: 0 }),
        CadMutation::DeleteBrep(semio_s_artifact_cad_cad_mut_documents::delete_brep::DeleteBrep { child_id: "brep-fresh".into() }),
        CadMutation::CreateAnnotation(semio_s_artifact_cad_cad_mut_documents::create_annotation::CreateAnnotation { annotation: sample_annotation("annotation-fresh"), index: None }),
        CadMutation::ReplaceAnnotation(semio_s_artifact_cad_cad_mut_documents::replace_annotation::ReplaceAnnotation { annotation: sample_annotation("annotation-fresh") }),
        CadMutation::DeleteAnnotation(semio_s_artifact_cad_cad_mut_documents::delete_annotation::DeleteAnnotation { annotation_id: "annotation-fresh".into() }),
        CadMutation::CreateConstructionPlane(semio_s_artifact_cad_cad_mut_documents::create_construction_plane::CreateConstructionPlane { plane: semio_s_artifact_cad_cad_model::snapshot::CadConstructionPlane { id: "plane-fresh".into(), label: "P1".into(), origin: [0.0, 0.0, 3.0], x_axis: [1.0, 0.0, 0.0], y_axis: [0.0, 1.0, 0.0], layer: String::new() }, index: None }),
        CadMutation::DeleteConstructionPlane(semio_s_artifact_cad_cad_mut_documents::delete_construction_plane::DeleteConstructionPlane { plane_id: "plane-fresh".into() }),
        CadMutation::CreateLayer(semio_s_artifact_cad_cad_mut_layers::create_layer::CreateLayer { layer: semio_s_artifact_cad_cad_model::snapshot::CadLayer { id: "layer-fresh".into(), name: "Walls".into(), color: None, material: None, hidden: false, locked: false }, index: None }),
        CadMutation::DeleteLayer(semio_s_artifact_cad_cad_mut_layers::delete_layer::DeleteLayer { layer_id: "layer-fresh".into() }),
        CadMutation::RenameLayer(semio_s_artifact_cad_cad_mut_layers::rename_layer::RenameLayer { layer_id: "layer-fresh".into(), new_name: "Columns".into() }),
        CadMutation::ReorderLayer(semio_s_artifact_cad_cad_mut_layers::reorder_layer::ReorderLayer { layer_id: "layer-fresh".into(), new_index: 0 }),
        CadMutation::ChangeLayerHidden(semio_s_artifact_cad_cad_mut_layers::change_layer_hidden::ChangeLayerHidden { layer_id: "layer-fresh".into(), new_hidden: true }),
        CadMutation::ChangeLayerLocked(semio_s_artifact_cad_cad_mut_layers::change_layer_locked::ChangeLayerLocked { layer_id: "layer-fresh".into(), new_locked: true }),
        CadMutation::ChangeLayerColor(semio_s_artifact_cad_cad_mut_layers::change_layer_color::ChangeLayerColor { layer_id: "layer-fresh".into(), new_color: Some("#aa0000".into()) }),
        CadMutation::ChangeLayerMaterial(semio_s_artifact_cad_cad_mut_layers::change_layer_material::ChangeLayerMaterial { layer_id: "layer-fresh".into(), new_material: Some("concrete".into()) }),
        CadMutation::CreateNode(CreateNode { node: semio_s_artifact_cad_cad_model::snapshot::CadNode { id: "node-fresh".into(), label: "Root".into(), kind: "group".into() } , index: None }),
        CadMutation::DeleteNode(DeleteNode { node_id: "node-1".into() }),
        CadMutation::RenameNode(RenameNode { node_id: "node-1".into(), new_label: "Renamed".into() }),
        CadMutation::ChangeReferenceHidden(ChangeReferenceHidden { model_definition_id: "spatial.shape".into(), reference_id: "ref-1".into(), new_hidden: true }),
        CadMutation::ChangeReferenceLocked(ChangeReferenceLocked { model_definition_id: "spatial.shape".into(), reference_id: "ref-1".into(), new_locked: false }),
        CadMutation::ChangeReferenceWidth(ChangeReferenceWidth { model_definition_id: "spatial.shape".into(), reference_id: "ref-1".into(), new_width_world: 12.0 }),
        CadMutation::MoveReference(MoveReference { model_definition_id: "spatial.shape".into(), reference_id: "ref-1".into(), new_origin: [1.0, 1.0, 1.0] }),
        CadMutation::ReplaceReferenceMedia(ReplaceReferenceMedia {
            model_definition_id: "spatial.shape".into(),
            reference_id: "ref-1".into(),
            new_source_url: "https://example.test/other.png".into(),
            new_media_kind: "image".into(),
            new_orientation: None,
            new_scale: Some(2.0),
            new_opacity: Some(0.5),
        }),
        CadMutation::ReplaceReferences(ReplaceReferences { model_definition_id: "spatial.shape".into(), references: vec![sample_reference()] }),
    ]
}

#[semio_framework_async_macros::async_test]
async fn inverse_inverts_every_variant_against_a_populated_scene() {
    let base = sample_scene();
    for op in every_mutation() {
        let forward = protocol::apply_diff_cold(op.diff(&base).diff(), &base).expect("valid mutation diff");
        let mut restored = forward.clone();
        for inverse in op.inverse(&base).expect("valid retained mutation inverse fixture") {
            restored = protocol::apply_diff_cold(inverse.diff(&restored).diff(), &restored).expect("valid inverse mutation diff");
        }
        assert_eq!(restored, base, "inverse must restore the base scene for {op:?}");
    }
}

#[semio_framework_async_macros::async_test]
async fn every_variant_registers_an_approved_semantic_descriptor() {
    for op in every_mutation() {
        let descriptor = protocol::SemanticMutation::semantics(&op);
        assert!(protocol::is_approved_verb(descriptor.verb), "unapproved verb {:?} on {op:?}", descriptor.verb);
    }
    assert_eq!(<CadMutation as protocol::SemanticMutation<CadSnapshot>>::kinds().len(), every_mutation().len(), "kinds() must register exactly one descriptor per dispatch variant");
}

//#region 🧪️MutationLaws
/// ⚖️ Shared law helpers from `🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🧪️test/🦀️kit.rs`
/// (reachable here as `store::os_spr::protocol_laws`, the same `semio_os_kernel` alias every
/// other law/round-trip assertion in this crate already goes through), exercised against the
/// three most structurally distinct new variants: a fixed-slot create/delete pair
/// (`create-shape-model`), a Vec-collection create/delete pair (`create-drawing`), and a
/// nested-address scalar setter (`change-reference-hidden`) carried over unchanged.
#[semio_framework_async_macros::async_test]
async fn create_shape_model_satisfies_the_inverse_and_absorb_laws() {
    let base = sample_scene();
    let sample = sample_model_child("law-model-1");
    let mutation = CadMutation::CreateShapeModel(CreateShapeModel { child_id: sample.child_id.clone(), target: sample.target.clone() });
    store::os_spr::protocol_laws::assert_mutation_inverse_law(&base, &mutation).await;
    let d1 = mutation.diff(&base).diff().clone();
    let d2 = CadMutation::DeleteShapeModel(DeleteShapeModel {}).diff(&base).diff().clone();
    store::os_spr::protocol_laws::assert_mutation_diff_absorb_law(&base, d1, d2).await;
}

#[semio_framework_async_macros::async_test]
async fn create_drawing_satisfies_the_inverse_and_absorb_laws() {
    let base = sample_scene();
    let mutation = CadMutation::CreateDrawing(CreateDrawing { child_id: "drawing-law-1".into(), target: semio_framework_artifact_reference::ArtifactRef { artifact_id:"drawing-law-1".into(), dialect:semio_framework_artifact_reference::ArtifactDialect {artifact_kind:"s.stdio.semio".into(),standard:"v1".into(),subset:"drawing".into()} } , index: None });
    store::os_spr::protocol_laws::assert_mutation_inverse_law(&base, &mutation).await;
    let d1 = mutation.diff(&base).diff().clone();
    let d2 = CadMutation::DeleteDrawing(DeleteDrawing { child_id: "drawing-law-1".into() }).diff(&base).diff().clone();
    store::os_spr::protocol_laws::assert_mutation_diff_absorb_law(&base, d1, d2).await;
}

#[semio_framework_async_macros::async_test]
async fn change_reference_hidden_satisfies_the_inverse_and_absorb_laws() {
    let base = sample_scene();
    let mutation = CadMutation::ChangeReferenceHidden(ChangeReferenceHidden { model_definition_id: "spatial.shape".into(), reference_id: "ref-1".into(), new_hidden: true });
    store::os_spr::protocol_laws::assert_mutation_inverse_law(&base, &mutation).await;
    let d1 = mutation.diff(&base).diff().clone();
    let d2 = CadMutation::ChangeReferenceLocked(ChangeReferenceLocked { model_definition_id: "spatial.shape".into(), reference_id: "ref-1".into(), new_locked: false }).diff(&base).diff().clone();
    store::os_spr::protocol_laws::assert_mutation_diff_absorb_law(&base, d1, d2).await;
}
//#endregion 🧪️MutationLaws

//#region 🧪️OutcomeLaws
/// ⚖️ `📋️contract-freeze.md` §C2 laws, per verb family: `assert_missing_target_is_error`/
/// `assert_fatal_never_applies` below, `assert_outcome_policy_matrix` cases further down (delete
/// node/drawing, rename, change, create node/drawing).
#[semio_framework_async_macros::async_test]
async fn delete_missing_node_is_a_target_missing_error() {
    let base = sample_scene();
    store::os_spr::protocol_laws::assert_missing_target_is_error(&base, &CadMutation::DeleteNode(DeleteNode { node_id: "does-not-exist".into() })).await;
}

#[semio_framework_async_macros::async_test]
async fn rename_missing_node_is_a_target_missing_error() {
    let base = sample_scene();
    store::os_spr::protocol_laws::assert_missing_target_is_error(&base, &CadMutation::RenameNode(RenameNode { node_id: "does-not-exist".into(), new_label: "New".into() })).await;
}

#[semio_framework_async_macros::async_test]
async fn change_hidden_on_missing_reference_is_a_target_missing_error() {
    let base = sample_scene();
    store::os_spr::protocol_laws::assert_missing_target_is_error(&base, &CadMutation::ChangeReferenceHidden(ChangeReferenceHidden { model_definition_id: "spatial.shape".into(), reference_id: "does-not-exist".into(), new_hidden: true })).await;
}

#[semio_framework_async_macros::async_test]
async fn create_node_duplicate_id_never_applies() {
    let base = sample_scene();
    let duplicate = CadMutation::CreateNode(CreateNode { node: semio_s_artifact_cad_cad_model::snapshot::CadNode { id: "node-1".into(), label: "Dup".into(), kind: "group".into() } , index: None });
    store::os_spr::protocol_laws::assert_fatal_never_applies(&duplicate.diff(&base)).await;
}

#[semio_framework_async_macros::async_test]
async fn delete_missing_drawing_is_a_target_missing_error() {
    let base = sample_scene();
    store::os_spr::protocol_laws::assert_missing_target_is_error(&base, &CadMutation::DeleteDrawing(DeleteDrawing { child_id: "does-not-exist".into() })).await;
}

#[semio_framework_async_macros::async_test]
async fn create_drawing_duplicate_id_never_applies() {
    let sample = sample_model_child("dup-drawing-1");
    let mut base = sample_scene();
    base = protocol::apply_diff_cold(CadMutation::CreateDrawing(CreateDrawing { child_id: "drawing-dup".into(), target: sample.target.clone() , index: None }).diff(&base).diff(), &base).expect("valid mutation diff");
    let duplicate = CadMutation::CreateDrawing(CreateDrawing { child_id: "drawing-dup".into(), target: sample.target.clone() , index: None });
    store::os_spr::protocol_laws::assert_fatal_never_applies(&duplicate.diff(&base)).await;
}

#[semio_framework_async_macros::async_test]
async fn delete_node_outcome_obeys_the_policy_matrix() {
    let base = sample_scene();
    store::os_spr::protocol_laws::assert_outcome_policy_matrix(&base, &CadMutation::DeleteNode(DeleteNode { node_id: "node-1".into() })).await;
}

#[semio_framework_async_macros::async_test]
async fn rename_node_outcome_obeys_the_policy_matrix() {
    let base = sample_scene();
    store::os_spr::protocol_laws::assert_outcome_policy_matrix(&base, &CadMutation::RenameNode(RenameNode { node_id: "node-1".into(), new_label: "Renamed".into() })).await;
}

#[semio_framework_async_macros::async_test]
async fn change_reference_hidden_outcome_obeys_the_policy_matrix() {
    let base = sample_scene();
    store::os_spr::protocol_laws::assert_outcome_policy_matrix(&base, &CadMutation::ChangeReferenceHidden(ChangeReferenceHidden { model_definition_id: "spatial.shape".into(), reference_id: "ref-1".into(), new_hidden: true })).await;
}

#[semio_framework_async_macros::async_test]
async fn create_node_outcome_obeys_the_policy_matrix() {
    let base = sample_scene();
    store::os_spr::protocol_laws::assert_outcome_policy_matrix(&base, &CadMutation::CreateNode(CreateNode { node: semio_s_artifact_cad_cad_model::snapshot::CadNode { id: "node-fresh".into(), label: "Root".into(), kind: "group".into() } , index: None })).await;
}

#[semio_framework_async_macros::async_test]
async fn delete_drawing_outcome_obeys_the_policy_matrix() {
    let sample = sample_model_child("law-drawing-2");
    let mut base = sample_scene();
    base = protocol::apply_diff_cold(CadMutation::CreateDrawing(CreateDrawing { child_id: "cad-drawing-2".into(), target: sample.target.clone() , index: None }).diff(&base).diff(), &base).expect("valid mutation diff");
    store::os_spr::protocol_laws::assert_outcome_policy_matrix(&base, &CadMutation::DeleteDrawing(DeleteDrawing { child_id: "cad-drawing-2".into() })).await;
}

#[semio_framework_async_macros::async_test]
async fn create_drawing_outcome_obeys_the_policy_matrix() {
    let base = sample_scene();
    let sample = sample_model_child("law-drawing-3");
    store::os_spr::protocol_laws::assert_outcome_policy_matrix(&base, &CadMutation::CreateDrawing(CreateDrawing { child_id: "cad-drawing-3".into(), target: sample.target.clone() , index: None })).await;
}
//#endregion 🧪️OutcomeLaws
//#region 🧪️KindsCatalog
/// 🏷️ [`KINDS`] must name every declared variant, in the exact order and spelling
/// `#[derive(dsl::Mutations)]` assigns, and every entry must also appear in the committed oracle
/// manifest's catalog — the framework never parses Rust, so this is the only thing that keeps
/// the declared vocabulary and the measured one from drifting apart.
#[test]
fn kinds_match_the_enum_and_the_catalog() {
    let descriptors = <CadMutation as protocol::SemanticMutation<CadSnapshot>>::kinds();
    assert_eq!(KINDS.len(), descriptors.len(), "KINDS must name exactly one entry per declared CadMutation variant");
    for (kind, descriptor) in KINDS.iter().zip(descriptors.iter()) {
        assert_eq!(*kind, descriptor.kind, "KINDS must match #[derive(dsl::Mutations)]'s own declaration order and spelling");
    }
    let manifest = std::fs::read_to_string(fixture_path!("../../../../🔮️oracles/🔣️.json")).expect("../../../../🔮️oracles/🔣️.json").leak();
    for kind in KINDS {
        assert!(manifest.contains(&format!("\"{kind}\"")), "KINDS entry {kind:?} must also appear in the committed oracle manifest's catalog");
    }
}
//#endregion 🧪️KindsCatalog

/// ⚖️ Ordered-collection law on a MIDDLE row: deleting the middle node or drawing inverts to an insert at its original index,
/// the concrete inverse sums to exactly the negative diff, and an explicit-index insert lands where it says.
#[semio_framework_async_macros::async_test]
async fn deleting_a_middle_row_inverts_at_its_original_index() {
    let mut base = sample_scene();
    for id in ["node-a", "node-b", "node-c"] {
        base.nodes.push(semio_s_artifact_cad_cad_model::snapshot::CadNode { id: id.into(), label: id.into(), kind: "group".into() });
    }
    let mut target = sample_model_child("middle-drawing").target;
    target.dialect.subset = "drawing".into();
    for id in ["drawing-a", "drawing-b", "drawing-c"] {
        base.drawings.push(semio_s_artifact_cad_cad_model::snapshot::cad_drawing_child(id, &target).expect("drawing child"));
    }
    let delete_node = CadMutation::DeleteNode(DeleteNode { node_id: "node-b".into() });
    let position = base.nodes.iter().position(|node| node.id == "node-b").expect("middle node");
    assert!(matches!(delete_node.inverse(&base).expect("inverse").as_slice(), [CadMutation::CreateNode(CreateNode { index: Some(index), .. })] if *index as usize == position));
    protocol::os_spr::protocol_laws::assert_mutation_inverse_sum_law(&delete_node, &base).await;
    let delete_drawing = CadMutation::DeleteDrawing(DeleteDrawing { child_id: "drawing-b".into() });
    let position = base.drawings.iter().position(|drawing| drawing.child_id == "drawing-b").expect("middle drawing");
    assert!(matches!(delete_drawing.inverse(&base).expect("inverse").as_slice(), [CadMutation::CreateDrawing(CreateDrawing { index: Some(index), .. })] if *index as usize == position));
    protocol::os_spr::protocol_laws::assert_mutation_inverse_sum_law(&delete_drawing, &base).await;
    let insert = CadMutation::CreateNode(CreateNode { node: semio_s_artifact_cad_cad_model::snapshot::CadNode { id: "node-first".into(), label: "First".into(), kind: "group".into() }, index: Some(0) });
    let after = protocol::apply_diff_cold(insert.diff(&base).diff(), &base).expect("insert applies");
    assert_eq!(after.nodes[0].id, "node-first");
    protocol::os_spr::protocol_laws::assert_mutation_inverse_sum_law(&insert, &base).await;
}

//#region 🧪️HubEnvelopeFixture
/// 📨️ The language-agnostic hub fixture of real CAD mutation envelopes: forward `CreateShapeModel` and `MoveReference`, then their inverses, as exact operation bytes plus the snapshot hash after every step.
/// [shared fixture](../../../../../../../../../../../🌎️hub/🧪️tests/🧫️fixtures/📐️cad-mutation-envelopes-v1/🔣️.json)
fn hub_fixture_path() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../../../../../../../../../../🌎️hub/🧪️tests/🧫️fixtures/📐️cad-mutation-envelopes-v1/🔣️.json")
}

const BASE64_ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

fn base64_encode(bytes: &[u8]) -> String {
    let mut text = String::new();
    for chunk in bytes.chunks(3) {
        let word = (u32::from(chunk[0]) << 16) | (u32::from(*chunk.get(1).unwrap_or(&0)) << 8) | u32::from(*chunk.get(2).unwrap_or(&0));
        for (index, shift) in [18, 12, 6, 0].into_iter().enumerate() {
            if index <= chunk.len() { text.push(BASE64_ALPHABET[((word >> shift) & 63) as usize] as char) } else { text.push('=') }
        }
    }
    text
}

fn base64_decode(text: &str) -> Vec<u8> {
    let mut bytes = Vec::new();
    let mut word = 0_u32;
    let mut bits = 0_u32;
    for symbol in text.bytes().filter(|symbol| *symbol != b'=') {
        word = (word << 6) | BASE64_ALPHABET.iter().position(|candidate| *candidate == symbol).expect("base64 symbol") as u32;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            bytes.push((word >> bits) as u8);
            word &= (1 << bits) - 1;
        }
    }
    bytes
}

fn snapshot_json(snapshot: &semio_s_artifact_cad_cad_model::snapshot::CadSnapshot) -> String {
    semio_framework_pack_json::to_json_string(snapshot)
}

fn sha256_hex(text: &str) -> String {
    semio_framework_hash::Sha256::digest(text.as_bytes()).iter().map(|byte| format!("{byte:02x}")).collect()
}

fn apply(op: &CadMutation, base: &semio_s_artifact_cad_cad_model::snapshot::CadSnapshot) -> semio_s_artifact_cad_cad_model::snapshot::CadSnapshot {
    protocol::apply_diff_cold(op.diff(base).diff(), base).expect("fixture mutation applies")
}

fn build_hub_fixture() -> serde_json::Value {
    use protocol::OpBinary;
    let base = sample_scene();
    let child = sample_model_child("fresh-model-1");
    let forward = [
        ("create-shape-model", CadMutation::CreateShapeModel(CreateShapeModel { child_id: child.child_id.clone(), target: child.target.clone() })),
        ("move-reference", CadMutation::MoveReference(MoveReference { model_definition_id: "spatial.shape".into(), reference_id: "ref-1".into(), new_origin: [3.0, 2.0, 1.0] })),
    ];
    let mut steps: Vec<(String, &str, CadMutation)> = Vec::new();
    let mut state = base.clone();
    let mut inverses = Vec::new();
    for (kind, op) in &forward {
        inverses.push(op.inverse(&state).expect("fixture inverse"));
        steps.push((format!("forward-{kind}"), *kind, op.clone()));
        state = apply(op, &state);
    }
    for (index, ops) in inverses.iter().enumerate().rev() {
        for op in ops {
            steps.push((format!("inverse-{}", forward[index].0), forward[index].0, op.clone()));
        }
    }
    let mut state = base.clone();
    let mut envelopes = Vec::new();
    for (index, (role, _kind, op)) in steps.iter().enumerate() {
        let before = state.clone();
        let inverse_payload = protocol::encode_ops_vec(&op.inverse(&before).expect("step inverse").iter().map(|inverse| inverse.encode_op().expect("encode inverse op")).collect::<Vec<_>>());
        state = apply(op, &before);
        let mutation_json = serde_json::from_str::<serde_json::Value>(&semio_framework_pack_json::to_json_string(op)).expect("mutation json");
        envelopes.push(serde_json::json!({
            "mutationId": format!("cad-envelope-{}", index + 1),
            "role": role,
            "kind": mutation_json["mutation"].clone(),
            "mutation": mutation_json,
            "diffSchema": "cad.cad.operation",
            "diffBase64": base64_encode(&op.encode_op().expect("encode op")),
            "inverseSchema": "cad.cad.operation.inverse",
            "inverseBase64": base64_encode(&inverse_payload),
            "snapshotSha256After": sha256_hex(&snapshot_json(&state)),
        }));
    }
    serde_json::json!({
        "schema": "semio.hub.cad-mutation-envelopes/v1",
        "version": 1,
        "documentSchema": "cad.cad",
        "baseSnapshot": serde_json::from_str::<serde_json::Value>(&snapshot_json(&base)).expect("base json"),
        "baseSnapshotSha256": sha256_hex(&snapshot_json(&base)),
        "envelopes": envelopes,
        "afterForwardSha256": envelopes_hash_after(&envelopes, forward.len()),
        "finalSha256": sha256_hex(&snapshot_json(&base)),
    })
}

fn envelopes_hash_after(envelopes: &[serde_json::Value], count: usize) -> String {
    envelopes[count - 1]["snapshotSha256After"].as_str().expect("step hash").to_string()
}

/// 🔒️ The committed fixture equals what this crate generates; `SEMIO_FIXTURE_REGENERATE=1` rewrites it, `=print` fails with the rendered text (for runs on a snapshot lane).
#[test]
fn the_hub_envelope_fixture_has_no_drift() {
    let generated = build_hub_fixture();
    let path = hub_fixture_path();
    let rendered = serde_json::to_string_pretty(&generated).expect("fixture json") + "\n";
    if std::env::var("SEMIO_FIXTURE_REGENERATE").as_deref() == Ok("print") {
        panic!("FIXTURE-BEGIN\n{rendered}FIXTURE-END");
    }
    if std::env::var("SEMIO_FIXTURE_REGENERATE").as_deref() == Ok("1") {
        std::fs::create_dir_all(path.parent().expect("fixture folder")).expect("create fixture folder");
        std::fs::write(&path, &rendered).expect("write fixture");
    }
    let Ok(text) = std::fs::read_to_string(&path) else { panic!("FIXTURE-BEGIN\n{rendered}FIXTURE-END") };
    let committed: serde_json::Value = serde_json::from_str(&text).expect("committed fixture json");
    assert_eq!(committed, generated, "hub fixture drifted; regenerate with SEMIO_FIXTURE_REGENERATE=1");
}

/// 🔀️ Two replicas replay the exact fixture bytes, one of them across a drop, and hold the same snapshot hash after every step.
#[test]
fn two_replicas_replay_the_fixture_bytes_to_the_same_snapshot_hash() {
    use protocol::OpBinary;
    let fixture: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(hub_fixture_path()).expect("committed hub fixture")).expect("fixture json");
    let base = sample_scene();
    assert_eq!(sha256_hex(&snapshot_json(&base)), fixture["baseSnapshotSha256"].as_str().expect("base hash"));
    let rows = fixture["envelopes"].as_array().expect("envelopes");
    let ops: Vec<CadMutation> = rows.iter().map(|row| CadMutation::decode_op(&base64_decode(row["diffBase64"].as_str().expect("diff"))).expect("operation bytes decode")).collect();
    let mut replica_a = base.clone();
    let mut replica_b = base.clone();
    let drop_after = 1;
    for (index, op) in ops.iter().enumerate() {
        replica_a = apply(op, &replica_a);
        assert_eq!(sha256_hex(&snapshot_json(&replica_a)), rows[index]["snapshotSha256After"].as_str().expect("step hash"), "replica A step {index}");
        if index < drop_after {
            replica_b = apply(op, &replica_b);
        }
    }
    assert_ne!(sha256_hex(&snapshot_json(&replica_b)), fixture["finalSha256"].as_str().expect("final"), "B is behind while disconnected");
    for op in &ops[drop_after..] {
        replica_b = apply(op, &replica_b);
    }
    assert_eq!(snapshot_json(&replica_a), snapshot_json(&replica_b), "replicas converge after the catch-up");
    assert_eq!(sha256_hex(&snapshot_json(&replica_b)), fixture["finalSha256"].as_str().expect("final"));
    assert_eq!(sha256_hex(&snapshot_json(&replica_b)), fixture["baseSnapshotSha256"].as_str().expect("base"), "the inverses restore the base");
    let after_forward = fixture["afterForwardSha256"].as_str().expect("after forward");
    assert!(rows.iter().any(|row| row["snapshotSha256After"].as_str() == Some(after_forward)));
    let base_hash = fixture["baseSnapshotSha256"].as_str().expect("base");
    assert_ne!(after_forward, base_hash, "the forward envelopes change the snapshot");
    let step_hashes: Vec<&str> = rows.iter().map(|row| row["snapshotSha256After"].as_str().expect("step hash")).collect();
    assert_ne!(step_hashes[0], base_hash, "CreateShapeModel changes the snapshot");
    assert_ne!(step_hashes[1], step_hashes[0], "MoveReference changes the snapshot");
    assert_eq!(step_hashes[2], step_hashes[0], "the inverse move restores the created state");
}
//#endregion 🧪️HubEnvelopeFixture
