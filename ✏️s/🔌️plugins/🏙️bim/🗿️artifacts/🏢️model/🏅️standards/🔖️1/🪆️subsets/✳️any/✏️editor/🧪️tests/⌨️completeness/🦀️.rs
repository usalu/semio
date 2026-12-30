//! 🧪️ The completeness law of the editor UI: every mutation kind has a way in from the UI (a command, a field row or a tool), every visible text comes from the one `app_labels!` block
//! in both languages, every window and panel has an accessible name, and the gesture in progress shows in the 3D window too.

use semio_s_artifact_bim_model_dispatch_context::editor::bim::dispatch_context::BimDispatchCtx;
use semio_s_artifact_bim_model_tests::editor::bim::terminology::{BimLabels, bim_labels};
use semio_plugin::{ConfigView, Emit, Fault, ViewModel, WindowMeasure};
use semio_s_artifact_bim_model_tests::editor::bim::config::{BimConfig, BimConfigMutation};
use semio_s_artifact_bim_model_mut_any_190::standards::v1::subsets::any::schema::mutations::ModelMutation;
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot;
use semio_s_artifact_bim_model_coordination::editor::bim::commands::{create_entity, flip_walls, set_field};
use semio_s_artifact_bim_model_commands::editor::bim::commands::{place_elements, remove_classification, remove_property, set_classification, set_property, split_wall};
use semio_s_artifact_bim_model_move_storey::editor::bim::commands::move_storey;
use semio_s_artifact_bim_model_dispatch_context::editor::bim::panels::{diagnostics as diagnostics_panel, outliner as outliner_panel};
use semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::{plan, world};
use semio_plugin::{ArtifactEditor as _, PluginApp as _};
use semio_s_artifact_bim_model_entities::editor::bim::entities::kind_of;
use semio_s_artifact_bim_model_bim::editor::bim::fixture::context::{bim_app_with_demo, dispatch, history_verb, render_text, view, BimApp};
use semio_s_artifact_bim_model_bim::editor::bim::fixture::support::{applied, ctx, demo, run};
use semio_ui_locale::{LabelText, Locale};
use semio_s_artifact_bim_model_bim::editor::bim::{BIM_TOOL_IDS, BimCommand, BimModelApp, all_keybindings, bim_fault_notices, create_bim_app, window_menu, ACTION_CATEGORIES, ARTIFACT_COMMAND_CATEGORIES};

fn code(result: Result<Emit<ModelMutation, BimConfigMutation>, Fault>) -> Option<String> {
    result.err().map(|fault| fault.code.0)
}

fn set(snapshot: &ModelSnapshot, ids: &[&str], field: &str, value: &str) -> Result<Emit<ModelMutation, BimConfigMutation>, Fault> {
    let mut ctx = ctx(&[]);
    run(snapshot, |doc, cfg| semio_s_artifact_bim_model_coordination::editor::bim::commands::set_field::handle(&semio_s_artifact_bim_model_coordination::editor::bim::commands::set_field::SetField { ids: ids.iter().map(|id| id.to_string()).collect(), field: field.into(), value: value.into() }, doc, cfg, &mut ctx))
}

fn with(snapshot: ModelSnapshot, kind: &str, id: &str, parent: &str) -> ModelSnapshot {
    let create = kind_of(kind).and_then(|row| row.create).expect("a creatable kind");
    let mutation = create(&snapshot, id, parent, "Sample").expect("creates");
    semio_s_artifact_bim_model_mut_any_190::standards::v1::subsets::any::schema::mutations::apply_model_mutation(&snapshot, &mutation).expect("applies")
}

fn furnished() -> ModelSnapshot {
    let mut snapshot = demo();
    for (kind, id, parent) in [("slab-type", "sl-1", ""), ("slab", "slab-1", "st-ground"), ("roof-type", "rf-1", ""), ("roof", "roof-1", "st-ground"), ("stair", "stair-1", "st-ground")] {
        snapshot = with(snapshot, kind, id, parent);
    }
    snapshot
}

//#region 🔖️Labels
#[semio_framework_async_macros::async_test]
async fn the_manifest_takes_every_visible_text_from_the_one_label_block_in_both_languages() {
    let json = serde_json::to_string(&create_bim_app()).expect("app definition json");
    let picks: [fn(&BimLabels) -> LabelText; 12] = [
        |labels| labels.cmd_create_entity,
        |labels| labels.cmd_create_entity_describe,
        |labels| labels.cmd_flip_walls,
        |labels| labels.cmd_engagement_submit,
        |labels| labels.utility_slab_walls,
        |labels| labels.utility_split_wall,
        |labels| labels.utility_select,
        |labels| labels.domain_elements,
        |labels| labels.domain_library,
        |labels| labels.arg_fraction,
        |labels| labels.arg_typed_line,
        |labels| labels.arg_container,
    ];
    for pick in picks {
        for labels in [&BimLabels::NATIVE_EN, &BimLabels::NATIVE_DE] {
            assert!(json.contains(pick(labels).as_str()), "the manifest lacks '{}'", pick(labels).as_str());
        }
    }
}

#[semio_framework_async_macros::async_test]
async fn every_refusal_code_the_new_paths_raise_has_a_notice() {
    let codes: Vec<&str> = bim_fault_notices().iter().map(|(code, _)| *code).collect();
    for code in [
        "bim.tool.input-invalid",
        "bim.split.target-missing",
        "bim.split.fraction-invalid",
        "bim.flip.wall-missing",
        "bim.property.target-missing",
        "bim.property.name-invalid",
        "bim.property.value-invalid",
        "bim.property.missing",
        "bim.place.target-missing",
        "bim.place.point-invalid",
        "bim.place.unsupported",
        "bim.diagnostic.target-missing",
        "bim.classification.target-missing",
        "bim.classification.invalid",
        "bim.classification.missing",
    ] {
        assert!(codes.contains(&code), "no notice for {code}");
    }
}

#[semio_framework_async_macros::async_test]
async fn a_default_name_comes_from_the_label_block_in_the_viewers_language_and_never_from_a_literal() {
    use semio_s_artifact_bim_model_dispatch_context::editor::bim::gestures::session::{Surface, ToolContext};
    let snapshot = demo();
    let inference = semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::model_graph::instance::with_inference(None, &snapshot, Clone::clone);
    let mut context = ToolContext::new(&snapshot, &inference, Surface::Plan { storey: "st-ground".into() }, "seed");
    assert_eq!(context.name_of(|labels| labels.kind_column, 0), "Column 1", "without a viewer the first language's labels name it");
    context.labels = Some(&BimLabels::NATIVE_DE);
    assert_eq!((context.name_of(|labels| labels.kind_column, 1), context.name_of(|labels| labels.kind_stair, 0)), ("Stütze 2".to_string(), "Treppe 1".to_string()));
}

#[semio_framework_async_macros::async_test]
async fn a_storey_is_renamed_through_rename_element_only() {
    let snapshot = demo();
    let mut context = ctx(&[]);
    let by_command = run(&snapshot, |doc, cfg| semio_s_artifact_bim_model_coordination::editor::bim::commands::rename_entity::handle(&semio_s_artifact_bim_model_coordination::editor::bim::commands::rename_entity::RenameEntity { id: "st-first".into(), name: "Upper".into() }, doc, cfg, &mut context)).expect("renames");
    let by_field = set(&snapshot, &["st-first"], "name", "Upper").expect("renames");
    for emit in [by_command, by_field] {
        assert!(matches!(emit.artifact_mutations.as_slice(), [ModelMutation::RenameElement(rename)] if rename.id == "st-first" && rename.name == "Upper"), "{:?}", emit.artifact_mutations);
        assert_eq!(applied(&snapshot, &emit).storeys["st-first"].name, "Upper");
    }
}
//#endregion 🔖️Labels

//#region 🔖️Fields
#[semio_framework_async_macros::async_test]
async fn a_slab_outline_and_its_holes_are_edited_as_text_through_set_slab_boundary() {
    let snapshot = furnished();
    let emit = set(&snapshot, &["slab-1"], "boundary", "0, 0; 6, 0; 6, 4 ⌒ 0.5; 0, 4").expect("sets the outline");
    assert!(matches!(emit.artifact_mutations.as_slice(), [ModelMutation::SetSlabBoundary(_)]));
    let slab = &applied(&snapshot, &emit).slabs["slab-1"];
    assert_eq!((slab.boundary.len(), slab.boundary[2].bulge), (4, 0.5));
    let with_hole = applied(&snapshot, &set(&snapshot, &["slab-1"], "holes", "1, 1; 2, 1; 2, 2").expect("sets a hole"));
    assert_eq!(with_hole.slabs["slab-1"].holes.len(), 1);
    assert_eq!(with_hole.slabs["slab-1"].boundary, snapshot.slabs["slab-1"].boundary, "the hole edit keeps the outline");
    let cleared = applied(&with_hole, &set(&with_hole, &["slab-1"], "holes", "").expect("clears the holes"));
    assert!(cleared.slabs["slab-1"].holes.is_empty());
    assert_eq!(code(set(&snapshot, &["slab-1"], "boundary", "1, 1; 2, 2")), Some("bim.set.value-invalid".to_string()), "two corners are no outline");
}

