use super::*;

/// 🗂️ Every case editing path of EN1992 (add from the catalogue, set a number, typed unit row, set a choice, clear with the null set, duplicate, remove) resolves to the artifact's own mutations, and after each step the live report equals the full evaluation.
#[test]
fn every_case_editing_path_resolves_to_mutations_and_keeps_the_live_report_exact() {
    semio_s_plugin_norm_app_surface::assert_case_edit_paths::<En1992Family, semio_s_artifact_norm_en1992_checks::En1992Cases>(semio_s_artifact_norm_en1992_model::En1992Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De), |document| document.cases.clone(), |document, edit| semio_s_artifact_norm_en1992_mutations::resolve_edit(document, edit));
}

/// 🧽 The empty entry of the tightness picker clears the class of the member, a class sets it, and the same word stays text in any other field.
#[test]
fn the_empty_tightness_choice_clears_the_class_and_stays_text_elsewhere() {
    use semio_framework_value::DslValue;
    use semio_s_artifact_norm_en1992_mutations::{resolve_edit, En1992Mutation};
    use semio_s_plugin_norm_app_surface::NormEdit;
    let document = semio_s_artifact_norm_en1992_model::En1992Snapshot::compliant_office_frame();
    let member = document.members[0].id.clone();
    let edit = |path: &str, value: &str| resolve_edit(&document, &NormEdit::SetField { path: path.into(), value: DslValue::String(value.into()) }).expect("edit resolves");
    for path in ["members[0].tightness".to_string(), format!("members[id={member}].tightness")] {
        assert!(matches!(edit(&path, "none").as_slice(), [En1992Mutation::ClearMemberTightness(cleared)] if cleared.member_id == member), "{path}");
        assert!(matches!(edit(&path, "Tc1").as_slice(), [En1992Mutation::ChangeMemberTightness(changed)] if changed.member_id == member), "{path}");
    }
    assert!(matches!(edit("title", "none").as_slice(), [En1992Mutation::ChangeTitle(changed)] if changed.new_title == "none"));
}
