use crate::PlaybookSnapshot;
use crate::standards::v1::subsets::any::schema::mutations::*;
use protocol::os_spr::protocol_laws::{assert_mutation_diff_absorb_law, assert_mutation_inverse_law, assert_mutation_inverse_sum_law};
use protocol::{ColdMutation as _, MutationKind};
use protocol::SemanticMutation;

fn titled(title: Option<&str>) -> PlaybookSnapshot {
    PlaybookSnapshot { title: title.map(str::to_string), ..PlaybookSnapshot::default() }
}

//#region 🔖️MutationLaws
#[semio_framework_async_macros::async_test]
async fn change_title_inverse_law() {
    assert_mutation_inverse_law(&titled(None), &PlaybookMutation::ChangeTitle(ChangeTitle { new_title: Some("Recipe".into()) })).await;
    assert_mutation_inverse_sum_law(&PlaybookMutation::ChangeTitle(ChangeTitle { new_title: Some("Recipe".into()) }), &titled(None)).await;
    assert_mutation_inverse_law(&titled(Some("Recipe")), &PlaybookMutation::ChangeTitle(ChangeTitle { new_title: None })).await;
    assert_mutation_inverse_sum_law(&PlaybookMutation::ChangeTitle(ChangeTitle { new_title: None }), &titled(Some("Recipe"))).await;
}

#[semio_framework_async_macros::async_test]
async fn change_title_diff_absorb_law() {
    let base = titled(None);
    let first = ChangeTitle { new_title: Some("Draft".into()) }.diff(&base).into_parts().0;
    let middle = protocol::apply_diff_cold(&first, &base).expect("valid mutation diff");
    let second = ChangeTitle { new_title: Some("Recipe".into()) }.diff(&middle).into_parts().0;
    assert_mutation_diff_absorb_law(&base, first, second).await;
}

/// 🪆️ The title edit is a single-field patch: it never replaces the `flow` coordinate the steps live behind.
#[test]
fn change_title_never_touches_the_flow_coordinate() {
    let diff = ChangeTitle { new_title: Some("Recipe".into()) }.diff(&titled(None)).into_parts().0;
    assert!(diff.flow.is_none() && diff.artifact.is_none());
    assert_eq!(diff.title, Some(Some("Recipe".into())));
}

#[semio_framework_async_macros::async_test]
async fn dispatch_registers_semantic_descriptors() {
    register_playbook_mutation_descriptors(::semio_framework_schema_state::StateClass::Artifact).expect("mutation descriptor registration");
    for kind in PlaybookMutation::kinds() {
        assert!(protocol::is_approved_verb(kind.verb), "verb '{}' must be in APPROVED_VERBS", kind.verb);
    }
    assert_eq!(PlaybookMutation::kinds().len(), 1, "steps and blocks are edited on the flow child's lane, never by a parent leaf");
}
//#endregion 🔖️MutationLaws

#[test]
fn persisted_receiving_uses_the_authored_tagged_operation_source() {
    use protocol::OpBinary;
    let operation = PlaybookMutation::ChangeTitle(ChangeTitle { new_title: Some("Recipe".into()) });
    let bytes = operation.encode_op().expect("authored operation wire");
    let wire = <PlaybookMutation as semio_os_kernel::ArtifactPersistedOperation>::install_persisted_receiving(semio_os_kernel::ArtifactOperationWire::semantic::<PlaybookSnapshot>().with_batch_digest());
    assert_eq!(bytes[0], 1);
    assert!(bytes[1] < 128);
    let semio_os_kernel::ArtifactPreparedOperationSource::Pack { tag, .. } = wire.source(&operation).expect("installed operation source") else { panic!("persisted source must stream the authored tagged record") };
    assert_eq!(tag, u64::from(bytes[1]));
    semio_os_kernel::os_dsl::original_receiving::check_receiving_round_trip(std::slice::from_ref(&operation)).expect("original cursor receives authored operation bytes");
    assert_eq!(<PlaybookMutation as OpBinary>::decode_op(&bytes).expect("authored round trip"), operation);
}
