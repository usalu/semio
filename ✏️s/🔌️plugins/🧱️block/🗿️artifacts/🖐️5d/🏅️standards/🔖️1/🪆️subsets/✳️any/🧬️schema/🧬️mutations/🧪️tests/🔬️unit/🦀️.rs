
use semio_s_artifact_block_5d_mutations::*;
use semio_s_artifact_block_5d_io::text::snapshot::empty_block5d_snapshot;
use semio_s_artifact_block_5d_model::{Block5dGripKind, Block5dGripTemplate};
use semio_s_plugin_block::{BlockAttribute, BlockAuthor, BlockCompatibilityRule, BlockRepresentation};
use protocol::ColdMutation;
use protocol::MutationDiff;
use semio_s_artifact_block_5d_mut_representations_2::add_representation_tag::add_representation_tag;
use semio_s_artifact_block_5d_mut_representations_2::add_representation_tag::add_representation_tag_at;
use semio_s_artifact_block_5d_mut_representations_2::change_representation_description::change_representation_description;
use semio_s_artifact_block_5d_mut_representations_2::change_representation_lod::change_representation_lod;
use semio_s_artifact_block_5d_mut_representations_2::remove_representation_tag::remove_representation_tag;
use semio_s_artifact_block_5d_mut_representations_2::rename_representation::rename_representation;
use protocol::SemanticMutation;
use semio_os_kernel::os_spr::protocol_laws::{assert_mutation_diff_absorb_law, assert_mutation_inverse_law, assert_mutation_inverse_sum_law};

fn round_trip(base: &Block5dSnapshot, mutation: &Block5dMutation) -> Block5dSnapshot {
    let forward = protocol::apply_diff_cold(mutation.diff(base).diff(), base).expect("valid mutation diff");
    let mut restored = forward.clone();
    let mut backward = mutation.inverse(base).expect("valid retained mutation inverse fixture");
    backward.reverse();
    for undo in &backward {
        restored = protocol::apply_diff_cold(undo.diff(&restored).diff(), &restored).expect("valid mutation diff");
    }
    assert_eq!(&restored, base, "inverse must restore the pre-mutation snapshot");
    forward
}

fn seeded_snapshot() -> Block5dSnapshot {
    let mut base = empty_block5d_snapshot();
    base.representations.push(BlockRepresentation {
        id: "r0".into(),
        name: "r0".into(),
        mesh_url: None,
        tags: vec!["lod0".into()],
        lod: None,
        description: String::new(),
        attributes: vec![BlockAttribute { key: "finish".into(), value: "matte".into(), definition: None }],
    });
    base.grip_kinds.push(Block5dGripKind { id: "gk0".into(), name: "gk0".into(), label: "GK0".into(), color: "#888".into(), default_rope_kind: "rope.link".into() });
    base.grips.push(Block5dGripTemplate { id: "g0".into(), grip_kind: "gk0".into(), angle: 0.0, radius_2d: 0.3, position: [0.0, 0.0, 0.0], direction: [0.0, 1.0, 0.0], radius_3d: 0.3 });
    base.compatibility.push(BlockCompatibilityRule { id: "c0".into(), source: "a".into(), target: "b".into(), bidirectional: true });
    base.attributes.push(BlockAttribute { key: "material".into(), value: "concrete".into(), definition: None });
    base.authors.push(BlockAuthor { id: "a0".into(), name: "Ada".into(), email: None });
    base
}

//#region 🔖️Behavior
#[semio_framework_async_macros::async_test]
async fn rename_and_change_part_kind_round_trip() {
    let base = empty_block5d_snapshot();
    let renamed = round_trip(&base, &rename_part_kind("Renamed".into()));
    assert_eq!(renamed.part_kind.name, "Renamed");
}

#[semio_framework_async_macros::async_test]
async fn update_part_2d_and_part_3d_round_trip() {
    let base = empty_block5d_snapshot();
    let after2d = round_trip(&base, &update_part_2d(Some("circle".into()), Some(0.4), None, None, Some("#fff".into()), None));
    assert_eq!(after2d.part_2d.shape.as_deref(), Some("circle"));
    let after3d = round_trip(&after2d, &update_part_3d(Some([0.0, 0.0, 0.0, 1.0]), Some([1.0, 1.0, 1.0])));
    assert_eq!(after3d.part_3d.orientation, Some([0.0, 0.0, 0.0, 1.0]));
}