#[semio_framework_async_macros::async_test]
async fn a_roof_footprint_and_shape_are_edited_as_text() {
    let snapshot = furnished();
    let footprint = applied(&snapshot, &set(&snapshot, &["roof-1"], "footprint", "0, 0; 8, 0; 8, 6; 0, 6").expect("sets the footprint"));
    assert_eq!(footprint.roofs["roof-1"].footprint.len(), 4);
    for (text, expected) in [("flat", semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::RoofShape::Flat), ("shed 0.2 1.57", semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::RoofShape::Shed { pitch: 0.2, direction: 1.57 }), ("gable 0.52 0", semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::RoofShape::Gable { pitch: 0.52, ridge_direction: 0.0 }), ("hip 0.4", semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::RoofShape::Hip { pitch: 0.4 }), ("MANSARD 1.2 0.5 2", semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::RoofShape::Mansard { lower_pitch: 1.2, upper_pitch: 0.5, break_height: 2.0 })] {
        let emit = set(&snapshot, &["roof-1"], "shape", text).unwrap_or_else(|fault| panic!("{text}: {}", fault.message));
        assert_eq!(applied(&snapshot, &emit).roofs["roof-1"].shape, expected, "{text}");
    }
    assert_eq!(code(set(&snapshot, &["roof-1"], "shape", "gable 0.5")), Some("bim.set.value-invalid".to_string()));
    assert_eq!(code(set(&snapshot, &["roof-1"], "shape", "dome 1")), Some("bim.set.value-invalid".to_string()));
}

#[semio_framework_async_macros::async_test]
async fn a_stair_flight_is_edited_as_text() {
    let snapshot = furnished();
    for (text, expected) in [
        ("l-turn 1.5 left", semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::StairFlight::LTurn { split: 1.5, turn: semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::Turn::Left }),
        ("u-turn 0.2", semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::StairFlight::UTurn { gap: 0.2 }),
        ("spiral 1.5 6.28", semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::StairFlight::Spiral { radius: 1.5, sweep: 6.28 }),
    ] {
        let emit = set(&snapshot, &["stair-1"], "flight", text).unwrap_or_else(|fault| panic!("{text}: {}", fault.message));
        assert_eq!(applied(&snapshot, &emit).stairs["stair-1"].flight, expected, "{text}");
    }
    let bent = applied(&snapshot, &set(&snapshot, &["stair-1"], "flight", "u-turn 0.2").expect("bends"));
    let straightened = applied(&bent, &set(&bent, &["stair-1"], "flight", "straight").expect("straightens"));
    assert_eq!(straightened.stairs["stair-1"].flight, semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::StairFlight::Straight);
    assert_eq!(code(set(&snapshot, &["stair-1"], "flight", "l-turn 1.5 up")), Some("bim.set.value-invalid".to_string()));
    assert_eq!(semio_s_artifact_bim_model_authored::editor::bim::entities::field_codecs::flight_text(&semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::StairFlight::LTurn { split: 1.5, turn: semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::Turn::Right }), "l-turn 1.5 right", "the text reads back as it was written");
}

#[semio_framework_async_macros::async_test]
async fn the_project_record_is_edited_through_the_project_id() {
    let snapshot = demo();
    let renamed = applied(&snapshot, &set(&snapshot, &["project"], "name", "  Villa Rosa ").expect("renames the project"));
    assert_eq!(renamed.project.name, "Villa Rosa");
    let described = applied(&snapshot, &set(&snapshot, &["project"], "phase_names", "Design, Build ,, Handover").expect("sets the phases"));
    assert_eq!(described.project.phase_names, vec!["Design", "Build", "Handover"]);
    let reads: [(&str, fn(&semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::Project) -> String); 3] = [("description", |p| p.description.clone()), ("author", |p| p.author.clone()), ("organization", |p| p.organization.clone())];
    for (field, read) in reads {
        assert_eq!(read(&applied(&snapshot, &set(&snapshot, &["project"], field, "Text").expect(field)).project), "Text", "{field}");
    }
    assert_eq!(code(set(&snapshot, &["project"], "colour", "red")), Some("bim.set.field-unknown".to_string()));
}

#[semio_framework_async_macros::async_test]
async fn the_classification_is_no_field_row_any_more_it_has_its_commands_and_its_panel_rows() {
    let snapshot = demo();
    assert_eq!(code(set(&snapshot, &["w-south"], "classification", "Uniclass Ss_25")), Some("bim.set.field-unknown".to_string()), "a classification is one code per system: the setClassification and removeClassification commands write it");
}

#[semio_framework_async_macros::async_test]
async fn the_wall_sweep_the_attach_and_the_reveal_are_reachable_from_the_ui_through_set_field_and_the_commands() {
    let snapshot = with(with(furnished(), "wall-sweep", "sw-1", "w-south"), "opening", "op-1", "w-south");
    assert_eq!(snapshot.wall_sweeps["sw-1"].host, "w-south", "createEntity names the wall as the container of a sweep");
    for (field, value) in [("side", "Right"), ("profile", "circle 0.04"), ("height", "0.2"), ("inset", "0.005"), ("name", "Skirting"), ("host", "w-east"), ("material", "m-wool")] {
        let emit = set(&snapshot, &["sw-1"], field, value).unwrap_or_else(|fault| panic!("{field}: {}", fault.message));
        assert!(matches!(emit.artifact_mutations.as_slice(), [ModelMutation::SetWallSweep(_) | ModelMutation::RenameElement(_)]), "{field}");
        applied(&snapshot, &emit);
    }
    assert_eq!(code(set(&snapshot, &["sw-1"], "side", "Up")), Some("bim.set.value-invalid".to_string()));
    let attached = applied(&snapshot, &set(&snapshot, &["w-south"], "top_attach", "roof-1").expect("attaches the top"));
    assert!(matches!(attached.walls["w-south"].top, semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::TopConstraint::Roof { .. }));
    let based = applied(&attached, &set(&attached, &["w-south"], "base_slab", "slab-1").expect("follows the slab"));
    assert_eq!(based.walls["w-south"].base_slab.as_deref(), Some("slab-1"));
    let freed = applied(&based, &set(&based, &["w-south"], "top_attach", "").expect("frees the top"));
    assert!(matches!(freed.walls["w-south"].top, semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::TopConstraint::StoreyTop { .. }));
    let revealed = applied(&snapshot, &set(&snapshot, &["op-1"], "reveal_depth", "0.1").expect("sets the reveal"));
    assert_eq!(revealed.openings["op-1"].reveal_depth, Some(0.1));
    let json = serde_json::to_string(&create_bim_app()).expect("app definition json");
    let picks: [fn(&BimLabels) -> LabelText; 4] = [|labels| labels.utility_sweep, |labels| labels.cmd_arm_sweep, |labels| labels.cmd_attach_walls, |labels| labels.cmd_attach_walls_describe];
    for pick in picks {
        for labels in [&BimLabels::NATIVE_EN, &BimLabels::NATIVE_DE] {
            assert!(json.contains(pick(labels).as_str()), "the manifest lacks '{}'", pick(labels).as_str());
        }
    }
    let notices: Vec<&str> = bim_fault_notices().iter().map(|(code, _)| *code).collect();
    for code in ["bim.attach.wall-missing", "bim.attach.target-missing", "bim.create.wall-missing", "bim.create.material-missing"] {
        assert!(notices.contains(&code), "no notice for {code}");
    }
}
//#endregion 🔖️Fields

//#region 🔖️Panel
fn panel(snapshot: &ModelSnapshot, elements: &[&str], library: &[&str], locale: Locale) -> String {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let own = |ids: &[&str]| ids.iter().map(|id| id.to_string()).collect::<Vec<_>>();
    let inference = semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::model_graph::instance::with_inference(None, snapshot, Clone::clone);
    let view = ViewModel::new(locale, semio_ui_locale::Terminology::Native);
    let node = semio_s_artifact_bim_model_gestures::editor::bim::panels::properties::render(snapshot, &inference, &own(elements), &own(library), bim_labels(&view), &semio_plugin::TreeWindows::unhosted(), false).expect("the properties panel renders");
    semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node)).expect("projects")
}

#[semio_framework_async_macros::async_test]
async fn a_wall_offers_flip_split_place_classification_and_property_rows_in_both_languages() {
    let mut snapshot = demo();
    snapshot.properties.cold_insert("w-south".into(), [("Pset".to_string(), [("Load".to_string(), semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::PropertyValue::Real { value: 2.5 })].into())].into());
    snapshot.classification_systems.cold_insert("cs-uni".into(), semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ClassificationSystem { name: "Uniclass 2015".into(), edition: String::new(), source: None, entries: vec![semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::ClassificationItem { code: "Ss_25".into(), title: "Walls".into(), parent: None }] });
    let english = panel(&snapshot, &["w-south"], &[], Locale::En);
    for expected in ["Flip wall", "Split wall at", "Place at x, y", "bim-properties.action.split.input", "bim-properties.action.place.input", "Classification", "bim-properties.classification.cs-uni.input", "Property sets", "Pset · Load (real)", "bim-properties.property.0.input", "Remove property Pset.Load", "Add property: Set.Property = value", "bim-properties.property.add.input"] {
        assert!(english.contains(expected), "the English wall panel shows '{expected}': {english}");
    }
    let german = panel(&snapshot, &["w-south"], &[], Locale::De);
    for expected in ["Wand wenden", "Wand teilen bei", "Platzieren bei x, y", "Klassifizierung", "Eigenschaftssätze", "Eigenschaft Pset.Load entfernen", "Eigenschaft hinzufügen"] {
        assert!(german.contains(expected), "the German wall panel shows '{expected}': {german}");
    }
}

