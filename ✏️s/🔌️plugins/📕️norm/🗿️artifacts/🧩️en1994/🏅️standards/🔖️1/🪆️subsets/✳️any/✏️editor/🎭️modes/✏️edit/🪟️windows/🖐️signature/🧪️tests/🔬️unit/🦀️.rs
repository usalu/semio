use crate::modes::edit::windows::signature::*;
use semio_plugin::{TreeWindows, ViewModel};
use semio_s_artifact_norm_en1994_model::En1994Snapshot;
use semio_s_plugin_norm_compliance::{AnnexChoice, CheckReport};
use semio_ui_locale::{Locale, Terminology};

pub(crate) fn document() -> En1994Snapshot {
    En1994Snapshot::example(AnnexChoice::De)
}

pub(crate) fn report_of(document: &En1994Snapshot) -> CheckReport {
    <crate::En1994Family as semio_s_plugin_norm_compliance::NormFamily>::evaluate(document)
}

pub(crate) fn render_text(render: impl Fn(&TreeWindows<'_>, Locale) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode>, locale: Locale) -> String {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let view = ViewModel::new(locale, Terminology::Native);
    semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(render(&TreeWindows::for_body(&view, "norm.en1994.test"), locale).expect("the window renders"))).expect("the window projects")
}

fn find<'a>(gestures: &'a [Gesture], id: &str) -> &'a Gesture {
    gestures.iter().find(|gesture| gesture.id == id).unwrap_or_else(|| panic!("gesture {id} in {:?}", gestures.iter().map(|g| &g.id).collect::<Vec<_>>()))
}

#[test]
fn the_composite_gestures_pick_the_section_and_step_the_slab_and_the_sheeting() {
    let document = document();
    let beam = &document.beams[0];
    let gestures = composite_gestures(beam);
    let current = find(&gestures, &format!("steel.{}", beam.steel.designation));
    assert_eq!(current.selected, Some(true));
    assert_eq!(current.path, format!("beams[id={}].steel.designation", beam.id));
    assert_eq!(find(&gestures, "thicker-slab").value, Some(Value::Number(beam.slab_thickness_m + THICKNESS_STEP)));
    assert_eq!(find(&gestures, "thicker-slab").path, format!("beams[id={}].slabThicknessM", beam.id));
    assert!(gestures.iter().all(|gesture| gesture.action == "setField"));
}

#[test]
fn the_stud_gestures_insert_after_the_last_stud_and_remove_the_last_stud() {
    let document = document();
    let beam = &document.beams[0];
    let gestures = stud_gestures(&document, beam);
    let add = gestures.iter().find(|gesture| gesture.action == "insertItem").expect("an insert gesture");
    assert_eq!((add.path.as_str(), add.index), ("studs", Some(document.studs.len())));
    assert!(matches!(&add.value, Some(Value::Record(fields)) if fields.iter().any(|(key, _)| *key == "beamId")));
    let remove = gestures.iter().find(|gesture| gesture.action == "removeItem").expect("a remove gesture");
    let last = document.studs.iter().enumerate().filter(|(_, stud)| stud.beam_id == beam.id).max_by(|a, b| a.1.x_m.total_cmp(&b.1.x_m)).map(|(index, _)| index);
    assert_eq!(remove.index, last);
    let mut bare = document.clone();
    bare.studs.clear();
    assert!(stud_gestures(&bare, &bare.beams[0]).iter().all(|gesture| gesture.action == "insertItem"));
}

/// 📍️ However often a stud is added, it lands on the beam and never on another stud; on an empty beam the first ones start at its beginning.
#[test]
fn an_added_stud_stays_on_the_beam_beside_the_others() {
    let full = document();
    let mut bare = full.clone();
    bare.studs.clear();
    for mut document in [full, bare] {
        for _ in 0..40 {
            let gestures = stud_gestures(&document, &document.beams[0]);
            let Some(Gesture { value: Some(Value::Record(fields)), .. }) = gestures.iter().find(|gesture| gesture.action == "insertItem") else { panic!("an insert gesture") };
            let number = |name: &str| fields.iter().find_map(|(key, value)| if let Scalar::Number(number) = value { (*key == name).then_some(*number) } else { None }).expect("a number");
            let x = number("xM");
            assert!((0.0..=document.beams[0].span_m).contains(&x), "{x}");
            assert!(document.studs.iter().all(|stud| (stud.x_m - x).abs() > 1e-3), "{x}");
            let id = format!("beam-B1-stud-{}", 1000 + document.studs.len());
            document.studs.push(semio_s_artifact_norm_en1994_model::Stud::typical(&id, "beam-B1", x));
        }
    }
}

#[test]
fn the_slab_gestures_write_the_concrete_thickness_and_the_sheeting_height() {
    let document = document();
    let slab = &document.slabs[0];
    let gestures = slab_gestures(slab);
    assert_eq!(find(&gestures, "thinner-slab").path, format!("slabs[id={}].concreteThicknessM", slab.id));
    assert!(gestures.iter().any(|gesture| gesture.path.ends_with("sheeting.heightM")));
}

#[test]
fn the_focus_picks_the_beam_or_the_slab_and_falls_back_to_the_first() {
    let document = document();
    let beam = &document.beams[0];
    assert_eq!(beam_of(&document, Some(&format!("{}:stud-1", beam.id))).map(|b| b.id.as_str()), Some(beam.id.as_str()));
    assert_eq!(beam_of(&document, Some("nothing")).map(|b| b.id.as_str()), Some(beam.id.as_str()));
    assert_eq!(slab_of(&document, None).map(|s| s.id.as_str()), document.slabs.first().map(|s| s.id.as_str()));
}

#[test]
fn a_document_without_the_subject_shows_a_hint_in_both_languages() {
    for (locale, hint) in [(Locale::En, "no composite beam"), (Locale::De, "keinen Verbundträger")] {
        let shown = render_text(|_, locale| missing("The document has no composite beam.", "Das Dokument enthält keinen Verbundträger.", locale), locale);
        assert!(shown.contains(hint), "{locale:?}: {shown}");
    }
}