#[semio_framework_async_macros::async_test]
async fn create_rename_tag_attribute_delete_representation_round_trip() {
    let base = empty_block5d_snapshot();
    let representation = BlockRepresentation { id: "r0".into(), name: "r0".into(), mesh_url: None, tags: Vec::new(), lod: None, description: String::new(), attributes: Vec::new() };
    let created = round_trip(&base, &create_representation(representation));
    assert_eq!(created.representations.len(), 1);
    let renamed = round_trip(&created, &rename_representation("r0".into(), "renamed".into()));
    assert_eq!(renamed.representations[0].name, "renamed");
    let tagged = round_trip(&renamed, &add_representation_tag("r0".into(), "lod0".into()));
    assert_eq!(tagged.representations[0].tags, vec!["lod0".to_string()]);
    let deleted = round_trip(&tagged, &delete_representation("r0".into()));
    assert!(deleted.representations.is_empty());
}

#[semio_framework_async_macros::async_test]
async fn create_rename_delete_grip_kind_round_trip() {
    let base = empty_block5d_snapshot();
    let grip_kind = Block5dGripKind { id: "gk0".into(), name: "gk0".into(), label: "GK0".into(), color: "#888".into(), default_rope_kind: "rope.link".into() };
    let created = round_trip(&base, &create_grip_kind(grip_kind));
    assert_eq!(created.grip_kinds.len(), 1);
    let renamed = round_trip(&created, &rename_grip_kind("gk0".into(), "renamed".into()));
    assert_eq!(renamed.grip_kinds[0].name, "renamed");
    let deleted = round_trip(&renamed, &delete_grip_kind("gk0".into()));
    assert!(deleted.grip_kinds.is_empty());
}

#[semio_framework_async_macros::async_test]
async fn create_move_resize_delete_grip_round_trip() {
    let base = seeded_snapshot();
    let grip = Block5dGripTemplate { id: "g1".into(), grip_kind: "gk0".into(), angle: 0.0, radius_2d: 0.2, position: [0.0, 0.0, 0.0], direction: [0.0, 1.0, 0.0], radius_3d: 0.2 };
    let created = round_trip(&base, &create_grip(grip));
    assert_eq!(created.grips.len(), 2);
    let moved2d = round_trip(&created, &move_grip_2d("g1".into(), 1.2, 0.5));
    assert_eq!(moved2d.grips.iter().find(|g| g.id == "g1").unwrap().angle, 1.2);
    let moved3d = round_trip(&moved2d, &move_grip_3d("g1".into(), [1.0, 2.0, 3.0], [1.0, 0.0, 0.0]));
    assert_eq!(moved3d.grips.iter().find(|g| g.id == "g1").unwrap().position, [1.0, 2.0, 3.0]);
    let resized = round_trip(&moved3d, &resize_grip_3d("g1".into(), 0.9));
    assert_eq!(resized.grips.iter().find(|g| g.id == "g1").unwrap().radius_3d, 0.9);
    let deleted = round_trip(&resized, &delete_grip("g1".into()));
    assert!(!deleted.grips.iter().any(|g| g.id == "g1"));
}

#[semio_framework_async_macros::async_test]
async fn add_remove_compatibility_rule_round_trip() {
    let base = empty_block5d_snapshot();
    let rule = BlockCompatibilityRule { id: "c0".into(), source: "a".into(), target: "b".into(), bidirectional: true };
    let added = round_trip(&base, &add_compatibility_rule(rule));
    assert_eq!(added.compatibility.len(), 1);
    let removed = round_trip(&added, &remove_compatibility_rule("c0".into()));
    assert!(removed.compatibility.is_empty());
}

#[semio_framework_async_macros::async_test]
async fn add_remove_attribute_round_trip() {
    let base = empty_block5d_snapshot();
    let attribute = BlockAttribute { key: "material".into(), value: "concrete".into(), definition: None };
    let added = round_trip(&base, &add_attribute(attribute));
    assert_eq!(added.attributes.len(), 1);
    let removed = round_trip(&added, &remove_attribute("material".into()));
    assert!(removed.attributes.is_empty());
}