#[semio_framework_async_macros::async_test]
async fn the_rows_follow_the_kind_and_the_selection() {
    let snapshot = demo();
    let storey = panel(&snapshot, &["st-first"], &[], Locale::En);
    assert!(!storey.contains("Flip wall") && !storey.contains("Place at"), "a storey is neither a wall nor placed: {storey}");
    assert!(storey.contains("Property sets"), "but it can be described");
    let two = panel(&snapshot, &["w-south", "w-east"], &[], Locale::En);
    assert!(two.contains("Flip wall") && !two.contains("Property sets"), "several elements flip together, but their property sets are edited one by one: {two}");
    let library = panel(&snapshot, &[], &["wt-300"], Locale::En);
    assert!(library.contains("Property sets") && !library.contains("Flip wall"), "a type carries properties, which its instances inherit, but is no wall: {library}");
    let material = panel(&snapshot, &[], &["m-brick"], Locale::En);
    assert!(!material.contains("Property sets"), "a material carries no properties: {material}");
}

#[semio_framework_async_macros::async_test]
async fn with_nothing_selected_the_panel_edits_the_project() {
    let english = panel(&demo(), &[], &[], Locale::En);
    for expected in ["Project", "Demo House", "bim-properties.name.input", "bim-properties.description.input", "bim-properties.author.input", "bim-properties.organization.input", "bim-properties.phase_names.input", "Phase names"] {
        assert!(english.contains(expected), "the project section shows '{expected}': {english}");
    }
    assert!(panel(&demo(), &[], &[], Locale::De).contains("Phasennamen"));
}
//#endregion 🔖️Panel

//#region 🔖️Accessibility
async fn accessible(app: &mut BimApp, body: &str, view: &ViewModel) -> (Option<String>, Option<String>) {
    use semio_plugin::PluginApp;
    semio_plugin::artifact_app_laws::observe_registered_fixture_app(&mut app.0, body, view, app.1.cx(), |root| {
        let name = root.accessibility.label.as_ref().map(|label| label.0.as_str().to_string());
        let description = root.accessibility.description.as_ref().map(|label| label.0.as_str().to_string());
        (name, description)
    }).await.expect("render")
}

#[semio_framework_async_macros::async_test]
async fn every_window_and_panel_body_has_an_accessible_name_in_the_viewers_language() {
    let mut app = bim_app_with_demo().await;
    for (locale, names) in [(Locale::En, ["Plan", "3D", "Section", "Schedule", "Outliner", "Properties", "Library", "Diagnostics"]), (Locale::De, ["Grundriss", "3D", "Schnitt", "Mengen", "Struktur", "Eigenschaften", "Bibliothek", "Diagnose"])] {
        let view = view(locale, &[], None);
        for (body, name) in [semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::plan::BODY_KEY, semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::world::BODY_KEY, semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::section::BODY_KEY, semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::schedule::BODY_KEY, semio_s_artifact_bim_model_dispatch_context::editor::bim::panels::outliner::BODY_KEY, semio_s_artifact_bim_model_gestures::editor::bim::panels::properties::BODY_KEY, semio_s_artifact_bim_model_dispatch_context::editor::bim::panels::library::BODY_KEY, semio_s_artifact_bim_model_dispatch_context::editor::bim::panels::diagnostics::BODY_KEY].into_iter().zip(names) {
            assert_eq!(accessible(&mut app, body, &view).await.0.as_deref(), Some(name), "{body} in {locale:?}");
        }
    }
}

#[semio_framework_async_macros::async_test]
async fn the_drawing_surfaces_say_how_to_drive_them_without_a_pointer() {
    let mut app = bim_app_with_demo().await;
    let view = view(Locale::En, &[], None);
    for body in [semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::plan::BODY_KEY, semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::world::BODY_KEY, semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::section::BODY_KEY, semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::schedule::BODY_KEY] {
        let description = accessible(&mut app, body, &view).await.1;
        assert!(description.is_some_and(|text| !text.is_empty()), "{body} has a description");
    }
    assert!(accessible(&mut app, plan::BODY_KEY, &view).await.1.is_some_and(|text| text.contains("Enter")), "the plan names the entry field's Enter");
    assert!(accessible(&mut app, outliner_panel::BODY_KEY, &view).await.1.is_none(), "a panel's tree labels itself");
}
//#endregion 🔖️Accessibility

//#region 🔖️Keyboard
#[semio_framework_async_macros::async_test]
async fn no_key_is_bound_twice_across_the_commands_the_utilities_and_the_gesture_keys() {
    let bindings = all_keybindings();
    let mut seen: std::collections::BTreeMap<&str, &str> = std::collections::BTreeMap::new();
    for (keys, action) in &bindings {
        if let Some(other) = seen.insert(keys, action) {
            panic!("the key {keys} is bound to both {other} and {action}");
        }
    }
    assert!(bindings.len() > semio_s_artifact_bim_model_kit::editor::bim::utilities::UTILITIES.len(), "the commands and the gesture keys are listed too");
}

#[semio_framework_async_macros::async_test]
async fn every_modify_utility_is_armed_by_its_own_key_in_the_plan_and_the_3d_window() {
    use semio_s_artifact_bim_model_kit::editor::bim::utilities::{UTILITIES, for_window};
    let bindings = all_keybindings();
    let json = serde_json::to_string(&create_bim_app()).expect("app definition json");
    for id in ["copy", "mirror", "array", "array-radial", "offset", "trim", "extend", "align", "split", "corner", "fillet", "match"] {
        let row = UTILITIES.iter().find(|row| row.id == id).unwrap_or_else(|| panic!("no utility {id}"));
        let (keys, arm) = row.keys.zip(row.arm).unwrap_or_else(|| panic!("{id} has no hotkey"));
        assert!(bindings.contains(&(keys, arm)), "{id}: {keys} is registered");
        assert!(json.contains(arm), "{id}: the manifest offers {arm}");
        assert_eq!(row.group, Some("modify"), "{id} sits in the modify ribbon group");
        for window in [semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::plan::WINDOW_KIND_ID, semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::world::WINDOW_KIND_ID] {
            assert!(for_window(window).iter().any(|utility| utility.as_str() == id), "{id} is armed in {window}");
        }
        let command = BimModelApp::command_from_action(arm, &mut None, &mut None).unwrap_or_else(|error| panic!("{arm}: {}", error.message));
        assert!(BIM_TOOL_IDS.contains(&command.command_id()), "{arm} is a tool command");
        for labels in [&BimLabels::NATIVE_EN, &BimLabels::NATIVE_DE] {
            assert!((row.label)(labels).as_str().len() > 1, "{id} has a label");
        }
    }
    assert_eq!(bindings.iter().find(|(_, action)| *action == "flipWalls"), Some(&("shift+f", "flipWalls")), "the wall flip does not take the key of the offset tool");
}
//#endregion 🔖️Keyboard

//#region 🔖️Bridge
const FRAMEWORK_VERBS: [&str; 2] = ["undo", "redo"];

#[semio_framework_async_macros::async_test]
async fn every_arm_action_and_every_keybinding_action_resolves_through_the_args_bridge() {
    use semio_s_artifact_bim_model_kit::editor::bim::utilities::UTILITIES;
    let arms: Vec<(&str, &str)> = UTILITIES.iter().filter_map(|row| row.arm.map(|arm| (row.id, arm))).collect();
    assert_eq!(arms.len(), UTILITIES.len(), "every utility is armed by an action");
    for (id, arm) in arms {
        BimModelApp::command_from_action(arm, &mut None, &mut None).unwrap_or_else(|error| panic!("utility {id}: {arm}: {}", error.message));
    }
    for (keys, action) in all_keybindings().into_iter().filter(|(_, action)| !FRAMEWORK_VERBS.contains(action)) {
        BimModelApp::command_from_action(action, &mut None, &mut None).unwrap_or_else(|error| panic!("key {keys}: {action}: {}", error.message));
    }
    let unknown = BimModelApp::command_from_action("noSuchAction", &mut None, &mut None).err().expect("an unknown action is refused");
    assert_eq!(unknown.code.0, "app.command.unsupported");
}
//#endregion 🔖️Bridge

//#region 🔖️Notices
fn raised_codes(dir: &std::path::Path, found: &mut std::collections::BTreeSet<String>) {
    for entry in std::fs::read_dir(dir).expect("readable source folder").flatten() {
        let path = entry.path();
        if path.is_dir() {
            if !path.file_name().is_some_and(|name| name.to_string_lossy().ends_with("tests")) {
                raised_codes(&path, found);
            }
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            let source = std::fs::read_to_string(&path).expect("readable source file");
            for opener in ["ok_or(\"", "fault(\"", "Err(\"", "FaultCode::new(\"", "map_err(|_| \""] {
                for (at, _) in source.match_indices(opener) {
                    let code = source[at + opener.len()..].split('"').next().unwrap_or_default();
                    if code.starts_with("bim.") {
                        found.insert(code.to_string());
                    }
                }
            }
        }
    }
}

#[semio_framework_async_macros::async_test]
async fn every_refusal_code_raised_in_the_editor_sources_has_a_bilingual_notice_row() {
    let here = std::path::Path::new(file!());
    let root = std::env::current_dir().expect("working directory").ancestors().find(|dir| dir.join(here).is_file()).expect("an ancestor of the working directory holds this test file").to_path_buf();
    let editor = root.join(here).ancestors().nth(3).expect("the editor folder").to_path_buf();
    let mut raised = std::collections::BTreeSet::new();
    raised_codes(&editor, &mut raised);
    assert!(raised.len() > 100, "the scan finds the raised codes: {}", raised.len());
    let notices: Vec<&str> = bim_fault_notices().iter().map(|(code, _)| *code).collect();
    let unique: std::collections::BTreeSet<&str> = notices.iter().copied().collect();
    assert_eq!(unique.len(), notices.len(), "no code has two notice rows");
    let missing: Vec<&String> = raised.iter().filter(|code| !unique.contains(code.as_str())).collect();
    assert!(missing.is_empty(), "raised codes without a notice row: {missing:?}");
}
//#endregion 🔖️Notices

