//! 🗺️ The typed commands that arrange whole zones, reachable by keyboard from any window.

use super::{command, number};
use semio_plugin::{ActionArgDef, CommandDefinition};
use semio_ui_locale::LocalizedLabel;

pub use crate::editor_commands::{ARRAY_ZONES_ACTION_ID, COPY_ZONES_ACTION_ID, MIRROR_ZONES_ACTION_ID, ROTATE_ZONES_ACTION_ID, STACK_STOREYS_ACTION_ID};

/// 📜️ The arrange commands with their arguments.
pub fn command_definitions() -> Vec<CommandDefinition> {
    let zone = || number("zone", "Zone id (empty: selection)", "Zonen-Id (leer: Auswahl)");
    let offset = || [number("dx", "East (m)", "Ost (m)"), number("dy", "North (m)", "Nord (m)"), number("dz", "Up (m)", "Oben (m)")];
    let count = |en: &str, de: &str| number("count", en, de).required();
    let in_place = || ActionArgDef::toggle("inPlace", LocalizedLabel::native("Move instead of copy", "Verschieben statt kopieren"));
    vec![
        command(
            COPY_ZONES_ACTION_ID,
            "Copy zones",
            "Zonen kopieren",
            "Copies the selected zones by an offset with their windows, loads, thermostats and schedules, and matches adjacent surfaces, as one undoable step.",
            "Kopiert die ausgewählten Zonen um einen Versatz samt Fenstern, Lasten, Thermostaten und Zeitplänen und verbindet angrenzende Flächen in einem rückgängig machbaren Schritt.",
            std::iter::once(zone()).chain(offset()).collect(),
        ),
        command(
            ARRAY_ZONES_ACTION_ID,
            "Array zones",
            "Zonen aneinanderreihen",
            "Creates a row of copies of the selected zones, each shifted by the same offset, and matches adjacent surfaces.",
            "Erzeugt eine Reihe von Kopien der ausgewählten Zonen mit gleichem Versatz und verbindet angrenzende Flächen.",
            [zone(), count("Copies (1 to 100)", "Kopien (1 bis 100)")].into_iter().chain(offset()).collect(),
        ),
        command(
            MIRROR_ZONES_ACTION_ID,
            "Mirror zones",
            "Zonen spiegeln",
            "Mirrors the selected zones at the vertical plane through two plan points.",
            "Spiegelt die ausgewählten Zonen an der senkrechten Ebene durch zwei Grundrisspunkte.",
            vec![zone(), number("x1", "Line start x (m)", "Achsenanfang x (m)").required(), number("y1", "Line start y (m)", "Achsenanfang y (m)").required(), number("x2", "Line end x (m)", "Achsenende x (m)").required(), number("y2", "Line end y (m)", "Achsenende y (m)").required(), in_place()],
        ),
        command(
            ROTATE_ZONES_ACTION_ID,
            "Rotate zones",
            "Zonen drehen",
            "Rotates the selected zones counter-clockwise about a plan point; without one, about their centre.",
            "Dreht die ausgewählten Zonen gegen den Uhrzeigersinn um einen Grundrisspunkt; ohne Angabe um ihre Mitte.",
            vec![zone(), number("degrees", "Angle (°)", "Winkel (°)").required(), number("x", "Pivot x (m)", "Drehpunkt x (m)"), number("y", "Pivot y (m)", "Drehpunkt y (m)"), in_place()],
        ),
        command(
            STACK_STOREYS_ACTION_ID,
            "Add storeys",
            "Geschosse hinzufügen",
            "Repeats one floor upwards: the selected zones, else the lowest ones. Without a storey height the floor's own height is used.",
            "Wiederholt ein Geschoss nach oben: die ausgewählten Zonen, sonst die untersten. Ohne Geschosshöhe gilt die Höhe des Geschosses.",
            vec![zone(), count("Storeys to add (1 to 100)", "Zusätzliche Geschosse (1 bis 100)"), number("height", "Storey height (m)", "Geschosshöhe (m)")],
        ),
    ]
}