#[semio_framework_async_macros::async_test]
async fn add_remove_author_round_trip() {
    let base = empty_block5d_snapshot();
    let author = BlockAuthor { id: "a0".into(), name: "Ada".into(), email: None };
    let added = round_trip(&base, &add_author(author));
    assert_eq!(added.authors.len(), 1);
    let removed = round_trip(&added, &remove_author("a0".into()));
    assert!(removed.authors.is_empty());
}

#[semio_framework_async_macros::async_test]
async fn move_and_scale_both_cameras_round_trip() {
    let base = empty_block5d_snapshot();
    let moved2d = round_trip(&base, &move_camera2d(10.0, -4.0));
    assert_eq!((moved2d.camera2d.x, moved2d.camera2d.y), (10.0, -4.0));
    let scaled2d = round_trip(&moved2d, &scale_camera2d(2.5));
    assert_eq!(scaled2d.camera2d.zoom, 2.5);
    let moved3d = round_trip(&scaled2d, &move_camera3d([1.0, 2.0, 3.0], [0.0, 0.0, 0.0]));
    assert_eq!(moved3d.camera3d.position, [1.0, 2.0, 3.0]);
    let scaled3d = round_trip(&moved3d, &scale_camera3d(1.5));
    assert_eq!(scaled3d.camera3d.zoom, 1.5);
}

#[semio_framework_async_macros::async_test]
async fn change_meta_description_round_trips() {
    let base = empty_block5d_snapshot();
    let after = round_trip(&base, &change_meta_description("session notes".into()));
    assert_eq!(after.meta.description, "session notes");
}
//#endregion 🔖️Behavior

//#region 🔖️MutationLaws
#[semio_framework_async_macros::async_test]
async fn every_mutation_kind_satisfies_the_inverse_law() {
    let base = seeded_snapshot();

    assert_mutation_inverse_law(&base, &rename_part_kind::<Block5dMutation>("x".into())).await;
    assert_mutation_inverse_law(&base, &change_part_kind_label::<Block5dMutation>("x".into())).await;
    assert_mutation_inverse_law(&base, &change_part_kind_variant(Some("v2".into()))).await;
    assert_mutation_inverse_law(&base, &change_part_kind_description("d".into())).await;
    assert_mutation_inverse_law(&base, &change_part_kind_icon(Some("i".into()))).await;
    assert_mutation_inverse_law(&base, &change_part_kind_unit(Some("m".into()))).await;
    assert_mutation_inverse_law(&base, &update_part_2d(Some("s".into()), Some(1.0), None, None, None, None)).await;
    assert_mutation_inverse_law(&base, &update_part_3d(Some([0.0, 0.0, 0.0, 1.0]), Some([1.0, 1.0, 1.0]))).await;
    assert_mutation_inverse_law(&base, &create_representation(BlockRepresentation { id: "r1".into(), name: "r1".into(), mesh_url: None, tags: Vec::new(), lod: None, description: String::new(), attributes: Vec::new() })).await;
    assert_mutation_inverse_law(&base, &delete_representation("r0".into())).await;
    assert_mutation_inverse_law(&base, &rename_representation("r0".into(), "renamed".into())).await;
    assert_mutation_inverse_law(&base, &change_representation_mesh_url("r0".into(), Some("https://example/x".into()))).await;
    assert_mutation_inverse_law(&base, &change_representation_lod("r0".into(), Some("lod1".into()))).await;
    assert_mutation_inverse_law(&base, &change_representation_description("r0".into(), "d".into())).await;
    assert_mutation_inverse_law(&base, &add_representation_tag("r0".into(), "lod2".into())).await;
    assert_mutation_inverse_law(&base, &remove_representation_tag("r0".into(), "lod0".into())).await;
    assert_mutation_inverse_law(&base, &add_representation_attribute("r0".into(), BlockAttribute { key: "color".into(), value: "red".into(), definition: None })).await;
    assert_mutation_inverse_law(&base, &remove_representation_attribute("r0".into(), "finish".into())).await;
    assert_mutation_inverse_law(&base, &create_grip_kind(Block5dGripKind { id: "gk1".into(), name: "gk1".into(), label: "GK1".into(), color: "#000".into(), default_rope_kind: "rope.link".into() })).await;
    assert_mutation_inverse_law(&base, &delete_grip_kind("gk0".into())).await;
    assert_mutation_inverse_law(&base, &rename_grip_kind("gk0".into(), "renamed".into())).await;
    assert_mutation_inverse_law(&base, &change_grip_kind_label("gk0".into(), "Renamed".into())).await;
    assert_mutation_inverse_law(&base, &change_grip_kind_color("gk0".into(), "#fff".into())).await;
    assert_mutation_inverse_law(&base, &change_grip_kind_default_rope_kind("gk0".into(), "rope.heavy".into())).await;
    assert_mutation_inverse_law(&base, &create_grip(Block5dGripTemplate { id: "g1".into(), grip_kind: "gk0".into(), angle: 0.0, radius_2d: 0.2, position: [0.0, 0.0, 0.0], direction: [0.0, 1.0, 0.0], radius_3d: 0.2 })).await;
    assert_mutation_inverse_law(&base, &delete_grip("g0".into())).await;
    assert_mutation_inverse_law(&base, &move_grip_2d("g0".into(), 1.5, 0.9)).await;
    assert_mutation_inverse_law(&base, &move_grip_3d("g0".into(), [1.0, 1.0, 1.0], [0.0, 1.0, 0.0])).await;
    assert_mutation_inverse_law(&base, &resize_grip_3d("g0".into(), 0.9)).await;
    assert_mutation_inverse_law(&base, &change_grip_grip_kind("g0".into(), "gk0".into())).await;
    assert_mutation_inverse_law(&base, &add_compatibility_rule(BlockCompatibilityRule { id: "c1".into(), source: "a".into(), target: "c".into(), bidirectional: false })).await;
    assert_mutation_inverse_law(&base, &remove_compatibility_rule("c0".into())).await;
    assert_mutation_inverse_law(&base, &add_attribute(BlockAttribute { key: "weight".into(), value: "10".into(), definition: None })).await;
    assert_mutation_inverse_law(&base, &remove_attribute("material".into())).await;
    assert_mutation_inverse_law(&base, &add_author(BlockAuthor { id: "a1".into(), name: "Bo".into(), email: None })).await;
    assert_mutation_inverse_law(&base, &remove_author("a0".into())).await;
    assert_mutation_inverse_law(&base, &move_camera2d(3.0, 4.0)).await;
    assert_mutation_inverse_law(&base, &scale_camera2d(1.5)).await;
    assert_mutation_inverse_law(&base, &move_camera3d([3.0, 4.0, 5.0], [0.0, 0.0, 0.0])).await;
    assert_mutation_inverse_law(&base, &scale_camera3d(1.5)).await;
    assert_mutation_inverse_law(&base, &change_meta_description("notes".into())).await;
}

