//! 📋️ Architect register window — the active register's rows as a block-list surface.

use crate::editor::architect::catalog::register_entities;
use crate::editor::architect::chrome::{entity_id_from_json, entity_name_from_json};
use crate::standards::v1::subsets::any::schema::snapshot::ProgramSnapshot;
use semio_plugin::{BlockListScene,BlockListStep,BlockListBlock,BlockListPaletteEntry};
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
        actions: Vec::new(),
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
    if entities.is_empty() {
        return semio_plugin::built_text_node(Label::data(format!("No entities in register '{register}'."))).map_err(|_| crate::editor::architect::editor_vocabulary::ui_capacity_error());
    }

    let steps: Vec<BlockListStep> = entities
        .iter()
        .filter_map(|entity| {
            let id = entity_id_from_json(entity)?;
            let name = entity_name_from_json(entity);
            Some(BlockListStep {id:id.clone(),title:name.clone(),description:None,target:None,block_offset:None,block_count:None,blocks:vec![BlockListBlock {id:format!("{id}-block"),label:name,kind:register.into(),description:None,target:None,required:None,badges:None,preview:None}]})
        })
        .collect();
    let palette=vec![BlockListPaletteEntry {block_kind:register.into(),label:register.into(),icon_id:"square".into(),group:None}];
    let scene = BlockListScene { steps, palette, selected_id: None, dragging_id: None, domain_id: None, selected_ids: None, commands: None, row_extent: None, selected_count: None };
    semio_plugin::scene_surface(ARCHITECT_BODY_REGISTER, semio_ui_contract::SurfaceKind::BlockList, &scene, semio_plugin::surface_name(locale, "Register", "Register"), None)
}
//#endregion 🔖️Render

//#region 🧪️Tests
//#endregion 🧪️Tests