//#region 🔖️Mounted
#[semio_framework_async_macros::async_test]
async fn splitting_and_flipping_walls_are_single_undoable_rows_of_the_mounted_app() {
    let mut app = bim_app_with_demo().await;
    assert!(dispatch(&mut app, BimCommand::SplitWallAt(split_wall::SplitWallAt { ids: vec!["w-south".into()], at: "25%".into() })).await.edited_document());
    assert_eq!(app.snapshot().expect("snapshot").walls.len(), 5);
    history_verb(&mut app, "undo").await;
    assert_eq!(app.snapshot().expect("snapshot").walls.len(), 4);
    let before = app.snapshot().expect("snapshot").walls["w-south"].axis.clone();
    assert!(dispatch(&mut app, BimCommand::FlipWalls(flip_walls::FlipWalls { ids: vec!["w-south".into()] })).await.edited_document());
    assert_ne!(app.snapshot().expect("snapshot").walls["w-south"].axis, before, "the wall runs the other way");
    history_verb(&mut app, "undo").await;
    assert_eq!(app.snapshot().expect("snapshot").walls["w-south"].axis, before);
}

#[semio_framework_async_macros::async_test]
async fn moving_a_wall_between_storeys_by_menu_key_or_drop_is_one_undoable_row_and_its_openings_follow() {
    let mut app = bim_app_with_demo().await;
    let host = |app: &BimApp, wall: &str| app.snapshot().expect("snapshot").openings.values().filter(|opening| opening.host == wall).count();
    let hosted = host(&app, "w-south");
    assert!(dispatch(&mut app, BimCommand::StoreyUp(move_storey::StoreyUp { ids: vec!["w-south".into()] })).await.edited_document());
    assert_eq!(app.snapshot().expect("snapshot").walls["w-south"].storey, "st-first");
    assert_eq!(host(&app, "w-south"), hosted, "the openings follow their host");
    history_verb(&mut app, "undo").await;
    assert_eq!(app.snapshot().expect("snapshot").walls["w-south"].storey, "st-ground");
    let dropped = BimModelApp::command_from_action("setField", &mut Some((semio_plugin::DslValue::object([("field", "storey"), ("value", "st-first"), (semio_s_artifact_bim_model_dispatch_context::editor::bim::panels::outliner::DRAG_ELEMENT_MIME, "w-east")].map(|(key, value)| (key.to_string(), semio_plugin::DslValue::String(value.into()))))).clone()), &mut None).expect("the drop decodes");
    assert!(dispatch(&mut app, dropped).await.edited_document());
    assert_eq!(app.snapshot().expect("snapshot").walls["w-east"].storey, "st-first", "the row dropped on a storey stands on it");
    history_verb(&mut app, "undo").await;
    assert_eq!(app.snapshot().expect("snapshot").walls["w-east"].storey, "st-ground");
}

#[semio_framework_async_macros::async_test]
async fn properties_classifications_the_project_and_typed_placements_are_undoable_through_the_mounted_app() {
    let mut app = bim_app_with_demo().await;
    assert!(dispatch(&mut app, BimCommand::SetProperty(set_property::SetProperty { ids: vec!["w-south".into()], pset: String::new(), property: String::new(), value: "Pset.Fire = 90".into() })).await.edited_document());
    assert!(app.snapshot().expect("snapshot").properties.contains_key("w-south"));
    assert!(dispatch(&mut app, BimCommand::RemoveProperty(remove_property::RemoveProperty { ids: vec!["w-south".into()], pset: "Pset".into(), property: "Fire".into() })).await.edited_document());
    assert!(!app.snapshot().expect("snapshot").properties.contains_key("w-south"), "the last property drops the entry");
    history_verb(&mut app, "undo").await;
    assert!(app.snapshot().expect("snapshot").properties.contains_key("w-south"), "the remove's concrete inverse restores it");
    assert!(dispatch(&mut app, BimCommand::SetField(set_field::SetField { ids: vec!["project".into()], field: "name".into(), value: "Villa Rosa".into() })).await.edited_document());
    assert_eq!(app.snapshot().expect("snapshot").project.name, "Villa Rosa");
    assert!(dispatch(&mut app, BimCommand::CreateEntity(create_entity::CreateEntity { kind: "classification-system".into(), parent: String::new(), name: "Uniclass".into() })).await.edited_document());
    let system = app.snapshot().expect("snapshot").classification_systems.keys().next().cloned().expect("the new system");
    assert!(dispatch(&mut app, BimCommand::SetClassification(set_classification::SetClassification { ids: vec!["w-south".into()], system: system.clone(), code: "Ss_25".into() })).await.edited_document());
    assert!(app.snapshot().expect("snapshot").classifications.contains_key("w-south"));
    assert!(dispatch(&mut app, BimCommand::PlaceAt(place_elements::PlaceAt { ids: vec!["w-south".into()], at: "10, 5".into() })).await.edited_document());
    let ends = semio_s_artifact_bim_model_storey_levels::editor::bim::gestures::plane::axis_ends(&app.snapshot().expect("snapshot").walls["w-south"].axis);
    assert_eq!(ends, ([10.0, 5.0], [18.0, 5.0]));
    history_verb(&mut app, "undo").await;
    assert_eq!(semio_s_artifact_bim_model_storey_levels::editor::bim::gestures::plane::axis_ends(&app.snapshot().expect("snapshot").walls["w-south"].axis), ([0.0, 0.0], [8.0, 0.0]), "place-elements restores the base placement exactly");
}
//#endregion 🔖️Mounted

//#region 🔖️WorldPreview
#[semio_framework_async_macros::async_test]
async fn the_marks_of_a_gesture_become_segments_and_points_at_the_floor_of_the_storey_in_the_3d_window() {
    use semio_s_artifact_bim_model_bim::editor::bim::fixture::{room, Rig};
    let mut rig = Rig::plan("wall", room());
    rig.down(0.0, -2.0);
    rig.mv(3.0, -2.0);
    let inference = semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::model_graph::instance::with_inference(None, &rig.snapshot, Clone::clone);
    let config = semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::world::config::BimWorldWindowConfig::default();
    assert!(world::scene(&rig.snapshot, &inference, &config, &[], &[], 1).engagement_preview_json.is_none(), "a scene without a gesture has no preview");
    let scene = semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::world::scene_over(&rig.snapshot, &inference, &config, &[], &[], 1, &rig.preview);
    let items: Vec<serde_json::Value> = serde_json::from_str(&scene.engagement_preview_json.expect("the gesture shows")).expect("a JSON array");
    let segment = items.iter().find(|item| item["kind"] == "segment").expect("the rubber band is a segment");
    let numbers = |value: &serde_json::Value| value.as_array().map(|items| items.iter().filter_map(serde_json::Value::as_f64).collect::<Vec<_>>()).unwrap_or_default();
    let (from, to) = (numbers(&segment["from"]), numbers(&segment["to"]));
    assert!(from.iter().zip([0.0, -2.0, 0.02]).chain(to.iter().zip([3.0, -2.0, 0.02])).all(|(found, expected)| (found - expected).abs() < 1e-9), "{from:?} -> {to:?}");
    assert!(items.iter().any(|item| item["kind"] == "point"), "the snap marker is a point cross");
    let isolated = semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::world::config::BimWorldWindowConfig { isolated_storey: "st-first".into(), ..config };
    let lifted = semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::world::scene_over(&rig.snapshot, &inference, &isolated, &[], &[], 1, &rig.preview);
    let items: Vec<serde_json::Value> = serde_json::from_str(&lifted.engagement_preview_json.expect("the gesture shows")).expect("a JSON array");
    assert!(items.iter().find(|item| item["kind"] == "segment").and_then(|item| item["from"][2].as_f64()).is_some_and(|z| (z - 3.02).abs() < 1e-9), "the marks float over the isolated storey");
}

#[semio_framework_async_macros::async_test]
async fn a_closed_path_gets_its_closing_segment_and_a_label_has_no_3d_form() {
    use semio_s_artifact_bim_model_storey_levels::editor::bim::marks::{Mark, Preview, Style};
    let snapshot = demo();
    let inference = semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::model_graph::instance::with_inference(None, &snapshot, Clone::clone);
    let preview = Preview::of(vec![Mark::path(&[[0.0, 0.0], [2.0, 0.0], [2.0, 2.0]], true, Style::Ghost), Mark::label([1.0, 1.0], "2.00 m")]);
    let items = semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::world::preview_items(&snapshot, &inference, &semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::world::config::BimWorldWindowConfig::default(), &preview);
    assert_eq!(items.len(), 3, "two segments and the closing one; the label stays in the plan");
}
//#endregion 🔖️WorldPreview

