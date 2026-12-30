use crate::modes::view::windows::signature::*;
use semio_plugin::{TreeWindows, ViewModel};
use semio_s_artifact_norm_en1994_model::En1994Snapshot;
use semio_s_plugin_norm_compliance::AnnexChoice;
use semio_ui_locale::{Locale, Terminology};

fn shown(window: &Signature, locale: Locale) -> String {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let document = En1994Snapshot::example(AnnexChoice::De);
    let report = semio_s_artifact_norm_en1994_inferences::live::report(&document, &live());
    let view = ViewModel::new(locale, Terminology::Native);
    semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(render(window, &document, &report, None, &TreeWindows::for_body(&view, window.body_key), locale).expect("the window renders"))).expect("the window projects")
}

#[test]
fn every_signature_window_declares_its_id_and_body_key_in_both_languages() {
    for window in &WINDOWS {
        let kind = definition(window);
        assert_eq!((kind.id.as_str(), kind.body_key.as_str()), (format!("norm-en1994-{}", window.role).as_str(), window.body_key));
        assert_eq!(kind.label.resolve(Terminology::Native, Locale::En).to_string(), window.en);
        assert_eq!(kind.label.resolve(Terminology::Native, Locale::De).to_string(), window.de);
        assert_eq!(of_body(window.body_key).map(|found| found.role), Some(window.role));
    }
}

#[test]
fn each_window_shows_its_drawing_in_english_and_german_and_offers_no_edit() {
    for (window, en, de) in [(&WINDOWS[0], "Composite section –", "Verbundquerschnitt –"), (&WINDOWS[1], "Stud layout along the span", "Dübelanordnung über die Spannweite"), (&WINDOWS[2], "Slab moment over span", "Deckenmoment über der Spannweite")] {
        let (shown_en, shown_de) = (shown(window, Locale::En), shown(window, Locale::De));
        assert!(shown_en.contains(en) && shown_de.contains(de), "{}", window.role);
        for edit in ["setField", "setFields", "insertItem", "removeItem"] {
            assert!(!shown_en.contains(edit) && !shown_de.contains(edit), "a read-only window must not bind {edit}");
        }
    }
}

#[test]
fn a_beam_window_targets_the_beam_and_a_slab_window_the_slab() {
    let document = En1994Snapshot::example(AnnexChoice::De);
    assert_eq!(target(&document, Subject::Beam, Some("nothing")), document.beams.first().map(|beam| beam.id.as_str()));
    assert_eq!(target(&document, Subject::Slab, None), document.slabs.first().map(|slab| slab.id.as_str()));
}

/// 🪟️ The request of the window of the running test: its owner is the test thread, so tests running in parallel never share a retained evaluation.
fn live() -> semio_s_plugin_norm_compliance::LiveRequest {
    semio_s_plugin_norm_compliance::LiveRequest::of_thread(semio_s_plugin_norm_compliance::incremental_evaluation::CancelToken::never())
}
