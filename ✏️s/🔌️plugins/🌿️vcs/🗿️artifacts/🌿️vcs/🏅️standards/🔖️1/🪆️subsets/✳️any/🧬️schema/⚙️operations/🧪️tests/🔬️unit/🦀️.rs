use crate::mutations::VcsDemoMutation;
use crate::standards::v1::subsets::any::schema::operations::*;
use crate::mutations::{add_tag, add_tag_at, change_counter, change_notes, register_vcs_demo_mutation_descriptors, remove_tag, rename_vcs, AddTag, RemoveTag};
use crate::standards::v1::subsets::any::schema::empty_vcs_snapshot;
use protocol::{ColdMutation, ColdMutationKind, Mutation, SemanticMutation};
use semio_os_kernel::os_spr::protocol_laws::{assert_mutation_diff_absorb_law, assert_mutation_inverse_law, assert_mutation_inverse_sum_law};

#[semio_framework_async_macros::async_test]
async fn vcs_demo_mutation_round_trips_store() {
    let mut store = new_vcs_store(store::os_store::document_materialize::create_document_envelope("vcs.vcs", "vcs", empty_vcs_snapshot(), None, &::semio_os_kernel::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer), protocol::ActorId(protocol::LOCAL_ACTOR_ID.into())).await.expect("valid artifact store fixture");
    store.dispatch(store::os_store::store_schema::ArtifactCommand::Apply { mutations: vec![change_counter(3)], transaction: None }, &mut semio_plugin::artifact_app_laws::fixture_identity()).await.expect("apply");
    assert_eq!(store.snapshot().expect("snapshot").counter, 3);
}

#[semio_framework_async_macros::async_test]
async fn rename_vcs_inverse_law_holds() {
    let base = empty_vcs_snapshot();
    let mutation = rename_vcs("Renamed".into());
    assert_mutation_inverse_law(&base, &mutation).await;
    assert_mutation_inverse_sum_law(&mutation, &base).await;
}

#[semio_framework_async_macros::async_test]
async fn change_counter_inverse_law_holds() {
    let base = empty_vcs_snapshot();
    let mutation = change_counter(42);
    assert_mutation_inverse_law(&base, &mutation).await;
    assert_mutation_inverse_sum_law(&mutation, &base).await;
}

#[semio_framework_async_macros::async_test]
async fn add_tag_then_remove_tag_inverse_laws_hold() {
    let base = empty_vcs_snapshot();
    assert_mutation_inverse_law(&base, &add_tag("wip".into())).await;
    assert_mutation_inverse_sum_law(&add_tag("wip".into()), &base).await;
    let mut with_tag = base.clone();
    with_tag.tags.push("wip".into());
    assert_mutation_inverse_law(&with_tag, &remove_tag("wip".into())).await;
    assert_mutation_inverse_sum_law(&remove_tag("wip".into()), &with_tag).await;
}

#[semio_framework_async_macros::async_test]
async fn tag_edits_in_the_middle_of_the_list_restore_their_original_index() {
    let mut base = empty_vcs_snapshot();
    base.tags = vec!["a".into(), "b".into(), "c".into(), "d".into()];
    for mutation in [remove_tag("b".into()), remove_tag("a".into()), remove_tag("d".into()), add_tag_at("x".into(), 0), add_tag_at("x".into(), 2), add_tag_at("x".into(), 9), add_tag("x".into())] {
        assert_mutation_inverse_law(&base, &mutation).await;
        assert_mutation_inverse_sum_law(&mutation, &base).await;
    }
}

#[semio_framework_async_macros::async_test]
async fn change_notes_diff_absorb_law_holds() {
    let base = empty_vcs_snapshot();
    let d1 = change_notes("first".into()).diff(&base).into_parts().0;
    let mid = protocol::apply_diff_cold(&d1, &base).expect("valid mutation diff");
    let d2 = change_notes("second".into()).diff(&mid).into_parts().0;
    assert_mutation_diff_absorb_law(&base, d1, d2).await;
}

#[semio_framework_async_macros::async_test]
async fn add_tag_is_a_noop_when_base_already_has_the_tag() {
    let mut base = empty_vcs_snapshot();
    base.tags.push("wip".into());
    let payload = AddTag { tag: "wip".into(), index: None };
    let outcome = ColdMutationKind::diff(&payload, &base);
    assert_eq!(outcome.diff(), &crate::VcsDiff::default());
    assert!(outcome.messages().iter().any(|message| message.code.0 == "mutation.no-op"), "a duplicate add must carry a no-op message");
    assert!(ColdMutationKind::inverse(&payload, &base).expect("valid retained mutation inverse fixture").is_empty(), "inverse of a no-op add must have nothing to undo");
}

