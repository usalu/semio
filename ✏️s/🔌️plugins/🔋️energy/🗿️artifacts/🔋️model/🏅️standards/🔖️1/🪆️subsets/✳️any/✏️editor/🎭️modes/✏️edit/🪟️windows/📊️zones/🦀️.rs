//! 📊️ Energy model editor — `zones` window: a real, directly editable table of every `crate::model::
//! Model` zone, built from the framework `TableWindowKit` (contract §2.6) — the same row/column shape
//! `crate::energy_zones_table_from_model` already derives for the artifact's own
//! composed `zones` child, kept in lockstep by hand (both read straight off `crate::model::Zone`).

use crate::snapshot::EnergyModelSnapshot;
use semio_plugin::app::{TableView, TableWindowKit, WindowKit};
use semio_plugin::ActionArgDef;
use semio_plugin::{ActionDefinition, CommandDefinition};
use semio_plugin::ActionKind;
use semio_plugin::BuiltNode;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::UiAssemblyResult;
use semio_plugin::WindowKindDefinition;

//#region 🔖️Constants
pub const WINDOW_KIND_ID: &str = TableWindowKit::KIND_ID;
pub const BODY_KEY: &str = TableWindowKit::KIND_ID;
//#endregion 🔖️Constants

//#region 🔖️Definition
fn command(id: &str, en: &str, de: &str, args: Vec<ActionArgDef>) -> CommandDefinition {
    CommandDefinition::bounded_catalog(id, LocalizedLabel::native(en, de), "document", ActionKind::Mutation).with_args(args)
}

/// 🆕️ `create-zone` — a command of the artifact: a table cell can retarget an existing row but can never add one, and the `mod+shift+n` keybinding that reaches it fires whichever window is active.
pub fn create_zone_command() -> CommandDefinition {
    command(
        "create-zone",
        "Create zone",
        "Zone anlegen",
        vec![
            ActionArgDef::text("name", LocalizedLabel::native("Name", "Bezeichnung")).required(),
            ActionArgDef::number("volumeM3", LocalizedLabel::native("Volume (m³)", "Volumen (m³)")).required(),
            ActionArgDef::number("multiplier", LocalizedLabel::native("Multiplier", "Multiplikator")),
            ActionArgDef::toggle("conditioned", LocalizedLabel::native("Conditioned", "Konditioniert")),
        ],
    )
}

/// ✏️ `rename-zone` — likewise a command of the artifact, reachable from every window.
pub fn rename_zone_command() -> CommandDefinition {
    command("rename-zone", "Rename zone", "Zone umbenennen", vec![ActionArgDef::number("zone", LocalizedLabel::native("Zone id", "Zonen-Id")).required(), ActionArgDef::text("newName", LocalizedLabel::native("New name", "Neuer Name")).required()])
}

/// 📊️ Nothing left: both authored verbs are commands of the artifact (see above), and the kit's own `set-cell` is
/// this window's by construction. The list stays as the seam a future table-only verb would use.
pub fn actions() -> Vec<ActionDefinition> {
    Vec::new()
}

/// 🧱️ Stitched into the editor manifest by `crate::editor::model::create_energy_model_editor` — the
/// kit's own `set-cell` action is kept and this window's authored verbs appended; `delete-zone` is a command of the artifact.
pub fn definition() -> WindowKindDefinition {
    let kit = TableWindowKit::editable_window_kind();
    let mut actions = kit.actions.clone();
    actions.extend(self::actions());
    WindowKindDefinition { label: LocalizedLabel::native("Zones", "Zonen"), icon_id: "table-2".into(), actions, ..kit }
}
//#endregion 🔖️Definition

//#region 🔖️Render
/// ✏️ Real `EnergyModelSnapshot -> UiNode`: one row per `crate::model::Zone`, columns `id`/`name`/
/// `volumeM3`/`multiplier`/`conditioned`/`partOfTotalFloorArea` — every column but `id` is a real
/// `set-cell` edit target (`EnergyModelEditorCommand::SetZoneCell`, keyed by row index into
/// `model.zones`).
pub fn render(document: &EnergyModelSnapshot, locale: semio_plugin::Locale) -> UiAssemblyResult<BuiltNode> {
    let model = document.model.read();
    let columns = vec!["id".to_string(), "name".to_string(), "volumeM3".to_string(), "multiplier".to_string(), "conditioned".to_string(), "partOfTotalFloorArea".to_string()];
    let rows = model.zones.iter().map(|zone| vec![zone.id.0.to_string(), zone.name.get().clone(), format!("{}", zone.volume_m3), zone.multiplier.to_string(), zone.conditioned.to_string(), zone.part_of_total_floor_area.to_string()]).collect();
    TableWindowKit::render(&TableView { columns, rows }, locale)
}
//#endregion 🔖️Render

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
