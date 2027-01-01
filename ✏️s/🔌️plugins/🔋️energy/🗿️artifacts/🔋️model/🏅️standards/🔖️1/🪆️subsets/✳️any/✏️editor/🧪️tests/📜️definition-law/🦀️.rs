//! 📜️ Published Energy editor definition contracts.
use std::collections::BTreeSet;
use semio_os_kernel as protocol;
use semio_s_artifact_energy_model_mutations::EnergyModelMutation;
use semio_s_artifact_energy_model_snapshot::EnergyModelSnapshot;
use semio_s_artifact_energy_model_editor_commands::{EnergyModelEditorCommand, SET_FENESTRATION_PROPERTY_ACTION_ID};
use semio_plugin::{ArtifactEditor, InteractiveJobClassification};
use semio_s_artifact_energy_model_editor::{app_level_command_definitions, create_energy_model_editor, EnergyModelEditor};
use semio_s_artifact_energy_model_editor_commands::{inspector_action_definitions, ENERGY_MODEL_RETAINED_TOOL_IDS, SET_ACTIVE_EXAMPLE_ACTION_ID};
use semio_s_artifact_energy_model_editor_edit::windows::{model as model_window, simulation, structure, zones};
use semio_s_artifact_energy_model_editor_interaction::ENERGY_MODEL_INTERACTION_DOMAIN;
use semio_s_artifact_energy_model_snapshot::MODEL_DIALECT;

fn definition() -> semio_plugin::AppDefinition {
    semio_plugin::artifact_app_laws::publish_framework_schemas();
    create_energy_model_editor()
}

#[semio_framework_async_macros::async_test]
async fn create_energy_model_editor_builds_a_definition_for_the_editor_role() {
    let def = definition();
    assert_eq!(def.role, semio_plugin::AppRole::Editor);
    assert_eq!(def.dialect, MODEL_DIALECT.into());
}

#[semio_framework_async_macros::async_test]
async fn editor_dialect_matches_the_artifact_coordinate() {
    assert_eq!(<EnergyModelEditor as ArtifactEditor>::DIALECT, MODEL_DIALECT);
}

#[semio_framework_async_macros::async_test]
async fn editor_declares_every_window() {
    let def = definition();
    for id in [structure::WINDOW_KIND_ID, zones::WINDOW_KIND_ID, simulation::WINDOW_KIND_ID, model_window::WINDOW_KIND_ID] {
        assert!(def.window_kinds.iter().any(|window| window.id == id), "missing window kind {id}");
    }
    let world = def.window_kinds.iter().find(|window| window.id == model_window::WINDOW_KIND_ID).expect("the 3d model window");
    assert!(world.interactions.iter().any(|reference| reference.as_str() == ENERGY_MODEL_INTERACTION_DOMAIN), "the 3d window is not bound to the energy interaction domain: {:?}", world.interactions);
    assert!(def.interactions.iter().any(|domain| domain.id == ENERGY_MODEL_INTERACTION_DOMAIN), "the domain itself is declared exactly once on the app");
}

#[semio_framework_async_macros::async_test]
async fn every_declared_action_is_classified_and_resolves_to_a_command() {
    let def = definition();
    for action in def.window_kinds.iter().flat_map(|window| semio_framework::window_kind_actions(&def, window)) {
        assert_ne!(action.semantics.execution.interactive_job, InteractiveJobClassification::Unclassified, "action {} is unclassified", action.id);
    }
    for command in &def.commands {
        assert_ne!(command.semantics.execution.interactive_job, InteractiveJobClassification::Unclassified, "command {} is unclassified", command.id);
    }
    for tool_id in ENERGY_MODEL_RETAINED_TOOL_IDS {
        let command = <EnergyModelEditor as ArtifactEditor>::command_from_action(tool_id, &mut None, &mut None).unwrap_or_else(|error| panic!("action {tool_id} has no command: {error:?}"));
        assert_eq!(command.action_id(), *tool_id);
    }
}

