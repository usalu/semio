use semio_framework_test_fixtures::fixture_path;
use semio_s_artifact_lowpoly_lowpoly_model::standards::v1::subsets::any::io::text::snapshot::default_snapshot;
use super::*;
use semio_s_artifact_lowpoly_lowpoly_model::{snapshot::LowpolyObject, snapshot::LowpolySnapshot};
use protocol::{ColdMutation, Mutation};

fn tiny_object(id: &str, name: &str) -> LowpolyObject {
    let mesh = default_snapshot().objects[0].mesh.clone();
    LowpolyObject { texture_size: None, mesh_state:None, id: id.into(), name: name.into(), transform: Default::default(), smooth_shading: false, mesh, paint_layers: Vec::new(), mesh_content: String::new() }
}

//#region ⚖️SemanticLaws
/// ⚖️ `assert_mutation_inverse_law`/`assert_mutation_diff_absorb_law` (`protocol::os_spr::protocol_laws`,
/// reachable via this crate's existing `semio-os-kernel` dependency — no new Cargo
/// dependency needed) against an id-keyed create/delete pair and a scalar rename.
#[semio_framework_async_macros::async_test]
async fn create_object_obeys_the_inverse_and_absorb_laws() {
    let base = default_snapshot();
    let create = LowpolyMutation::CreateObject(semio_s_artifact_lowpoly_lowpoly_mut_objects::create_object::CreateObject { index: base.objects.len(), object: tiny_object("obj-99", "Extra") });
    protocol::os_spr::protocol_laws::assert_mutation_inverse_law(&base, &create).await;
    protocol::os_spr::protocol_laws::assert_mutation_inverse_sum_law(&create, &base).await;
    let d1 = create.diff(&base).into_parts().0;
    let after = protocol::apply_diff_cold(&d1, &base).expect("valid mutation diff");
    let d2 = LowpolyMutation::RenameObject(semio_s_artifact_lowpoly_lowpoly_mut_objects::rename_object::RenameObject { id: "obj-99".into(), new_name: "Renamed".into() }).diff(&after).into_parts().0;
    protocol::os_spr::protocol_laws::assert_mutation_diff_absorb_law(&base, d1, d2).await;
}

#[semio_framework_async_macros::async_test]
async fn delete_object_of_a_missing_id_has_an_empty_inverse() {
    let base = default_snapshot();
    let delete = LowpolyMutation::DeleteObject(semio_s_artifact_lowpoly_lowpoly_mut_objects::delete_object::DeleteObject { id: "nope".into() });
    assert!(delete.inverse(&base).expect("valid retained mutation inverse fixture").is_empty(), "deleting an absent id has nothing to undo");
}

#[semio_framework_async_macros::async_test]
async fn move_object_obeys_the_inverse_law() {
    let base = default_snapshot();
    let id = base.objects[0].id.clone();
    let mutation = LowpolyMutation::MoveObject(semio_s_artifact_lowpoly_lowpoly_mut_objects::move_object::MoveObject { id, new_position: [4.0, 5.0, 6.0] });
    protocol::os_spr::protocol_laws::assert_mutation_inverse_law(&base, &mutation).await;
    protocol::os_spr::protocol_laws::assert_mutation_inverse_sum_law(&mutation, &base).await;
}
//#endregion ⚖️SemanticLaws

//#region 🔖️OutcomeLaws
/// ✅️ 26/08/16 MUTATION-OUTCOMES-MERGE-POLICIES-AND-FIRST-CLASS-CONFLICTS §C2 laws — one per
/// representative verb family: [`every_kind_folds_as_a_warned_no_op_when_its_target_is_gone_or_changed`] and `assert_fatal_never_applies`, `assert_outcome_policy_matrix` below (create, delete, move, rename).
#[semio_framework_async_macros::async_test]
async fn create_object_duplicate_id_is_fatal_and_never_applies() {
    let base = default_snapshot();
    let existing_id = base.objects[0].id.clone();
    let mutation = LowpolyMutation::CreateObject(semio_s_artifact_lowpoly_lowpoly_mut_objects::create_object::CreateObject { index: 0, object: tiny_object(&existing_id, "Dup") });
    let outcome = mutation.diff(&base);
    assert_eq!(outcome.worst_level(), Some(semio_framework_diagnostic::Severity::Fatal));
    protocol::os_spr::protocol_laws::assert_fatal_never_applies(&outcome).await;
}