//#region 🔖️View
#[semio_framework_async_macros::async_test]
async fn the_projection_of_the_3d_window_must_be_one_of_its_five_kinds_and_the_chrome_offers_exactly_those() {
    let view = view(Locale::En, &[("bim-world", semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::world::WINDOW_KIND_ID)], Some("bim-world"));
    for (value, accepted) in [("orthographic", true), ("threePoint", true), ("twoPoint", true), ("cabinet", false), ("", false)] {
        let mut context = BimDispatchCtx::new(Vec::new(), Vec::new(), Some(&view), None, None);
        let result = run(&demo(), |doc, cfg| semio_s_artifact_bim_model_coordination::editor::bim::commands::set_view::handle(&semio_s_artifact_bim_model_coordination::editor::bim::commands::set_view::SetView { field: "projection".into(), value: value.into(), pressed: None }, doc, cfg, &mut context));
        assert_eq!(result.is_ok(), accepted, "{value}");
        if !accepted {
            assert_eq!(code(result), Some("bim.view.value-invalid".to_string()));
        }
    }
    let cfg = ConfigView { snapshot: &BimConfig::default(), window: None };
    let measures = semio_s_artifact_bim_model_dispatch_context::editor::bim::chrome::measures(&demo(), &cfg, &view).remove("bim-world").expect("the world measures");
    let Some(WindowMeasure::Select { items, .. }) = measures.iter().find(|measure| matches!(measure, WindowMeasure::Select { id, .. } if id == "bim.measure.world.projection")) else { panic!("the projection select") };
    assert_eq!(items.iter().map(|item| item.value.as_str()).collect::<Vec<_>>(), world::PROJECTION_KINDS);
}
//#endregion 🔖️View

#[semio_framework_async_macros::async_test]
async fn the_diagnostics_panel_of_the_mounted_app_names_a_clean_model_in_both_languages() {
    let mut app = bim_app_with_demo().await;
    dispatch(&mut app, BimCommand::AnalyseModel(semio_s_artifact_bim_model_bim::editor::bim::commands::analyse_model::AnalyseModel { pressed: None })).await;
    assert!(render_text(&mut app, diagnostics_panel::BODY_KEY, &view(Locale::En, &[], None)).await.contains("No problems found"));
    assert!(render_text(&mut app, diagnostics_panel::BODY_KEY, &view(Locale::De, &[], None)).await.contains("Keine Probleme gefunden"));
}

#[path = "📤️first-export/🦀️.rs"]
mod first_export;

#[semio_framework_async_macros::async_test]
async fn the_mounted_issues_command_downloads_a_bcf_archive() {
    use semio_plugin::Effect;
    use semio_s_artifact_bim_model_io::standards::v1::subsets::any::io::bcf;

    let mut app = bim_app_with_demo().await;
    let snapshot = app.snapshot().expect("snapshot");
    let arguments = semio_plugin::DslValue::object([("format".to_string(), semio_plugin::DslValue::String("bcf".into()))]);
    let command = BimModelApp::command_from_action("exportModel", &mut Some(arguments), &mut None).expect("issues action");
    let result = dispatch(&mut app, command).await;
    let [Effect::DownloadMediaExport { filename, mime_type, data, encoding: Some(encoding) }, Effect::Notify { .. }] = result.requested_effects.as_slice() else {
        panic!("expected the mounted BCF archive: {:?}", result.requested_effects);
    };
    assert!(filename.ends_with(".bcfzip"));
    assert_eq!(mime_type, "application/zip");
    assert_eq!(encoding, semio_plugin::kernel::MEDIA_EXPORT_BASE64_ENCODING);
    let bytes = semio_plugin::kernel::media_export_bytes(data, Some(encoding)).expect("the shell decodes the download");
    assert_eq!(bytes, bcf::export_bcf(&snapshot).expect("the registered BCF serializer"));
    assert_eq!(bcf::read_document(&bytes).expect("BCF archive roundtrip").version, "2.1");
    assert!(!result.edited_document());
}

#[semio_framework_async_macros::async_test]
async fn activating_a_finding_selects_its_elements_in_the_shared_elements_domain_without_touching_the_document() {
    let mut app = bim_app_with_demo().await;
    let before = app.document_pack().await.expect("pack");
    let selected = dispatch(&mut app, BimCommand::SelectFindings(semio_s_artifact_bim_model_commands::editor::bim::commands::select_findings::SelectFindings { ids: vec!["w-south".into(), "w-east".into()] })).await;
    assert!(!selected.edited_document());
    let selection = app.interaction_state().await.selection.get(semio_s_artifact_bim_model_interaction::editor::bim::interaction::BIM_ELEMENT_DOMAIN).map(|selection| selection.ids.clone()).unwrap_or_default();
    assert_eq!(selection, vec!["w-south".to_string(), "w-east".to_string()], "the plan, the 3D view and the outliner share this selection");
    let after = app.document_pack().await.expect("pack");
    assert!(before.pack == after.pack && before.spr == after.spr, "selecting a finding writes no document byte");
}

#[semio_framework_async_macros::async_test]
async fn classifying_and_unclassifying_through_the_typed_commands_are_undoable_rows_of_the_mounted_app() {
    let mut app = bim_app_with_demo().await;
    assert!(dispatch(&mut app, BimCommand::CreateEntity(create_entity::CreateEntity { kind: "classification-system".into(), parent: String::new(), name: "Uniclass".into() })).await.edited_document());
    let system = app.snapshot().expect("snapshot").classification_systems.keys().next().cloned().expect("the new system");
    let classify = BimCommand::SetClassification(semio_s_artifact_bim_model_commands::editor::bim::commands::set_classification::SetClassification { ids: vec!["w-south".into(), "w-east".into()], system: system.clone(), code: "Ss_25".into() });
    assert!(dispatch(&mut app, classify).await.edited_document());
    assert_eq!(app.snapshot().expect("snapshot").classifications.len(), 2);
    assert!(dispatch(&mut app, BimCommand::RemoveClassification(remove_classification::RemoveClassification { ids: vec!["w-south".into()], system })).await.edited_document());
    assert!(!app.snapshot().expect("snapshot").classifications.contains_key("w-south"));
    history_verb(&mut app, "undo").await;
    assert!(app.snapshot().expect("snapshot").classifications.contains_key("w-south"), "the remove has a concrete inverse");
    history_verb(&mut app, "undo").await;
    assert!(app.snapshot().expect("snapshot").classifications.is_empty(), "the classification of both walls is one row");
    history_verb(&mut app, "undo").await;
    assert!(app.snapshot().expect("snapshot").classification_systems.is_empty(), "the new system is one row");
}

#[semio_framework_async_macros::async_test]
async fn the_mounted_editor_creates_a_sheet_and_exports_svg_and_pdf() {
    use semio_plugin::Effect;
    use semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::sheet;
    use semio_s_artifact_bim_model_bim::editor::bim::fixture::context::dispatch_in;
    use semio_s_artifact_bim_model_coordination::editor::bim::commands::create_entity::CreateEntity;

    let mut app = bim_app_with_demo().await;
    let command = BimCommand::CreateEntity(CreateEntity { kind: "sheet".into(), parent: String::new(), name: "Details".into() });
    assert!(dispatch(&mut app, command).await.edited_document());
    let addressed = view(Locale::En, &[("model", sheet::WINDOW_KIND_ID)], Some("model"));
    assert!(!render_text(&mut app, sheet::BODY_KEY, &addressed).await.is_empty());
    for format in ["svg", "pdf"] {
        let arguments = semio_plugin::DslValue::object([("format".to_owned(), semio_plugin::DslValue::String(format.into()))]);
        let command = BimModelApp::command_from_action("exportSheets", &mut Some(arguments), &mut None).expect("sheet export action");
        let result = dispatch_in(&mut app, command, &addressed).await;
        let [Effect::DownloadMediaExport { filename, mime_type, data, encoding }] = result.requested_effects.as_slice() else {
            panic!("expected a mounted sheet download: {:?}", result.requested_effects);
        };
        assert!(filename.ends_with(&format!(".{format}")));
        let bytes = semio_plugin::kernel::media_export_bytes(data, encoding.as_deref()).expect("shell download");
        if format == "pdf" {
            assert_eq!(mime_type, "application/pdf");
            assert!(bytes.starts_with(b"%PDF-"));
            assert!(bytes.windows(5).any(|window| window == b"%%EOF"));
        } else {
            assert_eq!(mime_type, "image/svg+xml");
            let svg = std::str::from_utf8(&bytes).expect("SVG text");
            assert!(svg.contains("<svg") && svg.contains("Details"));
        }
        assert!(!result.edited_document());
    }
}

#[test]
fn no_argument_asks_for_a_typed_id() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../📋️manifest/🗂️picks/🧫️fixtures/🔣️.json")).expect("pick fixtures");
    let named: Vec<&str> = fixture["idArguments"].as_array().expect("names").iter().filter_map(serde_json::Value::as_str).collect();
    let app: serde_json::Value = serde_json::to_value(create_bim_app()).expect("app definition json");
    let mut declared = Vec::new();
    let mut pending = vec![&app];
    while let Some(value) = pending.pop() {
        match value {
            serde_json::Value::Array(items) => pending.extend(items),
            serde_json::Value::Object(members) => {
                pending.extend(members.values());
                let (Some(action), Some(args)) = (members.get("id").and_then(serde_json::Value::as_str), members.get("args").and_then(serde_json::Value::as_array)) else { continue };
                if BIM_TOOL_IDS.contains(&action) {
                    declared.extend(args.iter().filter(|arg| named.contains(&arg["id"].as_str().unwrap_or_default())).map(|arg| (action.to_string(), arg["id"].as_str().unwrap_or_default().to_string(), arg["schema"].clone())));
                }
            }
            _ => {}
        }
    }
    for (action, arg, schema) in &declared {
        assert_eq!(schema["kind"], "reference", "{action}.{arg} asks for a typed id");
    }
    for case in fixture["declared"].as_array().expect("declared") {
        let found = declared.iter().find(|(action, arg, _)| case["action"] == action.as_str() && case["arg"] == arg.as_str()).unwrap_or_else(|| panic!("{case} is declared"));
        assert_eq!(found.2["kinds"], case["kinds"], "{case}");
    }
}

