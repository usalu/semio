//! 🖼️ Rendered scene and manifest tests of the CAD editor unit tests: the world scene per pane, the utility, the manifest stitching and the reference verbs. See [`super`].

use super::*;
#[cfg(test)] use semio_s_artifact_cad_cad_modes as edit;

//#region 🔖️Render
#[semio_framework_async_macros::async_test]
async fn renders_world_scene_for_each_pane() {
    let app = CadPlayApp::default();
    let scene = forest_play_scene();
    let history = empty_history();
    let doc = ArtifactView::new(&scene, &history);
    let view_state = ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native);
    for body_key in [shape::BODY_KEY, building::BODY_KEY, energy::BODY_KEY, structure_classic::BODY_KEY] {
        let node = render_direct(&app, body_key, &doc, &CadConfig::default(), &view_state).expect("CAD UI assembly");
        let semio_plugin::plugin_app_close_prelude::Component::Surface(props) = &node.component else { panic!("body {body_key} should render a surface") };
        assert_eq!(props.doc_schema.as_str(), "world-3d@1", "body {body_key} should render a world-3d scene");
        let lanes: Vec<&str> = node.children.iter().map(|child| child.key.as_str()).collect();
        for lane in ["meshes", "instances", "selection", "references", "environment", "fit"] {
            assert!(lanes.iter().any(|key| key.ends_with(&format!(".{lane}"))), "body {body_key} must publish the {lane} lane beside the spine, got {lanes:?}");
        }
    }
}

#[semio_framework_async_macros::async_test]
async fn world_scene_binds_the_cad_interaction_domain_at_object_granularity() {
    let scene = forest_play_scene();
    let view = view(scene, CadPlayRuntime::default());
    let node = edit::build_world_scene_for_pane(&view, CadPaneId::Shape, shape::SURFACE_ID, None, CadDislocateOptions::default(), semio_ui_locale::Terminology::Native, semio_ui_locale::Locale::En).expect("scene surface");
    assert_eq!(node.key.as_str(), shape::SURFACE_ID);
    let semio_plugin::plugin_app_close_prelude::Component::Surface(props) = &node.component else { panic!("world-3d surface node") };
    let world: semio_plugin::World3dScene = semio_ui_scene::decode(props).expect("world-3d spine");
    assert_eq!(world.domain_id.as_deref(), Some(CAD_INTERACTION_DOMAIN));
    assert_eq!(world.domain_granularity_id.as_deref(), Some(edit::CAD_WORLD_PICK_GRANULARITY));
}

/// 🛡️ Anti-regression guard for the "four empty windows" defect: every pane of the forest document must compose real
/// objects — from its model child, or from the genesis scene its child id names while no child is live — and
/// `build_world_scene_for_pane` must publish them. Checks the exact `instances_json` string it feeds
/// `MeshWindowKit::render` — the built scene's world-3d payload the defect left permanently empty — for every pane.
#[semio_framework_async_macros::async_test]
async fn forest_example_world_scene_has_non_empty_instances_for_every_pane() {
    let envelope = forest_view();
    for pane in CadPaneId::all() {
        let composed = envelope.panes.pane(pane);
        let (objects, geometry) = (composed.objects.as_slice(), composed.geometry(pane));
        assert!(!objects.is_empty(), "pane {pane:?} must have real objects, not the empty-defect slice");
        let instances_json = edit::world_instances_json(objects, geometry, &envelope);
        assert_ne!(instances_json, "[]", "pane {pane:?} instances_json must not be empty");
        let meshes_json = edit::world_meshes_json(objects, geometry);
        assert!(meshes_json.contains("\"data\""), "pane {pane:?} must inline its solids' tessellation into meshesJson");
        assert!(!meshes_json.contains("\"kind\""), "pane {pane:?} must not degrade authored solids to placeholder kinds");
    }
}

