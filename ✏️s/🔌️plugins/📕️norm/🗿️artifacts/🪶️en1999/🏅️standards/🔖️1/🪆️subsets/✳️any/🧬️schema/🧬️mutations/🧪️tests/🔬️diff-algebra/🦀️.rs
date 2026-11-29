//! 🧪️ Keyed-diff algebra of En1999: nested-key coalescing, list-setter rows and the negative diff.

use semio_s_artifact_norm_en1999_mut_member_more::MemberMoreMutation;
use semio_s_artifact_norm_en1999_mut_members::MembersMutation;
use semio_s_artifact_norm_en1999_mut_members_more::MembersMoreMutation;
use semio_s_artifact_norm_en1999_diff::En1999Diff;
use semio_s_artifact_norm_en1999_mut_members::insert_member::InsertMember;
use semio_s_artifact_norm_en1999_mut_members::change_member_buckling_length::ChangeMemberBucklingLength;
use semio_s_artifact_norm_en1999_mut_member::change_member_length::ChangeMemberLength;
use semio_s_artifact_norm_en1999_mut_members::change_plate_thickness::ChangePlateThickness;
use semio_s_artifact_norm_en1999_mut_members::remove_member::RemoveMember;
use crate::En1999Mutation;
use semio_s_artifact_norm_en1999_model::En1999Snapshot;
use protocol::{ColdDiffAlgebra as _, ColdMutation as _, DiffAlgebra as _, Mutation as _, MutationDiff as _};
use protocol::ColdMutationDiff;

fn diff_of(mutation: &En1999Mutation, base: &En1999Snapshot) -> En1999Diff {
    let raised = mutation.diff(base);
    assert!(raised.messages().is_empty(), "{mutation:?} raised {:?}", raised.messages());
    raised.diff().clone()
}

async fn law(base: &En1999Snapshot, first: &En1999Mutation, second: impl Fn(&En1999Snapshot) -> En1999Mutation) -> En1999Diff {
    let d1 = diff_of(first, base);
    let mid = protocol::apply_diff_cold(&d1, base).expect("first");
    let d2 = diff_of(&second(&mid), &mid);
    let mut sum = d1.clone();
    sum.absorb(d2.clone());
    protocol::os_spr::protocol_laws::assert_mutation_diff_absorb_law(base, d1, d2).await;
    sum
}

fn buckling(base: &En1999Snapshot, axis: &str, value: f64) -> En1999Mutation {
    En1999Mutation::Members(MembersMutation::ChangeMemberBucklingLength(ChangeMemberBucklingLength { member_id: base.members[0].id.clone(), axis: axis.into(), new_length: value }))
}

#[semio_framework_async_macros::async_test]
async fn buckling_patches_on_one_member_coalesce_into_one_patch() {
    let base = En1999Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    let sum = law(&base, &buckling(&base, "y", 2.5), |mid| buckling(mid, "z", 3.5)).await;
    let rows = sum.members.expect("members");
    assert_eq!(rows.modified.len(), 1);
    assert_eq!(rows.modified[0].patch.buckling_length_y, Some(2.5));
    assert_eq!(rows.modified[0].patch.buckling_length_z, Some(3.5));
}

#[semio_framework_async_macros::async_test]
async fn nested_element_patches_coalesce_by_element_id() {
    let base = En1999Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    let section = base.sections.iter().find(|section| !section.elements.is_empty()).expect("section with elements").clone();
    let set = |value: f64| En1999Mutation::MembersMore(MembersMoreMutation::ChangePlateThickness(ChangePlateThickness { section_id: section.id.clone(), element_id: section.elements[0].id.clone(), new_thickness: value }));
    let sum = law(&base, &set(0.004), |_| set(0.006)).await;
    let patches = sum.sections.expect("sections").modified;
    assert_eq!(patches.len(), 1);
    assert_eq!(patches[0].patch.elements.as_ref().expect("elements").modified.len(), 1);
}

#[semio_framework_async_macros::async_test]
async fn add_then_remove_cancels_and_remove_then_add_replaces() {
    let base = En1999Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    let mut member = base.members[0].clone();
    member.id = "member-created".into();
    let sum = law(&base, &En1999Mutation::MembersMore(MembersMoreMutation::InsertMember(InsertMember { index: 1, member: member.clone() })), |_| En1999Mutation::MembersMore(MembersMoreMutation::RemoveMember(RemoveMember { id: member.id.clone() }))).await;
    assert!(sum.is_empty(), "create∘delete must cancel: {sum:?}");
    let existing = base.members[0].clone();
    let sum = law(&base, &En1999Mutation::MembersMore(MembersMoreMutation::RemoveMember(RemoveMember { id: existing.id.clone() })), |_| En1999Mutation::MembersMore(MembersMoreMutation::InsertMember(InsertMember { index: 0, member: existing.clone() }))).await;
    assert_eq!(protocol::apply_diff_cold(&sum, &base).expect("replace"), base);
}

#[semio_framework_async_macros::async_test]
async fn a_typed_leaf_names_one_row_and_inverts() {
    let base = En1999Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    let mutation = En1999Mutation::MemberMore(MemberMoreMutation::ChangeMemberLength(ChangeMemberLength { member_id: base.members[0].id.clone(), new_length: base.members[0].length + 1.0 }));
    let forward = diff_of(&mutation, &base);
    let after = protocol::apply_diff_cold(&forward, &base).expect("apply");
    assert_eq!(after.members[0].length, base.members[0].length + 1.0);
    assert_eq!(protocol::apply_diff_cold(&forward.inverse(&base), &after).expect("inverse"), base);
    protocol::os_spr::protocol_laws::assert_mutation_inverse_sum_law(&mutation, &base).await;
}
