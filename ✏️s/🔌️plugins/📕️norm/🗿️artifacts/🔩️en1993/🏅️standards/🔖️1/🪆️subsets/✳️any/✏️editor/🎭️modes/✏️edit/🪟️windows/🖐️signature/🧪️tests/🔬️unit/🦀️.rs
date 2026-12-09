use crate::modes::edit::windows::signature::*;
use semio_plugin::{TreeWindows, ViewModel};
use semio_s_artifact_norm_en1993_model::En1993Snapshot;
use semio_s_plugin_norm_compliance::CheckReport;
use semio_ui_locale::{Locale, Terminology};

pub(crate) fn document() -> En1993Snapshot {
    En1993Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De)
}

pub(crate) fn report_of(document: &En1993Snapshot) -> CheckReport {
    semio_s_artifact_norm_en1993_checks::check_full_steel_structure(document)
}

pub(crate) fn render_text(render: impl Fn(&TreeWindows<'_>, Locale) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode>, locale: Locale) -> String {
    let _arena = semio_s_plugin_norm_app_surface::law_ui_arena();
    let view = ViewModel::new(locale, Terminology::Native);
    let node = render(&TreeWindows::for_body(&view, "norm.en1993.test"), locale).expect("the window renders");
    semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node)).expect("project the window")
}

fn find<'a>(gestures: &'a [Gesture], id: &str) -> &'a Gesture {
    gestures.iter().find(|gesture| gesture.id == id).unwrap_or_else(|| panic!("gesture {id} in {:?}", gestures.iter().map(|g| &g.id).collect::<Vec<_>>()))
}

#[test]
fn the_catalogue_picker_writes_the_section_id_and_marks_the_current_section() {
    let document = document();
    let member = &document.members[0];
    let gestures = profile_gestures(&document, member);
    assert_eq!(gestures.len(), document.sections.len());
    let current = find(&gestures, &format!("section.{}", member.section_id));
    assert_eq!(current.selected, Some(true));
    assert_eq!(current.path, format!("members[id={}].sectionId", member.id));
    assert_eq!(current.value, Value::Text(member.section_id.clone()));
}

#[test]
fn the_buckling_gestures_write_both_lengths_as_factors_of_the_member_length() {
    let document = document();
    let member = &document.members[0];
    let gestures = buckling_gestures(member);
    assert_eq!(gestures.len(), 8);
    let half = find(&gestures, "length-z.0.5");
    assert_eq!(half.path, format!("members[id={}].bucklingLengthZ", member.id));
    assert_eq!(half.value, Value::Number(0.5 * member.length));
    assert_eq!(find(&gestures, "length-y.1.0").selected, Some((member.buckling_length_y - member.length).abs() < 1.0e-6));
}

#[test]
fn the_connection_gestures_step_rows_bolts_and_the_catalogue_diameter() {
    let document = document();
    let joint = &document.joints[0];
    let gestures = connection_gestures(joint);
    assert_eq!(find(&gestures, "more-rows").value, Value::Number(f64::from(joint.bolt_rows + 1)));
    assert_eq!(find(&gestures, "more-per-row").path, format!("joints[id={}].boltsPerRow", joint.id));
    assert_eq!(find(&gestures, "larger-bolt").value, Value::Number(0.022));
    assert_eq!(find(&gestures, "smaller-bolt").value, Value::Number(0.016));
    let mut single = joint.clone();
    single.bolt_rows = 1;
    assert!(!connection_gestures(&single).iter().any(|gesture| gesture.id == "fewer-rows"));
}

#[test]
fn the_focus_picks_the_member_or_the_joint_and_falls_back_to_the_first() {
    let document = document();
    let joint = &document.joints[0];
    assert_eq!(member_of(&document, Some(&joint.id)).map(|m| m.id.as_str()), Some(joint.member_id.as_str()));
    assert_eq!(joint_of(&document, Some(&joint.member_id)).map(|j| j.id.as_str()), Some(joint.id.as_str()));
    assert_eq!(member_of(&document, Some("nothing")).map(|m| m.id.as_str()), document.members.first().map(|m| m.id.as_str()));
    assert_eq!(joint_of(&document, None).map(|j| j.id.as_str()), document.joints.first().map(|j| j.id.as_str()));
}

#[test]
fn a_document_without_the_subject_shows_a_hint_in_both_languages() {
    for (locale, hint) in [(Locale::En, "no steel member"), (Locale::De, "kein Stahlbauteil")] {
        let shown = render_text(|_, locale| missing("The document has no steel member.", "Das Dokument enthält kein Stahlbauteil.", locale), locale);
        assert!(shown.contains(hint), "{locale:?}: {shown}");
    }
}
