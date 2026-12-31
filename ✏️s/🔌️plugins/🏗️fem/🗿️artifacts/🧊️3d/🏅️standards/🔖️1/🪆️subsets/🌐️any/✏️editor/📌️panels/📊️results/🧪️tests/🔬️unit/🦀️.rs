use super::*;
use semio_s_artifact_fem_3d_editor_terminology::editor::fem3d::terminology::Fem3dLabels;

fn labels() -> &'static Fem3dLabels {
    semio_plugin::resolve_labels::<Fem3dLabels>(&semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native))
}

/// 🌲️ The boot snapshot, holding the UI value arena the panel tree is built in and retiring itself when the law ends.
struct Boot(Option<semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::snapshot::Fem3dSnapshot>, semio_plugin::artifact_app_laws::FixtureUiArena);

fn boot() -> Boot {
    let arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    Boot(Some(semio_s_artifact_fem_3d_io::standards::v1::subsets::any::io::fem3d_boot_snapshot().expect("boot snapshot")), arena)
}

impl std::ops::Deref for Boot {
    type Target = semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::snapshot::Fem3dSnapshot;
    fn deref(&self) -> &Self::Target { self.0.as_ref().expect("boot snapshot is live") }
}

impl Drop for Boot {
    fn drop(&mut self) {
        let Some(value) = self.0.take() else { return };
        if std::thread::panicking() { std::mem::forget(value); return; }
        let mut fixture = semio_plugin::artifact_app_laws::OriginalWorkFixture::new();
        fixture.retire_owned(value, semio_plugin::artifact_app_laws::OriginalWorkFixture::stock());
        fixture.finish();
    }
}

fn panel_json(window: &Fem3dResultsWindowConfig) -> String {
    panel_json_at(window, None)
}

fn panel_json_at(window: &Fem3dResultsWindowConfig, clock: Option<&FemPlaybackClock>) -> String {
    let doc = boot();
    let node = render(&doc, Some(window), clock, "results-left", labels(), &TreeWindows::unhosted()).expect("results panel admission");
    semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node)).expect("fixture projection")
}

/// 📊️ LAW: every section of the panel renders, and every control binds the command that owns the
/// field it changes — a transport whose buttons name no action is a dead panel.
#[semio_framework_async_macros::async_test]
async fn results_panel_binds_every_transport_control_to_its_owning_command() {
    let json = panel_json(&Fem3dResultsWindowConfig::default());
    for id in ["fem3d-play-results.display", "fem3d-play-results.playback", "fem3d-play-results.analysis", "fem3d-play-results.phase", "fem3d-play-results.speed", "fem3d-play-results.transport.play"] {
        assert!(json.contains(id), "missing {id}: {json}");
    }
    for action in [DISPLAY_ACTION, PLAYBACK_ACTION, ANALYSIS_ACTION] {
        assert!(json.contains(action), "missing action {action}: {json}");
    }
    for field in ["sourceId", "mode", "modeIndex", "phase", "phaseStep", "speed", "loopMode", "waveform", "playing", "modalCount", "bucklingCount", "deformationScale"] {
        assert!(json.contains(field), "missing field binding {field}: {json}");
    }
}

/// 🪟️ LAW: every control is tagged with the results window it speaks for, so a split layout cannot
/// retune the pane the user is not looking at.
#[semio_framework_async_macros::async_test]
async fn results_panel_tags_every_control_with_its_window() {
    let json = panel_json(&Fem3dResultsWindowConfig::default());
    assert!(json.contains("windowId"), "{json}");
    assert!(json.contains("results-left"), "{json}");
}

/// ⏯️ LAW: the play button flips to a pause button while the window runs.
#[semio_framework_async_macros::async_test]
async fn results_panel_play_button_switches_to_pause_while_running() {
    let stopped = panel_json(&Fem3dResultsWindowConfig::default());
    assert!(stopped.contains(labels().play.as_str()), "{stopped}");
    let running = panel_json_at(&Fem3dResultsWindowConfig::default(), Some(&FemPlaybackClock { playing: true, ..FemPlaybackClock::REST }));
    assert!(running.contains("\"icon\":\"pause\""), "{running}");
}

