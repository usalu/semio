use crate::modes::view::windows::signature::*;
use semio_plugin::{TreeWindows, ViewModel};
use semio_s_artifact_norm_en1993_model::En1993Snapshot;
use semio_s_plugin_norm_compliance::AnnexChoice;
use semio_ui_locale::{Locale, Terminology};

fn shown(window: &Signature, locale: Locale) -> String {
    let _arena = semio_s_plugin_norm_app_surface::law_ui_arena();
    let document = En1993Snapshot::example(AnnexChoice::De);
    let report = semio_s_artifact_norm_en1993_inferences::live::responsive(&document, semio_s_plugin_norm_app_surface::PAINT_BUDGET, &live()).0;
    let view = ViewModel::new(locale, Terminology::Native);
    let node = render(window, &document, &report, None, &TreeWindows::for_body(&view, window.body_key), locale).expect("the window renders");
    semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node)).expect("project the window")
}

#[test]
fn every_signature_window_declares_its_id_and_body_key_in_both_languages() {
    for window in &WINDOWS {
        let kind = definition(window);
        assert_eq!((kind.id.as_str(), kind.body_key.as_str()), (format!("norm-en1993-{}", window.role).as_str(), window.body_key));
        assert_eq!(kind.label.resolve(Terminology::Native, Locale::En).to_string(), window.en);
        assert_eq!(kind.label.resolve(Terminology::Native, Locale::De).to_string(), window.de);
        assert_eq!(of_body(window.body_key).map(|found| found.role), Some(window.role));
    }
}

#[test]
fn each_window_shows_its_drawing_in_english_and_german_and_offers_no_edit() {
    for (window, en, de) in [(&WINDOWS[0], "Profile and section class", "Profil und Querschnittsklasse"), (&WINDOWS[1], "Flexural buckling curves", "Knicklinien"), (&WINDOWS[2], "Bolted connection layout", "Schraubenbild des Anschlusses")] {
        let (shown_en, shown_de) = (shown(window, Locale::En), shown(window, Locale::De));
        assert!(shown_en.contains(en) && shown_de.contains(de), "{}", window.role);
        for edit in ["setField", "setFields", "insertItem", "removeItem"] {
            assert!(!shown_en.contains(edit) && !shown_de.contains(edit), "a read-only window must not bind {edit}");
        }
    }
}

#[test]
fn a_joint_window_targets_the_joint_and_a_member_window_the_member() {
    let document = En1993Snapshot::example(AnnexChoice::De);
    let joint = &document.joints[0];
    assert_eq!(target(&document, Subject::Joint, None), Some((joint.member_id.as_str(), joint.id.as_str())));
    assert_eq!(target(&document, Subject::Member, Some(&joint.id)).map(|(member, _)| member), Some(joint.member_id.as_str()));
}

/// 🪟️ The request of the window of the running test: its owner is the test thread, so tests running in parallel never share a retained evaluation.
fn live() -> semio_s_plugin_norm_compliance::LiveRequest {
    semio_s_plugin_norm_compliance::LiveRequest::of_thread(semio_s_plugin_norm_compliance::incremental_evaluation::CancelToken::never())
}