#[semio_framework_async_macros::async_test]
async fn app_definition_declares_one_window_scoped_dislocate_utility() {
    let definition = create_cad_app();
    let utility_ids: Vec<&str> = definition.utilities.iter().map(|utility| utility.id.as_str()).collect();
    assert_eq!(utility_ids, vec![CAD_DISLOCATE_UTILITY_ID]);
    let set_active_utility = definition.window_kinds.iter().flat_map(|window| semio_framework::window_kind_actions(&definition, window)).find(|action| action.id == SET_ACTIVE_UTILITY_ACTION_ID).expect("setActiveUtility auto-injected");
    assert_eq!(set_active_utility.kind, ActionKind::View);
    assert!(definition.utilities.iter().all(|utility| !utility.allows_actions_while_active));
    for window in &definition.window_kinds {
        let refs: Vec<&str> = window.utilities.iter().map(|utility_ref| utility_ref.as_str()).collect();
        assert_eq!(refs, vec![CAD_DISLOCATE_UTILITY_ID], "window {} utilities", window.id);
    }
}

/// 🧱️ The manifest stitch: every window kind / panel tab the taxonomy nodes export lands in the
/// built `AppDefinition` with the same id, body key, surface kind and (empty) manifest measures the
/// pre-consolidation scalar `.window_kind(..)`/`.panel_tab(..)` calls produced — measures stay
/// config-derived per frame via `ArtifactApp::window_measures`, never frozen into the manifest.
#[semio_framework_async_macros::async_test]
async fn manifest_stitches_every_taxonomy_node_with_its_pre_migration_shape() {
    let definition = create_cad_app();
    let windows: Vec<(&str, &str)> = definition.window_kinds.iter().map(|window| (window.id.as_str(), window.body_key.as_str())).collect();
    assert_eq!(windows, vec![(shape::WINDOW_KIND_ID, shape::BODY_KEY), (building::WINDOW_KIND_ID, building::BODY_KEY), (energy::WINDOW_KIND_ID, energy::BODY_KEY), (structure_classic::WINDOW_KIND_ID, structure_classic::BODY_KEY),]);
    for window in definition.window_kinds.iter() {
        assert_eq!(window.surface_kind, semio_ui_declaration::ui::SurfaceKind::World3d, "window {} surface kind", window.id);
        assert!(window.options.measures.is_empty(), "window {} must not freeze measures into the manifest", window.id);
    }
    let modes: Vec<&str> = definition.modes.iter().map(|mode| mode.id.as_str()).collect();
    assert_eq!(modes, vec![edit::CAD_PLAY_MODE_EDIT]);
    assert_eq!(definition.default_mode_id, edit::CAD_PLAY_MODE_EDIT);
    let panels: Vec<(&str, Option<&str>)> = definition.panel_tabs.iter().map(|tab| (tab.id(), tab.body_key.as_deref())).take(3).collect();
    assert_eq!(
        panels,
        vec![
            (semio_plugin::FRAMEWORK_PANEL_TAB_ARTIFACT_ID, Some(document::CAD_PLAY_BODY_ARTIFACT)),
            (semio_plugin::FRAMEWORK_PANEL_TAB_CATALOGUE_ID, Some(catalogue::CAD_PLAY_BODY_CATALOGUE)),
            (semio_plugin::FRAMEWORK_PANEL_TAB_INSPECTION_ID, Some(inspection::CAD_PLAY_BODY_PROPERTIES)),
        ]
    );
    let layout_json = semio_framework_pack_json::to_json_string(&edit::layout());
    for window_kind_id in [shape::WINDOW_KIND_ID, building::WINDOW_KIND_ID, energy::WINDOW_KIND_ID, structure_classic::WINDOW_KIND_ID] {
        assert!(layout_json.contains(window_kind_id), "default quad layout must place {window_kind_id}: {layout_json}");
    }
    assert_eq!(definition.artifact_kinds.iter().map(|kind| kind.id.as_str()).collect::<Vec<_>>(), vec!["3d.cad"]);
}