#[semio_framework_async_macros::async_test]
async fn every_mutation_kind_satisfies_the_inverse_sum_law() {
    let base = seeded_snapshot();

    assert_mutation_inverse_sum_law(&rename_part_kind::<Block5dMutation>("x".into()), &base).await;
    assert_mutation_inverse_sum_law(&change_part_kind_label::<Block5dMutation>("x".into()), &base).await;
    assert_mutation_inverse_sum_law(&change_part_kind_variant(Some("v2".into())), &base).await;
    assert_mutation_inverse_sum_law(&change_part_kind_description("d".into()), &base).await;
    assert_mutation_inverse_sum_law(&change_part_kind_icon(Some("i".into())), &base).await;
    assert_mutation_inverse_sum_law(&change_part_kind_unit(Some("m".into())), &base).await;
    assert_mutation_inverse_sum_law(&update_part_2d(Some("s".into()), Some(1.0), None, None, None, None), &base).await;
    assert_mutation_inverse_sum_law(&update_part_3d(Some([0.0, 0.0, 0.0, 1.0]), Some([1.0, 1.0, 1.0])), &base).await;
    assert_mutation_inverse_sum_law(&create_representation(BlockRepresentation { id: "r1".into(), name: "r1".into(), mesh_url: None, tags: Vec::new(), lod: None, description: String::new(), attributes: Vec::new() }), &base).await;
    assert_mutation_inverse_sum_law(&delete_representation("r0".into()), &base).await;
    assert_mutation_inverse_sum_law(&rename_representation("r0".into(), "renamed".into()), &base).await;
    assert_mutation_inverse_sum_law(&change_representation_mesh_url("r0".into(), Some("https://example/x".into())), &base).await;
    assert_mutation_inverse_sum_law(&change_representation_lod("r0".into(), Some("lod1".into())), &base).await;
    assert_mutation_inverse_sum_law(&change_representation_description("r0".into(), "d".into()), &base).await;
    assert_mutation_inverse_sum_law(&add_representation_tag("r0".into(), "lod2".into()), &base).await;
    assert_mutation_inverse_sum_law(&remove_representation_tag("r0".into(), "lod0".into()), &base).await;
    assert_mutation_inverse_sum_law(&add_representation_attribute("r0".into(), BlockAttribute { key: "color".into(), value: "red".into(), definition: None }), &base).await;
    assert_mutation_inverse_sum_law(&remove_representation_attribute("r0".into(), "finish".into()), &base).await;
    assert_mutation_inverse_sum_law(&create_grip_kind(Block5dGripKind { id: "gk1".into(), name: "gk1".into(), label: "GK1".into(), color: "#000".into(), default_rope_kind: "rope.link".into() }), &base).await;
    assert_mutation_inverse_sum_law(&delete_grip_kind("gk0".into()), &base).await;
    assert_mutation_inverse_sum_law(&rename_grip_kind("gk0".into(), "renamed".into()), &base).await;
    assert_mutation_inverse_sum_law(&change_grip_kind_label("gk0".into(), "Renamed".into()), &base).await;
    assert_mutation_inverse_sum_law(&change_grip_kind_color("gk0".into(), "#fff".into()), &base).await;
    assert_mutation_inverse_sum_law(&change_grip_kind_default_rope_kind("gk0".into(), "rope.heavy".into()), &base).await;
    assert_mutation_inverse_sum_law(&create_grip(Block5dGripTemplate { id: "g1".into(), grip_kind: "gk0".into(), angle: 0.0, radius_2d: 0.2, position: [0.0, 0.0, 0.0], direction: [0.0, 1.0, 0.0], radius_3d: 0.2 }), &base).await;
    assert_mutation_inverse_sum_law(&delete_grip("g0".into()), &base).await;
    assert_mutation_inverse_sum_law(&move_grip_2d("g0".into(), 1.5, 0.9), &base).await;
    assert_mutation_inverse_sum_law(&move_grip_3d("g0".into(), [1.0, 1.0, 1.0], [0.0, 1.0, 0.0]), &base).await;
    assert_mutation_inverse_sum_law(&resize_grip_3d("g0".into(), 0.9), &base).await;
    assert_mutation_inverse_sum_law(&change_grip_grip_kind("g0".into(), "gk0".into()), &base).await;
    assert_mutation_inverse_sum_law(&add_compatibility_rule(BlockCompatibilityRule { id: "c1".into(), source: "a".into(), target: "c".into(), bidirectional: false }), &base).await;
    assert_mutation_inverse_sum_law(&remove_compatibility_rule("c0".into()), &base).await;
    assert_mutation_inverse_sum_law(&add_attribute(BlockAttribute { key: "weight".into(), value: "10".into(), definition: None }), &base).await;
    assert_mutation_inverse_sum_law(&remove_attribute("material".into()), &base).await;
    assert_mutation_inverse_sum_law(&add_author(BlockAuthor { id: "a1".into(), name: "Bo".into(), email: None }), &base).await;
    assert_mutation_inverse_sum_law(&remove_author("a0".into()), &base).await;
    assert_mutation_inverse_sum_law(&move_camera2d(3.0, 4.0), &base).await;
    assert_mutation_inverse_sum_law(&scale_camera2d(1.5), &base).await;
    assert_mutation_inverse_sum_law(&move_camera3d([3.0, 4.0, 5.0], [0.0, 0.0, 0.0]), &base).await;
    assert_mutation_inverse_sum_law(&scale_camera3d(1.5), &base).await;
    assert_mutation_inverse_sum_law(&change_meta_description("notes".into()), &base).await;
}