/// 📚️ LAW: the source select offers every load case AND every combination of the live document.
#[semio_framework_async_macros::async_test]
async fn results_panel_source_select_offers_cases_and_combinations() {
    let doc = boot();
    let json = panel_json(&Fem3dResultsWindowConfig::default());
    for case in &doc.load_cases {
        assert!(json.contains(case.id.as_str()), "missing load case {}: {json}", case.id);
    }
    for combination in &doc.combinations {
        assert!(json.contains(combination.id.as_str()), "missing combination {}: {json}", combination.id);
    }
}

/// 🪟️ LAW: the tag every control carries is the SAME id `addressed_window_id` resolves it to — a
/// panel that tags one pane while the command writes another is the split-layout bug this closes.
#[semio_framework_async_macros::async_test]
async fn results_panel_tag_resolves_to_the_partition_the_command_writes() {
    let config = semio_plugin::NoConfig::default();
    let cfg = semio_plugin::ConfigView { snapshot: &config, window: None };
    let split = semio_plugin::ViewModel {
        window_instances: vec![
            semio_plugin::ViewWindowInstance { id: "results-left".into(), window_kind_id: semio_s_artifact_fem_3d_editor_results_window::editor::fem3d::modes::edit::windows::results::FEM3D_WINDOW_RESULTS.into() },
            semio_plugin::ViewWindowInstance { id: "results-right".into(), window_kind_id: semio_s_artifact_fem_3d_editor_results_window::editor::fem3d::modes::edit::windows::results::FEM3D_WINDOW_RESULTS.into() },
        ],
        focused_window_id: Some("results-left".into()),
        ..semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)
    };
    let tag = semio_s_artifact_fem_3d_editor_results_window::editor::fem3d::modes::edit::windows::results::results_window_instance_id(&split).expect("a panel projection resolves a results window");
    assert_eq!(tag, "results-left", "the panel tags the focused results pane");
    let resolved = semio_s_artifact_fem_3d_editor_results_window::editor::fem3d::modes::edit::windows::results::config::addressed_window_id(&cfg, &split, Some(&tag)).expect("the tag addresses an open results window");
    assert_eq!(resolved, tag);
    let json = panel_json(&Fem3dResultsWindowConfig::default());
    assert!(json.contains("results-left"), "every control carries the tag: {json}");
}

/// 🪟️ LAW: a panel projection that captured another pane still renders a working transport — a bare
/// play/pause toggle naming only the window — and says which pane to focus for live readouts.
#[semio_framework_async_macros::async_test]
async fn results_panel_without_a_captured_window_offers_a_toggle_and_a_focus_hint() {
    let doc = boot();
    let node = render(&doc, None, None, "results-left", labels(), &TreeWindows::unhosted()).expect("results panel admission");
    let json = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node)).expect("fixture projection");
    assert!(json.contains(labels().focus_results_hint.as_str()), "{json}");
    assert!(json.contains(&format!("{} / {}", labels().play.as_str(), labels().pause.as_str())), "{json}");
    assert!(json.contains("fem3d-play-results.transport.play"), "{json}");
    assert!(json.matches(labels().focus_results_hint.as_str()).count() >= 2, "the toggle describes its unknown state: {json}");
}

/// 🎯️ LAW: the source select offers canonical result-source identities (the only values `setResultDisplay` admits), and a window showing one of them renders it as the selected value, so the combobox text follows the choice.
#[semio_framework_async_macros::async_test]
async fn results_panel_source_options_are_canonical_identities_and_the_selection_follows() {
    let doc = boot();
    let identities: Vec<String> = doc.load_cases.iter().map(|case| semio_s_fem_analyses_model::encode_result_source_parts("loadCase", &case.id).expect("identity")).chain(doc.combinations.iter().map(|combination| semio_s_fem_analyses_model::encode_result_source_parts("combination", &combination.id).expect("identity"))).collect();
    assert!(identities.len() >= 2, "the boot document offers several sources");
    let json = panel_json(&Fem3dResultsWindowConfig::default());
    for identity in &identities {
        assert!(json.contains(identity.as_str()), "option {identity} missing: {json}");
        semio_s_fem_analyses_model::validate_result_source_identity(identity).expect("canonical identity");
    }
    let chosen = &identities[1];
    let followed = panel_json(&Fem3dResultsWindowConfig { result_source_id: Some(chosen.clone()), ..Fem3dResultsWindowConfig::default() });
    assert!(followed.matches(chosen.as_str()).count() > json.matches(chosen.as_str()).count(), "the select value follows the chosen source: {followed}");
}

