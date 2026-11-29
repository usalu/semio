use super::*;
use semio_s_fem_app_surface::FemResultsAnimation;
use semio_s_artifact_fem_2d_editor_terminology::editor::fem2d::terminology::Fem2dLabels;

fn labels() -> &'static Fem2dLabels {
    semio_plugin::resolve_labels::<Fem2dLabels>(&semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native))
}

fn panel_json(window: &Fem2dResultsWindowConfig) -> String {
    let doc = semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::snapshot::Fem2dSnapshotRetiring::new(semio_s_artifact_fem_2d_model::standards::v1::subsets::any::io::text::snapshot::default_fem2d_snapshot().expect("bundled demo loads"));
    let node = render(&doc, Some(window), None, "results-left", labels()).expect("results panel admission");
    semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node)).expect("fixture projection")
}

/// 📊️ LAW: every section of the panel renders, and every control binds the command that owns the
/// field it changes — a transport whose buttons name no action is a dead panel.
#[semio_framework_async_macros::async_test]
async fn results_panel_binds_every_transport_control_to_its_owning_command() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let json = panel_json(&Fem2dResultsWindowConfig::default());
    for id in ["fem2d-play-results.display", "fem2d-play-results.playback", "fem2d-play-results.analysis", "fem2d-play-results.phase", "fem2d-play-results.speed", "fem2d-play-results.transport.play"] {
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
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let json = panel_json(&Fem2dResultsWindowConfig::default());
    assert!(json.contains("windowId"), "{json}");
    assert!(json.contains("results-left"), "{json}");
}

/// ⏯️ LAW: the play button flips to a pause button while the window runs.
#[semio_framework_async_macros::async_test]
async fn results_panel_play_button_switches_to_pause_while_running() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let stopped = panel_json(&Fem2dResultsWindowConfig::default());
    assert!(stopped.contains(labels().play.as_str()), "{stopped}");
    let running = Fem2dResultsWindowConfig { animation: FemResultsAnimation { playing: true, ..FemResultsAnimation::default() }, ..Fem2dResultsWindowConfig::default() };
    let running = panel_json(&running);
    assert!(running.contains("\"icon\":\"pause\""), "{running}");
}

/// 📚️ LAW: the source select offers every load case AND every combination of the live document.
#[semio_framework_async_macros::async_test]
async fn results_panel_source_select_offers_cases_and_combinations() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let doc = semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::snapshot::Fem2dSnapshotRetiring::new(semio_s_artifact_fem_2d_model::standards::v1::subsets::any::io::text::snapshot::default_fem2d_snapshot().expect("bundled demo loads"));
    let json = panel_json(&Fem2dResultsWindowConfig::default());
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
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let config = semio_plugin::NoConfig::default();
    let cfg = semio_plugin::ConfigView { snapshot: &config, window: None };
    let split = semio_plugin::ViewModel {
        window_instances: vec![
            semio_plugin::ViewWindowInstance { id: "results-left".into(), window_kind_id: semio_s_artifact_fem_2d_editor_results_window::editor::fem2d::modes::edit::windows::results::WINDOW_KIND_ID.into() },
            semio_plugin::ViewWindowInstance { id: "results-right".into(), window_kind_id: semio_s_artifact_fem_2d_editor_results_window::editor::fem2d::modes::edit::windows::results::WINDOW_KIND_ID.into() },
        ],
        focused_window_id: Some("results-left".into()),
        ..semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)
    };
    let tag = semio_s_artifact_fem_2d_editor_results_window::editor::fem2d::modes::edit::windows::results::results_window_instance_id(&split).expect("a panel projection resolves a results window");
    assert_eq!(tag, "results-left", "the panel tags the focused results pane");
    let resolved = semio_s_artifact_fem_2d_results_state::config::addressed_window_id(&cfg, &split, Some(&tag)).expect("the tag addresses an open results window");
    assert_eq!(resolved, tag);
    let json = panel_json(&Fem2dResultsWindowConfig::default());
    assert!(json.contains("results-left"), "every control carries the tag: {json}");
}

/// 🪟️ LAW: a panel projection that captured another pane still renders a working transport — a bare
/// play/pause toggle naming only the window — and says which pane to focus for live readouts.
#[semio_framework_async_macros::async_test]
async fn results_panel_without_a_captured_window_offers_a_toggle_and_a_focus_hint() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let doc = semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::snapshot::Fem2dSnapshotRetiring::new(semio_s_artifact_fem_2d_model::standards::v1::subsets::any::io::text::snapshot::default_fem2d_snapshot().expect("bundled demo loads"));
    let node = render(&doc, None, None, "results-left", labels()).expect("results panel admission");
    let json = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node)).expect("fixture projection");
    assert!(json.contains(labels().focus_results_hint.as_str()), "{json}");
    assert!(json.contains(&format!("{} / {}", labels().play.as_str(), labels().pause.as_str())), "{json}");
    assert!(json.contains("fem2d-play-results.transport.play"), "{json}");
    assert!(json.matches(labels().focus_results_hint.as_str()).count() >= 2, "the toggle describes its unknown state: {json}");
}

/// 🔏️ LAW: a number row commits on blur or Enter, and the host dispatches such a field as `commit` (never `change`), so its binding must be a commit binding: a change binding would never fire and the typed Mode Index, Modal Count, Buckling Count or Deformation Scale would be silently dropped.
#[semio_framework_async_macros::async_test]
async fn results_panel_number_rows_bind_the_commit_trigger_2d() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let json = panel_json(&Fem2dResultsWindowConfig::default());
    for row in ["mode-index", "modal-count", "buckling-count", "deformation-scale"] {
        let at = json.find(&format!("fem2d-play-results.{row}.control")).unwrap_or_else(|| panic!("missing {row}: {json}"));
        let before = &json[..at];
        let node = &before[before.rfind("\"bindings\":[").unwrap_or_else(|| panic!("{row} has no bindings: {before}"))..];
        assert!(node.contains("\"trigger\":\"commit\""), "{row} is not bound on commit: {node}");
    }
}