#[semio_framework_async_macros::async_test]
async fn create_object_outcome_obeys_the_policy_matrix() {
    let base = default_snapshot();
    let mutation = LowpolyMutation::CreateObject(semio_s_artifact_lowpoly_lowpoly_mut_objects::create_object::CreateObject { index: base.objects.len(), object: tiny_object("obj-99", "Extra") });
    protocol::os_spr::protocol_laws::assert_outcome_policy_matrix(&base, &mutation).await;
}

#[semio_framework_async_macros::async_test]
async fn delete_object_outcome_obeys_the_policy_matrix() {
    let base = default_snapshot();
    let existing_id = base.objects[0].id.clone();
    let mutation = LowpolyMutation::DeleteObject(semio_s_artifact_lowpoly_lowpoly_mut_objects::delete_object::DeleteObject { id: existing_id });
    protocol::os_spr::protocol_laws::assert_outcome_policy_matrix(&base, &mutation).await;
}

#[semio_framework_async_macros::async_test]
async fn move_object_outcome_obeys_the_policy_matrix() {
    let base = default_snapshot();
    let id = base.objects[0].id.clone();
    let mutation = LowpolyMutation::MoveObject(semio_s_artifact_lowpoly_lowpoly_mut_objects::move_object::MoveObject { id, new_position: [4.0, 5.0, 6.0] });
    protocol::os_spr::protocol_laws::assert_outcome_policy_matrix(&base, &mutation).await;
}

#[semio_framework_async_macros::async_test]
async fn rename_object_outcome_obeys_the_policy_matrix() {
    let base = default_snapshot();
    let id = base.objects[0].id.clone();
    let mutation = LowpolyMutation::RenameObject(semio_s_artifact_lowpoly_lowpoly_mut_objects::rename_object::RenameObject { id, new_name: "Renamed".into() });
    protocol::os_spr::protocol_laws::assert_outcome_policy_matrix(&base, &mutation).await;
}
//#endregion 🔖️OutcomeLaws

//#region 👻️NoOpFolds
/// ⚖️ LAW over every mutation kind (`🧫️fixtures/👻️no-op-folds`): a leaf whose target is gone, or whose mesh changed since it
/// was made, folds as one warning with an empty diff and an empty inverse, never as an error. An error would drop the edit on
/// the replica that receives it late and keep it on its author's. A new kind fails here until the fixture names it.
#[semio_framework_async_macros::async_test]
async fn every_kind_folds_as_a_warned_no_op_when_its_target_is_gone_or_changed() {
    let fixture: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(fixture_path!("../../../../🧪️tests/🧫️fixtures/👻️no-op-folds/🔣️.json")).expect("the no-op fold cases")).expect("the no-op fold cases parse");
    let base: LowpolySnapshot = fixture_json_decode(&std::fs::read_to_string(fixture_path!("../../../../🧪️tests/🧫️fixtures/🧬️mutations/🚚️move-selection/🚚️moves/📸️snapshot/⬅️before/🔣️.json")).expect("the base document"));
    let state = base.objects[0].mesh_state.as_ref().expect("the base object carries a mesh");
    assert_eq!(semio_s_artifact_lowpoly_lowpoly_model::snapshot::mesh_topology_id(state), fixture["topology"].as_str().expect("topology"), "the topology identity agrees with the independent implementation");
    let cases = fixture["cases"].as_array().expect("cases");
    let named: std::collections::BTreeSet<&str> = cases.iter().map(|case| case["kind"].as_str().expect("kind")).chain(fixture["creators"].as_array().expect("creators").iter().filter_map(|kind| kind.as_str())).collect();
    for kind in KINDS {
        assert!(named.contains(kind), "{kind:?} has no case in the no-op fold fixture: state what it does when its target is gone");
    }
    for case in cases {
        let at = format!("{} {}", case["kind"].as_str().expect("kind"), case["name"].as_str().expect("name"));
        let mutation: LowpolyMutation = fixture_json_decode(&case["mutation"].to_string());
        let outcome = <LowpolyMutation as ColdMutation<LowpolySnapshot>>::diff(&mutation, &base);
        let raised: Vec<(String, semio_framework_diagnostic::Severity)> = outcome.messages().iter().map(|message| (message.code.0.to_string(), message.level)).collect();
        assert_eq!(raised, vec![(case["code"].as_str().expect("code").to_string(), semio_framework_diagnostic::Severity::Warning)], "{at}");
        assert_eq!(outcome.diff(), &LowpolyDiff::default(), "{at}: a folded leaf changes nothing");
        assert!(mutation.inverse(&base).expect("inverse").is_empty(), "{at}: a folded leaf has nothing to undo");
    }
}
//#endregion 👻️NoOpFolds