#[semio_framework_async_macros::async_test]
async fn change_part_kind_label_diff_absorb_law() {
    let base = empty_block5d_snapshot();
    let d1 = change_part_kind_label::<Block5dMutation>("first".into()).diff(&base).into_parts().0;
    let mid = protocol::apply_diff_cold(&d1, &base).expect("valid mutation diff");
    let d2 = change_part_kind_label::<Block5dMutation>("second".into()).diff(&mid).into_parts().0;
    assert_mutation_diff_absorb_law(&base, d1, d2).await;
}

#[semio_framework_async_macros::async_test]
async fn move_grip_2d_diff_absorb_law() {
    let base = seeded_snapshot();
    let d1 = move_grip_2d::<Block5dMutation>("g0".into(), 0.5, 0.3).diff(&base).into_parts().0;
    let mid = protocol::apply_diff_cold(&d1, &base).expect("valid mutation diff");
    let d2 = move_grip_2d::<Block5dMutation>("g0".into(), 1.1, 0.6).diff(&mid).into_parts().0;
    assert_mutation_diff_absorb_law(&base, d1, d2).await;
}

#[semio_framework_async_macros::async_test]
async fn dispatch_registers_semantic_descriptors_with_approved_verbs() {
    register_block5d_mutation_descriptors(::semio_framework_schema_state::StateClass::Artifact).expect("mutation descriptor registration");
    for kind in Block5dMutation::kinds() {
        assert!(protocol::is_approved_verb(kind.verb), "verb '{}' must be in APPROVED_VERBS", kind.verb);
    }
    assert_eq!(Block5dMutation::kinds().len(), 41);
}
//#endregion 🔖️MutationLaws

