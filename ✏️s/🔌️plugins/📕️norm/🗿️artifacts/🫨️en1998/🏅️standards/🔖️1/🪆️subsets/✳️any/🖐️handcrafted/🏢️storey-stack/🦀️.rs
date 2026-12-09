//! 🏢️ EN 1998 storey stack: the storeys of a building from the top down with the seismic mass, the storey force and shear of each direction, the interstorey drift against its limit (EN 1998-1, 4.4.3.2) and the shear resistance, each status a glyph and a word; the editable height, mass, drift and resistance rows and the insert and remove rows of storeys; the shear and drift drawings of the scene with their table twin.

use super::*;
use semio_s_artifact_norm_en1998_model::{En1998Building, En1998Storey};
use semio_s_artifact_norm_en1998_scene::response::{respond, site};
use semio_s_artifact_norm_en1998_scene::storey_response::{drift_limits_m, storey_shears};
use semio_s_plugin_norm_app_surface::blocks::{add_row, group_row};
use semio_s_plugin_norm_app_surface::{pick_diagrams, render_signature_window, signature_field_rows, signature_remove_row, signature_status_row, signature_table_row, SignatureGroup};
use semio_s_plugin_norm_compliance::CheckStatus;

/// 🔢️ The buildings and storeys listed.
pub const BUILDING_ROWS: usize = 3;
pub const STOREY_ROWS: usize = 12;

/// 📐️ The path of a field of the storey `storey` of the building `building`.
pub fn storey_path(building: &str, storey: &str, field: &str) -> String {
    format!("buildings[id={building}].storeys[id={storey}].{field}")
}

/// 🚦️ The status of a ratio of demand to limit: pass up to one, fail above; `None` without a limit.
pub fn ratio_status(demand: f64, limit: f64) -> Option<(CheckStatus, f64)> {
    (limit > 0.0).then(|| (if demand <= limit { CheckStatus::Pass } else { CheckStatus::Fail }, demand / limit))
}

fn storey_block(cx: &Cx<'_>, sig: &SignatureContext<'_>, base: &str, building: &En1998Building) -> UiAssemblyResult<Vec<BuiltNode>> {
    let number = |value: f64, precision: u16| semio_s_plugin_norm_app_surface::format_number(value, precision, cx.locale);
    let response = respond(&site(cx.document), building);
    let limits = drift_limits_m(building);
    let shears: Vec<(String, Vec<f64>)> = response.systems.iter().map(|system| ((if system.along_y { "y" } else { "x" }).to_owned(), storey_shears(&system.forces))).collect();
    let mut rows = Vec::new();
    for (index, storey) in building.storeys.iter().enumerate().take(STOREY_ROWS).collect::<Vec<_>>().into_iter().rev() {
        rows.push(storey_row(cx, sig, base, building, storey, index, &response.masses, &limits, &shears, &number)?);
    }
    let count = building.storeys.len();
    rows.extend(add_row(cx.controller, cx.locale, base, &format!("buildings[id={}].storeys", building.id), count, "Add storey", "Geschoss hinzufügen")?);
    group_row(format!("{base}.building.{}", building.id), format!("{} {}", cx.say("Building", "Gebäude"), building.id), true, rows).map(|group| vec![group])
}

#[allow(clippy::too_many_arguments)]
fn storey_row(cx: &Cx<'_>, sig: &SignatureContext<'_>, base: &str, building: &En1998Building, storey: &En1998Storey, index: usize, masses: &[f64], limits: &[f64], shears: &[(String, Vec<f64>)], number: &dyn Fn(f64, u16) -> String) -> UiAssemblyResult<BuiltNode> {
    let id = format!("{}.{}", building.id, storey.id);
    let mut rows = vec![signature_table_row(format!("{base}.mass.{id}"), &cx.say("Seismic mass", "Seismische Masse"), &[format!("m {} t", number(masses.get(index).copied().unwrap_or(0.0) / 1000.0, 1)), format!("h {} m", number(storey.height_m, 2))])?];
    for (direction, values) in shears {
        let shear = values.get(index).copied().unwrap_or(0.0);
        rows.push(signature_table_row(format!("{base}.shear.{id}.{direction}"), &format!("{} {direction}", cx.say("Storey shear", "Stockwerksquerkraft")), &[format!("V {} kN", number(shear / 1000.0, 0))])?);
        if let Some((status, ratio)) = ratio_status(shear, storey.shear_resistance_n) {
            rows.push(signature_status_row(format!("{base}.shear-status.{id}.{direction}"), &format!("{} {direction}", cx.say("Shear resistance", "Schubwiderstand")), status, Some(ratio), cx.locale)?);
        }
        let drift = if direction == "y" { storey.drift_y_m } else { storey.drift_x_m };
        if let Some((status, ratio)) = ratio_status(drift, limits.get(index).copied().unwrap_or(0.0)) {
            rows.push(signature_status_row(format!("{base}.drift-status.{id}.{direction}"), &format!("{} {direction} · {} mm", cx.say("Interstorey drift", "Stockwerksverschiebung"), number(drift * 1000.0, 1)), status, Some(ratio), cx.locale)?);
        }
    }
    let paths: Vec<String> = ["heightM", "permanentGkN", "driftXM", "driftYM", "shearResistanceN"].iter().map(|field| storey_path(&building.id, &storey.id, field)).collect();
    rows.extend(signature_field_rows(&format!("{base}.{id}"), sig, &paths)?);
    rows.extend(signature_remove_row(&format!("{base}.{id}"), sig, &format!("buildings[id={}].storeys", building.id), index, "Remove storey", "Geschoss entfernen")?);
    group_row(format!("{base}.storey.{id}"), format!("{} {}", cx.say("Storey", "Geschoss"), storey.id), index + 1 == building.storeys.len(), rows)
}

fn alternative(cx: &Cx<'_>) -> String {
    let parts: Vec<String> = cx.document.buildings.iter().take(BUILDING_ROWS).map(|building| format!("{}: {}", building.id, building.storeys.len())).collect();
    cx.say(&format!("Storey stacks with storey count: {}.", parts.join(", ")), &format!("Geschossstapel mit Geschossanzahl: {}.", parts.join(", ")))
}

/// 🪟️ The storey stack window: one group per building with its storeys from the top down, each with mass, shear, drift and status rows and its editable rows, and the shear and drift drawings of the scene.
pub fn render(cx: &Cx<'_>, tree: &DslValue, body_key: &str, windows: &TreeWindows<'_>) -> UiAssemblyResult<BuiltNode> {
    let sig = cx.signature(tree);
    let mut groups = Vec::new();
    for building in cx.document.buildings.iter().take(BUILDING_ROWS) {
        groups.push(SignatureGroup { key: format!("{body_key}.stack.{}", building.id), title: format!("{} {} ({})", cx.say("Storey stack", "Geschossstapel"), building.id, building.storeys.len()), rows: storey_block(cx, &sig, body_key, building)? });
    }
    let drawings = pick_diagrams(&semio_s_artifact_norm_en1998_scene::diagrams(cx.document, cx.report, None), &["storey-shear:", "storey-drift:"]);
    render_signature_window(body_key, &cx.say("Storey stack", "Geschossstapel"), &alternative(cx), groups, &drawings, cx.controller, windows, cx.locale)
}
