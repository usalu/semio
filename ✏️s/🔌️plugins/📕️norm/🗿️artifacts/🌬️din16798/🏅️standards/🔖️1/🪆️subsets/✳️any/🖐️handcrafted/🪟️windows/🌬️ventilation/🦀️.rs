//! 🌬️ The ventilation rate calculator: for the followed room the outdoor-air flow of the persons `n · q_p` and of the building `A · q_a` in each comfort category I to IV, the sum against the supplied flow, and the inputs that drive it (occupants, floor area, pollution class, supplied outdoor air, design method).
//!
//! 🔗️ DIN EN 16798-1 §6.3 und Tabellen B.6/B.7 (Methode 1, empfundene Luftqualität).

use crate::handcrafted::{verdict_rows, zone_path, Cx};
use super::room_name;
use semio_framework_value::DslValue;
use semio_plugin::{BuiltNode, TreeWindows, UiAssemblyResult};
use semio_s_artifact_norm_din16798_scene::{category_name, diagrams, diagrams::ventilation_table};
use semio_s_plugin_norm_app_surface::{render_signature_window, signature_field_rows, signature_table_row, SignatureGroup};

/// 🧮️ The calculator rows of a room: category name, persons flow, building flow and sum, all in m³/h.
pub fn table(zone: &semio_s_artifact_norm_din16798_model::ZoneDocument) -> Vec<(String, f64, f64, f64)> {
    ventilation_table(zone).into_iter().map(|(category, persons, building)| (category_name(category).to_owned(), persons, building, persons + building)).collect()
}

/// 📝️ The text alternative of the calculator: the required flow per category against the supplied flow.
pub fn alternative(cx: &Cx<'_>) -> String {
    let Some(zone) = cx.zone() else { return cx.say("The model has no room yet.", "Das Modell hat noch keinen Raum.") };
    let rows: Vec<String> = table(zone).into_iter().map(|(name, persons, building, sum)| format!("{} {name}: {} + {} = {} m³/h", cx.say("category", "Kategorie"), cx.num(persons, 0), cx.num(building, 0), cx.num(sum, 0))).collect();
    format!("{}: {} {} m³/h. {}", room_name(cx, zone), cx.say("supplied", "zugeführt"), cx.num(zone.outdoor_air_supplied_m3_h, 0), rows.join("; "))
}

/// 🪟️ The ventilation window: calculator table, inputs, verdict and the ventilation-rate drawing of the followed room.
pub fn render(cx: &Cx<'_>, tree: &DslValue, body_key: &str, windows: &TreeWindows<'_>) -> UiAssemblyResult<BuiltNode> {
    let sig = cx.signature(tree);
    let mut groups = Vec::new();
    let mut drawn = Vec::new();
    if let Some(zone) = cx.zone() {
        let rows = table(zone)
            .into_iter()
            .map(|(name, persons, building, sum)| {
                signature_table_row(format!("{body_key}.category.{name}"), &format!("{} {name}", cx.say("Category", "Kategorie")), &[format!("n·q_p {} m³/h", cx.num(persons, 0)), format!("A·q_a {} m³/h", cx.num(building, 0)), format!("Σ {} m³/h", cx.num(sum, 0))])
            })
            .collect::<UiAssemblyResult<Vec<_>>>()?;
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
