//! 🧱️ `s.wfc.grid3d` editor — the GRID window: one instance per shown cell, placed at the cumulative
//! NON-UNIFORM offsets `cellSizesX/Y/Z` declare. The mesh tells the cell's state by shape.
//!
//! 🖱️ A pick (framework `interactionSelect`) carries the cell key `x:y:z` as the instance id, and the
//! ARMED UTILITY decides what it means: `pin` pins the window's active tile, `mask` carves the cell
//! out, `select` only reports it. Nothing else in this window writes the document.

use crate::editor::grid3d::window::Grid3dWindowConfig;
use crate::schema::scene_internals::{self, volume};
use crate::standards::v1::subsets::any::io::text::inferences::scene_projection::volume_json;
use crate::Grid3dSnapshot;
use semio_framework::InteractiveJobClassification;
use semio_plugin::world3d_camera_json;
use semio_plugin::world3d_scene;
use semio_plugin::ActionArgDef;
use semio_plugin::ActionArgOption;
use semio_plugin::{ActionDefinition, CommandDefinition};
use semio_plugin::ActionKind;
use semio_plugin::BuiltNode;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::UiAssemblyResult;
use semio_plugin::UtilityDefinition;
use semio_plugin::WindowKindDefinition;
use semio_plugin::WindowOptions;
use semio_plugin::WorldSunConfig;
use semio_plugin::plugin_app_close_prelude::SurfaceKind;

//#region 🔖️Constants
pub const WINDOW_KIND_ID: &str = "wfc-grid3d-grid";
pub const BODY_KEY: &str = "wfc.grid3d.grid";
pub const SURFACE_ID: &str = "wfc.grid3d.grid";
pub const UTILITY_SELECT: &str = "select";
pub const UTILITY_LASSO: &str = "selectLasso";
pub const UTILITY_PIN: &str = "pin";
pub const UTILITY_MASK: &str = "mask";
pub const INTERACTION_DOMAIN: &str = "cell";
pub const INTERACTION_GRANULARITY_CELL: &str = "cell";
pub const INTERACTION_GRANULARITY_TILE: &str = "tile";
pub const INTERACTION_GRANULARITY_RULE: &str = "rule";
pub const HOVER_CHANNEL: &str = "wfc.grid3d.cell";
/// 🖱️ The plugin-private instance-pick verb `World3dHost` dispatches for a scene that declares NO
/// `domainId` — `{ids:[<instance id>], merge}`. It is what carries a cell key back to the app while a
/// WRITING utility is armed; the framework's own `interactionSelect` only ever writes selection state.
pub const ACTION_WORLD_SELECT: &str = "worldSelect";
/// 📚️ The navbar example picker's verb. The shell dispatches it at boot against the FOCUSED window's
/// kind, so a kind has to declare it or the whole picker is refused as `undeclared-action`.
pub const ACTION_SET_ACTIVE_EXAMPLE: &str = "setActiveExample";
/// 🖱️ The host's DOMAINLESS hover verb, the twin of `worldSelect`. An undeclared one is refused once
/// per pointer move, so a window that ever runs domainless has to declare it.
pub const ACTION_SET_HOVER: &str = "setHover";
/// 🖱️ The domainless lane's clear/component pick — dispatched when a click hits no instance at all.
pub const ACTION_WORLD_PICK: &str = "worldPick";
//#endregion 🔖️Constants

//#region 🔖️Utilities
/// 🧰️ The things a pick or drag in this window can mean. No utility is armed until the host presses
/// one, and `select` is the inert default the framework falls back to.
pub fn utilities() -> Vec<UtilityDefinition> {
    vec![
        UtilityDefinition::new(UTILITY_SELECT, LocalizedLabel::native("Select", "Auswählen"), "mouse-pointer"),
        UtilityDefinition::new(UTILITY_LASSO, LocalizedLabel::native("Lasso Select", "Lasso-Auswahl"), "lasso"),
        UtilityDefinition::new(UTILITY_PIN, LocalizedLabel::native("Pin", "Anheften"), "lock"),
        UtilityDefinition::new(UTILITY_MASK, LocalizedLabel::native("Mask", "Ausblenden"), "square-dashed"),
    ]
}
//#endregion 🔖️Utilities

