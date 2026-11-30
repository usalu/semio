//! 🧪️ Keyed-diff algebra of En1992: same-key coalescing and the negative diff, over real mutation diffs.

use semio_s_artifact_norm_en1992_diff::En1992Diff;
use semio_s_artifact_norm_en1992_mut_resistance::change_action_vk::ChangeActionVk;
use semio_s_artifact_norm_en1992_mut_members::change_member_height::ChangeMemberHeight;
use semio_s_artifact_norm_en1992_mut_members::change_member_width::ChangeMemberWidth;
use semio_s_artifact_norm_en1992_mut_members::insert_member::InsertMember;
use semio_s_artifact_norm_en1992_mut_members::remove_member::RemoveMember;
use semio_s_artifact_norm_en1992_mut_members::change_member_order::ChangeMemberOrder;
use semio_s_artifact_norm_en1992_mutations::En1992Mutation;
use semio_s_artifact_norm_en1992_model::En1992Snapshot;
use protocol::{ColdDiffAlgebra as _, ColdMutation as _, DiffAlgebra as _, MutationDiff as _};
use protocol::ColdMutationDiff;

fn diff_of(mutation: &En1992Mutation, base: &En1992Snapshot) -> En1992Diff {
    let raised = mutation.diff(base);
    assert!(raised.messages().is_empty(), "{mutation:?} raised {:?}", raised.messages());
    raised.diff().clone()
}

fn width(base: &En1992Snapshot, value: f64) -> En1992Mutation {
    En1992Mutation::ChangeMemberWidth(ChangeMemberWidth { member_id: base.members[0].id.clone(), new_value: value })
}

#[semio_framework_async_macros::async_test]
async fn patches_on_one_row_coalesce_into_one_patch() {
    let base = En1992Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    let first = diff_of(&width(&base, 0.41), &base);
    let mid = protocol::apply_diff_cold(&first, &base).expect("first");
    let second = diff_of(&En1992Mutation::ChangeMemberHeight(ChangeMemberHeight { member_id: base.members[0].id.clone(), new_value: 0.77 }), &mid);
    let mut sum = first.clone();
    sum.absorb(second.clone());
    assert_eq!(sum.members.as_ref().expect("members").modified.len(), 1);
    protocol::os_spr::protocol_laws::assert_mutation_diff_absorb_law(&base, first, second).await;
}

#[semio_framework_async_macros::async_test]
async fn nested_action_patches_coalesce_by_action_id() {
    let base = En1992Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    let member = base.members.iter().find(|member| !member.actions.is_empty()).expect("member with actions").clone();
    let action = member.actions[0].id.clone();
    let set = |value: f64| En1992Mutation::ChangeActionVk(ChangeActionVk { member_id: member.id.clone(), action_id: action.clone(), new_value: value });
    let first = diff_of(&set(11.0), &base);
    let mid = protocol::apply_diff_cold(&first, &base).expect("first");
    let second = diff_of(&set(22.0), &mid);
    let mut sum = first.clone();
    sum.absorb(second.clone());
    let patches = &sum.members.as_ref().expect("members").modified;
    assert_eq!(patches.len(), 1);
    assert_eq!(patches[0].patch.actions.as_ref().expect("actions").modified.len(), 1);
    protocol::os_spr::protocol_laws::assert_mutation_diff_absorb_law(&base, first, second).await;
}

#[semio_framework_async_macros::async_test]
async fn insert_then_remove_cancels_and_remove_then_insert_replaces() {
    let base = En1992Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    let mut member = base.members[0].clone();
    member.id = "member-created".into();
    let insert = En1992Mutation::InsertMember(InsertMember { index: 1, member: member.clone() });
    let created = diff_of(&insert, &base);
    let mid = protocol::apply_diff_cold(&created, &base).expect("insert");
    let deleted = diff_of(&En1992Mutation::RemoveMember(RemoveMember { member_id: member.id.clone() }), &mid);
    let mut sum = created.clone();
    sum.absorb(deleted.clone());
    assert!(sum.is_empty(), "create∘delete must cancel: {sum:?}");
    protocol::os_spr::protocol_laws::assert_mutation_diff_absorb_law(&base, created, deleted).await;

    let index = 0;
    let existing = base.members[index].clone();
    let removed = diff_of(&En1992Mutation::RemoveMember(RemoveMember { member_id: existing.id.clone() }), &base);
    let mid = protocol::apply_diff_cold(&removed, &base).expect("remove");
    let restored = diff_of(&En1992Mutation::InsertMember(InsertMember { index, member: existing.clone() }), &mid);
    let mut sum = removed.clone();
    sum.absorb(restored.clone());
    assert_eq!(protocol::apply_diff_cold(&sum, &base).expect("replace"), base);
    protocol::os_spr::protocol_laws::assert_mutation_diff_absorb_law(&base, removed, restored).await;
}

#[semio_framework_async_macros::async_test]
async fn reorder_and_inverse_follow_the_negative_diff() {
    let base = En1992Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    let moved = diff_of(&En1992Mutation::ChangeMemberOrder(ChangeMemberOrder { from_index: 0, to_index: base.members.len() - 1 }), &base);
    let after = protocol::apply_diff_cold(&moved, &base).expect("reorder");
    assert_ne!(after, base);
    assert_eq!(protocol::apply_diff_cold(&moved.inverse(&base), &after).expect("inverse"), base);
}
