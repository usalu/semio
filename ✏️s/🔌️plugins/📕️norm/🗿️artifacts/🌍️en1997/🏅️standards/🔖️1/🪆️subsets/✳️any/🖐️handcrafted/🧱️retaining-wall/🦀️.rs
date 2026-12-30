//! 🧱️ EN 1997 retaining wall sheet: the wall section with its earth pressure diagram and resultants (drawn by the scene of the standard), the earth pressure regime and wall movement as choice rows (EN 1997-1 9.5, DIN 4085), the geometry, backfill, actions and seismic coefficients as editable rows and the status of the checks of each wall.

use super::*;
use semio_s_artifact_norm_en1997_model::{EarthPressureMode, RetainingWall, WallMovement};
use semio_s_plugin_norm_app_surface::blocks::{group_row, token};
use semio_s_plugin_norm_app_surface::{named_entries, render_signature_window, signature_choice_rows, signature_entry, signature_table_row, ChoiceOption, ChoiceValue, SignatureSection};

/// 📐️ The path of a field of the wall `id`.
pub fn wall_path(id: &str, field: &str) -> String {
    format!("retainingWalls[id={id}].{field}")
}

fn option(value: String, en: &str, de: &str) -> ChoiceOption {
    ChoiceOption { value: ChoiceValue::Text(value), en: en.into(), de: de.into(), detail: None }
}

/// 🔘️ The earth pressure regimes of a wall.
pub fn pressure_options() -> Vec<ChoiceOption> {
    [(EarthPressureMode::Active, "Active", "Aktiv"), (EarthPressureMode::AtRest, "At rest", "Ruhedruck"), (EarthPressureMode::IncreasedActive, "Increased active", "Erhöhter aktiver Erddruck")].iter().map(|(mode, en, de)| option(token(mode), en, de)).collect()
}

/// 🔘️ The wall movement classes of a wall.
pub fn movement_options() -> Vec<ChoiceOption> {
    [(WallMovement::Free, "Free", "Frei verschieblich"), (WallMovement::Rigid, "Rigid", "Starr"), (WallMovement::Propped, "Propped", "Gestützt")].iter().map(|(movement, en, de)| option(token(movement), en, de)).collect()
}

fn wall_entry(cx: &Cx<'_>, sig: &SignatureContext<'_>, base: &str, index: usize, wall: &RetainingWall) -> UiAssemblyResult<BuiltNode> {
    let number = |value: f64, precision: u16| semio_s_plugin_norm_app_surface::format_number(value, precision, cx.locale);
    let id = &wall.id;
    let paths = held_paths(sig, &format!("retainingWalls[id={id}]"), &["height", "embedment", "baseWidth", "stemThickness", "backfillPhiDeg", "backfillGamma", "wallFrictionDeg", "ocr", "surcharge", "verticalPermanent", "horizontalPermanent", "seismicKh", "seismicKv", "reinforcementSpacing", "backfillSlopeDeg", "backBatterDeg", "baseFrictionDeg", "backfillSaturatedGamma", "weightArm"]);
    let choices = |key: &str, en: &str, de: &str, field: &str, options: &[ChoiceOption], chosen: String| -> UiAssemblyResult<BuiltNode> { group_row(format!("{base}.{key}.{id}"), cx.say(en, de), true, signature_choice_rows(&format!("{base}.{id}"), sig, &wall_path(id, field), options, &ChoiceValue::Text(chosen))?) };
    signature_entry(sig.windows, &format!("{base}.wall.{id}"), format!("{} {id}", cx.say("Wall", "Wand")), index == 0, 4 + paths.len(), |slot| match slot {
        0 => signature_table_row(format!("{base}.geometry.{id}"), &cx.say("Section", "Querschnitt"), &[format!("H {} m", number(wall.height, 2)), format!("D {} m", number(wall.embedment, 2)), format!("B {} m", number(wall.base_width, 2)), format!("φ′ {}°", number(wall.backfill_phi_deg, 1))]),
        1 => check_list(cx, sig, base, id),
        2 => choices("pressure", "Earth pressure regime", "Erddruckansatz", "earthPressureMode", &pressure_options(), token(&wall.earth_pressure_mode)),
        3 => choices("movement", "Wall movement", "Wandbewegung", "wallMovement", &movement_options(), token(&wall.wall_movement)),
        field => field_row(base, sig, &paths[field - 4]),
    })
}

/// 📝️ The text alternative: how many walls there are, the first ones with their height and how many more the list holds.
pub fn alternative(cx: &Cx<'_>) -> String {
    let walls = &cx.document.retaining_walls;
    let named = named_entries(walls.len(), ", ", ("in the list below", "in der Liste unten"), cx.locale, |index| format!("{} H {} m", walls[index].id, semio_s_plugin_norm_app_surface::format_number(walls[index].height, 2, cx.locale)));
    cx.say(&format!("Retaining walls with earth pressure diagram ({}): {named}.", walls.len()), &format!("Stützwände mit Erddruckfigur ({}): {named}.", walls.len()))
}

/// 🪟️ The retaining wall window: the earth pressure drawings of the scene, their table twin and a scrolling list with one entry per wall: its section, all its checks, its choice rows and its editable rows.
pub fn render(cx: &Cx<'_>, tree: &DslValue, body_key: &str, windows: &TreeWindows<'_>) -> UiAssemblyResult<BuiltNode> {
    let sig = cx.signature(tree, windows);
    let walls = &cx.document.retaining_walls;
    let title = cx.say(&format!("Retaining walls ({})", walls.len()), &format!("Stützwände ({})", walls.len()));
    let sections = vec![SignatureSection::listed(format!("{body_key}.walls"), title, walls.len(), move |index| wall_entry(cx, &sig, body_key, index, &walls[index]))];
    let drawings = semio_s_artifact_norm_en1997_scene::earth_pressure_diagrams(cx.document, cx.report);
    render_signature_window(body_key, &cx.say("Retaining wall sheet", "Stützwand-Datenblatt"), &alternative(cx), sections, &drawings, cx.controller, windows, cx.locale)
}