//#region 🧪️KindsCatalog
/// 🏷️ [`KINDS`] must name every declared variant, in the exact order and spelling
/// `#[derive(dsl::Mutations)]` assigns, and every entry must also appear in the committed oracle
/// manifest's catalog — the framework never parses Rust, so this is the only thing that keeps the
/// declared vocabulary and the measured one from drifting apart.
#[test]
fn kinds_match_the_enum_and_the_catalog() {
    let descriptors = <LowpolyMutation as protocol::SemanticMutation<LowpolySnapshot>>::kinds();
    assert_eq!(KINDS.len(), descriptors.len(), "KINDS must name exactly one entry per declared LowpolyMutation variant");
    for (kind, descriptor) in KINDS.iter().zip(descriptors.iter()) {
        assert_eq!(*kind, descriptor.kind, "KINDS must match #[derive(dsl::Mutations)]'s own declaration order and spelling");
    }
    let manifest = std::fs::read_to_string(fixture_path!("../../../../🔮️oracles/🔣️.json")).expect("../../../../🔮️oracles/🔣️.json").leak();
    for kind in KINDS {
        assert!(manifest.contains(&format!("\"{kind}\"")), "KINDS entry {kind:?} must also appear in the committed oracle manifest's catalog");
    }
}
//#endregion 🧪️KindsCatalog

//#region 🔄TestInputresh
fn fixture_json_encode<T: semio_framework_value::ToValue>(value: &T) -> String {
    serde_json::to_string_pretty(&Into::<serde_json::Value>::into(semio_s_artifact_lowpoly_lowpoly_model::standards::v1::subsets::any::io::text::lowpoly_json_value(value))).expect("fixture json encode") + "\n"
}

fn fixture_json_decode<T: semio_framework_value::FromValue>(text: &str) -> T {
    semio_s_artifact_lowpoly_lowpoly_model::standards::v1::subsets::any::io::text::lowpoly_json_decode(text).expect("fixture json decodes")
}