//#region 🕹️Interaction
/// 🕹️ The one selection domain both windows, the artifact tree and the inspector share: cells by
/// their `x:y:z` id, tiles and rules by their prefixed ids. Flat, so it needs no topology.
pub fn interaction() -> semio_plugin::InteractionDefinition {
    let granularity = |id: &str, en: &'static str, de: &'static str, icon: &str| semio_plugin::GranularityDefinition { id: id.into(), label: LocalizedLabel::native(en, de), icon_id: icon.into() };
    semio_plugin::InteractionDefinition {
        id: INTERACTION_DOMAIN.into(),
        label: LocalizedLabel::native("Cells", "Zellen"),
        granularities: vec![granularity(INTERACTION_GRANULARITY_CELL, "Cell", "Zelle", "box"), granularity(INTERACTION_GRANULARITY_TILE, "Tile", "Kachel", "shapes"), granularity(INTERACTION_GRANULARITY_RULE, "Rule", "Regel", "link")],
        hierarchy: semio_plugin::HierarchyProvider::Flat,
        hover: semio_plugin::HoverSpec { enabled: true, transitive: false, channels: vec![HOVER_CHANNEL.into()], broadcast: true },
        selection: semio_plugin::SelectionSpec {
            modes: vec![semio_plugin::SelectionMode::Multiple, semio_plugin::SelectionMode::Single],
            methods: vec![semio_plugin::SelectionMethod::Pick, semio_plugin::SelectionMethod::Rectangle],
            merges: vec![semio_plugin::MergeMode::Replace, semio_plugin::MergeMode::Additive, semio_plugin::MergeMode::Subtractive],
            transitive: false,
            broadcast: true,
        },
    }
}
//#endregion 🕹️Interaction

