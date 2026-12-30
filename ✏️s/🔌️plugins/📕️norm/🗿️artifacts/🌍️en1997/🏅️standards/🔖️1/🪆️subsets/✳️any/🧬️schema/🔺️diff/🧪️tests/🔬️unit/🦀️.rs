//! 🧪️ Keyed-diff algebra of En1997: same-key coalescing, position tracking and the negative diff.

use semio_s_artifact_norm_en1997_diff::En1997Diff;
use semio_s_artifact_norm_en1997_mut_foundations::change_footing_embedment::ChangeFootingEmbedment;
use semio_s_artifact_norm_en1997_mut_foundations::change_footing_width::ChangeFootingWidth;
use semio_s_artifact_norm_en1997_mut_foundations::insert_footing::InsertFooting;
use semio_s_artifact_norm_en1997_mut_foundations::remove_footing::RemoveFooting;
use semio_s_artifact_norm_en1997_mutations::En1997Mutation;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;
use protocol::{DiffAlgebra as _, Mutation as _, MutationDiff as _};
use protocol::ColdMutationDiff;
use protocol::{ColdDiffAlgebra as _, ColdMutation as _};
use semio_s_artifact_norm_en1997_mut_foundations::FoundationsMutation;
use semio_s_artifact_norm_en1997_mut_foundations_more::FoundationsMoreMutation;

fn base() -> En1997Snapshot {
    let mut base = En1997Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    let mut extra = base.footings[0].clone();
    extra.id = "footing-extra".into();
    base.footings.push(extra);
    base
}

fn diff_of(mutation: &En1997Mutation, base: &En1997Snapshot) -> En1997Diff {
    let raised = mutation.diff(base);
    assert!(raised.messages().is_empty(), "{mutation:?} raised {:?}", raised.messages());
    raised.diff().clone()
}

fn fresh(base: &En1997Snapshot) -> semio_s_artifact_norm_en1997_model::SpreadFoundation {
    let mut footing = base.footings[0].clone();
    footing.id = "footing-created".into();
    footing
}

async fn law(base: &En1997Snapshot, first: &En1997Mutation, second: impl Fn(&En1997Snapshot) -> En1997Mutation) -> En1997Diff {
    let d1 = diff_of(first, base);
    let mid = protocol::apply_diff_cold(&d1, base).expect("first");
    let d2 = diff_of(&second(&mid), &mid);
    let mut sum = d1.clone();
    sum.absorb(d2.clone());
    protocol::os_spr::protocol_laws::assert_mutation_diff_absorb_law(base, d1, d2).await;
    sum
}

#[semio_framework_async_macros::async_test]
async fn patches_on_one_row_coalesce_into_one_patch() {
    let base = base();
    let id = base.footings[0].id.clone();
    let sum = law(&base, &En1997Mutation::Foundations(FoundationsMutation::ChangeFootingWidth(ChangeFootingWidth { id: id.clone(), new_width: 2.9 })), |_| En1997Mutation::Foundations(FoundationsMutation::ChangeFootingEmbedment(ChangeFootingEmbedment { id: id.clone(), new_embedment: 1.7 }))).await;
    let rows = sum.footings.expect("footings");
    assert_eq!(rows.modified.len(), 1);
    assert_eq!(rows.modified[0].patch.width, Some(2.9));
    assert_eq!(rows.modified[0].patch.embedment, Some(1.7));
}

#[semio_framework_async_macros::async_test]
async fn insert_then_remove_cancels_and_a_patch_on_an_added_row_folds_into_it() {
    let base = base();
    let created = fresh(&base);
    let sum = law(&base, &En1997Mutation::FoundationsMore(FoundationsMoreMutation::InsertFooting(InsertFooting { index: 1, footing: created.clone() })), |_| En1997Mutation::FoundationsMore(FoundationsMoreMutation::RemoveFooting(RemoveFooting { index: 1 }))).await;
    assert!(sum.is_empty(), "create∘delete must cancel: {sum:?}");
    let sum = law(&base, &En1997Mutation::FoundationsMore(FoundationsMoreMutation::InsertFooting(InsertFooting { index: 0, footing: created.clone() })), |_| En1997Mutation::Foundations(FoundationsMutation::ChangeFootingWidth(ChangeFootingWidth { id: created.id.clone(), new_width: 3.3 }))).await;
    let rows = sum.footings.expect("footings");
    assert!(rows.modified.is_empty(), "{:?} with inserted {:?}", rows.modified, rows.inserted.iter().map(|row| (&row.row.id, row.index)).collect::<Vec<_>>());
    assert_eq!(rows.inserted[0].row.width, 3.3);
    assert_eq!(rows.inserted[0].index, 0);
}