/// 🖼️ A reference pick is app-owned runtime state, and it clears the framework `"cad"` object
/// selection through the sanctioned `InteractionWrite` lane so the inspection panel can show it.
#[semio_framework_async_macros::async_test]
async fn reference_pick_selects_the_reference_and_clears_the_cad_domain() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let scene = forest_play_scene();
    let selected = forest_working_scene().building_objects[0].id.clone();
    let history = empty_history();
    let doc = ArtifactView::new(&scene, &history);
    let config = CadConfig::default();
    let cfg = ConfigView { snapshot: &config, window: None };
    let command = command_from_action("setReferenceSelection", Some(&json!({ "modelDefinitionId": CAD_MODEL_DEFINITION_ENERGY, "referenceId": "ref-concrete-forest" })));
    let mut ctx = CadDispatchCtx::new(selecting(&[selected.as_str()]), None, CadWorldWindowTransient::default());
    let emit = command.dispatch(&doc, &cfg, &mut ctx).expect("reference pick");
    assert!(emit.artifact_mutations.is_empty(), "a reference pick is never a document edit");
    let runtime = runtime_after(&emit, &config);
    assert_eq!(runtime.selected_reference_model_definition_id.as_deref(), Some(CAD_MODEL_DEFINITION_ENERGY));
    assert_eq!(runtime.selected_reference_id.as_deref(), Some("ref-concrete-forest"));
    assert_eq!(emit.interaction_writes.len(), 1);
    assert_eq!(emit.interaction_writes[0].domain, CAD_INTERACTION_DOMAIN);
    assert_eq!(emit.interaction_writes[0].merge, protocol::MergeMode::Subtractive, "an empty replace is a no-op; the live ids are subtracted");
    assert_eq!(emit.interaction_writes[0].targets.iter().map(|target| target.id.as_str()).collect::<Vec<_>>(), vec![selected.as_str()]);
    let mut idle = CadDispatchCtx::new(CadInteractionSnapshot::default(), None, CadWorldWindowTransient::default());
    assert!(command.dispatch(&doc, &cfg, &mut idle).expect("reference pick").interaction_writes.is_empty(), "nothing selected, nothing to subtract");
    let view = view(scene, runtime);
    let panel = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::ComponentTree::new(inspection::build_properties_panel(&view, cad_labels(&ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)), None, &semio_plugin::TreeWindows::unhosted()).expect("panel"))).expect("projection");
    assert!(panel.contains("cad-play-inspector.reference.width.grow"), "{panel}");
}

#[semio_framework_async_macros::async_test]
async fn internal_and_plumbing_actions_excluded_from_palette() {
    let definition = create_cad_app();
    let hidden_actions = [
        "patchCadPlayReference",
        "setReferenceHidden",
        "setReferenceLocked",
        "engagementSubmit",
        "setNodeSelection",
        "setReferenceSelection",
        "referenceHover",
        "engagementInput",
        "engagementPossibleSelect",
        "engagementRepeatLast",
        "engagementAbort",
        "worldPointerDown",
        "worldPointerUp",
        "worldPointerMove",
        "previewResult",
        "setDislocateOption",
    ];
    for action_id in hidden_actions {
        let in_palette = definition.window_kinds.iter().flat_map(|window| semio_framework::window_kind_actions(&definition, window)).find(|entry| entry.id == action_id).map(|action| action.in_palette).or_else(|| definition.commands.iter().find(|command| command.id == action_id).map(|command| command.in_palette)).unwrap_or_else(|| panic!("verb {action_id} missing from manifest"));
        assert!(!in_palette, "internal verb {action_id} must have in_palette: false");
    }

    let palette_user_actions = ["startTool", "addObject", "deleteObject", "duplicateObject", "translateSelection", "rotateSelection", "scaleSelection"];
    for action_id in palette_user_actions {
        let in_palette = definition.window_kinds.iter().flat_map(|window| semio_framework::window_kind_actions(&definition, window)).find(|entry| entry.id == action_id).map(|action| action.in_palette).or_else(|| definition.commands.iter().find(|command| command.id == action_id).map(|command| command.in_palette)).unwrap_or_else(|| panic!("user verb {action_id} missing from manifest"));
        assert!(in_palette, "user verb {action_id} must have in_palette: true");
    }
}

