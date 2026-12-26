//! 🎬️ The actions of direct editing: the framework's engagement pointer and the keyboard verbs of a gesture belong to the
//! 3D model window; every gesture has a typed twin that is a command of the artifact, reachable from any window.

use semio_plugin::{ActionArgDef, ActionDefinition, ActionKind, CommandDefinition, InteractiveJobClassification};
use semio_ui_locale::LocalizedLabel;

#[path = "🗺️arrange/🦀️.rs"]
pub mod arrange;

pub use crate::editor_commands::{ADD_WINDOW_ACTION_ID, DRAW_ZONE_ACTION_ID, GESTURE_CANCEL_ACTION_ID, GESTURE_COMMIT_ACTION_ID, GESTURE_POINT_ACTION_ID, MATCH_ZONES_ACTION_ID, MOVE_CORNER_ACTION_ID, MOVE_SELECTION_ACTION_ID, POINTER_DOWN_ACTION_ID, POINTER_MOVE_ACTION_ID, POINTER_UP_ACTION_ID, SET_DRAW_HEIGHT_ACTION_ID, SET_RESULT_PERIOD_ACTION_ID, SET_WINDOW_RATIO_ACTION_ID};

/// ⌨️ The keys of a gesture in progress.
pub const KEYBINDINGS: &[(&str, &str)] = &[("escape", GESTURE_CANCEL_ACTION_ID), ("enter", GESTURE_COMMIT_ACTION_ID)];
/// 👆️ The host's pointer actions, hidden from action panels.
pub const POINTER_ACTION_IDS: &[&str] = &[POINTER_DOWN_ACTION_ID, POINTER_MOVE_ACTION_ID, POINTER_UP_ACTION_ID];

fn window_action(id: &str, en: &str, de: &str, kind: ActionKind, args: Vec<ActionArgDef>) -> ActionDefinition {
    let mut action = ActionDefinition::bounded_catalog(id, LocalizedLabel::native(en, de), kind).with_args(args);
    action.semantics.execution.interactive_job = InteractiveJobClassification::Migrated;
    action
}

fn number(id: &str, en: &str, de: &str) -> ActionArgDef { ActionArgDef::number(id, LocalizedLabel::native(en, de)) }

/// 🪟️ The window's gesture actions.
pub fn window_actions() -> Vec<ActionDefinition> {
    vec![
        window_action(POINTER_DOWN_ACTION_ID, "Press in the model", "Im Modell drücken", ActionKind::Mutation, Vec::new()),
        window_action(POINTER_MOVE_ACTION_ID, "Move over the model", "Über das Modell fahren", ActionKind::View, Vec::new()),
        window_action(POINTER_UP_ACTION_ID, "Release in the model", "Im Modell loslassen", ActionKind::Mutation, Vec::new()),
        window_action(GESTURE_POINT_ACTION_ID, "Add footprint corner", "Grundrissecke hinzufügen", ActionKind::View, vec![number("x", "East x (m)", "Ost x (m)").required(), number("y", "North y (m)", "Nord y (m)").required(), ActionArgDef::toggle("relative", LocalizedLabel::native("From the last corner", "Von der letzten Ecke"))]),
        window_action(GESTURE_COMMIT_ACTION_ID, "Finish gesture", "Geste abschließen", ActionKind::Mutation, Vec::new()),
        window_action(GESTURE_CANCEL_ACTION_ID, "Cancel gesture", "Geste abbrechen", ActionKind::View, Vec::new()),
        window_action(SET_DRAW_HEIGHT_ACTION_ID, "Set drawing height", "Zeichenhöhe setzen", ActionKind::View, vec![number("height", "Zone height (m)", "Zonenhöhe (m)").required(), number("base", "Floor level (m)", "Bodenhöhe (m)")]),
        window_action(SET_RESULT_PERIOD_ACTION_ID, "Show results of a month", "Ergebnisse eines Monats zeigen", ActionKind::View, vec![number("period", "Month of the run (0: whole run)", "Monat des Laufs (0: gesamter Lauf)")]),
    ]
}

fn command(id: &str, en: &str, de: &str, describe_en: &str, describe_de: &str, args: Vec<ActionArgDef>) -> CommandDefinition {
    CommandDefinition::bounded_catalog(id, LocalizedLabel::native(en, de), "document", ActionKind::Mutation).with_args(args).describe(LocalizedLabel::native(describe_en, describe_de))
}