//#region 🔖️Definition
/// 🧱️ The whole-artifact grid verbs: commands every window of the artifact resolves, each with its staged form and every one `Migrated`.
pub fn commands() -> Vec<CommandDefinition> {
    let mut commands = vec![
        CommandDefinition::bounded_catalog("change-seed", LocalizedLabel::native("Change Seed", "Startwert ändern"), "document", ActionKind::Mutation),
        CommandDefinition::bounded_catalog("resize-grid", LocalizedLabel::native("Resize Grid", "Raster ändern"), "document", ActionKind::Mutation),
        CommandDefinition::bounded_catalog("change-cell-sizes", LocalizedLabel::native("Change Cell Sizes", "Zellgrößen ändern"), "document", ActionKind::Mutation),
        CommandDefinition::bounded_catalog("change-periodicity", LocalizedLabel::native("Change Periodicity", "Periodizität ändern"), "document", ActionKind::Mutation),
        CommandDefinition::bounded_catalog("change-solver", LocalizedLabel::native("Change Solver", "Löser ändern"), "document", ActionKind::Mutation),
        CommandDefinition::bounded_catalog("create-tile", LocalizedLabel::native("Create Tile", "Kachel erstellen"), "document", ActionKind::Mutation),
        CommandDefinition::bounded_catalog("delete-tile", LocalizedLabel::native("Delete Tile", "Kachel löschen"), "document", ActionKind::Mutation),
        CommandDefinition::bounded_catalog("change-tile-weight", LocalizedLabel::native("Change Tile Weight", "Kachelgewicht ändern"), "document", ActionKind::Mutation),
        CommandDefinition::bounded_catalog("change-tile-color", LocalizedLabel::native("Change Tile Colour", "Kachelfarbe ändern"), "document", ActionKind::Mutation),
        CommandDefinition::bounded_catalog("change-tile-label", LocalizedLabel::native("Change Tile Label", "Kachelbezeichnung ändern"), "document", ActionKind::Mutation),
        CommandDefinition::bounded_catalog("rename-tile", LocalizedLabel::native("Rename Tile", "Kachel umbenennen"), "document", ActionKind::Mutation),
        CommandDefinition::bounded_catalog("change-tile-shape", LocalizedLabel::native("Change Tile Shape", "Kachelform ändern"), "document", ActionKind::Mutation),
        CommandDefinition::bounded_catalog("change-rule", LocalizedLabel::native("Change Rule", "Regel ändern"), "document", ActionKind::Mutation),
        CommandDefinition::bounded_catalog("create-rule", LocalizedLabel::native("Create Rule", "Regel erstellen"), "document", ActionKind::Mutation),
        CommandDefinition::bounded_catalog("delete-rule", LocalizedLabel::native("Delete Rule", "Regel löschen"), "document", ActionKind::Mutation),
        CommandDefinition::bounded_catalog("pin-cells", LocalizedLabel::native("Pin Cells", "Zellen anheften"), "document", ActionKind::Mutation),
        CommandDefinition::bounded_catalog("restrict-cells", LocalizedLabel::native("Restrict Cells", "Zellen einschränken"), "document", ActionKind::Mutation),
        CommandDefinition::bounded_catalog("release-cells", LocalizedLabel::native("Release Cells", "Zellen freigeben"), "document", ActionKind::Mutation),
        CommandDefinition::bounded_catalog("mask-cells", LocalizedLabel::native("Mask Cells", "Zellen ausblenden"), "document", ActionKind::Mutation),
        CommandDefinition::bounded_catalog("unmask-cells", LocalizedLabel::native("Unmask Cells", "Zellen einblenden"), "document", ActionKind::Mutation),
        CommandDefinition::bounded_catalog("keep-preview", LocalizedLabel::native("Keep Preview", "Vorschau übernehmen"), "document", ActionKind::Mutation),
        CommandDefinition::bounded_catalog("collapse-selected", LocalizedLabel::native("Collapse Selected", "Auswahl kollabieren"), "document", ActionKind::Mutation),
        CommandDefinition::bounded_catalog("set-layer", LocalizedLabel::native("Show Layer", "Ebene anzeigen"), "document", ActionKind::View),
        CommandDefinition::bounded_catalog("next-layer", LocalizedLabel::native("Next Layer", "Nächste Ebene"), "document", ActionKind::View).with_keys("PageUp"),
        CommandDefinition::bounded_catalog("previous-layer", LocalizedLabel::native("Previous Layer", "Vorherige Ebene"), "document", ActionKind::View).with_keys("PageDown"),
        CommandDefinition::bounded_catalog("toggle-layer-ghost", LocalizedLabel::native("Toggle Hidden Ghosts", "Verborgene andeuten"), "document", ActionKind::View).with_keys("g"),
        CommandDefinition::bounded_catalog("select-layer", LocalizedLabel::native("Select Layer", "Ebene auswählen"), "document", ActionKind::View),
        CommandDefinition::bounded_catalog("select-column", LocalizedLabel::native("Select Column", "Säule auswählen"), "document", ActionKind::View),
        CommandDefinition::bounded_catalog("select-neighbours", LocalizedLabel::native("Select Neighbours", "Nachbarn auswählen"), "document", ActionKind::View),
        CommandDefinition::bounded_catalog("select-all-cells", LocalizedLabel::native("Select All Cells", "Alle Zellen auswählen"), "document", ActionKind::View),
        CommandDefinition::bounded_catalog("select-right", LocalizedLabel::native("Select Right", "Rechts auswählen"), "document", ActionKind::View),
        CommandDefinition::bounded_catalog("select-left", LocalizedLabel::native("Select Left", "Links auswählen"), "document", ActionKind::View),
        CommandDefinition::bounded_catalog("select-up", LocalizedLabel::native("Select Up", "Oben auswählen"), "document", ActionKind::View),
        CommandDefinition::bounded_catalog("select-down", LocalizedLabel::native("Select Down", "Unten auswählen"), "document", ActionKind::View),
        CommandDefinition::bounded_catalog("select-back", LocalizedLabel::native("Select Back", "Hinten auswählen"), "document", ActionKind::View),
        CommandDefinition::bounded_catalog("select-front", LocalizedLabel::native("Select Front", "Vorne auswählen"), "document", ActionKind::View),
        CommandDefinition::bounded_catalog("extend-right", LocalizedLabel::native("Extend Right", "Nach rechts erweitern"), "document", ActionKind::View),
        CommandDefinition::bounded_catalog("extend-left", LocalizedLabel::native("Extend Left", "Nach links erweitern"), "document", ActionKind::View),
        CommandDefinition::bounded_catalog("extend-up", LocalizedLabel::native("Extend Up", "Nach oben erweitern"), "document", ActionKind::View),
        CommandDefinition::bounded_catalog("extend-down", LocalizedLabel::native("Extend Down", "Nach unten erweitern"), "document", ActionKind::View),
        CommandDefinition::bounded_catalog("extend-back", LocalizedLabel::native("Extend Back", "Nach hinten erweitern"), "document", ActionKind::View),
        CommandDefinition::bounded_catalog("extend-front", LocalizedLabel::native("Extend Front", "Nach vorne erweitern"), "document", ActionKind::View),
        CommandDefinition::bounded_catalog("pin-candidate-1", LocalizedLabel::native("Pin Candidate 1", "Kandidat 1 anheften"), "document", ActionKind::Mutation),
        CommandDefinition::bounded_catalog("pin-candidate-2", LocalizedLabel::native("Pin Candidate 2", "Kandidat 2 anheften"), "document", ActionKind::Mutation),
        CommandDefinition::bounded_catalog("pin-candidate-3", LocalizedLabel::native("Pin Candidate 3", "Kandidat 3 anheften"), "document", ActionKind::Mutation),
        CommandDefinition::bounded_catalog("pin-candidate-4", LocalizedLabel::native("Pin Candidate 4", "Kandidat 4 anheften"), "document", ActionKind::Mutation),
        CommandDefinition::bounded_catalog("pin-candidate-5", LocalizedLabel::native("Pin Candidate 5", "Kandidat 5 anheften"), "document", ActionKind::Mutation),
        CommandDefinition::bounded_catalog("pin-candidate-6", LocalizedLabel::native("Pin Candidate 6", "Kandidat 6 anheften"), "document", ActionKind::Mutation),
        CommandDefinition::bounded_catalog("pin-candidate-7", LocalizedLabel::native("Pin Candidate 7", "Kandidat 7 anheften"), "document", ActionKind::Mutation),
        CommandDefinition::bounded_catalog("pin-candidate-8", LocalizedLabel::native("Pin Candidate 8", "Kandidat 8 anheften"), "document", ActionKind::Mutation),
        CommandDefinition::bounded_catalog("pin-candidate-9", LocalizedLabel::native("Pin Candidate 9", "Kandidat 9 anheften"), "document", ActionKind::Mutation),
        CommandDefinition::bounded_catalog(ACTION_SET_ACTIVE_EXAMPLE, LocalizedLabel::native("Set Active Example", "Aktives Beispiel festlegen"), "document", ActionKind::Mutation),
    ];
    for command in &mut commands {
        command.semantics.execution.interactive_job = InteractiveJobClassification::Migrated;
        command.args = action_args(&command.id);
    }
    commands
}

