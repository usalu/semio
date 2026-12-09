//! 🧱️ EN 1997 retaining wall sheet: the wall section with its earth pressure diagram and resultants (drawn by the scene of the standard), the earth pressure regime and wall movement as choice rows (EN 1997-1 9.5, DIN 4085), the geometry, backfill, actions and seismic coefficients as editable rows and the status of the checks of each wall.

use super::*;
use semio_s_artifact_norm_en1997_model::{EarthPressureMode, RetainingWall, WallMovement};
use semio_s_plugin_norm_app_surface::blocks::{group_row, token};
use semio_s_plugin_norm_app_surface::{pick_diagrams, render_signature_window, signature_choice_rows, signature_field_rows, signature_status_row, signature_table_row, ChoiceOption, ChoiceValue, SignatureGroup};

/// 🔢️ The walls drawn and listed.
pub const WALL_ROWS: usize = 3;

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

fn wall_group(cx: &Cx<'_>, sig: &SignatureContext<'_>, base: &str, wall: &RetainingWall) -> UiAssemblyResult<BuiltNode> {
    let number = |value: f64, precision: u16| semio_s_plugin_norm_app_surface::format_number(value, precision, cx.locale);
    let id = &wall.id;
    let mut rows = vec![signature_table_row(format!("{base}.geometry.{id}"), &cx.say("Section", "Querschnitt"), &[format!("H {} m", number(wall.height, 2)), format!("D {} m", number(wall.embedment, 2)), format!("B {} m", number(wall.base_width, 2)), format!("φ′ {}°", number(wall.backfill_phi_deg, 1))])?];
    for (index, check) in cx.report.checks.iter().filter(|check| check.subject.entity_id == *id).take(8).enumerate() {
        rows.push(signature_status_row(format!("{base}.check.{id}.{index}"), check.title.resolve(&cx.locale), check.status, Some(check.utilization), cx.locale)?);
    }
    rows.push(group_row(format!("{base}.pressure.{id}"), cx.say("Earth pressure regime", "Erddruckansatz"), true, signature_choice_rows(&format!("{base}.{id}"), sig, &wall_path(id, "earthPressureMode"), &pressure_options(), &ChoiceValue::Text(token(&wall.earth_pressure_mode)))?)?);
    rows.push(group_row(format!("{base}.movement.{id}"), cx.say("Wall movement", "Wandbewegung"), true, signature_choice_rows(&format!("{base}.{id}"), sig, &wall_path(id, "wallMovement"), &movement_options(), &ChoiceValue::Text(token(&wall.wall_movement)))?)?);
    let paths: Vec<String> = ["height", "embedment", "baseWidth", "stemThickness", "backfillPhiDeg", "backfillGamma", "wallFrictionDeg", "ocr", "surcharge", "verticalPermanent", "horizontalPermanent", "seismicKh", "seismicKv", "reinforcementSpacing"].iter().map(|field| wall_path(id, field)).collect();
    rows.extend(signature_field_rows(&format!("{base}.{id}"), sig, &paths)?);
    group_row(format!("{base}.wall.{id}"), format!("{} {id}", cx.say("Wall", "Wand")), true, rows)
}

fn alternative(cx: &Cx<'_>) -> String {
    let walls = &cx.document.retaining_walls;
    let drawn = walls.iter().take(WALL_ROWS).map(|wall| format!("{} H {} m", wall.id, semio_s_plugin_norm_app_surface::format_number(wall.height, 2, cx.locale))).collect::<Vec<_>>().join(", ");
    cx.say(&format!("{} retaining walls with earth pressure diagram: {drawn}.", walls.len()), &format!("{} Stützwände mit Erddruckfigur: {drawn}.", walls.len()))
}

/// 🪟️ The retaining wall window: the earth pressure drawings of the scene, their table twin and one group per wall with its status, choice rows and editable rows.
pub fn render(cx: &Cx<'_>, tree: &DslValue, body_key: &str, windows: &TreeWindows<'_>) -> UiAssemblyResult<BuiltNode> {
    let sig = cx.signature(tree);
    let mut walls = Vec::new();
    for wall in cx.document.retaining_walls.iter().take(WALL_ROWS) {
        walls.push(wall_group(cx, &sig, body_key, wall)?);
    }
    let count = cx.document.retaining_walls.len();
    let groups = vec![SignatureGroup { key: format!("{body_key}.walls"), title: cx.say(&format!("Retaining walls ({count})"), &format!("Stützwände ({count})")), rows: walls }];
    let drawings = pick_diagrams(&semio_s_artifact_norm_en1997_scene::diagrams(cx.document, cx.report, None), &["earth-pressure:"]);
    render_signature_window(body_key, &cx.say("Retaining wall sheet", "Stützwand-Datenblatt"), &alternative(cx), groups, &drawings, cx.controller, windows, cx.locale)
}