/// 🧱️ Interaction steps that can commit child edits must be admitted as mutation verbs.
#[test]
fn committing_engagement_actions_are_mutations() {
    let definition = create_cad_app();
    for id in ["engagementSubmit", "engagementPossibleSelect", "worldPointerDown", "worldPointerUp"] {
        let action = definition.window_kinds.iter().flat_map(|window| semio_framework::window_kind_actions(&definition, window)).find(|action| action.id == id).unwrap_or_else(|| panic!("missing {id}"));
        assert_eq!(action.kind, ActionKind::Mutation, "{id}");
    }
}

#[semio_framework_async_macros::async_test]
async fn engagement_input_and_possible_engagements_present() {
    let mut app = new_app().await;
    let engagements = app.window_engagements(&four_pane_view()).await;
    let shape = engagements.get(shape::WINDOW_KIND_ID).expect("shape engagement");
    assert!(shape.input.is_some());
    assert!(shape.possible_engagements.as_ref().is_some_and(|rows| !rows.is_empty()));
    close(&mut app);
}

/// 🕹️ The interaction-view threading law for window chrome: the HUD's `cad-status` row counts the
/// live `"cad"` domain selection `window_engagements_with_request_context` threads in, so it can never
/// disagree with what the world scene paints. Before this was threaded the row read `0` forever.
#[semio_framework_async_macros::async_test]
async fn the_engagement_hud_counts_the_threaded_cad_selection() {
    let labels = cad_labels(&ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native));
    let count_of = |interaction: CadInteractionSnapshot| -> String {
        let engagement = shape::engagement(&CadPlayRuntime::default(), interaction.ids.len(), labels, semio_ui_locale::Terminology::Native, semio_ui_locale::Locale::En);
        engagement.status.expect("cad status rows").into_iter().find(|row| row.id == "cad-status").expect("cad-status row").text
    };
    assert!(count_of(CadInteractionSnapshot::default()).starts_with('0'), "an empty cad domain must report zero selected");
    let selected = CadInteractionSnapshot { granularity: "object".into(), ids: vec!["1".into(), "2".into()], anchor_id: None, hovered_ids: Vec::new(), peers: Vec::new() };
    assert!(count_of(selected).starts_with('2'), "the HUD must count the threaded cad selection");
}

#[semio_framework_async_macros::async_test]
async fn window_engagements_registered_for_all_four_panes() {
    let mut app = new_app().await;
    let engagements = app.window_engagements(&four_pane_view()).await;
    for window_kind in CAD_PANE_WINDOW_KIND_IDS {
        assert!(engagements.contains_key(window_kind), "missing engagement for {window_kind}");
    }
    close(&mut app);
}

/// 🌐️ Engagement chrome is derived from the addressed transient and selection without a document view.
#[test]
fn engagement_chrome_preserves_pane_session_and_locale() {
    let mut runtime = CadPlayRuntime::default();
    runtime.engagement_input = "draft".into();
    runtime.engagement_session = start_session("building.building.placeWall", CadPaneId::Building);
    assert!(runtime.engagement_session.is_some());
    for locale in [semio_ui_locale::Locale::En, semio_ui_locale::Locale::De] {
        let labels = cad_labels(&ViewModel::new(locale, semio_ui_locale::Terminology::Native));
        let building = building::engagement(&runtime, 2, labels, semio_ui_locale::Terminology::Native, locale);
        let shape = shape::engagement(&runtime, 2, labels, semio_ui_locale::Terminology::Native, locale);
        assert_eq!(building.session_active, Some(true));
        assert_eq!(shape.session_active, Some(false));
        assert_eq!(building.input.as_ref().and_then(|input| input.value.as_deref()), Some("draft"));
        let action = building.input.as_ref().and_then(|input| input.on_change.as_ref()).expect("building input route");
        assert_eq!(action.action, "engagementInput");
        assert_eq!(semio_framework_pack_json::to_json_string(action.args.as_ref().unwrap()), "{\"pane\":\"building\"}");
        assert!(building.status.as_ref().unwrap().iter().any(|row| row.id == "engagement-step"));
        assert!(!building.status.as_ref().unwrap().iter().any(|row| row.id == "cad-status"), "a running tool shows its step instead of the selection count");
        assert!(shape.status.as_ref().unwrap().iter().any(|row| row.id == "cad-status" && row.text.starts_with('2')));
        assert!(shape.possible_engagements.as_ref().is_some_and(|rows| !rows.is_empty()));
    }
}

