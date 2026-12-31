//! 🧬️ Flow play app — the `generate` mode: explore parameter generations of the current fixture across
//! three windows (generation list, input form, evaluated preview).

use semio_plugin::ActionArgDef;
use crate::editor::flow::editor_vocabulary::{FLOW_PLAY_WINDOW_GENERATE_FORM, FLOW_PLAY_WINDOW_GENERATE_PREVIEW, FLOW_PLAY_WINDOW_GENERATIONS};
use crate::editor::flow::modes::generate::windows::{form, generations, preview};
use semio_plugin::{create_default_layout, Axis};
use semio_plugin::create_named_layout;
use semio_plugin::ActionKind;
use semio_plugin::CommandDefinition;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::ModeDefinition;
use semio_plugin::NamedLayout;

pub const FLOW_PLAY_MODE_GENERATE: &str = "generate";
pub const FLOW_PLAY_LAYOUT_GENERATE: &str = "flow-generate";

//#region 🔖️Definition
pub fn definition() -> ModeDefinition {
    let mode_command = |id, en, de, kind| {
        let mut command = CommandDefinition::bounded_catalog(id, LocalizedLabel::native(en, de), "generation", kind);
        command.in_palette = false;
        command
    };
    ModeDefinition {
        id: FLOW_PLAY_MODE_GENERATE.into(),
        label: LocalizedLabel::native("Generate", "Generieren"),
        icon_id: "sparkles".into(),
        tools: Vec::new(),
        layout_id: Some(FLOW_PLAY_LAYOUT_GENERATE.into()),
        commands: vec![
            mode_command("addGeneration", "Add Generation", "Generation hinzufügen", ActionKind::Mutation),
            mode_command("removeGeneration", "Remove Generation", "Generation entfernen", ActionKind::Mutation).with_args([ActionArgDef::text("id", LocalizedLabel::native("Generation", "Generation")).required().hidden()]),
            mode_command("selectGeneration", "Select Generation", "Generation auswählen", ActionKind::View),
            mode_command("renameGeneration", "Rename Generation", "Generation umbenennen", ActionKind::Mutation).with_args([ActionArgDef::text("id", LocalizedLabel::native("Generation", "Generation")).required().hidden(), ActionArgDef::text("name", LocalizedLabel::native("New Name", "Neuer Name")).required().hidden()]),
            mode_command("updateGenerationValues", "Update Generation Values", "Generationswerte aktualisieren", ActionKind::Mutation).with_args([ActionArgDef::text("generationId", LocalizedLabel::native("Generation", "Generation")).describe(LocalizedLabel::native("Defaults to the selected generation.", "Vorgabe ist die ausgewählte Generation.")).hidden(), ActionArgDef::text("questionId", LocalizedLabel::native("Question", "Frage")).required().hidden(), ActionArgDef::index("fieldIndex", LocalizedLabel::native("Field Index", "Feldindex")).hidden(), ActionArgDef::any("value", LocalizedLabel::native("Value", "Wert")).required().hidden()]),
        ],
    }
}

/// 🪟️ The three-window generate layout, registered as an app-level named layout.
pub fn layout() -> NamedLayout {
    create_named_layout(
        FLOW_PLAY_LAYOUT_GENERATE,
        LocalizedLabel::native("Generate", "Generieren"),
        create_default_layout(
            &[FLOW_PLAY_WINDOW_GENERATIONS.into(), FLOW_PLAY_WINDOW_GENERATE_FORM.into(), FLOW_PLAY_WINDOW_GENERATE_PREVIEW.into()], Axis::Horizontal,
            Some(&[0.22, 0.43, 0.35]),
            Some(&["Generations".into(), "Form".into(), "Preview".into()])),
        "builtin",
        Some("sparkles".into()),
        None,
    )
}
//#endregion 🔖️Definition

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