/// 🎯️ LAW: the mode select and the mode index input render the window's chosen values.
#[semio_framework_async_macros::async_test]
async fn results_panel_renders_the_chosen_mode_and_index() {
    let idle = panel_json(&Fem3dResultsWindowConfig::default());
    let chosen = panel_json(&Fem3dResultsWindowConfig { result_mode: semio_s_fem_app_surface::ResultMode::Modal, result_mode_index: 2, ..Fem3dResultsWindowConfig::default() });
    assert_ne!(idle, chosen);
    assert!(chosen.contains("\"modal\"") && chosen.contains("\"3\""), "{chosen}");
}

/// ⏯️ LAW (F9): the play control of a readable pane is a pressed-state toggle — pressed exactly while the transport plays —
/// whose change dispatches the `playing` field, so the button reflects the state and Pause is the same control un-pressed.
#[semio_framework_async_macros::async_test]
async fn results_panel_play_control_is_a_pressed_toggle_that_follows_the_transport() {
    let config = Fem3dResultsWindowConfig::default();
    let idle = panel_json(&config);
    let running = panel_json_at(&config, Some(&FemPlaybackClock { playing: true, ..FemPlaybackClock::REST }));
    let control = |json: &str| {
        let end = json.find("\"key\":\"fem3d-play-results.transport.play\"").expect("play control");
        json[end.saturating_sub(420)..end].to_owned()
    };
    assert!(control(&idle).contains("\"type\":\"toggle\""), "{}", control(&idle));
    assert!(control(&idle).contains("\"on\":false"), "{}", control(&idle));
    assert!(control(&running).contains("\"on\":true"), "{}", control(&running));
    assert!(control(&running).contains("\"field\":\"playing\""), "the change dispatches the playing field: {}", control(&running));
}

/// 🔏️ LAW: a number row commits on blur or Enter, and the host dispatches such a field as `commit` (never `change`), so its binding must be a commit binding: a change binding would never fire and the typed Mode Index, Modal Count, Buckling Count or Deformation Scale would be silently dropped.
#[semio_framework_async_macros::async_test]
async fn results_panel_number_rows_bind_the_commit_trigger_3d() {
    let json = panel_json(&Fem3dResultsWindowConfig::default());
    for row in ["mode-index", "modal-count", "buckling-count", "deformation-scale"] {
        let at = json.find(&format!("fem3d-play-results.{row}.control")).unwrap_or_else(|| panic!("missing {row}: {json}"));
        let before = &json[..at];
        let node = &before[before.rfind("\"bindings\":[").unwrap_or_else(|| panic!("{row} has no bindings: {before}"))..];
        assert!(node.contains("\"trigger\":\"commit\""), "{row} is not bound on commit: {node}");
    }
}

/// 📊️ A document with 40 extra load cases — more result sources than a select carries.
fn many_sources() -> Boot {
    let extra: String = (0..40).map(|index| format!("  extra{index} \"Extra {index}\" {{
  }}
  false
")).collect();
    let mut text = semio_s_artifact_fem_3d_io::examples::house::PRIMARY_TEXT.to_owned();
    let close = text[..text.find("combinations [").expect("the demo declares combinations")].rfind('}').expect("the load-case block closes");
    text.insert_str(close, &extra);
    Boot(Some(semio_s_artifact_fem_3d_model::standards::v1::subsets::any::io::text::snapshot::parse_dsl(&text).expect("many-sources house parses")), semio_plugin::artifact_app_laws::FixtureUiArena::admit())
}

fn find<'a>(node: &'a serde_json::Value, key: &str) -> Option<&'a serde_json::Value> {
    if node["key"].as_str() == Some(key) {
        return Some(node);
    }
    node["children"].as_array()?.iter().find_map(|child| find(child, key))
}

