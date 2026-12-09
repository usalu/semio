//! 🏢️ EN 1991-1-1 imposed load window (6.3, Table 6.2): the use category table with q_k and Q_k of the selected annex, the floors of the structure each with its category stepped through the table, its area and the loads it takes, rows added and removed through the event-sourced list commands.

use super::{action_pair, diagram_set, insert_row, number_row, remove_row, row_value, table_row, Cx, BODY_IMPOSED};
use semio_plugin::{BuiltNode, TreeWindows, UiAssemblyResult, UiValue};
use semio_s_artifact_norm_en1991_checks::part_1_1::{categories, imposed_row};
use semio_s_artifact_norm_en1991_model::{En1991Snapshot, FloorArea};
use semio_s_plugin_norm_app_surface::{pick_diagrams, render_signature_window, ui_value_text, SignatureGroup, UnitDisplay};
use semio_s_plugin_norm_compliance::CheckReport;

const FLOOR_CAP: usize = 6;

fn fresh_id(document: &En1991Snapshot) -> String {
    (1..).map(|n| format!("F-{n}")).find(|id| !document.floors.iter().any(|floor| &floor.id == id)).unwrap_or_else(|| "F".to_owned())
}

/// 🏷️ The loads of a category as the table states them, `q_k = … kN/m² · Q_k = … kN`.
pub fn category_loads(cx: &Cx, category: &str, document: &En1991Snapshot) -> String {
    imposed_row(category, document.annex).map_or_else(|| cx.say("unknown category", "unbekannte Kategorie"), |(qk, big_qk)| format!("q_k = {} kN/m² · Q_k = {} kN", cx.number(qk, 2), cx.number(big_qk, 2)))
}

/// ↔️ The categories next to `category` in the table of the annex: previous and next, `None` at the ends.
pub fn neighbours(document: &En1991Snapshot, category: &str) -> (Option<String>, Option<String>) {
    let all = categories(document.annex);
    let Some(at) = all.iter().position(|candidate| candidate.eq_ignore_ascii_case(category)) else { return (all.first().cloned(), None) };
    (at.checked_sub(1).and_then(|before| all.get(before).cloned()), all.get(at + 1).cloned())
}

fn floor_rows(cx: &Cx, document: &En1991Snapshot, index: usize, floor: &FloorArea) -> UiAssemblyResult<Vec<BuiltNode>> {
    let id = format!("imposed.floor.{}", floor.id);
    let path = format!("floors[id={}]", floor.id);
    let mut rows = vec![table_row(format!("{id}.category"), &format!("{} — {}: {}", floor.id, cx.say("category", "Kategorie"), floor.category), &[category_loads(cx, &floor.category, document)])?];
    let (before, after) = neighbours(document, &floor.category);
    rows.extend(action_pair(cx, &id, &format!("{path}.category"), before, after)?);
    rows.push(number_row(cx, &format!("{id}.area"), &format!("{} — A [m²]", floor.id), &format!("{path}.area"), floor.area, &UnitDisplay::plain(), 1, Some((0.0, 100000.0)))?);
    rows.extend(remove_row(cx, &format!("{id}.remove"), &format!("{} {}", cx.say("Remove", "Entfernen"), floor.id), "floors", index)?);
    Ok(rows)
}

/// 🧱️ The groups of the window: the category table of Table 6.2, then one group per floor.
pub fn groups(cx: &Cx, document: &En1991Snapshot) -> UiAssemblyResult<Vec<SignatureGroup>> {
    let used = |category: &str| document.floors.iter().any(|floor| floor.category.eq_ignore_ascii_case(category));
    let table = categories(document.annex).into_iter().map(|category| table_row(format!("imposed.table.{category}"), &format!("{} {category}", if used(&category) { "●" } else { "○" }), &[category_loads(cx, &category, document), cx.say(if used(&category) { "in use" } else { "not in use" }, if used(&category) { "verwendet" } else { "nicht verwendet" })])).collect::<UiAssemblyResult<Vec<_>>>()?;
    let mut groups = vec![SignatureGroup { key: "imposed.table".into(), title: cx.say("Use categories (Table 6.2)", "Nutzungskategorien (Tabelle 6.2)"), rows: table }];
    for (index, floor) in document.floors.iter().enumerate().take(FLOOR_CAP) {
        groups.push(SignatureGroup { key: format!("imposed.floor.{}", floor.id), title: format!("{} {}", cx.say("Floor", "Decke"), floor.id), rows: floor_rows(cx, document, index, floor)? });
    }
    let first = categories(document.annex).into_iter().next().unwrap_or_default();
    let new = row_value(vec![("id", ui_value_text(&fresh_id(document))?), ("category", ui_value_text(&first)?), ("area", UiValue::Number(0.0)), ("assumedQk", UiValue::Number(0.0)), ("assumedQkConcentrated", UiValue::Number(0.0)), ("assumedPartitions", UiValue::Number(0.0))])?;
    let add = insert_row(cx, "imposed.floor.add", &cx.say("Add floor", "Decke hinzufügen"), "floors", document.floors.len(), Some(new))?;
    groups.push(SignatureGroup { key: "imposed.add".into(), title: cx.say("Floors", "Decken"), rows: add.into_iter().collect() });
    Ok(groups)
}

/// 🪟️ The imposed category window body.
pub fn render(cx: &Cx, document: &En1991Snapshot, report: &CheckReport, windows: &TreeWindows<'_>) -> UiAssemblyResult<BuiltNode> {
    let listing: Vec<String> = document.floors.iter().take(FLOOR_CAP).map(|floor| format!("{} {} ({})", floor.id, floor.category, category_loads(cx, &floor.category, document))).collect();
    let joined = if listing.is_empty() { "–".to_owned() } else { listing.join("; ") };
    let alternative = cx.say(&format!("Category table of EN 1991-1-1 Table 6.2 and the floors with their loads: {joined}."), &format!("Kategorietabelle nach EN 1991-1-1 Tabelle 6.2 und die Decken mit ihren Lasten: {joined}."));
    let drawings = pick_diagrams(&diagram_set(document, report), &["psi:"]);
    render_signature_window(BODY_IMPOSED, &cx.say("Imposed loads: categories q_k and Q_k", "Nutzlasten: Kategorien q_k und Q_k"), &alternative, groups(cx, document)?, &drawings, cx.controller, windows, cx.locale)
}