#[semio_framework_async_macros::async_test]
async fn the_artifact_panel_is_only_the_artifact_tree() {
    let mut app = new_app().await;
    let view = ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native);
    let json = render_registered_fixture_app(&mut app.0, "cad.play.artifact", &view, app.1.cx()).await.expect("the artifact body renders");
    close(&mut app);
    assert!(json.contains("\"type\":\"tree\""), "{json}");
}

/// 🙈️ LAW: a reference row's set-verbs are idempotent by value — `setReferenceHidden`/`setReferenceLocked` with the value
/// the row's target asks for emit exactly one reference edit, and replaying them against the edited document emits none,
/// so a stale second click leaves one history row's effect; a set-verb without its value is refused at the command
/// boundary, never defaulted into a flip.
#[semio_framework_async_macros::async_test]
async fn reference_set_verbs_are_idempotent_by_value_and_refuse_a_missing_value() {
    let scene = forest_play_scene();
    let reference = scene.references_by_model_definition_id.get(CAD_MODEL_DEFINITION_ENERGY).and_then(|references| references.first()).expect("energy reference").clone();
    let history = empty_history();
    let config = CadConfig::default();
    let cfg = ConfigView { snapshot: &config, window: None };
    let identity = json!({ "modelDefinitionId": CAD_MODEL_DEFINITION_ENERGY, "referenceId": reference.id.as_str() });
    for (verb, args, state) in [
        ("setReferenceHidden", json!({ "hidden": !reference.hidden, "modelDefinitionId": CAD_MODEL_DEFINITION_ENERGY, "referenceId": reference.id.as_str() }), (|reference: &CadReference| reference.hidden) as fn(&CadReference) -> bool),
        ("setReferenceLocked", json!({ "locked": !reference.locked, "modelDefinitionId": CAD_MODEL_DEFINITION_ENERGY, "referenceId": reference.id.as_str() }), (|reference: &CadReference| reference.locked) as fn(&CadReference) -> bool),
    ] {
        assert!(<CadPlayApp as ArtifactEditor>::command_from_action(verb, &mut Some(semio_framework_pack_json::to_dsl_value(&identity)), &mut None).is_err(), "{verb} without its value must be refused");
        let command = command_from_action(verb, Some(&args));
        let mut ctx = CadDispatchCtx::new(CadInteractionSnapshot::default(), None, CadWorldWindowTransient::default());
        let first = command.dispatch(&ArtifactView::new(&scene, &history), &cfg, &mut ctx).unwrap_or_else(|fault| panic!("{verb}: {fault:?}"));
        assert_eq!(first.artifact_mutations.len(), 1, "{verb} with the inverse value is exactly one reference edit");
        let outcome = <CadMutation as protocol::ColdMutation<CadSnapshot>>::diff(&first.artifact_mutations[0], &scene);
        let edited = protocol::apply_diff_cold(outcome.diff(), &scene).expect("the reference edit applies");
        let flagged = edited.references_by_model_definition_id.get(CAD_MODEL_DEFINITION_ENERGY).and_then(|references| references.iter().find(|entry| entry.id == reference.id)).expect("the reference survives its flag edit");
        assert_eq!(state(flagged), !state(&reference), "{verb} reaches the value the row asked for");
        let replay = command.dispatch(&ArtifactView::new(&edited, &history), &cfg, &mut ctx).unwrap_or_else(|fault| panic!("{verb} replay: {fault:?}"));
        assert!(replay.artifact_mutations.is_empty(), "replaying {verb} with the same value emits no second edit");
    }
}

