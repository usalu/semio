use crate::text::*;
use semio_s_plugin_norm_compliance::AnnexChoice;
use semio_s_artifact_norm_en1996_model::MortarClass;
use semio_s_artifact_norm_en1996_mut_project::change_annex;
use semio_s_artifact_norm_en1996_mut_mortar::change_mortar_class;
use semio_s_artifact_norm_en1996_mut_walls::{change_support_sides, change_wall_height, change_wall_thickness, insert_wall, remove_wall};
use semio_s_artifact_norm_en1996_mut_units::change_unit_fb;
use semio_s_artifact_norm_en1996_mut_design_cases::{change_case_entry_id, change_case_label_de, change_case_label_en, insert_case, remove_case, change_case_number, change_case_text};
use semio_s_artifact_norm_en1996_model::En1996Snapshot;

/// 🎲️ The one document every demo case applies to.
fn demo_mutation_base() -> En1996Snapshot {
    En1996Snapshot::compliant_clay_wall()
}

/// 🎲️ One mutation of every variant, in a valid state of [`demo_mutation_base`].
fn every_mutation() -> Vec<En1996Mutation> {
    let base = demo_mutation_base();
    let wall = semio_s_artifact_norm_en1996_model::MasonryWall { id: "wall-new".into(), ..base.walls[0].clone() };
    let wall_id = base.walls[0].id.clone();
    let case = semio_s_artifact_norm_en1996_model::CaseRow { id: "case-new".into(), ..base.cases[0].clone() };
    let case_id = base.cases[0].id.clone();
    vec![
        En1996Mutation::ChangeAnnex(change_annex::ChangeAnnex { new_annex: AnnexChoice::En }),
        En1996Mutation::InsertWall(insert_wall::InsertWall { index: 1, wall }),
        En1996Mutation::RemoveWall(remove_wall::RemoveWall { id: wall_id.clone() }),
        En1996Mutation::ChangeWallThickness(change_wall_thickness::ChangeWallThickness { id: wall_id.clone(), new_thickness_m: 0.49 }),
        En1996Mutation::ChangeWallHeight(change_wall_height::ChangeWallHeight { id: wall_id.clone(), new_height_m: 2.5 }),
        En1996Mutation::ChangeUnitFb(change_unit_fb::ChangeUnitFb { id: wall_id.clone(), new_f_b_pa: 28e6 }),
        En1996Mutation::ChangeMortarClass(change_mortar_class::ChangeMortarClass { id: wall_id.clone(), new_mortar_class: MortarClass::M20 }),
        En1996Mutation::ChangeSupportSides(change_support_sides::ChangeSupportSides { id: wall_id.clone(), new_support_sides: 3 }),
        En1996Mutation::InsertCase(insert_case::InsertCase { index: 0, case: case.clone() }),
        En1996Mutation::RemoveCase(remove_case::RemoveCase { id: case_id.clone() }),
        En1996Mutation::ChangeCaseNumber(change_case_number::ChangeCaseNumber { case_id: case_id.clone(), key: "la_m".into(), value: Some(3.0) }),
        En1996Mutation::ChangeCaseNumber(change_case_number::ChangeCaseNumber { case_id: case_id.clone(), key: "la_m".into(), value: None }),
        En1996Mutation::ChangeCaseText(change_case_text::ChangeCaseText { case_id: case_id.clone(), key: "support".into(), value: Some("simple".into()) }),
        En1996Mutation::ChangeCaseLabelEn(change_case_label_en::ChangeCaseLabelEn { case_id: case_id.clone(), new_value: "Arching".into() }),
        En1996Mutation::ChangeCaseLabelDe(change_case_label_de::ChangeCaseLabelDe { case_id: case_id.clone(), new_value: "Gewölbewirkung".into() }),
        En1996Mutation::ChangeCaseEntryId(change_case_entry_id::ChangeCaseEntryId { case_id: case_id.clone(), new_value: "M-31".into() }),
    ]
}

#[semio_framework_async_macros::async_test]
async fn op_text_round_trips_change_annex() {
    semio_os_store_test_support::assert_op_line_round_trip(&En1996Mutation::ChangeAnnex(change_annex::ChangeAnnex { new_annex: AnnexChoice::En }));
}

#[semio_framework_async_macros::async_test]
async fn every_variant_op_text_round_trips() {
    for mutation in every_mutation() {
        semio_os_store_test_support::assert_op_line_round_trip(&mutation);
    }
}

#[test]
fn every_demo_case_resolves_its_ids_and_is_accepted() {
    let base = demo_mutation_base();
    let mutations = every_mutation();
    let row_operations = mutations.iter().filter(|mutation| !matches!(mutation, En1996Mutation::InsertCase(_))).cloned().collect();
    let failures = semio_os_store_test_support::mutation_demo_case_failures(&base, row_operations);
    assert!(failures.is_empty(), "{} demo case breach(es): {failures:#?}", failures.len());
    let insertion = mutations.iter().find(|mutation| matches!(mutation, En1996Mutation::InsertCase(_))).expect("demo case insertion");
    let En1996Mutation::InsertCase(payload) = insertion else { unreachable!() };
    assert_eq!(payload.case.entry_id, base.cases[0].entry_id);
    let outcome = protocol::ColdMutation::diff(insertion, &base);
    let protocol::MutationAdmission::Admitted(outcome) = outcome.admit() else { panic!("admitted catalogue case insertion") };
    let after = protocol::apply_diff_cold(outcome.diff(), &base).expect("applied catalogue case insertion");
    assert_eq!(after.cases.len(), base.cases.len() + 1);
    assert_eq!(after.cases[payload.index], payload.case);
}

/// 🕳️ A case input edit without its `value` is refused; an explicit `null` is read as the removal.
#[test]
fn a_case_input_without_its_value_is_refused_and_null_removes_it() {
    let removals = [
        ("ChangeCaseNumber", En1996Mutation::ChangeCaseNumber(change_case_number::ChangeCaseNumber { case_id: "case".into(), key: "input".into(), value: None })),
        ("ChangeCaseText", En1996Mutation::ChangeCaseText(change_case_text::ChangeCaseText { case_id: "case".into(), key: "input".into(), value: None })),
    ];
    for (kind, removal) in removals {
        let error = decode_en1996_mutation_json(&format!(r#"{{"{kind}":{{"caseId":"case","key":"input"}}}}"#)).expect_err("the schema requires the value");
        assert!(error.contains("value"), "{kind}: {error}");
        assert_eq!(decode_en1996_mutation_json(&format!(r#"{{"{kind}":{{"caseId":"case","key":"input","value":null}}}}"#)).expect("null is a value"), removal);
    }
}