/// 🪧 26/08/16 MUTATION-OUTCOMES-MERGE-POLICIES-AND-FIRST-CLASS-CONFLICTS Pass 3 — the `remove`
/// family is this facet's only verb with a real Error `target-missing` path (`rename`/`change`/
/// `add` are all root-scoped or no-op-only here — see this lane's report for the full verb→family
/// mapping and reasoning). `assert_fatal_never_applies` has no meaningful call site: this facet
/// introduces no Fatal path (no `duplicate-id`/`invariant` verb in its vocabulary).
/// `assert_outcome_policy_matrix` is not landed under that name — only `assert_policy_matrix`.
#[semio_framework_async_macros::async_test]
async fn remove_tag_missing_target_is_error() {
    let base = empty_vcs_snapshot();
    let mutation = VcsDemoMutation::RemoveTag(RemoveTag { tag: "gone".into() });
    semio_os_kernel::os_spr::protocol_laws::assert_missing_target_is_error(&base, &mutation).await;
}

/// 🏷️ The three declarations of this vocabulary — the enum, [`KINDS`] and the committed
/// catalog — must agree, in spelling AND in order. The framework never parses Rust, so without
/// this test `KINDS` could drift from the enum and the catalog could keep measuring
/// `🌿️mutate-vcs-1` against a vocabulary the artifact no longer has.
#[test]
fn kinds_match_the_enum_and_the_catalog() {
    let descriptors = VcsDemoMutation::kinds();
    assert_eq!(KINDS.len(), descriptors.len(), "KINDS must name exactly one entry per declared variant");
    for (kind, descriptor) in KINDS.iter().zip(descriptors.iter()) {
        assert_eq!(*kind, descriptor.kind, "KINDS must match #[derive(dsl::Mutations)]'s own declaration order and spelling");
    }
    let manifest = runtime_fixture_text("../../../../../🔮️oracles/🔣️.json");
    for kind in KINDS {
        assert!(manifest.contains(&format!("\"{kind}\"")), "KINDS entry {kind:?} must also appear in the committed oracle manifest's catalog");
    }
    assert!(!manifest.contains("\"set-snapshot\"") && !manifest.contains("\"no-mutation\""), "whole-document replace is banned vocabulary here — the catalog must not smuggle it back in");
}

#[semio_framework_async_macros::async_test]
async fn dispatch_registers_semantic_descriptors() {
    register_vcs_demo_mutation_descriptors(::semio_framework_schema_state::StateClass::Artifact).expect("mutation descriptor registration");
    for kind in VcsDemoMutation::kinds() {
        assert!(protocol::is_approved_verb(kind.verb), "verb '{}' must be in APPROVED_VERBS", kind.verb);
    }
    assert_eq!(VcsDemoMutation::kinds().len(), 6);
}


/// 🏗 DSL txt carrier: serialize then deserialize must restore the snapshot exactly.
#[semio_framework_async_macros::async_test]
async fn txt_dsl_carrier_round_trips_exactly() {
    use semio_os_kernel::io::io_mechanism::{Deserializer, Serializer};
    use semio_framework::io_schema::IoPayload;
    let snapshot = crate::standards::v1::subsets::any::schema::empty_vcs_snapshot();
    let exported = semio_framework_test_original_snapshot_owners::with_encoding(|owner| semio_framework_async::poll::resolve_ready(crate::standards::v1::subsets::any::io::export::serializers::artifacts::txt::v_utf_8::any::VcsIntoTxt::serialize(&snapshot, &semio_os_kernel::io::io_mechanism::ArchiveChildren::empty(), &mut semio_os_kernel::io::io_mechanism::IoRunControl::encoding(owner.native(), semio_framework_test_original_snapshot_owners::original_grant())))).expect("dsl txt export");
    let IoPayload::Text(text) = exported.value else { panic!("txt is a text payload") };
    let back = semio_framework_test_original_snapshot_owners::with_decoding(|owner| semio_framework_async::poll::resolve_ready(crate::standards::v1::subsets::any::io::import::deserializers::artifacts::txt::v_utf_8::any::TxtIntoVcs::deserialize(&IoPayload::Text(text), &mut semio_os_kernel::io::io_mechanism::IoRunControl::decoding(owner.native(), semio_framework_test_original_snapshot_owners::original_grant())))).expect("dsl txt import");
    assert_eq!(back.value, snapshot);
}

fn runtime_fixture_text(relative: &str) -> &'static str {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(relative);
    Box::leak(std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("fixture {}: {error}", path.display())).into_boxed_str())
}