/// 🎯️ LAW: a reference row carries ONE target — the reference, the inverse of each flag, and `setReferenceSelection` as its
/// activation — and its two toggles name only their set-verbs, so the row and its toggles dispatch against the same target.
#[test]
fn a_reference_row_names_its_set_verbs_over_one_target_that_asks_for_the_inverse() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let scene = forest_play_scene();
    let reference = scene.references_by_model_definition_id.get(CAD_MODEL_DEFINITION_ENERGY).and_then(|references| references.first()).expect("energy reference").clone();
    let row = document::reference_tree_item(CAD_MODEL_DEFINITION_ENERGY, &reference, cad_labels(&ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native))).expect("the reference row is admitted");
    let semio_plugin::Component::TreeItem(props) = &row.component else { panic!("a reference row is a tree item") };
    let verbs: Vec<&str> = props.row_actions.iter().map(|action| action.verb.as_str()).collect();
    assert_eq!(verbs, ["setReferenceHidden", "setReferenceLocked"]);
    let target = props.target.as_ref().expect("the reference row carries one target");
    assert_eq!(target.activation.as_ref().map(|activation| activation.as_str()), Some("setReferenceSelection"));
    let asked = |flag: &str| target.args.as_ref().and_then(|args| args.iter().find(|(key, _)| key.as_str() == flag)).and_then(|(_, value)| match value {
        semio_plugin::UiValue::Bool(value) => Some(value),
        _ => None,
    });
    assert_eq!((asked("hidden"), asked("locked")), (Some(!reference.hidden), Some(!reference.locked)), "the row asks for the inverse of hidden={} locked={}", reference.hidden, reference.locked);
    semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::ComponentTree::new(row)).expect("the reference row retires");
}

#[semio_framework_async_macros::async_test]
async fn forest_example_includes_reference_overlay() {
    let scene = forest_play_scene();
    let references = edit::world_references_json(&scene, CadPaneId::Shape).expect("references");
    assert!(references.contains("ref-concrete-forest"));
}

#[semio_framework_async_macros::async_test]
async fn typology_extent_derives_from_authored_geometry() {
    let scene = forest_working_scene();
    let column = scene.building_objects.iter().find(|object| object.typology == "building.building.column").expect("column object");
    let extent = column.extent.expect("column extent derived from geometry");
    assert!(extent[2] > 0.05, "authored column height should be measurable");
    assert_ne!(extent, CAD_DEFAULT_TYPOLOGY_EXTENT, "should differ from the universal fallback");
}
//#endregion 🔖️Render

/// 🧰️ LAW: every catalogue row and every tool shortcut names a tool the addressed pane offers.
#[test]
fn every_catalogue_typology_and_tool_shortcut_has_a_tool() {
    use semio_s_artifact_cad_cad_kit::{cad_tools, cad_typology_tool, TYPOLOGY_CATALOG};
    for entry in TYPOLOGY_CATALOG {
        assert!(CadPaneId::all().into_iter().any(|pane| cad_typology_tool(pane, entry.typology).is_some()), "{} has a drawing tool", entry.typology);
    }
    let tools = cad_tools();
    for binding in create_cad_app().keybindings.iter().filter(|binding| binding.action.action == "startTool") {
        let tool = binding.action.args.as_ref().and_then(|args| args.get("tool")).and_then(semio_framework_value::DslValue::as_str).expect("a tool shortcut names its tool");
        assert!(tools.iter().any(|entry| entry.id == tool), "{} starts `{tool}`", binding.keys);
    }
}