/// 🧱️ Stitched into the editor manifest by `crate::editor::grid3d::create_grid3d_editor`.
/// 📝️ Staged argument forms. A palette row with no form is dispatched with an EMPTY argument bag,
/// so the bridge refuses it (`wfc.grid3d.action.missing-argument`) — declaring the verb is only half
/// of making it reachable. They must be attached HERE: the app builder's `action_args` searches only
/// app-scope actions, never a window kind's own, and silently drops what it cannot find.
pub fn definition() -> WindowKindDefinition {
    let mut definition = WindowKindDefinition {
        initial_utility_id: None,
        id: WINDOW_KIND_ID.into(),
        label: LocalizedLabel::native("Grid", "Raster"),
        body_key: BODY_KEY.into(),
        surface_kind: semio_plugin::SurfaceKind::World3d,
        icon_id: "grid-3x3".into(),
        options: WindowOptions::default(),
        actions: Vec::new(),
        utilities: vec![UTILITY_SELECT.into(), UTILITY_LASSO.into(), UTILITY_PIN.into(), UTILITY_MASK.into()],
        interactions: vec![semio_plugin::InteractionRef::new(INTERACTION_DOMAIN)],
        params_schema: None,
        artifact_snapshot_schema: None,
        input_event_schema: None,
        output_schema: None,
        capabilities: Vec::new(),
    };
    definition.actions.extend([
        ActionDefinition::bounded_catalog("set-active-tile", LocalizedLabel::native("Arm Tile", "Kachel wählen"), ActionKind::Mutation),
        ActionDefinition::bounded_catalog("pick-cell", LocalizedLabel::native("Pick Cell", "Zelle wählen"), ActionKind::Mutation),
        ActionDefinition::bounded_catalog(ACTION_WORLD_SELECT, LocalizedLabel::native("Pick Cell In World", "Zelle in der Welt wählen"), ActionKind::Mutation),
        ActionDefinition { in_palette: false, ..ActionDefinition::bounded_catalog(ACTION_SET_HOVER, LocalizedLabel::native("Set Hover", "Hover festlegen"), ActionKind::View) },
        ActionDefinition { in_palette: false, ..ActionDefinition::bounded_catalog(ACTION_WORLD_PICK, LocalizedLabel::native("World Pick", "Weltauswahl"), ActionKind::View) },
        ActionDefinition::bounded_catalog("set-camera", LocalizedLabel::native("Set Camera", "Kamera setzen"), ActionKind::Mutation),
        ActionDefinition::bounded_catalog("solve", LocalizedLabel::native("Solve", "Lösen"), ActionKind::Mutation),
    ]);
    for action in &mut definition.actions {
        action.semantics.execution.interactive_job = InteractiveJobClassification::Migrated;
        action.args = action_args(&action.id);
    }
    definition
}

