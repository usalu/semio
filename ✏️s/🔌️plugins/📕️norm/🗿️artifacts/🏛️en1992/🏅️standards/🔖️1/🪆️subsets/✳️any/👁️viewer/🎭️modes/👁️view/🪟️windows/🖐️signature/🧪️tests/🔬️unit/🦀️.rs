use crate::modes::view::windows::signature::*;
use semio_plugin::{TreeWindows, ViewModel};
use semio_s_artifact_norm_en1992_checks::evaluate_member;
use semio_s_artifact_norm_en1992_model::En1992Snapshot;
use semio_s_plugin_norm_compliance::{AnnexChoice, CheckReport};
use semio_ui_locale::{Locale, Terminology};

fn shown(window: &Signature, locale: Locale) -> String {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let document = En1992Snapshot::example(AnnexChoice::De);
    let mut report = CheckReport::default();
    document.members.iter().for_each(|member| report.extend(evaluate_member(&document, member)));
    let view = ViewModel::new(locale, Terminology::Native);
    semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(render(window, &document, &report, None, &TreeWindows::for_body(&view, window.body_key), locale).expect("the window renders"))).expect("the window projects")
}

#[test]
fn every_signature_window_declares_its_id_and_body_key_in_both_languages() {
    for window in &WINDOWS {
        let kind = definition(window);
        assert_eq!((kind.id.as_str(), kind.body_key.as_str()), (format!("norm-en1992-{}", window.role).as_str(), window.body_key));
        assert_eq!(kind.label.resolve(Terminology::Native, Locale::De).to_string(), window.de);
        assert_eq!(of_body(window.body_key).map(|found| found.role), Some(window.role));
    }
}

#[test]
fn the_section_designer_reads_in_english_and_german_and_offers_no_edit() {
    let (en, de) = (shown(&WINDOWS[0], Locale::En), shown(&WINDOWS[0], Locale::De));
    assert!(en.contains("RC section designer") && de.contains("Stahlbeton-Querschnittseditor"));
    for edit in ["setField", "setFields", "insertItem", "removeItem"] {
        assert!(!en.contains(edit) && !de.contains(edit), "a read-only window must not bind {edit}");
    }
}

#[test]
fn the_other_signature_windows_show_their_diagram_titles() {
    for (window, en, de) in [(&WINDOWS[1], "Section strains and stresses", "Querschnittsdehnungen und -spannungen"), (&WINDOWS[2], "M-N interaction", "M-N-Interaktion")] {
        assert!(shown(window, Locale::En).contains(en) && shown(window, Locale::De).contains(de), "{}", window.role);
    }
}