/// 🔄️ Re-encodes every committed mutation quintet under `🧫️fixtures/🧬️mutations` when
/// `REFRESH_LOWPOLY_MUTATION_FIXTURES=1`.
#[test]
fn refresh_lowpoly_mutation_fixtures_when_requested() {
    if std::env::var("REFRESH_LOWPOLY_MUTATION_FIXTURES").ok().as_deref() != Some("1") {
        return;
    }
    use std::path::{Path, PathBuf};
    let root = fixture_path!("../../../../🧪️tests/🧫️fixtures/🧬️mutations");
    fn collect_cases(dir: &Path, cases: &mut Vec<PathBuf>) {
        for entry in std::fs::read_dir(dir).expect("read fixtures dir") {
            let path = entry.expect("fixture dir entry").path();
            if !path.is_dir() {
                continue;
            }
            if path.join("🦠️mutation/🔣️.json").is_file() {
                cases.push(path);
            } else {
                collect_cases(&path, cases);
            }
        }
    }
    let mut cases = Vec::new();
    collect_cases(&root, &mut cases);
    for case in cases {
        let before_path = case.join("📸️snapshot/⬅️before/🔣️.json");
        let after_path = case.join("📸️snapshot/➡️after/🔣️.json");
        let mutation_path = case.join("🦠️mutation/🔣️.json");
        let diff_path = case.join("🔺️diff/🔣️.json");
        let before: LowpolySnapshot = fixture_json_decode(&std::fs::read_to_string(&before_path).expect("read before"));
        let mutation: LowpolyMutation = fixture_json_decode(&std::fs::read_to_string(&mutation_path).expect("read mutation"));
        std::fs::write(&before_path, fixture_json_encode(&before)).expect("write before");
        std::fs::write(&mutation_path, fixture_json_encode(&mutation)).expect("write mutation");
        let (after, _) = protocol::apply_mutation(&before, &mutation).expect("apply mutation");
        std::fs::write(&after_path, fixture_json_encode(&after)).expect("write after");
        let raised = <LowpolyMutation as ColdMutation<LowpolySnapshot>>::diff(&mutation, &before);
        std::fs::write(&diff_path, fixture_json_encode(raised.diff())).expect("write diff");
    }
}
//#endregion 🔄TestInputresh

/// ⚖️ Every ordered-collection kind deletes, inserts or moves a MIDDLE row: the inverse restores the exact original index and the
/// inverse diffs sum to the negative of the forward diff.
#[semio_framework_async_macros::async_test]
async fn middle_row_edits_restore_their_original_index() {
    let mut base = default_snapshot();
    base.objects = ["a", "b", "c", "d"].map(|id| tiny_object(id, id)).to_vec();
    base.objects[1].paint_layers = ["x", "y", "z"].map(semio_s_artifact_lowpoly_lowpoly_model::snapshot::LowpolyPaintLayer::new).to_vec();
    let mutations = vec![
        LowpolyMutation::DeleteObject(semio_s_artifact_lowpoly_lowpoly_mut_objects::delete_object::DeleteObject { id: "b".into() }),
        LowpolyMutation::CreateObject(semio_s_artifact_lowpoly_lowpoly_mut_objects::create_object::CreateObject { index: 2, object: tiny_object("n", "New") }),
        LowpolyMutation::ReorderObjects(semio_s_artifact_lowpoly_lowpoly_mut_objects::reorder_objects::ReorderObjects { id: "b".into(), to_index: 3 }),
        LowpolyMutation::ReorderObjects(semio_s_artifact_lowpoly_lowpoly_mut_objects::reorder_objects::ReorderObjects { id: "c".into(), to_index: 0 }),
        LowpolyMutation::RemovePaintLayer(semio_s_artifact_lowpoly_lowpoly_mut_paint::remove_paint_layer::RemovePaintLayer { layer_id: None, object_id: "b".into(), index: 1 }),
        LowpolyMutation::InsertPaintLayer(semio_s_artifact_lowpoly_lowpoly_mut_paint::insert_paint_layer::InsertPaintLayer { object_id: "b".into(), index: 1, layer: semio_s_artifact_lowpoly_lowpoly_model::snapshot::LowpolyPaintLayer::new("new") }),
    ];
    for mutation in mutations {
        protocol::os_spr::protocol_laws::assert_mutation_inverse_law(&base, &mutation).await;
        protocol::os_spr::protocol_laws::assert_mutation_inverse_sum_law(&mutation, &base).await;
    }
}