/// 📜️ The typed twins of the gestures.
pub fn command_definitions() -> Vec<CommandDefinition> {
    let element = || number("element", "Element id (empty: selection)", "Element-Id (leer: Auswahl)");
    let shift = || [number("dx", "East (m)", "Ost (m)"), number("dy", "North (m)", "Nord (m)"), number("dz", "Up (m)", "Oben (m)")];
    vec![
        command(
            DRAW_ZONE_ACTION_ID,
            "Draw zone by values",
            "Zone nach Werten zeichnen",
            "Creates a thermal zone with walls, floor and roof from a footprint (points \"x,y x,y x,y\") or from an origin, width and depth, and a height, as one undoable step.",
            "Erzeugt aus einem Grundriss (Punkte \"x,y x,y x,y\") oder aus Ursprung, Breite und Tiefe sowie einer Höhe eine thermische Zone mit Wänden, Boden und Dach in einem rückgängig machbaren Schritt.",
            vec![
                ActionArgDef::text("footprint", LocalizedLabel::native("Footprint points", "Grundrisspunkte")),
                number("x", "Origin x (m)", "Ursprung x (m)"),
                number("y", "Origin y (m)", "Ursprung y (m)"),
                number("width", "Width (m)", "Breite (m)"),
                number("depth", "Depth (m)", "Tiefe (m)"),
                number("height", "Height (m)", "Höhe (m)"),
                number("base", "Floor level (m)", "Bodenhöhe (m)"),
                ActionArgDef::text("name", LocalizedLabel::native("Zone name", "Zonenname")),
            ],
        ),
        command(
            ADD_WINDOW_ACTION_ID,
            "Add window by values",
            "Fenster nach Werten hinzufügen",
            "Adds a window of the given size to a wall; without an offset from the left edge it is centred. The window must stay inside its wall.",
            "Fügt einer Wand ein Fenster der angegebenen Größe hinzu; ohne Abstand von der linken Kante wird es zentriert. Das Fenster muss innerhalb der Wand bleiben.",
            vec![number("surface", "Wall id (empty: selection)", "Wand-Id (leer: Auswahl)"), number("width", "Width (m)", "Breite (m)").required(), number("height", "Height (m)", "Höhe (m)").required(), number("sill", "Sill height (m)", "Brüstungshöhe (m)"), number("offset", "Offset from the left (m)", "Abstand von links (m)")],
        ),
        command(
            SET_WINDOW_RATIO_ACTION_ID,
            "Set window-to-wall ratio",
            "Fensterflächenanteil setzen",
            "Replaces the windows of the selected walls with one centred window each, covering the given share of the wall area.",
            "Ersetzt die Fenster der ausgewählten Wände durch je ein zentriertes Fenster mit dem angegebenen Anteil an der Wandfläche.",
            vec![number("ratio", "Window-to-wall ratio (0 to 0.95)", "Fensterflächenanteil (0 bis 0,95)").required(), number("sill", "Sill height (m)", "Brüstungshöhe (m)"), number("surface", "Wall id (empty: selection)", "Wand-Id (leer: Auswahl)")],
        ),
        command(
            MOVE_SELECTION_ACTION_ID,
            "Move by values",
            "Nach Werten verschieben",
            "Moves a zone, surface or window: zones and windows translate, walls are pushed along their normal, floors and roofs move up or down.",
            "Verschiebt eine Zone, Fläche oder ein Fenster: Zonen und Fenster werden verschoben, Wände entlang ihrer Normalen geschoben, Böden und Dächer gehoben oder gesenkt.",
            std::iter::once(element()).chain(shift()).collect(),
        ),
        command(
            MOVE_CORNER_ACTION_ID,
            "Move corner by values",
            "Eckpunkt nach Werten verschieben",
            "Moves one corner of a surface or window; walls, floors and roofs of the zone stay flat.",
            "Verschiebt einen Eckpunkt einer Fläche oder eines Fensters; Wände, Böden und Dächer der Zone bleiben eben.",
            [element(), number("corner", "Corner number (from 0)", "Eckpunktnummer (ab 0)").required()].into_iter().chain(shift()).collect(),
        ),
        command(
            MATCH_ZONES_ACTION_ID,
            "Match adjacent zones",
            "Angrenzende Zonen verbinden",
            "Pairs coincident surfaces of different zones as interzone surfaces, splitting partly covered rectangles, and sets ground and outdoor boundaries.",
            "Verbindet deckungsgleiche Flächen verschiedener Zonen als Zwischenzonenflächen, teilt teilweise überdeckte Rechtecke und setzt Erdreich- und Außenluftränder.",
            Vec::new(),
        ),
    ]
}