#[semio_framework_async_macros::async_test]
async fn remove_then_insert_replaces_the_row_in_place() {
    let base = base();
    let removed = base.footings[0].clone();
    let sum = law(&base, &En1997Mutation::FoundationsMore(FoundationsMoreMutation::RemoveFooting(RemoveFooting { index: 0 })), |_| En1997Mutation::FoundationsMore(FoundationsMoreMutation::InsertFooting(InsertFooting { index: 0, footing: removed.clone() }))).await;
    assert_eq!(protocol::apply_diff_cold(&sum, &base).expect("replace"), base);
}

#[semio_framework_async_macros::async_test]
async fn inverse_follows_the_state() {
    let base = base();
    let inserted = diff_of(&En1997Mutation::FoundationsMore(FoundationsMoreMutation::InsertFooting(InsertFooting { index: 0, footing: fresh(&base) })), &base);
    let after = protocol::apply_diff_cold(&inserted, &base).expect("insert");
    assert_eq!(protocol::apply_diff_cold(&inserted.inverse(&base), &after).expect("inverse"), base);
    let removed = diff_of(&En1997Mutation::FoundationsMore(FoundationsMoreMutation::RemoveFooting(RemoveFooting { index: 0 })), &base);
    let after = protocol::apply_diff_cold(&removed, &base).expect("remove");
    assert_eq!(protocol::apply_diff_cold(&removed.inverse(&base), &after).expect("inverse"), base);
}

#[semio_framework_async_macros::async_test]
async fn precaution_evidence_set_clear_and_inverse_replay() {
    use semio_s_artifact_norm_en1997_model::PrecautionConclusion;
    use semio_s_artifact_norm_en1997_mut_load_case::{LoadCaseMutation, change_load_case_precautions::ChangeLoadCasePrecautions};
    let base = base();
    let footing_id = base.footings[0].id.clone();
    let id = base.footings[0].load_cases[0].id.clone();
    let event = |reference: Option<&str>, assessment: Option<&str>, conclusion: Option<PrecautionConclusion>| En1997Mutation::LoadCase(LoadCaseMutation::ChangeLoadCasePrecautions(ChangeLoadCasePrecautions { footing_id: footing_id.clone(), id: id.clone(), reference: reference.map(str::to_owned), assessment: assessment.map(str::to_owned), conclusion }));
    let first = diff_of(&event(Some("drawing"), Some("review"), Some(PrecautionConclusion::Adequate)), &base);
    let after = protocol::apply_diff_cold(&first, &base).expect("set evidence");
    assert_eq!(after.footings[0].load_cases[0].precaution_reference.as_deref(), Some("drawing"));
    let second = diff_of(&event(None, Some("review"), Some(PrecautionConclusion::Inadequate)), &after);
    let wire = serde_json::to_string(&second).expect("serialize clear");
    let replay: En1997Diff = serde_json::from_str(&wire).expect("deserialize clear");
    let cleared = protocol::apply_diff_cold(&replay, &after).expect("clear evidence");
    assert_eq!(cleared.footings[0].load_cases[0].precaution_reference, None);
    assert_eq!(protocol::apply_diff_cold(&second.inverse(&after), &cleared).expect("inverse"), after);
    protocol::os_spr::protocol_laws::assert_mutation_diff_absorb_law(&base, first, second).await;
}

#[semio_framework_async_macros::async_test]
async fn footing_interface_evidence_set_clear_and_inverse_replay() {
    use semio_s_artifact_norm_en1997_mut_footing::{FootingMutation, change_footing_interface::ChangeFootingInterface};
    let base = base();
    let id = base.footings[0].id.clone();
    let event = |friction_deg, reference: Option<&str>| En1997Mutation::Footing(FootingMutation::ChangeFootingInterface(ChangeFootingInterface { id: id.clone(), friction_deg, reference: reference.map(str::to_owned) }));
    let first = diff_of(&event(Some(20.0), Some("ground report 7")), &base);
    let after = protocol::apply_diff_cold(&first, &base).expect("set evidence");
    assert_eq!(after.footings[0].base_interface_friction_deg, Some(20.0));
    let second = diff_of(&event(None, Some("ground report 7")), &after);
    let wire = serde_json::to_string(&second).expect("serialize clear");
    let replay: En1997Diff = serde_json::from_str(&wire).expect("deserialize clear");
    let cleared = protocol::apply_diff_cold(&replay, &after).expect("clear evidence");
    assert_eq!(cleared.footings[0].base_interface_friction_deg, None);
    assert_eq!(protocol::apply_diff_cold(&second.inverse(&after), &cleared).expect("inverse"), after);
    protocol::os_spr::protocol_laws::assert_mutation_diff_absorb_law(&base, first, second).await;
}