#[semio_framework_async_macros::async_test]
async fn a_pick_list_holds_the_entities_of_its_kinds_by_name() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../📋️manifest/🗂️picks/🧫️fixtures/🔣️.json")).expect("pick fixtures");
    let snapshot = semio_s_artifact_bim_model_bim::editor::bim::fixture::room();
    for case in fixture["options"].as_array().expect("cases") {
        let mut output = vec![0; 65_536];
        let request = serde_json::to_vec(&serde_json::json!({ "kinds": case["kinds"], "language": case["language"] })).expect("request");
        let written = semio_s_artifact_bim_model_bim::editor::bim::picks::answer(&snapshot, semio_s_artifact_bim_model_bim::editor::bim::picks::ARGUMENT_OPTIONS_CAPABILITY, &request, &mut output, &mut |_| true).expect("answered");
        let page: serde_json::Value = serde_json::from_slice(&output[..written]).expect("serde_json reads the reply");
        let rows = page["rows"].as_array().expect("rows");
        assert!(page["next"].is_null(), "{case}");
        let ids: Vec<&str> = rows.iter().filter_map(|row| row["id"].as_str()).collect();
        assert!(rows.iter().all(|row| row["name"].as_str().is_some_and(|name| !name.is_empty())), "{case}");
        assert!(case["has"].as_array().expect("has").iter().all(|id| ids.contains(&id.as_str().unwrap_or_default())), "{case}: {ids:?}");
        assert!(!case["lacks"].as_array().expect("lacks").iter().any(|id| ids.contains(&id.as_str().unwrap_or_default())), "{case}: {ids:?}");
        let mut paged = Vec::new();
        let mut from = Some(0);
        while let Some(start) = from {
            let request = serde_json::to_vec(&serde_json::json!({ "kinds": case["kinds"], "language": case["language"], "from": start, "limit": 256 })).expect("request");
            let written = semio_s_artifact_bim_model_bim::editor::bim::picks::answer(&snapshot, semio_s_artifact_bim_model_bim::editor::bim::picks::ARGUMENT_OPTIONS_CAPABILITY, &request, &mut output, &mut |_| true).expect("answered");
            assert!(written <= 256, "{case}");
            let page: serde_json::Value = serde_json::from_slice(&output[..written]).expect("a page");
            paged.extend(page["rows"].as_array().expect("rows").iter().filter_map(|row| row["id"].as_str().map(str::to_string)));
            from = page["next"].as_u64().filter(|next| *next > start);
        }
        assert_eq!(paged, ids, "{case}");
    }
}

#[semio_framework_async_macros::async_test]
async fn a_bcf_file_over_a_megabyte_is_taken_over_in_bounded_steps() {
    use semio_s_artifact_bim_model_commands::editor::bim::commands::import_issues::{stream, Refusal, ACTION, IMPORTED, IMPORTED_UNLINKED};
    use semio_s_artifact_bim_model_mut_any_190::standards::v1::subsets::any::schema::mutations::apply_model_mutation;

    const DIRECTORY: &str = "../../🎮️commands/📥️import-issues/🧫️fixtures";
    let expected: serde_json::Value = serde_json::from_str(include_str!("../../🎮️commands/📥️import-issues/🧫️fixtures/🔣️.json")).expect("fixture");
    let large: &[u8] = include_bytes!("../../🎮️commands/📥️import-issues/🧫️fixtures/large.bcf");
    let foreign: &[u8] = include_bytes!("../../🎮️commands/📥️import-issues/🧫️fixtures/foreign.bcf");
    let empty: &[u8] = include_bytes!("../../🎮️commands/📥️import-issues/🧫️fixtures/empty.bcf");
    let read = |bytes: &[u8], snapshot: &ModelSnapshot| {
        let mut reader = stream(snapshot);
        for chunk in bytes.chunks(65_536) {
            reader.push(chunk)?;
        }
        let mut steps = 1;
        loop {
            if let Some(mutations) = reader.finish()? {
                return Ok::<_, semio_plugin::MediaError>((mutations, steps, reader.take_notice()));
            }
            steps += 1;
        }
    };
    let refused = |bytes: &[u8], snapshot: &ModelSnapshot| match read(bytes, snapshot) {
        Err(semio_plugin::MediaError::Payload(_, code)) => code,
        other => panic!("a refusal, got {other:?}"),
    };
    let counts = |imported: usize, skipped: usize| Some(semio_plugin::NaturalFileNotice::new(IMPORTED, semio_framework::Severity::Info).with("imported", &imported.to_string()).with("skipped", &skipped.to_string()));

    let archive = semio_framework_deflate::zip_archive::ZipArchive::parse(foreign).expect("foreign archive");
    let mut writer = semio_framework_deflate::zip_archive::ZipWriter::new();
    for entry in archive.entries() {
        let bytes = archive.read(&entry.name, 64 * 1024 * 1024).expect("archive entry");
        let bytes = if entry.name.ends_with("markup.bcf") {
            String::from_utf8(bytes).expect("markup text")
                .replace("187ba7ec-5499-5bfe-bb7c-25aeb5b5d21c\"", "187BA7EC-5499-5BFE-BB7C-25AEB5B5D21C\"")
                .replace("94897030-e638-52f7-8e8b-333e3d2777fa\"", "94897030-E638-52F7-8E8B-333E3D2777FA\"")
                .into_bytes()
        } else { bytes };
        writer.add(&entry.name, &bytes).expect("write archive entry");
    }
    let uppercase = writer.finish().expect("case variant archive");
    let (lower, _, _) = read(foreign, &ModelSnapshot::default()).expect("lowercase issue reads");
    let mut existing = ModelSnapshot::default();
    for mutation in &lower { existing = apply_model_mutation(&existing, mutation).expect("lowercase import applies"); }
    assert_eq!(refused(&uppercase, &existing), Refusal::NothingNew.code());
    let mut issue_only = ModelSnapshot::default();
    for mutation in &lower {
        if matches!(mutation, semio_s_artifact_bim_model_mut_any_190::standards::v1::subsets::any::schema::mutations::ModelMutation::CreateIssue(_)) {
            issue_only = apply_model_mutation(&issue_only, mutation).expect("existing issue applies");
        }
    }
    let issue_id = issue_only.issues.keys().next().expect("existing issue").clone();
    let (comments, _, _) = read(&uppercase, &issue_only).expect("uppercase comments read");
    assert_eq!(comments.len(), 1);
    for mutation in &comments { issue_only = apply_model_mutation(&issue_only, mutation).expect("comment links to existing issue"); }
    assert_eq!(issue_only.issues.len(), 1);
    assert_eq!(issue_only.issue_comments.values().next().expect("imported comment").issue, issue_id);

    assert!(large.len() as u64 > expected["leastBytes"].as_u64().expect("size"), "{DIRECTORY}");
    assert!(BimModelApp::FILE_ACTIONS.iter().any(|spec| spec.action == ACTION && spec.maximum_bytes as usize > large.len()));
    let mut model = demo();
    let (mutations, steps, notice) = read(large, &model).expect("reads");
    let issues = expected["titles"].as_array().expect("titles").len();
    assert_eq!(notice, counts(issues - model.issues.len(), 0));
    assert!(steps > 3, "{steps}");
    assert_eq!(mutations.len() as u64, expected["mutations"].as_u64().expect("mutations"));
    for mutation in &mutations {
        model = apply_model_mutation(&model, mutation).expect("an imported record applies");
    }
    let mut titles: Vec<String> = model.issues.values().map(|issue| issue.title.clone()).collect();
    titles.sort();
    assert_eq!(serde_json::json!(titles), expected["titles"]);
    assert_eq!(refused(large, &model), Refusal::NothingNew.code());
    let frame: &[u8] = include_bytes!("../../../🧪️tests/🧫️fixtures/🚪️bcf/🏢️frame/issues.bcf");
    for (name, bytes, snapshot) in [("foreign", foreign, demo()), ("frame", frame, ModelSnapshot::default())] {
        let row = &expected["unlinked"][name];
        let (mutations, _, notice) = read(bytes, &snapshot).expect("issues stand on their own");
        let count = |key: &str| row[key].as_u64().expect("count").to_string();
        assert_eq!(notice, Some(semio_plugin::NaturalFileNotice::new(IMPORTED_UNLINKED, semio_framework::Severity::Warning).with("missing", &count("missing")).with("imported", &count("imported")).with("skipped", &count("skipped"))), "{name}");
        let linked = mutations.iter().fold(snapshot, |model, mutation| apply_model_mutation(&model, mutation).expect("an imported record applies"));
        assert!(linked.issues.values().all(|issue| issue.elements.is_empty()), "{name}");
    }
    assert_eq!(refused(empty, &demo()), Refusal::NoIssues.code());
    assert_eq!(refused(&large[..large.len() / 2], &demo()), Refusal::Unreadable.code());
    let mut partly = demo();
    let first = mutations.iter().find(|mutation| matches!(mutation, semio_s_artifact_bim_model_mut_any_190::standards::v1::subsets::any::schema::mutations::ModelMutation::CreateIssue(_))).expect("an issue");
    partly = apply_model_mutation(&partly, first).expect("applies");
    let (_, _, notice) = read(large, &partly).expect("reads");
    assert_eq!(notice, counts(issues - partly.issues.len(), 1));
    for refusal in [Refusal::Unreadable, Refusal::NoIssues, Refusal::NothingNew, Refusal::TooLarge] {
        assert!(BimModelApp::fault_notices().iter().any(|(code, _)| *code == refusal.code()), "{}", refusal.code());
    }
    assert!([IMPORTED, IMPORTED_UNLINKED].iter().all(|notice| BimModelApp::fault_notices().iter().any(|(code, _)| code == notice)));
}