/// 📝️ The staged form one verb declares. The example argument is a SELECT over the manifest's own
/// append-only roster, so a pane can never stage an id this artifact publishes no example for.
fn action_args(action_id: &str) -> Vec<ActionArgDef> {
    let coordinate = |id: &'static str, label: &'static str| ActionArgDef::number(id, LocalizedLabel::native(label, label)).required().default_value(&0.0);
    let axis = || ActionArgDef::select("axis", LocalizedLabel::native("Axis", "Achse"), ["x", "y", "z"].into_iter().map(|axis| ActionArgOption::new(axis, LocalizedLabel::native(axis, axis))).collect()).required().default_value(&"z");
    let tile = || ActionArgDef::text("tileId", LocalizedLabel::native("Tile", "Kachel")).required();
    let rgba = || [("r", "Red", "Rot"), ("g", "Green", "Grün"), ("b", "Blue", "Blau"), ("a", "Alpha", "Alpha")].into_iter().map(|(id, en, de)| ActionArgDef::with_schema(id, LocalizedLabel::native(en, de), semio_framework::ArgSchema::number(Some(0.0), Some(255.0), Some(1.0), true)).default_value(&255u32)).collect::<Vec<_>>();
    match action_id {
        "change-seed" => vec![ActionArgDef::number("seed", LocalizedLabel::native("Seed", "Startwert")).required().default_value(&0.0)],
        "resize-grid" => vec![
            ActionArgDef::number("width", LocalizedLabel::native("Width", "Breite")).required().default_value(&1.0),
            ActionArgDef::number("height", LocalizedLabel::native("Height", "Höhe")).required().default_value(&1.0),
            ActionArgDef::number("depth", LocalizedLabel::native("Depth", "Tiefe")).required().default_value(&1.0),
        ],
        "change-cell-sizes" => vec![
            ActionArgDef::select("axis", LocalizedLabel::native("Axis", "Achse"), ["x", "y", "z"].into_iter().map(|axis| ActionArgOption::new(axis, LocalizedLabel::native(axis, axis))).collect()).required().default_value(&"x"),
            ActionArgDef::with_schema("sizes", LocalizedLabel::native("Cell Sizes", "Zellgrößen"), semio_framework::ArgSchema::Array { items: Box::new(semio_framework::ArgSchema::number(Some(0.0), None, None, false)), min_items: Some(1), max_items: None }).required(),
        ],
        "change-periodicity" => [("periodicX", "Wrap X", "X umlaufend"), ("periodicY", "Wrap Y", "Y umlaufend"), ("periodicZ", "Wrap Z", "Z umlaufend")].into_iter().map(|(id, en, de)| ActionArgDef::toggle(id, LocalizedLabel::native(en, de)).default_value(&false)).collect(),
        "change-solver" => vec![
            ActionArgDef::select("heuristic", LocalizedLabel::native("Cell Choice", "Zellwahl"), [("weighted-entropy", "Weighted entropy", "Gewichtete Entropie"), ("mrv", "Fewest options first", "Wenigste Optionen zuerst"), ("scanline", "Scanline", "Zeilenweise")].into_iter().map(|(token, en, de)| ActionArgOption::new(token, LocalizedLabel::native(en, de))).collect()).required().default_value(&"weighted-entropy"),
            ActionArgDef::number("maxBacktracks", LocalizedLabel::native("Backtrack Budget (empty = unlimited)", "Rücksprungbudget (leer = unbegrenzt)")),
            ActionArgDef::select("restart", LocalizedLabel::native("Restart", "Neustart"), [("never", "Never", "Nie"), ("fixed", "Fixed", "Fest"), ("geometric", "Geometric", "Geometrisch"), ("luby", "Luby", "Luby-Folge")].into_iter().map(|(token, en, de)| ActionArgOption::new(token, LocalizedLabel::native(en, de))).collect()).required().default_value(&"never"),
            ActionArgDef::number("restartBase", LocalizedLabel::native("Restart Base", "Neustart-Basis")),
            ActionArgDef::number("restartFactor", LocalizedLabel::native("Restart Factor", "Neustart-Faktor")),
            ActionArgDef::number("maxAttempts", LocalizedLabel::native("Attempts", "Versuche")).required().default_value(&1.0),
        ],
        "create-tile" => {
            let mut args = vec![
                ActionArgDef::text("id", LocalizedLabel::native("Id", "Id")).required(),
                ActionArgDef::text("label", LocalizedLabel::native("Label", "Bezeichnung")),
                ActionArgDef::number("weight", LocalizedLabel::native("Weight", "Gewicht")).required().default_value(&1.0),
            ];
            args.extend(rgba());
            args
        }
        "delete-tile" | "delete-rule" => vec![ActionArgDef::text("id", LocalizedLabel::native("Id", "Id")).required()],
        "change-tile-weight" => vec![tile(), ActionArgDef::number("weight", LocalizedLabel::native("Weight", "Gewicht")).required().default_value(&1.0)],
        "change-tile-color" => {
            let mut args = vec![tile()];
            args.extend(rgba());
            args
        }
        "change-tile-label" => vec![tile(), ActionArgDef::text("label", LocalizedLabel::native("Label (empty clears)", "Bezeichnung (leer entfernt)"))],
        "rename-tile" => vec![tile(), ActionArgDef::text("newId", LocalizedLabel::native("New Id", "Neue Id")).required()],
        "change-tile-shape" => vec![tile(), ActionArgDef::select("shape", LocalizedLabel::native("Shape", "Form"), [("box", "Box", "Quader"), ("wedge", "Wedge", "Keil"), ("pyramid", "Pyramid", "Pyramide")].into_iter().map(|(token, en, de)| ActionArgOption::new(token, LocalizedLabel::native(en, de))).collect()).required().default_value(&"box")],
        "change-rule" => vec![
            ActionArgDef::text("id", LocalizedLabel::native("Id", "Id")).required(),
            ActionArgDef::text("tileAId", LocalizedLabel::native("Tile A (empty keeps)", "Kachel A (leer behält)")),
            ActionArgDef::text("tileBId", LocalizedLabel::native("Tile B (empty keeps)", "Kachel B (leer behält)")),
            ActionArgDef::select("direction", LocalizedLabel::native("Direction", "Richtung"), [("RIGHT", "Right", "Rechts"), ("LEFT", "Left", "Links"), ("BACK", "Back", "Hinten"), ("FRONT", "Front", "Vorne"), ("TOP", "Top", "Oben"), ("BOTTOM", "Bottom", "Unten")].into_iter().map(|(token, en, de)| ActionArgOption::new(token, LocalizedLabel::native(en, de))).collect()).required().default_value(&"RIGHT"),
            ActionArgDef::toggle("allowed", LocalizedLabel::native("Allowed", "Erlaubt")).default_value(&true),
        ],
        "create-rule" => vec![
            ActionArgDef::text("id", LocalizedLabel::native("Id", "Id")).required(),
            ActionArgDef::text("tileAId", LocalizedLabel::native("Tile A", "Kachel A")).required(),
            ActionArgDef::text("tileBId", LocalizedLabel::native("Tile B", "Kachel B")).required(),
            ActionArgDef::select("direction", LocalizedLabel::native("Direction", "Richtung"), [("RIGHT", "Right", "Rechts"), ("LEFT", "Left", "Links"), ("BACK", "Back", "Hinten"), ("FRONT", "Front", "Vorne"), ("TOP", "Top", "Oben"), ("BOTTOM", "Bottom", "Unten")].into_iter().map(|(token, en, de)| ActionArgOption::new(token, LocalizedLabel::native(en, de))).collect()).required().default_value(&"RIGHT"),
            ActionArgDef::toggle("allowed", LocalizedLabel::native("Allowed", "Erlaubt")).default_value(&true),
        ],
        "set-camera" => vec![
            coordinate("x", "X"), coordinate("y", "Y"), coordinate("z", "Z"),
            ActionArgDef::number("targetX", LocalizedLabel::native("Target X", "Ziel X")).required().default_value(&0.0),
            ActionArgDef::number("targetY", LocalizedLabel::native("Target Y", "Ziel Y")).required().default_value(&0.0),
            ActionArgDef::number("targetZ", LocalizedLabel::native("Target Z", "Ziel Z")).required().default_value(&0.0),
            ActionArgDef::number("zoom", LocalizedLabel::native("Zoom", "Zoom")).required().default_value(&1.0),
        ],
        "set-active-tile" => vec![tile()],
        "pick-cell" => vec![ActionArgDef::text("cellId", LocalizedLabel::native("Cell", "Zelle")).required()],
        "pin-cells" => vec![ActionArgDef::text("tileId", LocalizedLabel::native("Tile (empty: armed tile)", "Kachel (leer: gewählte Kachel)"))],
        "restrict-cells" => vec![ActionArgDef::text("tileIds", LocalizedLabel::native("Candidate tiles, comma separated", "Mögliche Kacheln, durch Komma getrennt")).required()],
        "set-layer" => vec![axis(), ActionArgDef::number("layer", LocalizedLabel::native("Layer (0: all)", "Ebene (0: alle)")).required().default_value(&0.0)],
        "next-layer" | "previous-layer" | "select-layer" | "select-column" => vec![axis()],
        ACTION_SET_ACTIVE_EXAMPLE => vec![ActionArgDef::select(
            "exampleId",
            LocalizedLabel::native("Example", "Beispiel"),
            crate::examples::sources().iter().map(|source| ActionArgOption::new(source.id().to_string(), source.label().clone())).collect(),
        )
        .required()
        .default_value(&crate::examples::blocks::ID)],
        _ => Vec::new(),
    }
}
//#endregion 🔖️Definition

