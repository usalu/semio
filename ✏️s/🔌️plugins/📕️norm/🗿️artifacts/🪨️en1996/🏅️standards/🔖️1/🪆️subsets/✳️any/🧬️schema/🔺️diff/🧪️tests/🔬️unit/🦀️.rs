use semio_s_plugin_norm_compliance::AnnexChoice;
use semio_s_artifact_norm_en1996_mut_project::change_annex::ChangeAnnex;
use semio_s_artifact_norm_en1996_diff::En1996Diff;
use semio_s_artifact_norm_en1996_mutations::En1996Mutation;
use semio_s_artifact_norm_en1996_model::En1996Snapshot;
use protocol::{apply_diff_cold, DiffAlgebra, ColdMutation, Mutation};

#[test]
fn change_annex_diff_updates_only_annex() {
    let base = En1996Snapshot::compliant_clay_wall();
    let mutation = En1996Mutation::ChangeAnnex(ChangeAnnex { new_annex: AnnexChoice::En });
    let outcome = ::semio_os_kernel::ColdMutation::diff(&mutation, &base);
    let mut expected = base.clone();
    expected.annex = AnnexChoice::En;
    assert_eq!(apply_diff_cold(outcome.diff(), &base).expect("valid mutation diff"), expected);
}

#[test]
fn absorb_of_two_steps_equals_their_sequence() {
    let base = En1996Snapshot::compliant_clay_wall();
    let first = ::semio_os_kernel::ColdMutation::diff(&En1996Mutation::ChangeStoreys(semio_s_artifact_norm_en1996_mut_project::change_storeys::ChangeStoreys { new_storeys: 7 }), &base).diff().clone();
    let mid = apply_diff_cold(&first, &base).expect("first applies");
    let second = ::semio_os_kernel::ColdMutation::diff(&En1996Mutation::ChangeWallLength(semio_s_artifact_norm_en1996_mut_walls::change_wall_length::ChangeWallLength { id: base.walls[0].id.clone(), new_length_m: 9.5 }), &mid).diff().clone();
    let after = apply_diff_cold(&second, &mid).expect("second applies");
    let mut sum = first;
    <En1996Diff as protocol::ColdMutationDiff<En1996Snapshot>>::absorb(&mut sum, second);
    assert_eq!(apply_diff_cold(&sum, &base).expect("sum applies"), after);
}