fn windowed_json(doc: &Fem3dSnapshot, requests: Vec<semio_plugin::TreeWindowRequest>) -> serde_json::Value {
    let view = semio_plugin::ViewModel { tree_windows: requests, ..semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native) };
    let node = render(doc, None, None, "results-left", labels(), &TreeWindows::for_body(&view, BODY_KEY)).expect("results panel admission");
    let json = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node)).expect("fixture projection");
    serde_json::from_str(&json).expect("the results projection is JSON")
}

/// 📊️ LAW: a document with more result sources than a select carries offers a windowed picker whose
/// extent is every source; paging it reaches each one, bound to the display command's `sourceId`.
#[semio_framework_async_macros::async_test]
async fn results_panel_source_picker_reaches_every_source_beyond_the_select_capacity_3d() {
    
    let doc = many_sources();
    let sources = result_sources(&doc);
    assert!(sources.len() > REFERENCE_SELECT_ITEMS_MAX, "the fixture must overflow a select: {}", sources.len());
    let key = "fem3d-play-results.source.picker";
    let closed = windowed_json(&doc, Vec::new());
    assert!(find(&closed, "fem3d-play-results.source.control").is_none(), "no truncated select is rendered");
    let picker = find(&closed, key).expect("the source picker");
    assert_eq!(picker["component"]["window"]["total"].as_u64(), Some(sources.len() as u64), "the window spans every source");
    let mut reached = std::collections::BTreeSet::new();
    for offset in (0..sources.len() as u32).step_by(16) {
        let request = semio_plugin::TreeWindowRequest { body_key: BODY_KEY.into(), node_key: key.into(), open: Some(true), offset, rows: 16 };
        let page = windowed_json(&doc, vec![request]);
        for row in find(&page, key).expect("the open picker")["children"].as_array().expect("open picker rows") {
            let args = row["component"]["target"]["args"].to_string();
            assert!(args.contains("sourceId") && args.contains("results-left"), "{args}");
            reached.insert(row["key"].as_str().and_then(|row_key| row_key.strip_prefix(&format!("{key}.option."))).expect("option row key").to_owned());
        }
    }
    assert_eq!(reached, sources.iter().map(|(id, _)| id.clone()).collect(), "every source is reachable");
}

#[semio_framework_async_macros::async_test]
async fn results_transport_wraps_without_gaps_and_keeps_window_actions() {
    fn find<'a>(node: &'a BuiltNode, key: &str) -> Option<&'a BuiltNode> {
        if node.key.as_str() == key { return Some(node); }
        node.children.iter().find_map(|child| find(child, key))
    }
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../../../../../🧪️tests/🎛️transport.json")).unwrap();
    for (locale, language) in [(semio_ui_locale::Locale::En, "en"), (semio_ui_locale::Locale::De, "de")] {
        let doc = boot();
        let view = semio_plugin::ViewModel::new(locale, semio_ui_locale::Terminology::Native);
        let localized = semio_plugin::resolve_labels::<Fem3dLabels>(&view);
        assert_eq!(localized.step.as_str(), fixture[language]["step"].as_str().unwrap());
        assert_eq!(localized.play.as_str(), fixture[language]["play"].as_str().unwrap());
        let node = render(&doc, Some(&Fem3dResultsWindowConfig::default()), None, "results-left", localized, &TreeWindows::unhosted()).expect("results panel");
        let row = find(&node, "fem3d-play-results.transport.controls").expect("transport controls");
        let ui::LayoutSpec::Stack(layout) = &row.layout else { panic!("transport must be a stack"); };
        assert_eq!(layout.wrap, fixture["wrap"].as_bool().unwrap());
        assert_eq!(layout.gap, ui::SpaceToken::None);
        let expected = fixture["children"].as_array().unwrap();
        assert_eq!(row.children.len(), expected.len());
        for (child, suffix) in row.children.iter().zip(expected) {
            assert!(child.key.as_str().ends_with(suffix.as_str().unwrap()));
            let binding = format!("{:?}", child.bindings);
            assert!(binding.contains(PLAYBACK_ACTION) && binding.contains("results-left"), "{binding}");
        }
        semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node)).expect("fixture projection");
    }
}
