//! 🌬️ The ventilation rate calculator: for the followed room the outdoor-air flow its design method requires in each comfort category, with method 1 as the flow of the persons `n · q_p` and of the building `A · q_a`, against the supplied flow, and the inputs that drive it (occupants, floor area, pollution class, supplied outdoor air, design method).
//!
//! 🔗️ DIN EN 16798-1 §6.3 und Tabellen B.6/B.7 (Methode 1, empfundene Luftqualität); the numbers are those of the ventilation check.

use crate::handcrafted::{verdict_rows, zone_path, Cx};
use super::room_name;
use semio_framework_value::DslValue;
use semio_plugin::{BuiltNode, TreeWindows, UiAssemblyResult};
use semio_s_artifact_norm_din16798_model::ZoneDocument;
use semio_s_artifact_norm_din16798_scene::{diagrams, diagrams::required_outdoor_air};
use semio_s_plugin_norm_app_surface::{render_signature_window, signature_field_rows, signature_table_row, SignatureGroup};

/// 🧮️ The calculator rows of a room: the category name and the parts of its required flow in words, in m³/h.
pub fn table(cx: &Cx<'_>, zone: &ZoneDocument) -> Vec<(String, Vec<String>)> {
    required_outdoor_air(cx.document, zone)
        .into_iter()
        .map(|need| {
            let mut cells = match need.components {
                Some((persons, building)) => vec![format!("n·q_p {} m³/h", cx.num(persons, 0)), format!("A·q_a {} m³/h", cx.num(building, 0)), format!("Σ {} m³/h", cx.num(need.design_m3_h, 0))],
                None => vec![format!("{} {} m³/h", cx.say("required", "erforderlich"), cx.num(need.design_m3_h, 0))],
            };
            if need.hygienic_minimum_governs() {
                cells.push(format!("{} {} m³/h", cx.say("the higher hygienic minimum decides:", "der höhere hygienische Mindestwert entscheidet:"), cx.num(need.hygienic_m3_h, 0)));
            }
            (diagrams::category_name(need.category).to_owned(), cells)
        })
        .collect()
}

fn open_basis(cx: &Cx<'_>) -> String {
    cx.say("No tabulated rate for these inputs; the verification below names what is missing.", "Kein Tabellenwert für diese Eingaben; der Nachweis unten nennt, was fehlt.")
}

/// 📝️ The text alternative of the calculator: the required flow per category against the supplied flow.
pub fn alternative(cx: &Cx<'_>) -> String {
    let Some(zone) = cx.zone() else { return cx.say("The model has no room yet.", "Das Modell hat noch keinen Raum.") };
    let rows: Vec<String> = table(cx, zone).into_iter().map(|(name, cells)| format!("{} {name}: {}", cx.say("category", "Kategorie"), cells.join(", "))).collect();
    let needed = if rows.is_empty() { open_basis(cx) } else { rows.join("; ") };
    format!("{}: {} {} m³/h. {needed}", room_name(cx, zone), cx.say("supplied", "zugeführt"), cx.num(zone.outdoor_air_supplied_m3_h, 0))
}

/// 🪟️ The ventilation window: calculator table, inputs, verdict and the ventilation-rate drawing of the followed room.
pub fn render(cx: &Cx<'_>, tree: &DslValue, body_key: &str, windows: &TreeWindows<'_>) -> UiAssemblyResult<BuiltNode> {
    let sig = cx.signature(tree, windows);
    let mut groups = Vec::new();
    let mut drawn = Vec::new();
    if let Some(zone) = cx.zone() {
        let mut rows = table(cx, zone)
            .into_iter()
            .map(|(name, cells)| signature_table_row(format!("{body_key}.category.{name}"), &format!("{} {name}", cx.say("Category", "Kategorie")), &cells))
            .collect::<UiAssemblyResult<Vec<_>>>()?;
        if rows.is_empty() {
            rows.push(signature_table_row(format!("{body_key}.open"), &cx.say("Design basis open", "Auslegungsgrundlage offen"), &[open_basis(cx)])?);
        }
        groups.push(SignatureGroup { key: format!("{body_key}.calculator"), title: format!("{} {}", cx.say("Required outdoor air of", "Erforderliche Außenluft von"), room_name(cx, zone)), rows });
        let paths: Vec<String> = ["occupants", "floorAreaM2", "pollutionClass", "outdoorAirSuppliedM3H", "ventMethod"].iter().map(|field| zone_path(&zone.id, field)).collect();
        groups.push(SignatureGroup { key: format!("{body_key}.inputs"), title: cx.say("Inputs of the calculation", "Eingaben der Berechnung"), rows: signature_field_rows(body_key, &sig, &paths)? });
        if let Some(check) = cx.check(&format!("din16798-1.vent.{}", zone.id)) {
            groups.push(SignatureGroup { key: format!("{body_key}.verdict"), title: cx.say("Verification of the ventilation", "Nachweis der Lüftung"), rows: verdict_rows(cx, body_key, check)? });
        }
        drawn = diagrams(cx.document, cx.report, Some(&zone.id)).into_iter().filter(|diagram| diagram.id.starts_with("ventilation:")).collect();
    }
    render_signature_window(body_key, &cx.say("Ventilation rate calculator", "Lüftungsraten-Rechner"), &alternative(cx), groups, &drawn, cx.controller, windows, cx.locale)
}