//#region 📷️Camera
/// 📷️ How many grid spans the opening pose sits back from the grid's centre — the same framing seed
/// puzzle 3d uses, so a fresh document opens on a pose the user can orbit instead of one inside the
/// geometry.
const FRAMING_SPANS: f64 = 1.9;
const FRAMING_MINIMUM_DISTANCE: f64 = 2.5;

/// 📷️ The pose a pane opens on before any gesture: framed on what this document actually spans.
/// Idempotent — a pane the user (or a stored `WindowConfig`) already posed is left exactly as it is.
pub fn framed_camera(document: &Grid3dSnapshot, config: &Grid3dWindowConfig) -> ([f64; 3], [f64; 3]) {
    if !config.camera_unset() {
        return (config.position(), config.target());
    }
    let extent = scene_internals::grid_extent(document);
    let target = [extent[0] * 0.5, extent[1] * 0.5, extent[2] * 0.5];
    let span = extent[0].max(extent[1]).max(extent[2]).max(1.0);
    let distance = (span * FRAMING_SPANS).max(FRAMING_MINIMUM_DISTANCE);
    ([target[0] + distance, target[1] - distance, target[2] + distance * 0.75], target)
}
//#endregion 📷️Camera

//#region 🔖️Render
/// 🧱️ The authoring scene: every shown cell of the document, masked, pinned, restricted or open.
pub fn render(document: &Grid3dSnapshot, config: &Grid3dWindowConfig, selected: &[String], hovered: Option<&str>, utility: &str, locale: semio_ui_locale::Locale, requests: Option<semio_plugin::WindowResourceRequests<'_>>) -> UiAssemblyResult<BuiltNode> {
    crate::editor::grid3d::modes::edit::windows::preview::world_surface(SURFACE_ID, scene(document, config, selected, hovered, utility), semio_plugin::surface_name(locale, "Grid", "Raster"), requests)
}