//#region 🔖️OutcomeLaws
// 🎫️ 26/08/16/MUTATION-OUTCOMES-MERGE-POLICIES-AND-FIRST-CLASS-CONFLICTS — see
// `📓️w3-f-block-puzzle-report.md` for the `assert_outcome_policy_matrix` pending-helper note.
use semio_os_kernel::os_spr::protocol_laws::{assert_fatal_never_applies, assert_missing_target_is_error};
use semio_s_artifact_block_5d_model::Block5dSnapshot;
use semio_s_artifact_block_5d_mut_part_kind::rename_part_kind::rename_part_kind;
use semio_s_artifact_block_5d_mut_part_kind::update_part_2d::update_part_2d;
use semio_s_artifact_block_5d_mut_part_kind::update_part_3d::update_part_3d;
use semio_s_artifact_block_5d_mut_representations::create_representation::create_representation;
use semio_s_artifact_block_5d_mut_representations::delete_representation::delete_representation;
use semio_s_artifact_block_5d_mut_grip_kinds::create_grip_kind::create_grip_kind;
use semio_s_artifact_block_5d_mut_grip_kinds::rename_grip_kind::rename_grip_kind;
use semio_s_artifact_block_5d_mut_grip_kinds::delete_grip_kind::delete_grip_kind;
use semio_s_artifact_block_5d_mut_grips::create_grip::create_grip;
use semio_s_artifact_block_5d_mut_grips::move_grip_2d::move_grip_2d;
use semio_s_artifact_block_5d_mut_grips::move_grip_3d::move_grip_3d;
use semio_s_artifact_block_5d_mut_grips::resize_grip_3d::resize_grip_3d;
use semio_s_artifact_block_5d_mut_grips::delete_grip::delete_grip;
use semio_s_artifact_block_5d_mut_meta::add_compatibility_rule::add_compatibility_rule;
use semio_s_artifact_block_5d_mut_meta::remove_compatibility_rule::remove_compatibility_rule;
use semio_s_artifact_block_5d_mut_meta::add_attribute::add_attribute;
use semio_s_artifact_block_5d_mut_meta::remove_attribute::remove_attribute;
use semio_s_artifact_block_5d_mut_meta::add_author::add_author;
use semio_s_artifact_block_5d_mut_meta::remove_author::remove_author;
use semio_s_artifact_block_5d_mut_cameras::move_camera2d::move_camera2d;
use semio_s_artifact_block_5d_mut_cameras::scale_camera2d::scale_camera2d;
use semio_s_artifact_block_5d_mut_cameras::move_camera3d::move_camera3d;
use semio_s_artifact_block_5d_mut_cameras::scale_camera3d::scale_camera3d;
use semio_s_artifact_block_5d_mut_meta::change_meta_description::change_meta_description;
use semio_s_artifact_block_5d_mut_part_kind::change_part_kind_label::change_part_kind_label;
use semio_s_artifact_block_5d_mut_part_kind::change_part_kind_variant::change_part_kind_variant;
use semio_s_artifact_block_5d_mut_part_kind::change_part_kind_description::change_part_kind_description;
use semio_s_artifact_block_5d_mut_part_kind::change_part_kind_icon::change_part_kind_icon;
use semio_s_artifact_block_5d_mut_part_kind::change_part_kind_unit::change_part_kind_unit;
use semio_s_artifact_block_5d_mut_representations::change_representation_mesh_url::change_representation_mesh_url;
use semio_s_artifact_block_5d_mut_representations::add_representation_attribute::add_representation_attribute;
use semio_s_artifact_block_5d_mut_representations::remove_representation_attribute::remove_representation_attribute;
use semio_s_artifact_block_5d_mut_grip_kinds::change_grip_kind_label::change_grip_kind_label;
use semio_s_artifact_block_5d_mut_grip_kinds::change_grip_kind_color::change_grip_kind_color;
use semio_s_artifact_block_5d_mut_grip_kinds::change_grip_kind_default_rope_kind::change_grip_kind_default_rope_kind;
use semio_s_artifact_block_5d_mut_grips::change_grip_grip_kind::change_grip_grip_kind;
use semio_s_artifact_block_5d_mut_representations::create_representation::create_representation_at;
use semio_s_artifact_block_5d_mut_representations::add_representation_attribute::add_representation_attribute_at;
use semio_s_artifact_block_5d_mut_grips::create_grip::create_grip_at;
use semio_s_artifact_block_5d_mut_grip_kinds::create_grip_kind::create_grip_kind_at;
use semio_s_artifact_block_5d_mut_meta::add_compatibility_rule::add_compatibility_rule_at;
use semio_s_artifact_block_5d_mut_meta::add_attribute::add_attribute_at;
use semio_s_artifact_block_5d_mut_meta::add_author::add_author_at;