//#region 🪟️AppLevelOwnership
/// 🪟️ Generalises `every_inspector_verb_is_a_command_of_the_artifact` to the WHOLE command roster:
/// the simulation window's three config/document verbs and the creation verbs are commands of the artifact too, so
/// the inspector's result-field select and the `mod+shift+*` chords fire whatever window is active.
#[semio_framework_async_macros::async_test]
async fn every_app_level_verb_is_a_command_of_the_artifact() {
    let def = definition();
    assert!(def.window_kinds.len() >= 4, "the editor declares its four windows");
    for command in app_level_command_definitions() {
        assert_eq!(def.commands.iter().filter(|declared| declared.id == command.id).count(), 1, "the artifact declares command {} exactly once", command.id);
        assert!(def.actions.iter().all(|declared| declared.id != command.id), "{} is declared as both an action and a command", command.id);
        for window in &def.window_kinds {
            assert!(semio_framework::window_kind_actions(&def, window).iter().all(|declared| declared.id != command.id), "window kind {} lists the whole-artifact verb {} as its own action", window.id, command.id);
        }
    }
    assert!(def.commands.iter().any(|declared| declared.id == SET_ACTIVE_EXAMPLE_ACTION_ID), "{SET_ACTIVE_EXAMPLE_ACTION_ID} is a command of the artifact");
}

/// ⌨️ Every chord the editor binds must reach a command of the artifact, which no window has to own.
#[semio_framework_async_macros::async_test]
async fn every_bound_chord_reaches_a_command_of_the_artifact() {
    let def = definition();
    let bound: Vec<(&str, &str)> = def
        .keybindings
        .iter()
        .map(|binding| (binding.keys.as_str(), binding.action.action.as_str()))
        .filter(|(_, action)| ENERGY_MODEL_RETAINED_TOOL_IDS.contains(action))
        .collect();
    assert!(bound.len() >= 3, "the editor's own chords are bound: {:?}", def.keybindings.iter().map(|binding| (&binding.keys, &binding.action.action)).collect::<Vec<_>>());
    for (keys, action) in bound {
        assert!(def.commands.iter().any(|declared| declared.id == action), "chord {keys} is bound to {action}, which the artifact does not declare as a command");
    }
}

/// 🪟️ No window kind may re-declare a command of the artifact as its own action.
#[semio_framework_async_macros::async_test]
async fn no_window_kind_declares_an_app_level_verb_itself() {
    let app: BTreeSet<String> = app_level_command_definitions().into_iter().map(|command| command.id).collect();
    for (window, own) in [(structure::WINDOW_KIND_ID, structure::actions()), (zones::WINDOW_KIND_ID, zones::actions())] {
        for action in own {
            assert!(!app.contains(&action.id), "window kind {window} re-declares app-level verb {}, which would split it into an action and a command", action.id);
        }
    }
    assert!(simulation::definition().actions.is_empty(), "the simulation window's three verbs are commands now, not its own");
}
//#endregion 🪟️AppLevelOwnership

/// 🪟️ THE law the first browser probe broke, now structural: every verb the inspection panel can dispatch affects the whole artifact, so it is declared once as a command of the artifact and
/// never as an action of one window kind that another window would refuse.
#[semio_framework_async_macros::async_test]
async fn every_inspector_verb_is_a_command_of_the_artifact() {
    let def = definition();
    assert!(def.window_kinds.len() >= 3, "the editor declares its windows");
    for command in inspector_action_definitions() {
        assert_eq!(def.commands.iter().filter(|declared| declared.id == command.id).count(), 1, "the artifact declares inspector command {} exactly once", command.id);
        for window in &def.window_kinds {
            assert!(semio_framework::window_kind_actions(&def, window).iter().all(|declared| declared.id != command.id), "window kind {} lists inspector command {} as its own action", window.id, command.id);
        }
    }
}

