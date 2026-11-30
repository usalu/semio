use semio_s_artifact_norm_en1991_mut_gravity_floors::GravityFloorsMutation;
use semio_s_artifact_norm_en1991_diff::*;
use semio_s_artifact_norm_en1991_mutations::En1991Mutation;
use protocol::{apply_diff_cold, DiffAlgebra, Mutation as _, MutationDiff};
use protocol::ColdMutationDiff;
use semio_s_artifact_norm_en1991_model::En1991Snapshot;

/// 🔺️ A floor change patches only that floor's field; the document settings and the other lists stay untouched.
#[test]
fn change_floor_diff_patches_only_its_field() {
    let base = En1991Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    let mutation = En1991Mutation::GravityFloors(GravityFloorsMutation::ChangeFloorAssumedQk(semio_s_artifact_norm_en1991_mut_gravity_floors::change_floor_assumed_qk::ChangeFloorAssumedQk { id: base.floors[0].id.clone(), new_assumed_qk: base.floors[0].assumed_qk + 100.0 }));
    let outcome = protocol::ColdMutation::diff(&mutation, &base);
    let diff = outcome.diff();
    assert!(diff.annex.is_none() && diff.roofs.is_empty() && diff.wind_faces.is_empty());
    assert_eq!(diff.floors.modified.len(), 1);
    assert_eq!(diff.floors.modified[0].patch.assumed_qk, Some(base.floors[0].assumed_qk + 100.0));
    let mut expected = base.clone();
    expected.floors[0].assumed_qk += 100.0;
    assert_eq!(apply_diff_cold(diff, &base).expect("valid mutation diff"), expected);
}

/// 🧲 `absorb` coalesces a create followed by its delete into nothing and keeps sequential semantics for patches.
#[test]
fn absorb_cancels_a_create_followed_by_its_delete() {
    let base = En1991Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    let mut floor = base.floors[0].clone();
    floor.id = "floor-extra".into();
    let mut sum = protocol::ColdMutation::diff(&En1991Mutation::GravityFloors(GravityFloorsMutation::InsertFloor(semio_s_artifact_norm_en1991_mut_gravity_floors::insert_floor::InsertFloor { index: 1, item: floor })), &base).diff().clone();
    let mid = apply_diff_cold(&sum, &base).expect("the insertion applies");
    sum.absorb(En1991Diff { floors: En1991FloorDelta::removal(&mid.floors, 1), ..Default::default() });
    assert!(sum.is_empty());
}