#[semio_framework_async_macros::async_test]
async fn missing_target_is_error_per_verb_family() {
    let base = empty_block5d_snapshot();
    assert_missing_target_is_error(&base, &delete_grip_kind::<Block5dMutation>("missing".into())).await;
    assert_missing_target_is_error(&base, &remove_author("missing".into())).await;
    assert_missing_target_is_error(&base, &change_grip_kind_color("missing".into(), "#fff".into())).await;
    assert_missing_target_is_error(&base, &move_grip_2d("missing".into(), 1.0, 1.0)).await;
}

#[semio_framework_async_macros::async_test]
async fn create_duplicate_id_is_fatal_and_never_applies() {
    let mut base = empty_block5d_snapshot();
    let grip_kind = Block5dGripKind { id: "gk0".into(), name: "gk0".into(), label: "GK0".into(), color: "#888".into(), default_rope_kind: "rope.standard".into() };
    base.grip_kinds.push(grip_kind.clone());
    let outcome = create_grip_kind::<Block5dMutation>(grip_kind).diff(&base);
    assert_fatal_never_applies(&outcome).await;
    assert_eq!(outcome.worst_level(), Some(semio_framework_diagnostic::Severity::Fatal));
    assert!(outcome.messages().iter().any(|message| message.code.0 == "mutation.duplicate-id"));
}
//#endregion 🔖️OutcomeLaws

//#region 🧪️KindsCatalog
/// 🏷️ [`KINDS`] must name every declared variant, in the exact order and spelling
/// `#[derive(dsl::Mutations)]` assigns, and every entry must also appear in the committed oracle
/// manifest's catalog — the framework never parses Rust, so this is the only thing that keeps the
/// declared vocabulary and the measured one from drifting apart.
#[test]
fn kinds_match_the_enum_and_the_catalog() {
    let descriptors = <Block5dMutation as SemanticMutation<Block5dSnapshot>>::kinds();
    assert_eq!(KINDS.len(), descriptors.len(), "KINDS must name exactly one entry per declared Block5dMutation variant");
    for (kind, descriptor) in KINDS.iter().zip(descriptors.iter()) {
        assert_eq!(*kind, descriptor.kind, "KINDS must match #[derive(dsl::Mutations)]'s own declaration order and spelling");
    }
    let manifest = include_str!("../../../../🔮️oracles/🔣️.json");
    for kind in KINDS {
        assert!(manifest.contains(&format!("\"{kind}\"")), "KINDS entry {kind:?} must also appear in the committed oracle manifest's catalog");
    }
}
//#endregion 🧪️KindsCatalog