/// 🪟️ The other half of the same law: no window kind may declare an inspector verb itself, or it
/// becomes that window's alone again the moment someone re-adds it to a window's `actions()`.
#[semio_framework_async_macros::async_test]
async fn no_window_kind_declares_an_inspector_verb_itself() {
    let inspector: BTreeSet<String> = inspector_action_definitions().into_iter().map(|action| action.id).collect();
    for (window, own) in [
        (structure::WINDOW_KIND_ID, structure::actions()),
        (zones::WINDOW_KIND_ID, zones::actions()),
    ] {
        for action in own {
            assert!(!inspector.contains(&action.id), "window kind {window} re-declares inspector verb {}, which would split it into an action and a command", action.id);
        }
    }
}

/// 🧵️ Every inspector verb is still a classified retained tool with a publication contract — moving
/// its declaration app-level must not drop it out of the dispatch catalogue.
#[semio_framework_async_macros::async_test]
async fn every_inspector_verb_stays_a_classified_retained_tool() {
    let def = definition();
    for action in inspector_action_definitions() {
        assert!(ENERGY_MODEL_RETAINED_TOOL_IDS.contains(&action.id.as_str()), "{} left the retained roster", action.id);
        let declared = def.commands.iter().find(|declared| declared.id == action.id).expect("declared as a command of the artifact");
        assert_eq!(declared.semantics.execution.interactive_job, InteractiveJobClassification::Migrated, "{} is not Migrated", action.id);
        assert!(!declared.args.is_empty(), "{} lost its argument declarations", action.id);
    }
}

/// 🌉️ The inspector's controls author only `{field, id}` and the host merges `value` — the bridge
/// has to read that spelling back, not just the palette's `{property, <entity>}` one.
#[semio_framework_async_macros::async_test]
async fn the_action_bridge_accepts_the_inspector_field_id_value_payload() {
    let text = |value: &str| semio_framework_value::DslValue::String(value.to_string());
    let args = semio_framework_value::DslValue::Object(vec![("field".to_string(), text("uValueWM2K")), ("id".to_string(), text("50")), ("value".to_string(), text("1.4"))]);
    let command = <EnergyModelEditor as ArtifactEditor>::command_from_action(SET_FENESTRATION_PROPERTY_ACTION_ID, &mut Some((args).clone()), &mut None).expect("the inspector payload resolves");
    assert_eq!(command, EnergyModelEditorCommand::SetFenestrationProperty { fenestration: 50, property: "uValueWM2K".into(), value: "1.4".into() });
}


/// 🗂️ Every native mutation has one schema-derived typed payload form in the retained action.
#[semio_framework_async_macros::async_test]
async fn native_catalog_forms_cover_the_complete_mutation_vocabulary() {
    use protocol::Mutation;
    let actions = semio_s_artifact_energy_model_editor_commands::native_mutation_actions();
    let descriptors = <EnergyModelMutation as Mutation<EnergyModelSnapshot>>::DESCRIPTORS;
    assert_eq!(actions.len(), descriptors.len());
    for descriptor in descriptors {
        let action = actions.iter().find(|action| action.id == descriptor.aggregate_variant).unwrap();
        assert_eq!(action.id, descriptor.aggregate_variant);
        let command = semio_s_artifact_energy_model_editor_commands::args_bridge::command_from_action(&action.id, None).unwrap();
        assert_eq!(command.action_id(), action.id);
    }
    let descriptor = descriptors.iter().find(|descriptor| descriptor.semantic_kind == "configure-air-system").unwrap();
    let action = actions.iter().find(|action| action.id == descriptor.aggregate_variant).unwrap();
    use semio_ui_locale::{Locale, Terminology};
    assert_eq!(action.label.resolve(Terminology::Native, Locale::En), "Configure central air");
    assert_eq!(action.label.resolve(Terminology::Native, Locale::De), "Zentrale Lüftung konfigurieren");
    let fields = action.args.iter().map(|field| field.id.as_str()).collect::<Vec<_>>();
    for field in ["airLoopId", "design", "index"] {
        assert!(fields.contains(&field), "missing central-air input {field}");
    }
}