/// 🖱️ `utility` picks the PICK LANE, because a click means two different things here. Under `select`
/// the scene declares its `domainId` and `World3dHost` routes the hit through the framework verbs
/// `interactionSelect`/`interactionHover`, which write selection and nothing else. Under `pin`/`mask`
/// a click is an EDIT: the scene then declares no domain, so the host dispatches
/// `worldSelect {ids:[<cell key>]}`. The granularity has to be spelled for that fallback —
/// `World3dHost` reads `mesh`/`object` as "address the hit by ARRAY INDEX" and dispatches `worldPick`.
pub fn scene(document: &Grid3dSnapshot, config: &Grid3dWindowConfig, selected: &[String], hovered: Option<&str>, utility: &str) -> semio_ui_declaration::ui::World3dScene {
    let (position, target) = framed_camera(document, config);
    let writes = utility == UTILITY_PIN || utility == UTILITY_MASK;
    let volume = volume::volume(document, &volume::document_states(document), config.layers(), &volume::Marks::default());
    let (meshes, instances) = volume_json(&volume);
    semio_ui_declaration::ui::World3dScene {
        domain_id: (!writes).then(|| INTERACTION_DOMAIN.into()),
        domain_granularity_id: (!writes).then(|| INTERACTION_GRANULARITY_CELL.into()),
        ..world3d_scene(
            world3d_camera_json(position, target, 45.0),
            meshes,
            instances,
            semio_plugin::world3d_selection_json_with_granularity(if writes { ACTION_WORLD_SELECT } else { "interactionSelect" }, selected, hovered, Some(INTERACTION_GRANULARITY_CELL)),
            &WorldSunConfig::default(),
        )
    }
}
//#endregion 🔖️Render

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
