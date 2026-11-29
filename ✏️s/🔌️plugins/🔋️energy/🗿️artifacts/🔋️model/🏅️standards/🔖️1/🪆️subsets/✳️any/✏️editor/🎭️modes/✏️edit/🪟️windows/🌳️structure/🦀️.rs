//! 🌳️ Energy model editor — `structure` window: a real overview tree of the working `crate::model::
//! Model` behind the artifact's composed `structure` child, built from the framework `TreeWindowKit`
//! (contract §2.6). Two addressable edit-target leaves, `name`/`version` — the collection-size leaves
//! below them are a real read overview, not yet individually addressable (see the surface root's
//! `EnergyModelEditorCommand::SetStructureField` doc comment for the honest scope note).

use crate::snapshot::EnergyModelSnapshot;
use semio_plugin::app::{TreeWindowKit, WindowKit};
use semio_plugin::ActionArgDef;
use semio_plugin::{ActionDefinition, CommandDefinition};
use semio_plugin::ActionKind;
use semio_plugin::BuiltNode;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::UiAssemblyResult;
use semio_plugin::WindowKindDefinition;

//#region 🔖️Constants
pub const WINDOW_KIND_ID: &str = TreeWindowKit::KIND_ID;
pub const BODY_KEY: &str = TreeWindowKit::KIND_ID;
//#endregion 🔖️Constants

//#region 🔖️Definition
/// 🎬️ One authored document verb. Execution authority is granted by the surface root's registered
/// factory + proof, and `create_energy_model_editor` stamps `Migrated` on every retained tool id.
fn command(id: &str, en: &str, de: &str, args: Vec<ActionArgDef>) -> CommandDefinition {
    CommandDefinition::bounded_catalog(id, LocalizedLabel::native(en, de), "document", ActionKind::Mutation).with_args(args)
}

/// 🆕️ `create-surface` — a command of the artifact: it needs no window, so the `mod+shift+s` keybinding reaches it whichever window is active.
pub fn create_surface_command() -> CommandDefinition {
    command(
        "create-surface",
        "Create surface",
        "Fläche anlegen",
        vec![
            ActionArgDef::text("name", LocalizedLabel::native("Name", "Bezeichnung")).required(),
            ActionArgDef::number("zone", LocalizedLabel::native("Zone id", "Zonen-Id")).required(),
            ActionArgDef::number("construction", LocalizedLabel::native("Construction id", "Konstruktions-Id")).required(),
            ActionArgDef::text("class", LocalizedLabel::native("Surface class", "Flächenklasse")),
        ],
    )
}

/// 🧱️ `assign-surface-construction` — a command of the artifact too; the window keeps no authored action beside the kit's generic `set-node`.
pub fn assign_surface_construction_command() -> CommandDefinition {
    command(
        "assign-surface-construction",
        "Assign construction",
        "Konstruktion zuweisen",
        vec![ActionArgDef::number("surface", LocalizedLabel::native("Surface id", "Flächen-Id")).required(), ActionArgDef::number("construction", LocalizedLabel::native("Construction id", "Konstruktions-Id")).required()],
    )
}

pub fn actions() -> Vec<ActionDefinition> {
    Vec::new()
}

/// 🧱️ Stitched into the editor manifest by `crate::editor::model::create_energy_model_editor`. The
/// kit's own `set-node` action is KEPT and this window's authored verbs are appended to it — the
/// builder's `window_kind_actions` REPLACES a window's action list, so composing here is the only
/// way both survive.
pub fn definition() -> WindowKindDefinition {
    let kit = TreeWindowKit::editable_window_kind();
    let mut actions = kit.actions.clone();
    actions.extend(self::actions());
    WindowKindDefinition { label: LocalizedLabel::native("Structure", "Struktur"), icon_id: "list-tree".into(), actions, ..kit }
}
//#endregion 🔖️Definition

//#region 🔖️Render
/// ✏️ Real `EnergyModelSnapshot -> UiNode`: `name`/`version` (the two `set-node`-editable leaves),
/// the site line, then the grouped collection overview — the one tree `crate::energy_structure_tree`
/// derives for both surfaces, grouped so no node exceeds the kit's 32-sibling ceiling (the 33rd
/// sibling faults `tree-window.siblings` and the window would render empty).
pub fn render(document: &EnergyModelSnapshot, locale: semio_ui_locale::Locale) -> UiAssemblyResult<BuiltNode> {
    TreeWindowKit::render(&semio_s_artifact_energy_model_structure::energy_structure_tree(&document.model.read(), locale))
}
//#endregion 🔖️Render

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