/// ⌨️ No declared shortcut is one the operating system or the browser keeps, none types another character on a German
/// layout (Ctrl+Alt is AltGr there), no two bindings share a chord and none competes with the shell by the framework's
/// rule, under which the bare chord of a shell overlay (Escape of a dialog) is the app's while no overlay is open.
/// Escape has ONE declaration, the app's, which takes the framework's selection default over.
#[semio_framework_async_macros::async_test]
async fn declared_shortcuts_collide_with_nothing() {
    use semio_framework::manifest::shortcuts::{app_shortcut_rows, shortcut_chords, shortcut_conflicts, ShortcutRow, ShortcutScope, ShortcutTopic};
    let parse = |text: &str| semio_framework_pack_json::from_json_str::<semio_framework_value::DslValue>(text, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("fixture parses");
    let fixture = parse(include_str!("../../../../🧪️tests/🧫️fixtures/⌨️shortcut-conflicts/🔣️.json"));
    let shell = parse(include_str!("../../../../../../../../../../../../../🧰️framework/🔨️modules/🛂️manifest/⌨️shortcuts/🔣️shell.json"));
    let words = |value: &semio_framework_value::DslValue| value.as_array().expect("a list").iter().filter_map(|entry| entry.as_str().map(str::to_string)).collect::<Vec<_>>();
    let reserved = fixture.get("reserved").expect("reserved");
    let taken: Vec<String> = ["macos", "windows", "linux", "browser"].into_iter().flat_map(|platform| words(reserved.get(platform).expect("platform"))).collect();
    let shell_rows = shell.as_array().expect("rows").iter().map(|row| {
        let word = |key: &str| row.get(key).and_then(semio_framework_value::DslValue::as_str).expect("a shell row names its control and keys").to_string();
        let yields = row.get("yields").and_then(semio_framework_value::DslValue::as_bool).expect("a shell row says whether it yields");
        ShortcutRow { control_id: word("controlId"), label: semio_ui_locale::LocalizedLabel::data(word("controlId")), keys: word("keys"), topic: ShortcutTopic::Application, scope: ShortcutScope::Shell, yields, contexts: Default::default() }
    });
    let app = create_cad_app();
    let mut rows = app_shortcut_rows(&app);
    let escape: Vec<&str> = rows.iter().filter(|row| shortcut_chords(&row.keys).any(|chord| chord == "escape")).map(|row| row.control_id.as_str()).collect();
    assert_eq!(escape, ["engagementAbort"], "Escape ends the running tool and, without one, clears the selection");
    rows.extend(shell_rows);
    for apple in [false, true] {
        assert_eq!(shortcut_conflicts(&rows, apple), Vec::new(), "apple keys: {apple}");
    }
    let alt_gr = words(fixture.get("altGr").and_then(|value| value.get("keys")).expect("alt gr keys"));
    let mut seen = std::collections::BTreeMap::new();
    for binding in &app.keybindings {
        for chord in binding.keys.split(',').map(str::trim) {
            let what = format!("{:?}", binding.action);
            if let Some(other) = seen.insert(chord.to_string(), what.clone()) {
                assert_eq!(other, what, "{chord} is bound twice");
            }
            assert!(!taken.iter().any(|kept| kept == chord), "{chord} belongs to the system or the browser");
            let parts: Vec<&str> = chord.split('+').collect();
            if parts.contains(&"alt") && !parts.contains(&"shift") {
                assert!(!alt_gr.iter().any(|key| parts.last() == Some(&key.as_str())), "{chord} types another character with AltGr");
            }
        }
    }
    assert!(seen.len() >= 39, "the CAD shortcuts are declared: {}", seen.len());
}

/// 🗂️ The Actions panel of a CAD window is the published catalogue: the manifest opts in, and every chord a row shows is
/// the chord the app binds.
#[semio_framework_async_macros::async_test]
async fn the_catalogue_shows_only_chords_the_app_binds() {
    let definition = create_cad_app();
    assert!(definition.scopes.window_catalogue, "the windows' Actions panels show the catalogue");
    let bound: Vec<String> = definition.keybindings.iter().flat_map(|binding| binding.keys.split(',').map(|chord| chord.trim().to_string())).collect();
    for pane in CadPaneId::all() {
        let semio_plugin::WindowMeasure::Group { children, .. } = edit::catalogue::cad_window_catalogue(pane, &Default::default(), semio_ui_locale::Terminology::Native, semio_ui_locale::Locale::En) else { panic!("a catalogue is a group") };
        for category in children {
            let semio_plugin::WindowMeasure::Group { children, .. } = category else { panic!("a category is a group") };
            for row in children {
                if let semio_plugin::WindowMeasure::Toggle { id, text: Some(chord), .. } = row {
                    assert!(bound.contains(&chord), "{id}: {chord} is not bound");
                }
            }
        }
    }
}

/// 🪟️ Each world exposes its own view actions and shares the document commands.
#[test]
fn world_actions_and_document_commands_have_one_owner() {
    use semio_framework_value::DslValue;
    let definition = create_cad_app();
    let source = include_str!("../../../../🧪️tests/🧫️fixtures/🪟️verb-ownership/🔣️.json");
    let fixture = semio_framework_pack_json::from_json_str::<DslValue>(source, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("verb ownership");
    assert!(!definition.window_kinds.is_empty());
    for scope in ["app", "window"] {
        for entry in fixture.get(scope).and_then(DslValue::as_array).expect("verb list") {
            let id = entry.as_str().expect("verb id");
            assert_eq!(definition.commands.iter().any(|command| command.id == id), scope == "app", "{id}");
            for window in &definition.window_kinds {
                let present = semio_framework::window_kind_actions(&definition, window).into_iter().any(|action| action.id == id);
                assert_eq!(present, scope == "window", "{} / {id}", window.id);
            }
        }
    }
}

/// 🧭️ LAW: every verb a key or a panel control can send is declared and reaches a CAD tool or the framework's clipboard; the delete
/// keys send the verb that deletes what is selected; and a text, number or colour field of the inspector is bound to the trigger it fires.
#[test]
fn every_verb_the_page_can_send_has_a_route() {
    const FRAMEWORK: [&str; 9] = ["undo", "redo", "copy", "cut", "paste", "interactionSelect", "clearSelection", "selectAll", "setActiveUtility"];
    let definition = create_cad_app();
    let declared: std::collections::BTreeSet<String> = definition.commands.iter().map(|command| command.id.to_string()).chain(definition.actions.iter().map(|action| action.id.to_string())).collect();
    let panels = [include_str!("../../../📌️panels/🔍️inspection/🦀️.rs"), include_str!("../../../📌️panels/🗿️artifact/🦀️.rs")];
    let keyed = definition.keybindings.iter().map(|binding| binding.action.action.to_string());
    let shown = CAD_RETAINED_TOOL_IDS.iter().filter(|verb| panels.iter().any(|source| source.contains(&format!("\"{verb}\"")))).map(|verb| verb.to_string());
    for verb in keyed.chain(shown) {
        if FRAMEWORK.contains(&verb.as_str()) {
            continue;
        }
        assert!(declared.contains(&verb), "{verb} is sent but not declared");
        assert!(CAD_RETAINED_TOOL_IDS.contains(&verb.as_str()), "{verb} has no tool");
        assert_eq!(command_from_action(&verb, None).command_id(), verb, "{verb} parses into its own command");
    }
    for keys in ["delete", "backspace"] {
        let bound: Vec<_> = definition.keybindings.iter().filter(|binding| binding.keys.split(',').any(|chord| chord.trim() == keys)).map(|binding| binding.action.action.to_string()).collect();
        assert_eq!(bound, ["deleteObject"], "{keys}");
    }
    for field in ["fn input_row(", "fn number_row("] {
        let body = &panels[0][panels[0].find(field).expect("the inspector builds its fields")..];
        assert!(body[..body.find("\n}\n").expect("the field builder ends")].contains("bound(control, Trigger::Commit, "), "{field} fires Commit");
    }
}