#[semio_framework_async_macros::async_test]
async fn deleting_or_creating_a_middle_row_restores_its_original_index() {
    let mut base = empty_block5d_snapshot();
    for n in 0..3 {
        base.grip_kinds.push(Block5dGripKind { id: format!("gk{n}"), name: format!("gk{n}"), label: format!("GK{n}"), color: "#888".into(), default_rope_kind: "rope.link".into() });
        base.grips.push(Block5dGripTemplate { id: format!("g{n}"), grip_kind: "gk0".into(), angle: 0.0, radius_2d: 0.3, position: [0.0, 0.0, 0.0], direction: [0.0, 1.0, 0.0], radius_3d: 0.3 });
        base.compatibility.push(BlockCompatibilityRule { id: format!("c{n}"), source: "a".into(), target: "b".into(), bidirectional: true });
        base.attributes.push(BlockAttribute { key: format!("k{n}"), value: "v".into(), definition: None });
        base.authors.push(BlockAuthor { id: format!("a{n}"), name: format!("A{n}"), email: None });
        base.representations.push(BlockRepresentation {
            id: format!("r{n}"),
            name: format!("r{n}"),
            mesh_url: None,
            tags: vec!["t0".into(), "t1".into(), "t2".into()],
            lod: None,
            description: String::new(),
            attributes: (0..3).map(|m| BlockAttribute { key: format!("ak{m}"), value: "v".into(), definition: None }).collect(),
        });
    }
    for removal in [
        delete_grip("g1".into()),
        delete_grip_kind("gk1".into()),
        remove_compatibility_rule("c1".into()),
        remove_attribute("k1".into()),
        remove_author("a1".into()),
        delete_representation("r1".into()),
        remove_representation_tag("r1".into(), "t1".into()),
        remove_representation_attribute("r1".into(), "ak1".into()),
    ] {
        assert_mutation_inverse_sum_law(&removal, &base).await;
        round_trip(&base, &removal);
    }
    let representation = BlockRepresentation { id: "rx".into(), name: "rx".into(), mesh_url: None, tags: Vec::new(), lod: None, description: String::new(), attributes: Vec::new() };
    let created = round_trip(&base, &create_representation_at(representation.clone(), 1));
    assert_eq!(created.representations.iter().map(|item| item.id.as_str()).collect::<Vec<_>>(), ["r0", "rx", "r1", "r2"]);
    let tagged = round_trip(&base, &add_representation_tag_at("r1".into(), "tx".into(), 1));
    assert_eq!(tagged.representations[1].tags, ["t0", "tx", "t1", "t2"]);
    let attributed = round_trip(&base, &add_representation_attribute_at("r1".into(), BlockAttribute { key: "akx".into(), value: "v".into(), definition: None }, 1));
    assert_eq!(attributed.representations[1].attributes.iter().map(|item| item.key.as_str()).collect::<Vec<_>>(), ["ak0", "akx", "ak1", "ak2"]);
    for insertion in [
        create_representation_at(representation, 1),
        add_representation_tag_at("r1".into(), "tx".into(), 1),
        add_representation_attribute_at("r1".into(), BlockAttribute { key: "akx".into(), value: "v".into(), definition: None }, 1),
        create_grip_at(Block5dGripTemplate { id: "gx".into(), grip_kind: "gk0".into(), angle: 0.0, radius_2d: 0.3, position: [0.0, 0.0, 0.0], direction: [0.0, 1.0, 0.0], radius_3d: 0.3 }, 1),
        create_grip_kind_at(Block5dGripKind { id: "gkx".into(), name: "gkx".into(), label: "GKX".into(), color: "#888".into(), default_rope_kind: "rope.link".into() }, 1),
        add_compatibility_rule_at(BlockCompatibilityRule { id: "cx".into(), source: "a".into(), target: "b".into(), bidirectional: true }, 1),
        add_attribute_at(BlockAttribute { key: "kx".into(), value: "v".into(), definition: None }, 1),
        add_author_at(BlockAuthor { id: "ax".into(), name: "AX".into(), email: None }, 1),
    ] {
        assert_mutation_inverse_sum_law(&insertion, &base).await;
        round_trip(&base, &insertion);
    }
}