#[semio_framework_async_macros::async_test]
async fn no_edit_of_a_window_reaches_a_selected_element_it_hides() {
    use semio_plugin::ArtifactToolPublicationLane;
    use semio_s_artifact_bim_model_bim::editor::bim::{dispatch_on_shown, BIM_PUBLICATION_CONTRACTS};

    let model = demo();
    let walls: Vec<String> = model.walls.keys().cloned().collect();
    let placed: Vec<String> = model.walls.keys().chain(model.openings.keys()).chain(model.slabs.keys()).chain(model.columns.keys()).chain(model.beams.keys()).chain(model.roofs.keys()).chain(model.ceilings.keys()).chain(model.spaces.keys()).cloned().collect();
    let edits: Vec<&str> = BIM_PUBLICATION_CONTRACTS.iter().filter(|contract| contract.lanes.iter().any(|lane| matches!(lane, ArtifactToolPublicationLane::Artifact))).map(|contract| contract.tool_id).collect();
    let attempt = |id: &str, listed: &[String], hidden: &[String]| {
        let arguments = (!listed.is_empty()).then(|| semio_plugin::DslValue::object([("ids".to_string(), semio_plugin::DslValue::Array(listed.iter().map(|id| semio_plugin::DslValue::String(id.clone())).collect()))]));
        let command = BimModelApp::command_from_action(id, &mut arguments.clone(), &mut None).ok()?;
        let mut context = ctx(&[]);
        context.selected = placed.clone();
        context.window_kind = plan::WINDOW_KIND_ID.into();
        context.plan.hidden_elements = hidden.to_vec();
        Some(run(&model, |doc, cfg| dispatch_on_shown(&command, doc, cfg, &mut context)))
    };
    let kept = [walls.first().cloned().expect("a wall")];
    let all_but_one: Vec<String> = placed.iter().filter(|id| !kept.contains(id)).cloned().collect();
    for id in edits {
        for (hidden, listed) in [(&placed, &Vec::new()), (&placed, &placed), (&all_but_one, &Vec::new()), (&all_but_one, &placed)] {
            let Some(Ok(emit)) = attempt(id, listed, hidden) else { continue };
            let written = format!("{:?}", emit.artifact_mutations);
            for concealed in hidden {
                assert!(!written.contains(&format!("{concealed:?}")), "{id} reaches the hidden {concealed}: {written}");
            }
        }
    }
    for id in ["deleteSelection", "flipWalls", "splitWall", "storeyUp", "storeyDown", "duplicateSelection"] {
        let result = attempt(id, &[], &placed).expect("a command without arguments");
        assert_eq!(code(result), Some("bim.selection.hidden".to_string()), "{id}");
    }
    let hidden_wall: Vec<String> = walls.iter().skip(1).take(1).cloned().collect();
    assert!(!hidden_wall.is_empty(), "the demo model has a second wall to hide");
    for id in ["deleteSelection", "flipWalls", "splitWall", "storeyUp", "duplicateSelection"] {
        let result = attempt(id, &hidden_wall, &hidden_wall).expect("a command that takes ids");
        assert_eq!(code(result), Some("bim.selection.hidden".to_string()), "{id} must not fall back to what else is selected");
    }
    for id in ["engagementSubmit", "cursorLeft", "cursorPlace", "canvasEscape"] {
        let result = attempt(id, &[], &placed).expect("a command without arguments");
        assert_ne!(code(result), Some("bim.selection.hidden".to_string()), "{id} draws and never acts on the hidden selection");
    }
}

#[semio_framework_async_macros::async_test]
async fn copy_cut_and_delete_act_on_exactly_what_is_highlighted() {
    use semio_s_artifact_bim_model_bim::editor::bim::{dispatch_on_shown, hidden_elsewhere, resolve_selection};
    use semio_s_artifact_bim_model_gestures::editor::bim::commands::delete_selection;
    use semio_s_artifact_bim_model_move_storey::editor::bim::clipboard;
    use semio_s_artifact_bim_model_mut_any_190::standards::v1::subsets::any::schema::mutations::{apply_model_mutation, inverse_model_mutation};

    let table: serde_json::Value = serde_json::from_str(include_str!("👪️acting/🔣️.json")).expect("the acting table");
    let strings = |value: &serde_json::Value| value.as_array().expect("a list").iter().map(|item| item.as_str().expect("text").to_string()).collect::<Vec<_>>();
    let mut model = demo();
    let group = &table["group"];
    model.groups.cold_insert(group["id"].as_str().expect("id").into(), semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::Group { name: group["name"].as_str().expect("name").into(), members: strings(&group["members"]) });
    for case in table["cases"].as_array().expect("cases") {
        let (name, entered) = (case["name"].as_str().expect("name"), case["entered"].as_str().expect("entered"));
        let context = || {
            let mut context = ctx(&[]);
            context.selected = strings(&case["selected"]);
            context.window_kind = plan::WINDOW_KIND_ID.into();
            context.plan.hidden_elements = strings(&case["hidden"]);
            context
        };
        let expected = (!case["acts"].is_null()).then(|| strings(&case["acts"]));
        let undone = |mutations: &[ModelMutation], removed: &[String]| {
            let (mut state, mut inverse) = (model.clone(), Vec::new());
            for mutation in mutations {
                inverse.extend(inverse_model_mutation(&state, mutation).expect("an inverse"));
                state = apply_model_mutation(&state, mutation).expect("applies");
            }
            let gone: Vec<&String> = model.walls.keys().filter(|id| !state.walls.contains_key(id.as_str())).collect();
            assert_eq!(gone, model.walls.keys().filter(|id| removed.contains(id)).collect::<Vec<_>>(), "{name}");
            for mutation in inverse.iter().rev() {
                state = apply_model_mutation(&state, mutation).expect("the inverse applies");
            }
            assert_eq!(state, model, "{name}");
        };

        let mut copied = context();
        resolve_selection(&mut copied, &model, entered, true);
        assert_eq!((!copied.selected.is_empty()).then(|| copied.selected.clone()), expected, "{name}");
        if let Some(acted) = &expected {
            assert!(clipboard::fragment(&model, acted).is_ok(), "{name}");
            undone(&delete_selection::plan(&model, &clipboard::placeable(&model, acted).expect("placeable")).mutations, acted);
        }

        let command = BimModelApp::command_from_action("deleteSelection", &mut None, &mut None).expect("a command");
        let config = BimConfig { entered_group: entered.to_string(), ..BimConfig::default() };
        let mut deleted = context();
        let result = run(&model, |doc, _| dispatch_on_shown(&command, doc, &ConfigView { snapshot: &config, window: None }, &mut deleted));
        match &expected {
            Some(acted) => undone(&result.expect("deletes").artifact_mutations, acted),
            None => assert_eq!(code(result), Some("bim.selection.hidden".to_string()), "{name}"),
        }
    }

    let command = BimModelApp::command_from_action("deleteSelection", &mut None, &mut None).expect("a command");
    for case in table["windowless"].as_array().expect("windowless") {
        let name = case["name"].as_str().expect("name");
        let open = if case["open"].is_null() { Vec::new() } else { strings(&case["open"]) };
        let config = BimConfig::default().concealing_now("plan-1", strings(&case["hidden"]), strings(&case["isolated"])).forgetting_closed(&open.iter().map(String::as_str).collect::<Vec<_>>());
        let mut context = ctx(&[]);
        context.selected = strings(&case["selected"]);
        context.window_kind.clear();
        let mut acted = context.selected.clone();
        acted = semio_s_artifact_bim_model_dispatch_context::editor::bim::dispatch_context::grouped(&model, &acted, "");
        let refused = case["refused"].as_bool().expect("refused");
        assert_eq!(hidden_elsewhere(&model, &config, "", &acted).as_deref(), refused.then_some("plan-1"), "{name}");
        let result = run(&model, |doc, _| dispatch_on_shown(&command, doc, &ConfigView { snapshot: &config, window: None }, &mut context));
        match result {
            Ok(emit) => assert!(!refused && !emit.artifact_mutations.is_empty(), "{name}"),
            Err(fault) => {
                assert_eq!(fault.param("window"), Some("plan-1"), "{name}");
                assert_eq!(code(Err(fault)), refused.then(|| "bim.selection.hidden-elsewhere".to_string()), "{name}");
            }
        }
    }
}

