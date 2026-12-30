
use semio_s_artifact_block_2d_mutations::*;
use semio_s_artifact_block_2d_io::text::snapshot::empty_block2d_snapshot;
use semio_s_plugin_block::{BlockAttribute, BlockAuthor, BlockCompatibilityRule};
use protocol::ColdMutation;
use protocol::MutationDiff;
use protocol::SemanticMutation;
use semio_os_kernel::os_spr::protocol_laws::{assert_mutation_diff_absorb_law, assert_mutation_inverse_law, assert_mutation_inverse_sum_law};

fn round_trip(base: &Block2dSnapshot, mutation: &Block2dMutation) -> Block2dSnapshot {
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

//#region 🔖️Behavior
#[semio_framework_async_macros::async_test]
async fn rename_and_change_node_kind_round_trip() {
    let base = empty_block2d_snapshot();
    let renamed = round_trip(&base, &rename_node_kind("Renamed".into()));
    assert_eq!(renamed.node_kind.name, "Renamed");
    let relabeled = round_trip(&renamed, &change_node_kind_label("Label".into()));
    assert_eq!(relabeled.node_kind.label, "Label");
}

#[semio_framework_async_macros::async_test]
async fn update_presentation_round_trips() {
    let base = empty_block2d_snapshot();
    let after = round_trip(&base, &update_presentation(Some("circle".into()), Some(0.4), None, None, Some("#fff".into()), None));
    assert_eq!(after.presentation.shape.as_deref(), Some("circle"));
}

#[semio_framework_async_macros::async_test]
async fn create_rename_delete_handle_kind_round_trip() {
    let base = empty_block2d_snapshot();
    let handle_kind = semio_s_artifact_block_2d_model::Block2dHandleKind { id: "hk0".into(), name: "hk0".into(), label: "HK0".into(), color: "#888".into(), default_wire_kind: "cable.link".into() };
    let created = round_trip(&base, &create_handle_kind(handle_kind));
    assert_eq!(created.handle_kinds.len(), 1);
    let renamed = round_trip(&created, &rename_handle_kind("hk0".into(), "renamed".into()));
    assert_eq!(renamed.handle_kinds[0].name, "renamed");
    let deleted = round_trip(&renamed, &delete_handle_kind("hk0".into()));
    assert!(deleted.handle_kinds.is_empty());
}

#[semio_framework_async_macros::async_test]
async fn create_move_delete_handle_round_trip() {
    let mut base = empty_block2d_snapshot();
    base.handle_kinds.push(semio_s_artifact_block_2d_model::Block2dHandleKind { id: "hk0".into(), name: "hk0".into(), label: "HK0".into(), color: "#888".into(), default_wire_kind: "cable.link".into() });
    let handle = semio_s_artifact_block_2d_model::Block2dHandleTemplate { id: "h0".into(), handle_kind: "hk0".into(), angle: 0.0, radius: 0.3 };
    let created = round_trip(&base, &create_handle(handle));
    assert_eq!(created.handles.len(), 1);
    let moved = round_trip(&created, &move_handle("h0".into(), 1.2, 0.5));
    assert_eq!(moved.handles[0].angle, 1.2);
    let deleted = round_trip(&moved, &delete_handle("h0".into()));
    assert!(deleted.handles.is_empty());
}

#[semio_framework_async_macros::async_test]
async fn add_remove_compatibility_rule_round_trip() {
    let base = empty_block2d_snapshot();
    let rule = BlockCompatibilityRule { id: "c0".into(), source: "a".into(), target: "b".into(), bidirectional: true };
    let added = round_trip(&base, &add_compatibility_rule(rule));
    assert_eq!(added.compatibility.len(), 1);
    let removed = round_trip(&added, &remove_compatibility_rule("c0".into()));
    assert!(removed.compatibility.is_empty());
}

#[semio_framework_async_macros::async_test]
async fn add_remove_attribute_round_trip() {
    let base = empty_block2d_snapshot();
    let attribute = BlockAttribute { key: "material".into(), value: "concrete".into(), definition: None };
    let added = round_trip(&base, &add_attribute(attribute));
    assert_eq!(added.attributes.len(), 1);
    let removed = round_trip(&added, &remove_attribute("material".into()));
    assert!(removed.attributes.is_empty());
}

#[semio_framework_async_macros::async_test]
async fn add_remove_author_round_trip() {
    let base = empty_block2d_snapshot();
    let author = BlockAuthor { id: "a0".into(), name: "Ada".into(), email: None };
    let added = round_trip(&base, &add_author(author));
    assert_eq!(added.authors.len(), 1);
    let removed = round_trip(&added, &remove_author("a0".into()));
    assert!(removed.authors.is_empty());
}

#[semio_framework_async_macros::async_test]
async fn move_and_scale_camera2d_round_trip() {
    let base = empty_block2d_snapshot();
    let moved = round_trip(&base, &move_camera2d(10.0, -4.0));
    assert_eq!((moved.camera2d.x, moved.camera2d.y), (10.0, -4.0));
    let scaled = round_trip(&moved, &scale_camera2d(2.5));
    assert_eq!(scaled.camera2d.zoom, 2.5);
}

#[semio_framework_async_macros::async_test]
async fn change_meta_description_round_trips() {
    let base = empty_block2d_snapshot();
    let after = round_trip(&base, &change_meta_description("session notes".into()));
    assert_eq!(after.meta.description, "session notes");
}
//#endregion 🔖️Behavior

//#region 🔖️MutationLaws
#[semio_framework_async_macros::async_test]
async fn every_mutation_kind_satisfies_the_inverse_law() {
    let mut base = empty_block2d_snapshot();
    base.handle_kinds.push(semio_s_artifact_block_2d_model::Block2dHandleKind { id: "hk0".into(), name: "hk0".into(), label: "HK0".into(), color: "#888".into(), default_wire_kind: "cable.link".into() });
    base.handles.push(semio_s_artifact_block_2d_model::Block2dHandleTemplate { id: "h0".into(), handle_kind: "hk0".into(), angle: 0.2, radius: 0.3 });
    base.compatibility.push(BlockCompatibilityRule { id: "c0".into(), source: "a".into(), target: "b".into(), bidirectional: true });
    base.attributes.push(BlockAttribute { key: "material".into(), value: "concrete".into(), definition: None });
    base.authors.push(BlockAuthor { id: "a0".into(), name: "Ada".into(), email: None });

    assert_mutation_inverse_law(&base, &rename_node_kind::<Block2dMutation>("x".into())).await;
    assert_mutation_inverse_law(&base, &change_node_kind_label::<Block2dMutation>("x".into())).await;
    assert_mutation_inverse_law(&base, &change_node_kind_variant(Some("v2".into()))).await;
    assert_mutation_inverse_law(&base, &change_node_kind_description("d".into())).await;
    assert_mutation_inverse_law(&base, &change_node_kind_icon(Some("i".into()))).await;
    assert_mutation_inverse_law(&base, &change_node_kind_unit(Some("m".into()))).await;
    assert_mutation_inverse_law(&base, &update_presentation(Some("s".into()), Some(1.0), None, None, None, None)).await;
    assert_mutation_inverse_law(&base, &create_handle_kind(semio_s_artifact_block_2d_model::Block2dHandleKind { id: "hk1".into(), name: "hk1".into(), label: "HK1".into(), color: "#000".into(), default_wire_kind: "cable.link".into() })).await;
    assert_mutation_inverse_law(&base, &delete_handle_kind("hk0".into())).await;
    assert_mutation_inverse_law(&base, &rename_handle_kind("hk0".into(), "renamed".into())).await;
    assert_mutation_inverse_law(&base, &change_handle_kind_label("hk0".into(), "Renamed".into())).await;
    assert_mutation_inverse_law(&base, &change_handle_kind_color("hk0".into(), "#fff".into())).await;
    assert_mutation_inverse_law(&base, &change_handle_kind_default_wire_kind("hk0".into(), "cable.power".into())).await;
    assert_mutation_inverse_law(&base, &create_handle(semio_s_artifact_block_2d_model::Block2dHandleTemplate { id: "h1".into(), handle_kind: "hk0".into(), angle: 0.1, radius: 0.2 })).await;
    assert_mutation_inverse_law(&base, &delete_handle("h0".into())).await;
    assert_mutation_inverse_law(&base, &move_handle("h0".into(), 1.5, 0.9)).await;
    assert_mutation_inverse_law(&base, &change_handle_handle_kind("h0".into(), "hk0".into())).await;
    assert_mutation_inverse_law(&base, &add_compatibility_rule(BlockCompatibilityRule { id: "c1".into(), source: "a".into(), target: "c".into(), bidirectional: false })).await;
    assert_mutation_inverse_law(&base, &remove_compatibility_rule("c0".into())).await;
    assert_mutation_inverse_law(&base, &add_attribute(BlockAttribute { key: "finish".into(), value: "matte".into(), definition: None })).await;
    assert_mutation_inverse_law(&base, &remove_attribute("material".into())).await;
    assert_mutation_inverse_law(&base, &add_author(BlockAuthor { id: "a1".into(), name: "Bo".into(), email: None })).await;
    assert_mutation_inverse_law(&base, &remove_author("a0".into())).await;
    assert_mutation_inverse_law(&base, &move_camera2d(3.0, 4.0)).await;
    assert_mutation_inverse_law(&base, &scale_camera2d(1.5)).await;
    assert_mutation_inverse_law(&base, &change_meta_description("notes".into())).await;
}

#[semio_framework_async_macros::async_test]
async fn every_mutation_kind_satisfies_the_inverse_sum_law() {
    let mut base = empty_block2d_snapshot();
    base.handle_kinds.push(semio_s_artifact_block_2d_model::Block2dHandleKind { id: "hk0".into(), name: "hk0".into(), label: "HK0".into(), color: "#888".into(), default_wire_kind: "cable.link".into() });
    base.handles.push(semio_s_artifact_block_2d_model::Block2dHandleTemplate { id: "h0".into(), handle_kind: "hk0".into(), angle: 0.2, radius: 0.3 });
    base.compatibility.push(BlockCompatibilityRule { id: "c0".into(), source: "a".into(), target: "b".into(), bidirectional: true });
    base.attributes.push(BlockAttribute { key: "material".into(), value: "concrete".into(), definition: None });
    base.authors.push(BlockAuthor { id: "a0".into(), name: "Ada".into(), email: None });

    assert_mutation_inverse_sum_law(&rename_node_kind::<Block2dMutation>("x".into()), &base).await;
    assert_mutation_inverse_sum_law(&change_node_kind_label::<Block2dMutation>("x".into()), &base).await;
    assert_mutation_inverse_sum_law(&change_node_kind_variant(Some("v2".into())), &base).await;
    assert_mutation_inverse_sum_law(&change_node_kind_description("d".into()), &base).await;
    assert_mutation_inverse_sum_law(&change_node_kind_icon(Some("i".into())), &base).await;
    assert_mutation_inverse_sum_law(&change_node_kind_unit(Some("m".into())), &base).await;
    assert_mutation_inverse_sum_law(&update_presentation(Some("s".into()), Some(1.0), None, None, None, None), &base).await;
    assert_mutation_inverse_sum_law(&create_handle_kind(semio_s_artifact_block_2d_model::Block2dHandleKind { id: "hk1".into(), name: "hk1".into(), label: "HK1".into(), color: "#000".into(), default_wire_kind: "cable.link".into() }), &base).await;
    assert_mutation_inverse_sum_law(&delete_handle_kind("hk0".into()), &base).await;
    assert_mutation_inverse_sum_law(&rename_handle_kind("hk0".into(), "renamed".into()), &base).await;
    assert_mutation_inverse_sum_law(&change_handle_kind_label("hk0".into(), "Renamed".into()), &base).await;
    assert_mutation_inverse_sum_law(&change_handle_kind_color("hk0".into(), "#fff".into()), &base).await;
    assert_mutation_inverse_sum_law(&change_handle_kind_default_wire_kind("hk0".into(), "cable.power".into()), &base).await;
    assert_mutation_inverse_sum_law(&create_handle(semio_s_artifact_block_2d_model::Block2dHandleTemplate { id: "h1".into(), handle_kind: "hk0".into(), angle: 0.1, radius: 0.2 }), &base).await;
    assert_mutation_inverse_sum_law(&delete_handle("h0".into()), &base).await;
    assert_mutation_inverse_sum_law(&move_handle("h0".into(), 1.5, 0.9), &base).await;
    assert_mutation_inverse_sum_law(&change_handle_handle_kind("h0".into(), "hk0".into()), &base).await;
    assert_mutation_inverse_sum_law(&add_compatibility_rule(BlockCompatibilityRule { id: "c1".into(), source: "a".into(), target: "c".into(), bidirectional: false }), &base).await;
    assert_mutation_inverse_sum_law(&remove_compatibility_rule("c0".into()), &base).await;
    assert_mutation_inverse_sum_law(&add_attribute(BlockAttribute { key: "finish".into(), value: "matte".into(), definition: None }), &base).await;
    assert_mutation_inverse_sum_law(&remove_attribute("material".into()), &base).await;
    assert_mutation_inverse_sum_law(&add_author(BlockAuthor { id: "a1".into(), name: "Bo".into(), email: None }), &base).await;
    assert_mutation_inverse_sum_law(&remove_author("a0".into()), &base).await;
    assert_mutation_inverse_sum_law(&move_camera2d(3.0, 4.0), &base).await;
    assert_mutation_inverse_sum_law(&scale_camera2d(1.5), &base).await;
    assert_mutation_inverse_sum_law(&change_meta_description("notes".into()), &base).await;
}

#[semio_framework_async_macros::async_test]
async fn change_node_kind_label_diff_absorb_law() {
    let base = empty_block2d_snapshot();
    let d1 = change_node_kind_label::<Block2dMutation>("first".into()).diff(&base).into_parts().0;
    let mid = protocol::apply_diff_cold(&d1, &base).expect("valid mutation diff");
    let d2 = change_node_kind_label::<Block2dMutation>("second".into()).diff(&mid).into_parts().0;
    assert_mutation_diff_absorb_law(&base, d1, d2).await;
}

#[semio_framework_async_macros::async_test]
async fn move_handle_diff_absorb_law() {
    let mut base = empty_block2d_snapshot();
    base.handle_kinds.push(semio_s_artifact_block_2d_model::Block2dHandleKind { id: "hk0".into(), name: "hk0".into(), label: "HK0".into(), color: "#888".into(), default_wire_kind: "cable.link".into() });
    base.handles.push(semio_s_artifact_block_2d_model::Block2dHandleTemplate { id: "h0".into(), handle_kind: "hk0".into(), angle: 0.0, radius: 0.2 });
    let d1 = move_handle::<Block2dMutation>("h0".into(), 0.5, 0.3).diff(&base).into_parts().0;
    let mid = protocol::apply_diff_cold(&d1, &base).expect("valid mutation diff");
    let d2 = move_handle::<Block2dMutation>("h0".into(), 1.1, 0.6).diff(&mid).into_parts().0;
    assert_mutation_diff_absorb_law(&base, d1, d2).await;
}

#[semio_framework_async_macros::async_test]
async fn dispatch_registers_semantic_descriptors_with_approved_verbs() {
    register_block2d_mutation_descriptors(::semio_framework_schema_state::StateClass::Artifact).expect("mutation descriptor registration");
    for kind in Block2dMutation::kinds() {
        assert!(protocol::is_approved_verb(kind.verb), "verb '{}' must be in APPROVED_VERBS", kind.verb);
    }
    assert_eq!(Block2dMutation::kinds().len(), 26);
}
//#endregion 🔖️MutationLaws

//#region 🔖️OutcomeLaws
// 🎫️ 26/08/16/MUTATION-OUTCOMES-MERGE-POLICIES-AND-FIRST-CLASS-CONFLICTS — one
// `assert_missing_target_is_error` per verb family present in this facet, plus one
// `assert_fatal_never_applies` for the `create` family's duplicate-id path.
// `assert_outcome_policy_matrix` (one per verb family) is NOT YET landed in
// `📡️spr/🧪️tests/⚖️protocol-laws`'s `🔖️Laws` region (only `assert_missing_target_is_error`,
// `assert_fatal_never_applies`, `assert_outcome_deterministic`, `assert_policy_matrix` exist as
// of this lane's pass) — pending lane 1-D, tracked in `📓️w3-f-block-puzzle-report.md`.
use semio_os_kernel::os_spr::protocol_laws::{assert_fatal_never_applies, assert_missing_target_is_error};
use semio_s_artifact_block_2d_model::Block2dSnapshot;
use semio_s_artifact_block_2d_mut_node_kind::rename_node_kind::rename_node_kind;
use semio_s_artifact_block_2d_mut_node_kind::change_node_kind_label::change_node_kind_label;
use semio_s_artifact_block_2d_mut_node_kind::update_presentation::update_presentation;
use semio_s_artifact_block_2d_mut_handles::create_handle::create_handle;
use semio_s_artifact_block_2d_mut_handles::move_handle::move_handle;
use semio_s_artifact_block_2d_mut_handles::delete_handle::delete_handle;
use semio_s_artifact_block_2d_mut_meta::add_compatibility_rule::add_compatibility_rule;
use semio_s_artifact_block_2d_mut_meta::remove_compatibility_rule::remove_compatibility_rule;
use semio_s_artifact_block_2d_mut_meta::add_attribute::add_attribute;
use semio_s_artifact_block_2d_mut_meta::remove_attribute::remove_attribute;
use semio_s_artifact_block_2d_mut_meta::add_author::add_author;
use semio_s_artifact_block_2d_mut_meta::remove_author::remove_author;
use semio_s_artifact_block_2d_mut_meta::move_camera2d::move_camera2d;
use semio_s_artifact_block_2d_mut_meta::scale_camera2d::scale_camera2d;
use semio_s_artifact_block_2d_mut_meta::change_meta_description::change_meta_description;
use semio_s_artifact_block_2d_mut_node_kind::change_node_kind_variant::change_node_kind_variant;
use semio_s_artifact_block_2d_mut_node_kind::change_node_kind_description::change_node_kind_description;
use semio_s_artifact_block_2d_mut_node_kind::change_node_kind_icon::change_node_kind_icon;
use semio_s_artifact_block_2d_mut_node_kind::change_node_kind_unit::change_node_kind_unit;
use semio_s_artifact_block_2d_mut_handles::change_handle_kind_default_wire_kind::change_handle_kind_default_wire_kind;
use semio_s_artifact_block_2d_mut_handles::change_handle_handle_kind::change_handle_handle_kind;
use semio_s_artifact_block_2d_mut_handles::change_handle_kind_color::change_handle_kind_color;
use semio_s_artifact_block_2d_mut_handles::change_handle_kind_label::change_handle_kind_label;
use semio_s_artifact_block_2d_mut_handles::create_handle_kind::{create_handle_kind, create_handle_kind_at};
use semio_s_artifact_block_2d_mut_handles::delete_handle_kind::delete_handle_kind;
use semio_s_artifact_block_2d_mut_handles::rename_handle_kind::rename_handle_kind;
use semio_s_artifact_block_2d_mut_handles::create_handle::create_handle_at;
use semio_s_artifact_block_2d_mut_meta::add_compatibility_rule::add_compatibility_rule_at;
use semio_s_artifact_block_2d_mut_meta::add_attribute::add_attribute_at;
use semio_s_artifact_block_2d_mut_meta::add_author::add_author_at;

#[semio_framework_async_macros::async_test]
async fn missing_target_is_error_per_verb_family() {
    let base = empty_block2d_snapshot();
    assert_missing_target_is_error(&base, &delete_handle::<Block2dMutation>("missing".into())).await;
    assert_missing_target_is_error(&base, &delete_handle_kind::<Block2dMutation>("missing".into())).await;
    assert_missing_target_is_error(&base, &remove_author("missing".into())).await;
    assert_missing_target_is_error(&base, &remove_attribute("missing".into())).await;
    assert_missing_target_is_error(&base, &remove_compatibility_rule("missing".into())).await;
    assert_missing_target_is_error(&base, &rename_handle_kind("missing".into(), "x".into())).await;
    assert_missing_target_is_error(&base, &change_handle_kind_color("missing".into(), "#fff".into())).await;
    assert_missing_target_is_error(&base, &change_handle_handle_kind("missing".into(), "hk0".into())).await;
    assert_missing_target_is_error(&base, &move_handle("missing".into(), 1.0, 1.0)).await;
}

#[semio_framework_async_macros::async_test]
async fn create_duplicate_id_is_fatal_and_never_applies() {
    let mut base = empty_block2d_snapshot();
    let handle_kind = semio_s_artifact_block_2d_model::Block2dHandleKind { id: "hk0".into(), name: "hk0".into(), label: "HK0".into(), color: "#888".into(), default_wire_kind: "cable.link".into() };
    base.handle_kinds.push(handle_kind.clone());
    let outcome = create_handle_kind::<Block2dMutation>(handle_kind).diff(&base);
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
    let descriptors = <Block2dMutation as SemanticMutation<Block2dSnapshot>>::kinds();
    assert_eq!(KINDS.len(), descriptors.len(), "KINDS must name exactly one entry per declared Block2dMutation variant");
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
    let mut base = empty_block2d_snapshot();
    for n in 0..3 {
        base.handle_kinds.push(semio_s_artifact_block_2d_model::Block2dHandleKind { id: format!("hk{n}"), name: format!("hk{n}"), label: format!("HK{n}"), color: "#888".into(), default_wire_kind: "cable.link".into() });
        base.handles.push(semio_s_artifact_block_2d_model::Block2dHandleTemplate { id: format!("h{n}"), handle_kind: "hk0".into(), angle: 0.1 * f64::from(n), radius: 0.3 });
        base.compatibility.push(BlockCompatibilityRule { id: format!("c{n}"), source: "a".into(), target: "b".into(), bidirectional: true });
        base.attributes.push(BlockAttribute { key: format!("k{n}"), value: "v".into(), definition: None });
        base.authors.push(BlockAuthor { id: format!("a{n}"), name: format!("A{n}"), email: None });
    }
    for removal in [delete_handle("h1".into()), delete_handle_kind("hk1".into()), remove_compatibility_rule("c1".into()), remove_attribute("k1".into()), remove_author("a1".into())] {
        assert_mutation_inverse_sum_law(&removal, &base).await;
        round_trip(&base, &removal);
    }
    let handle = semio_s_artifact_block_2d_model::Block2dHandleTemplate { id: "hx".into(), handle_kind: "hk0".into(), angle: 0.0, radius: 0.3 };
    let created = round_trip(&base, &create_handle_at(handle.clone(), 1));
    assert_eq!(created.handles.iter().map(|item| item.id.as_str()).collect::<Vec<_>>(), ["h0", "hx", "h1", "h2"]);
    assert_eq!(round_trip(&base, &create_handle_at(handle.clone(), 3)).handles.last().map(|item| item.id.as_str()), Some("hx"));
    assert_eq!(round_trip(&base, &create_handle_at(handle, 99)).handles.last().map(|item| item.id.as_str()), Some("hx"));
    let kind = semio_s_artifact_block_2d_model::Block2dHandleKind { id: "hkx".into(), name: "hkx".into(), label: "HKX".into(), color: "#888".into(), default_wire_kind: "cable.link".into() };
    for insertion in [
        create_handle_kind_at(kind, 1),
        add_compatibility_rule_at(BlockCompatibilityRule { id: "cx".into(), source: "a".into(), target: "b".into(), bidirectional: true }, 1),
        add_attribute_at(BlockAttribute { key: "kx".into(), value: "v".into(), definition: None }, 1),
        add_author_at(BlockAuthor { id: "ax".into(), name: "AX".into(), email: None }, 1),
    ] {
        assert_mutation_inverse_sum_law(&insertion, &base).await;
        round_trip(&base, &insertion);
    }
}
