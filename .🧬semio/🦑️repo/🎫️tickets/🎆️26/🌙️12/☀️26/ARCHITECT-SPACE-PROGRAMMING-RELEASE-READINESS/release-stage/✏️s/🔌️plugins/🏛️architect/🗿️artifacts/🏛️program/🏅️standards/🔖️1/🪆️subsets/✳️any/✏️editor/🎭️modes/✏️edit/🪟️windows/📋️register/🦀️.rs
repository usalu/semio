//! 📋️ Architect register window — the active register's rows as a block-list surface.

use crate::editor::architect::catalog::{add_register_item_operation, register_entities, register_key, register_name};
use crate::editor::architect::chrome::{entity_id_from_json, entity_name_from_json};
use crate::standards::v1::subsets::any::schema::snapshot::ProgramSnapshot;
use semio_plugin::{BlockListScene,BlockListStep};
use semio_plugin::{ActionArgDef, ActionDefinition, ActionKind};
use semio_ui_locale::Label;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::SurfaceKind;
use semio_plugin::WindowKindDefinition;
use semio_plugin::WindowOptions;

#[path = "🎚️config/🦀️.rs"]
pub mod config;

//#region 🔖️Constants
pub const ARCHITECT_WINDOW_REGISTER: &str = "architect-register";
pub const ARCHITECT_BODY_REGISTER: &str = "architect.register";
//#endregion 🔖️Constants

//#region 🔖️Definition
/// 🏛️ Stitched into the app manifest by `crate::editor::architect::create_architect_app`.
pub fn definition() -> WindowKindDefinition {
    WindowKindDefinition {
        initial_utility_id: None,
        id: ARCHITECT_WINDOW_REGISTER.into(),
        label: LocalizedLabel::native("Register", "Register"),
        body_key: ARCHITECT_BODY_REGISTER.into(),
        surface_kind: SurfaceKind::BlockList,
        icon_id: "list".into(),
        options: WindowOptions::default(),
        actions: vec![
            ActionDefinition::bounded_catalog("removeStep", LocalizedLabel::native("Delete Entry", "Eintrag löschen"), ActionKind::Mutation).with_args([ActionArgDef::text("stepId", LocalizedLabel::native("Entity Id", "Entitäts-ID"))]),
            ActionDefinition::bounded_catalog("renameStep", LocalizedLabel::native("Rename Entry", "Eintrag umbenennen"), ActionKind::Mutation).with_args([ActionArgDef::text("stepId", LocalizedLabel::native("Entity Id", "Entitäts-ID")), ActionArgDef::text("title", LocalizedLabel::native("Name", "Name"))]),
            ActionDefinition::bounded_catalog("addStep", LocalizedLabel::native("Add Entry", "Eintrag hinzufügen"), ActionKind::Mutation),
        ],
        utilities: Vec::new(),
        params_schema: None,
        artifact_snapshot_schema: None,
        input_event_schema: None,
        output_schema: None,
        capabilities: Vec::new(),
        interactions: Vec::new(),
    }
}
//#endregion 🔖️Definition

//#region 🔖️Render
pub fn render(program: &ProgramSnapshot, cfg: &config::ArchitectRegisterWindowConfig, locale: semio_plugin::Locale) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    let register = cfg.active_register.as_str();
    let entities = register_entities(program, register);
    if entities.is_empty() && add_register_item_operation(program, register, register).is_none() {
        let name = register_name(register, locale);
        let english = format!("No entries in register \"{name}\".");
        let german = format!("Keine Einträge im Register „{name}“.");
        return semio_plugin::built_text_node(Label::data(semio_plugin::surface_name(locale, &english, &german).to_string())).map_err(|_| crate::editor::architect::editor_vocabulary::ui_capacity_error());
    }

    let steps: Vec<BlockListStep> = entities
        .iter()
        .filter_map(|entity| {
            let id = entity_id_from_json(entity)?;
            let name = entity_name_from_json(entity);
            Some(BlockListStep { id, title: name, description: None, target: None, block_offset: None, block_count: None, blocks: Vec::new() })
        })
        .collect();
    let commands = register_key(register).map(|_| vec!["renameStep".to_string()]);
    let scene = BlockListScene { steps, palette: Vec::new(), selected_id: None, dragging_id: None, domain_id: None, selected_ids: None, commands, row_extent: None, selected_count: None };
    semio_plugin::scene_surface(ARCHITECT_BODY_REGISTER, semio_ui_contract::SurfaceKind::BlockList, &scene, semio_plugin::surface_name(locale, "Register", "Register"), None)
}
//#endregion 🔖️Render

//#region 🧪️Tests
//#endregion 🧪️Tests