#[semio_framework_async_macros::async_test]
async fn a_command_leaves_every_element_its_window_does_not_show() {
    use semio_s_artifact_bim_model_bim::editor::bim::dispatch_on_shown;
    use semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::{plan, world};
    use semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::{Phase, ViewCategory, ViewCrop};
    use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::{DesignOption, ElementMembership, OptionGroup, Workset};
    use semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::Point2;

    let table: serde_json::Value = serde_json::from_str(include_str!("👪️acting/🔣️.json")).expect("the acting table");
    let strings = |value: &serde_json::Value| value.as_array().map(|items| items.iter().map(|item| item.as_str().expect("text").to_string()).collect::<Vec<_>>()).unwrap_or_default();
    let command = BimModelApp::command_from_action("deleteSelection", &mut None, &mut None).expect("a command");
    let view = ViewModel::new(Locale::En, semio_ui_locale::Terminology::Native);
    for case in table["shown"].as_array().expect("shown") {
        let (name, edit, config) = (case["name"].as_str().expect("name"), &case["model"], &case["config"]);
        let mut model = demo();
        for id in strings(&edit["demolished"]) {
            let mut wall = model.walls.get(&id).expect("wall").clone();
            wall.phase = Phase::Demolished;
            model.walls.cold_insert(id, wall);
        }
        if !edit["option"].is_null() {
            model.option_groups.cold_insert("og".into(), OptionGroup { name: "Entrance".into() });
            model.design_options.cold_insert("do-main".into(), DesignOption { group: "og".into(), name: "Main".into(), primary: true });
            model.design_options.cold_insert("do-other".into(), DesignOption { group: "og".into(), name: "Other".into(), primary: false });
            for id in strings(&edit["option"]) {
                model.element_options.cold_insert(id, ElementMembership { target: "do-other".into() });
            }
        }
        if !edit["workset"].is_null() {
            model.worksets.cold_insert("ws".into(), Workset { name: "Later".into(), default_visible: false });
            for id in strings(&edit["workset"]) {
                model.element_worksets.cold_insert(id, ElementMembership { target: "ws".into() });
            }
        }
        if let Some(shown) = edit["view"].as_str() {
            let mut row = model.views.get(shown).expect("view").clone();
            row.hidden = if edit["walls_hidden"] == true { vec![ViewCategory::Walls] } else { Vec::new() };
            row.phase = (edit["view_phase"] == "new").then_some(Phase::New);
            row.crop = edit["crop"].as_array().map(|values| {
                let at = |index: usize| values[index].as_f64().expect("number");
                ViewCrop { min: Point2 { x: at(0), y: at(1) }, max: Point2 { x: at(2), y: at(3) } }
            });
            model.views.cold_insert(shown.to_string(), row);
        }
        let mut context = ctx(&[]);
        context.view = Some(&view);
        context.selected = strings(&case["selected"]);
        match case["window"].as_str().expect("window") {
            "plan" => {
                context.window_kind = plan::WINDOW_KIND_ID.into();
                context.plan.view = config["view"].as_str().unwrap_or("v-plan-st-ground").into();
                context.plan.hidden_elements = strings(&config["hidden"]);
            }
            _ => {
                context.window_kind = world::WINDOW_KIND_ID.into();
                context.world.hidden_elements = strings(&config["hidden"]);
                context.world.hidden_storeys = strings(&config["hidden_storeys"]);
                context.world.view_phase = config["view_phase"].as_str().unwrap_or_default().into();
                context.world.section_box = config["section_box"].as_array().map(|values| values.iter().map(|value| value.as_f64().expect("number")).collect()).unwrap_or_default();
            }
        }
        let result = run(&model, |doc, cfg| dispatch_on_shown(&command, doc, cfg, &mut context));
        if case["acts"].is_null() {
            assert_eq!(code(result), Some("bim.selection.hidden".to_string()), "{name}");
            continue;
        }
        let emit = result.unwrap_or_else(|fault| panic!("{name}: {fault:?}"));
        let after = applied(&model, &emit);
        let mut gone: Vec<&String> = model.walls.keys().filter(|id| !after.walls.contains_key(id.as_str())).collect();
        gone.sort();
        assert_eq!(gone.into_iter().cloned().collect::<Vec<_>>(), strings(&case["acts"]), "{name}");
        let skipped = case["skipped"].as_u64().expect("skipped");
        let notices: Vec<&String> = emit.effects.iter().filter_map(|effect| match effect { semio_plugin::Effect::Notify { message } => Some(message), _ => None }).collect();
        assert_eq!(notices.len(), usize::from(skipped > 0), "{name}");
        assert!(notices.iter().all(|message| message.ends_with(&format!(": {skipped}"))), "{name}");
    }
}

#[semio_framework_async_macros::async_test]
async fn a_box_and_select_all_reach_what_the_window_shows_and_a_thousand_are_decided_at_once() {
    use semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::plan;
    use semio_s_artifact_bim_model_move_storey::editor::bim::clipboard;

    let model = demo();
    let mut context = ctx(&[]);
    context.window_kind = plan::WINDOW_KIND_ID.into();
    context.plan.view = "v-plan-st-ground".into();
    context.plan.hidden_elements = vec!["w-east".into()];
    let everything = clipboard::placed_elements(&model, None);
    let reached = clipboard::visible(&model, &context, &everything);
    assert!(reached.contains(&"w-north".to_string()) && !reached.contains(&"w-east".to_string()));
    assert!(reached.iter().all(|id| clipboard::placed_elements(&model, Some("st-ground")).contains(id)), "nothing of another storey");

    let thousand: Vec<String> = everything.iter().cycle().take(1000).cloned().collect();
    let started = std::time::Instant::now();
    clipboard::visible(&model, &context, &thousand);
    assert!(started.elapsed() < std::time::Duration::from_millis(100), "a thousand elements are decided without linework");
}

#[semio_framework_async_macros::async_test]
async fn what_a_view_draws_is_what_its_window_says_it_shows() {
    use semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::model_graph::instance::try_with_inference;
    use semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::{plan, section};

    let model = demo();
    let placed = semio_s_artifact_bim_model_move_storey::editor::bim::clipboard::placed_elements(&model, None);
    try_with_inference(None, &model, |inference| {
        for (view, drawing) in &inference.view_linework {
            let lines = &drawing.lines;
            let drawn: std::collections::BTreeSet<&String> = lines.regions.iter().map(|region| &region.element).chain(lines.polylines.iter().map(|line| &line.element)).filter(|id| placed.contains(id)).collect();
            if drawing.kind.is_plan() {
                let config = plan::config::BimPlanWindowConfig { view: view.clone(), ..Default::default() };
                let shows = plan::shows(&model, &config);
                assert!(drawn.iter().all(|id| shows(id)), "{view}: a drawn element is shown");
                for wall in model.walls.keys() {
                    assert_eq!(shows(wall), drawn.contains(wall), "{view}: {wall}");
                }
            } else if drawing.kind.is_vertical() {
                let config = section::config::BimSectionWindowConfig { view: view.clone(), ..Default::default() };
                let shows = section::shows(&model, &config);
                assert!(drawn.iter().all(|id| shows(id)), "{view}: a drawn element is shown");
            }
        }
    })
    .expect("the demo infers");
}

//#region 🎀️Categories
#[semio_framework_async_macros::async_test]
async fn every_window_action_has_one_category_the_shell_labels() {
    let app = create_bim_app();
    let labelled = ["tools", "create", "transform", "view", "selection", "export"];
    for action in &app.actions {
        assert!(ACTION_CATEGORIES.iter().all(|(_, ids)| !ids.contains(&action.id.as_str())) || action.category.as_deref().is_some_and(|category| labelled.contains(&category)), "{} has no labelled category", action.id);
    }
    for id in BIM_TOOL_IDS.iter().filter(|id| ARTIFACT_COMMAND_CATEGORIES.iter().all(|(command, _)| command != *id)) {
        assert_eq!(ACTION_CATEGORIES.iter().filter(|(_, ids)| ids.contains(id)).count(), 1, "{id} belongs to one category");
    }
}
//#endregion 🎀️Categories

//#region 🖱️ContextMenu
#[semio_framework_async_macros::async_test]
async fn every_context_menu_row_names_a_declared_verb_in_both_languages() {
    use semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::{section, sheet};
    let definition = create_bim_app();
    let registry = semio_plugin::AppActionRegistry::from_definition(&definition);
    let request = |window: &str| semio_plugin::ContextMenuRequest { menu: semio_plugin::UiMenuRef { id: "window".into(), args: None }, surface: None, window_instance_id: Some(window.into()), point: None };
    let common = ["showAllElements", "pasteInPlace"];
    let chosen = ["duplicateSelection", "groupSelection", "ungroupSelection", "selectSimilar", "isolateElements", "hideElements", "deleteSelection"];
    let armed = ["armMove", "armRotate", "armCopy", "armMirror"];
    for (kind, drawn) in [(plan::WINDOW_KIND_ID, true), (world::WINDOW_KIND_ID, true), (section::WINDOW_KIND_ID, false)] {
        for selected in [false, true] {
            for locale in [Locale::En, Locale::De] {
                let rows = window_menu(&request("one"), &view(locale, &[("one", kind)], Some("one")), &registry, selected);
                let expected: std::collections::BTreeSet<&str> = common.into_iter().chain(drawn.then_some("armPaste")).chain(drawn.then_some("tagUntagged")).chain(chosen.into_iter().filter(|_| selected)).chain(armed.into_iter().filter(|_| selected && drawn)).collect();
                assert_eq!(rows.iter().map(|row| row.id.as_str()).collect::<std::collections::BTreeSet<_>>(), expected, "{kind} selected={selected}");
                assert!(rows.iter().all(|row| row.label.as_deref().is_some_and(|label| !label.is_empty()) && row.action.as_deref() == Some(row.id.as_str())));
                assert!(rows.iter().all(|row| (row.destructive == Some(true)) == (row.id == "deleteSelection")));
            }
        }
    }
    let rows = window_menu(&request("one"), &view(Locale::En, &[("one", sheet::WINDOW_KIND_ID)], Some("one")), &registry, true);
    assert_eq!(rows.iter().map(|row| row.id.as_str()).collect::<Vec<_>>(), ["bim.sheet.pick-only", "deleteSelection"]);
}
//#endregion 🖱️ContextMenu
