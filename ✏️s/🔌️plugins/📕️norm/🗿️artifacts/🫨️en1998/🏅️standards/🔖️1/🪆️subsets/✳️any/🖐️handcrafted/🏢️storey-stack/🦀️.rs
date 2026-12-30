//! 🏢️ EN 1998 storey stack: the storeys of a building from the top down with the seismic mass, the storey force and shear of each direction, the interstorey drift against its limit (EN 1998-1, 4.4.3.2) and the shear resistance, each status a glyph and a word; the editable height, mass, drift and resistance rows and the insert and remove rows of storeys; the shear and drift drawings of the scene with their table twin.

use super::*;
use semio_s_artifact_norm_en1998_model::{En1998Building, En1998Storey};
use semio_s_artifact_norm_en1998_scene::response::{respond, site, SystemResponse};
use semio_s_artifact_norm_en1998_scene::storey_response::drift_limits_m;
use semio_s_plugin_norm_app_surface::{named_entries, pick_diagrams, render_signature_window, signature_status_row, signature_table_row, SignatureSection};
use semio_s_plugin_norm_compliance::CheckStatus;

/// 📐️ The path of a field of the storey `storey` of the building `building`.
pub fn storey_path(building: &str, storey: &str, field: &str) -> String {
    format!("buildings[id={building}].storeys[id={storey}].{field}")
}

/// 🚦️ The status of a ratio of demand to limit: pass up to one, fail above; `None` without a limit.
pub fn ratio_status(demand: f64, limit: f64) -> Option<(CheckStatus, f64)> {
    (limit > 0.0).then(|| (if demand <= limit { CheckStatus::Pass } else { CheckStatus::Fail }, demand / limit))
}

/// 🏢️ The storey shears of every system from the ground up with their direction, as the analysis combines them: with modes they are not the sums of the storey forces.
pub fn direction_shears(systems: &[SystemResponse]) -> Vec<(String, Vec<f64>)> {
    systems.iter().map(|system| ((if system.along_y { "y" } else { "x" }).to_owned(), system.shears.clone())).collect()
}

/// 🏢️ One building: its storeys from the top down and, while the window edits, the row that adds a storey.
fn building_entry(cx: &Cx<'_>, sig: &SignatureContext<'_>, base: &str, building: &En1998Building, open: bool) -> UiAssemblyResult<BuiltNode> {
    let response = respond(&site(cx.document), building);
    let limits = drift_limits_m(building);
    let shears = direction_shears(&response.systems);
    let count = building.storeys.len();
    let at = |index: usize| StoreyValues { index, top: index + 1 == count, mass_kg: response.masses.get(index).copied().unwrap_or(0.0), limit_m: limits.get(index).copied().unwrap_or(0.0), shears: &shears };
    let mut rows: Vec<LazyRow<'_>> = building.storeys.iter().enumerate().rev().map(|(index, storey)| Box::new(move || storey_entry(cx, sig, base, building, storey, &at(index))) as LazyRow<'_>).collect();
    rows.extend(lazy_add(base, sig, format!("buildings[id={}].storeys", building.id), count, ("Add storey", "Geschoss hinzufügen")));
    lazy_entry(sig, &format!("{base}.building.{}", building.id), format!("{} {} ({count})", cx.say("Building", "Gebäude"), building.id), open, &rows)
}

struct StoreyValues<'v> {
    index: usize,
    top: bool,
    mass_kg: f64,
    limit_m: f64,
    shears: &'v [(String, Vec<f64>)],
}

fn storey_entry(cx: &Cx<'_>, sig: &SignatureContext<'_>, base: &str, building: &En1998Building, storey: &En1998Storey, values: &StoreyValues<'_>) -> UiAssemblyResult<BuiltNode> {
    let number = &|value: f64, precision: u16| semio_s_plugin_norm_app_surface::format_number(value, precision, cx.locale);
    let id = &format!("{}.{}", building.id, storey.id);
    let mut rows: Vec<LazyRow<'_>> = vec![Box::new(move || signature_table_row(format!("{base}.mass.{id}"), &cx.say("Seismic mass", "Seismische Masse"), &[format!("m {} t", number(values.mass_kg / 1000.0, 1)), format!("h {} m", number(storey.height_m, 2))]))];
    for (direction, shears) in values.shears {
        let shear = shears.get(values.index).copied().unwrap_or(0.0);
        rows.push(Box::new(move || signature_table_row(format!("{base}.shear.{id}.{direction}"), &format!("{} {direction}", cx.say("Storey shear", "Stockwerksquerkraft")), &[format!("V {} kN", number(shear / 1000.0, 0))])));
        if let Some((status, ratio)) = ratio_status(shear, storey.shear_resistance_n) {
            rows.push(Box::new(move || signature_status_row(format!("{base}.shear-status.{id}.{direction}"), &format!("{} {direction}", cx.say("Shear resistance", "Schubwiderstand")), status, Some(ratio), cx.locale)));
        }
        let drift = if direction == "y" { storey.drift_y_m } else { storey.drift_x_m };
        if let Some((status, ratio)) = ratio_status(drift, values.limit_m) {
            rows.push(Box::new(move || signature_status_row(format!("{base}.drift-status.{id}.{direction}"), &format!("{} {direction} · {} mm", cx.say("Interstorey drift", "Stockwerksverschiebung"), number(drift * 1000.0, 1)), status, Some(ratio), cx.locale)));
        }
    }
    rows.extend(lazy_fields(base, sig, ["heightM", "permanentGkN", "driftXM", "driftYM", "shearResistanceN"].iter().map(|field| storey_path(&building.id, &storey.id, field)).collect()));
    rows.extend(lazy_remove(base, sig, format!("buildings[id={}].storeys", building.id), values.index, ("Remove storey", "Geschoss entfernen")));
    lazy_entry(sig, &format!("{base}.storey.{id}"), format!("{} {}", cx.say("Storey", "Geschoss"), storey.id), values.top, &rows)
}

fn alternative(cx: &Cx<'_>) -> String {
    let parts = named_entries(cx.document.buildings.len(), ", ", ("in the list below", "in der Liste unten"), cx.locale, |index| format!("{}: {}", cx.document.buildings[index].id, cx.document.buildings[index].storeys.len()));
    cx.say(&format!("Storey stacks with storey count: {parts}."), &format!("Geschossstapel mit Geschossanzahl: {parts}."))
}

/// 🪟️ The storey stack window: every building with its storeys from the top down, each with mass, shear, drift and status rows and its editable rows, and the shear and drift drawings of the scene.
pub fn render(cx: &Cx<'_>, tree: &DslValue, body_key: &str, windows: &TreeWindows<'_>) -> UiAssemblyResult<BuiltNode> {
    let sig = cx.signature(tree, windows);
    let buildings = &cx.document.buildings;
    let title = format!("{} ({})", cx.say("Storey stack", "Geschossstapel"), buildings.len());
    let sections = vec![SignatureSection::listed(format!("{body_key}.buildings"), title, buildings.len(), |index| building_entry(cx, &sig, body_key, &buildings[index], index == 0))];
    let drawings = pick_diagrams(&semio_s_artifact_norm_en1998_scene::diagrams(cx.document, cx.report, None), &["storey-shear:", "storey-drift:"]);
    render_signature_window(body_key, &cx.say("Storey stack", "Geschossstapel"), &alternative(cx), sections, &drawings, cx.controller, windows, cx.locale)
}
