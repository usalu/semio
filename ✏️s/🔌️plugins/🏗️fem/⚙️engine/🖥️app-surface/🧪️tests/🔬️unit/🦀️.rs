use super::*;

#[test]
fn hex_to_rgb01_parses_pure_colors() {
    assert_eq!(hex_to_rgb01("#ffffff"), (1.0, 1.0, 1.0));
    assert_eq!(hex_to_rgb01("#000000"), (0.0, 0.0, 0.0));
    assert_eq!(hex_to_rgb01("#ff0000"), (1.0, 0.0, 0.0));
}

#[test]
fn hex_to_rgb01_obeys_the_shared_color_input_corpus() {
    let corpus: serde_json::Value = serde_json::from_str(include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧬️contract/🧪️tests/🧫️fixtures/🧫️color-input/🔣️.json"))).expect("shared color input corpus");
    for row in corpus["parse"].as_array().expect("color rows") {
        let rgb = row["expected"].as_array().map(|channels| (channels[0].as_f64().unwrap(), channels[1].as_f64().unwrap(), channels[2].as_f64().unwrap())).unwrap_or_default();
        assert_eq!(hex_to_rgb01(row["text"].as_str().unwrap()), rgb, "{}", row["case"]);
    }
    for text in ["", "#", "#12", "#é0000", "#💥💥", "##ffffff"] {
        assert_eq!(hex_to_rgb01(text), (0.0, 0.0, 0.0), "invalid color {text:?}");
    }
}

#[test]
fn von_mises_color_maps_extremes_midpoint_and_clamps() {
    assert_eq!(von_mises_color(0.0, 0.0, 100.0), VON_MISES_BANDS[0]);
    assert_eq!(von_mises_color(100.0, 0.0, 100.0), VON_MISES_BANDS[VON_MISES_BANDS.len() - 1]);
    assert_eq!(von_mises_color(50.0, 0.0, 100.0), VON_MISES_BANDS[VON_MISES_BANDS.len() / 2]);
    assert_eq!(von_mises_color(-10.0, 0.0, 100.0), VON_MISES_BANDS[0]);
    assert_eq!(von_mises_color(200.0, 0.0, 100.0), VON_MISES_BANDS[VON_MISES_BANDS.len() - 1]);
}

//#region 🔖️Playback
/// ⏯️ LAW: a freshly opened results window is parked on the FULL deformed shape and is not playing —
/// the pre-playback behaviour, unchanged for anyone who never touches the transport.
#[test]
fn results_animation_default_is_a_still_full_deformation() {
    let animation = FemResultsAnimation::default();
    assert!(!animation.playing);
    assert_eq!(animation.phase, 1.0);
    assert_eq!(animation.amplitude(), 1.0);
    assert_eq!(animation.speed, 0.5);
    assert_eq!(animation.loop_mode, FemLoopMode::Loop);
    assert_eq!(animation.waveform, FemWaveform::Ramp);
    assert!(!animation.reverse);
}

/// 〰️ LAW: `Sine` swings through both signs; `Ramp` never leaves `0..=1`.
#[test]
fn results_animation_waveforms_map_phase_to_amplitude() {
    let ramp = FemResultsAnimation { phase: 0.25, waveform: FemWaveform::Ramp, ..FemResultsAnimation::default() };
    assert_eq!(ramp.amplitude(), 0.25);
    let sine = FemResultsAnimation { waveform: FemWaveform::Sine, ..FemResultsAnimation::default() };
    assert!((FemResultsAnimation { phase: 0.25, ..sine }.amplitude() - 1.0).abs() < 1e-9);
    assert!(FemResultsAnimation { phase: 0.75, ..sine }.amplitude() < -0.999);
    assert!(FemResultsAnimation { phase: 0.0, ..sine }.amplitude().abs() < 1e-9);
}

/// ▶️ LAW: arming a finished `Once` run rewinds it, so the play button is never a dead control.
#[test]
fn results_animation_start_rewinds_a_finished_once_run() {
    let mut animation = FemResultsAnimation { loop_mode: FemLoopMode::Once, phase: 1.0, ..FemResultsAnimation::default() };
    animation.start();
    assert!(animation.playing);
    assert_eq!(animation.phase, 0.0);
    let mut looping = FemResultsAnimation { phase: 1.0, ..FemResultsAnimation::default() };
    looping.start();
    assert_eq!(looping.phase, 1.0, "a looping run keeps its phase when armed");
}
//#endregion 🔖️Playback

#[test]
fn viewer_case_caption_names_the_load_case_in_both_locales() {
    assert_eq!(viewer_case_caption(Some("dead"), semio_plugin::Locale::En), "Case: dead");
    assert_eq!(viewer_case_caption(Some("dead"), semio_plugin::Locale::De), "Lastfall: dead");
    assert_eq!(viewer_case_caption(None, semio_plugin::Locale::En), "Case: ∅");
}

#[test]
fn viewer_meta_layer_pans_with_primary_and_secondary_drag() {
    let layer = canvas_2d_viewer_meta_layer();
    assert_eq!((layer["role"].as_str(), layer["leftDragPans"].as_bool(), layer["rightDragPans"].as_bool()), (Some("meta"), Some(true), Some(true)));
}

/// 📚️ LAW: the example options are the empty example first, then every registered example in registration order, and the `exampleId` select carries them with the given default.
#[test]
fn example_options_offer_the_empty_example_then_every_registered_example() {
    use semio_ui_locale::Locale;
    use semio_ui_locale::Terminology;
    let examples = vec![semio_plugin::ExampleSource::new("demo", LocalizedLabel::native("Demo", "Demo"), "{}", "file"), semio_plugin::ExampleSource::new("house", LocalizedLabel::native("House", "Haus"), "{}", "file")];
    let rows: Vec<(String, String, String)> = example_options(&examples).iter().map(|option| (option.value.clone(), option.label.resolve(Terminology::Native, Locale::En).to_string(), option.label.resolve(Terminology::Native, Locale::De).to_string())).collect();
    assert_eq!(rows, vec![(String::new(), "No example".into(), "Kein Beispiel".into()), ("demo".into(), "Demo".into(), "Demo".into()), ("house".into(), "House".into(), "Haus".into())]);
    let arg = set_active_example_arg(&examples, "house");
    assert_eq!(arg.id, "exampleId");
    assert_eq!(arg.default.as_ref().and_then(|value| value.as_str()), Some("house"));
}

/// 🎯️ A selection move repaints the canvases and exactly the two selection panels, a hover only the canvases, a mode switch the canvases and the measures rail; a verb on another domain is the framework's to answer.
#[test]
fn the_interaction_scope_leaves_the_panels_that_read_no_selection_alone() {
    use semio_framework::kernel::UiDirtyScope;
    use semio_plugin::InteractionVerb;
    let scope = |verb, domains: &[&str]| fem_interaction_scope(verb, domains, "fem2d", &["model", "results"], &["inspection", "artifact"]);
    let names = |list: &[&str]| list.iter().map(|name| (*name).to_owned()).collect::<Vec<_>>();
    for verb in [InteractionVerb::Select, InteractionVerb::ClearSelection, InteractionVerb::SelectAll] {
        let Some(UiDirtyScope::Partial { window_bodies, panel_bodies, measures, .. }) = scope(verb, &["fem2d"]) else { panic!("{verb:?} must answer a partial scope") };
        assert_eq!((window_bodies, panel_bodies, measures), (names(&["model", "results"]), names(&["inspection", "artifact"]), true), "{verb:?}");
    }
    let Some(UiDirtyScope::Partial { window_bodies, panel_bodies, measures, .. }) = scope(InteractionVerb::Hover, &["fem2d"]) else { panic!("hover must answer a partial scope") };
    assert_eq!((window_bodies, panel_bodies, measures), (names(&["model", "results"]), Vec::new(), false));
    for verb in [InteractionVerb::SetSelectionMode, InteractionVerb::SetGranularity] {
        let Some(UiDirtyScope::Partial { panel_bodies, measures, .. }) = scope(verb, &["fem2d"]) else { panic!("{verb:?} must answer a partial scope") };
        assert_eq!((panel_bodies, measures), (Vec::new(), true), "{verb:?}");
    }
    assert!(scope(InteractionVerb::Select, &[]).is_none() && scope(InteractionVerb::Select, &["other"]).is_none() && scope(InteractionVerb::Select, &["fem2d", "other"]).is_none());
}
