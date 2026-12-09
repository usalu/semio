//! 🌉️ The thermal bridge list: every linear thermal bridge with ψ, length, ψ·l and Beiblatt 2 category as a table twin, one editable group per bridge with insert and remove, the switches that decide the surcharge ΔU_WB (details conform, airtightness) and the verdict of the ΔU_WB verification.
//!
//! 🔗️ DIN 4108 Beiblatt 2 (Wärmebrücken), DIN 4108-6 (Wärmebrückenzuschlag ΔU_WB).

use crate::handcrafted::Cx;
use semio_s_plugin_norm_app_surface::blocks::{add_row, group_row};
use semio_framework_value::DslValue;
use semio_plugin::{BuiltNode, TreeWindows, UiAssemblyResult};
use semio_s_artifact_norm_din4108_model::ThermalBridge;
use semio_s_plugin_norm_app_surface::{render_signature_window, signature_field_rows, signature_remove_row, signature_table_row, SignatureGroup};

/// 🔢️ The bridges shown as editable groups; the outliner lists every bridge.
pub const BRIDGE_ROWS: usize = 12;

/// 📐️ The path of a field of the bridge `bridge`.
pub fn bridge_path(bridge: &str, field: &str) -> String {
    format!("thermalBridges[id={bridge}].{field}")
}

/// 🏷️ The English or German name of a Beiblatt 2 category.
pub fn category_name(cx: &Cx<'_>, bb2_type: &str) -> String {
    let (en, de) = match bb2_type {
        "categoryA" => ("Category A", "Kategorie A"),
        "categoryB" => ("Category B", "Kategorie B"),
        "detailed" => ("Detailed ψ", "Detailliertes ψ"),
        _ => return bb2_type.to_owned(),
    };
    cx.say(en, de)
}

/// 🌉️ The ΔU_WB line: the surcharge against its limit and the status of its verification.
pub fn surcharge_line(cx: &Cx<'_>) -> String {
    match cx.check("din4108-bb2.delta-u") {
        Some(check) => format!("ΔU_WB = {} W/(m²·K) · {} {} W/(m²·K) · {}", cx.num(check.computed.value, 3), cx.say("limit", "Grenzwert"), cx.num(check.limit.value, 3), cx.check_line(check)),
        None => cx.say("ΔU_WB not verified", "ΔU_WB nicht nachgewiesen"),
    }
}

/// 📝️ The text alternative of the list: the number of bridges, Σψ·l and the verdict.
pub fn alternative(cx: &Cx<'_>) -> String {
    let sum: f64 = cx.document.thermal_bridges.iter().map(|bridge| bridge.psi * bridge.length_m).sum();
    format!("{} {}, Σψ·l = {} W/K. {}", cx.document.thermal_bridges.len(), cx.say("thermal bridges", "Wärmebrücken"), cx.num(sum, 2), surcharge_line(cx))
}

fn bridge_group(cx: &Cx<'_>, sig: &semio_s_plugin_norm_app_surface::SignatureContext<'_>, base: &str, index: usize, bridge: &ThermalBridge) -> UiAssemblyResult<BuiltNode> {
    let paths: Vec<String> = ["psi", "lengthM", "bb2Type"].iter().map(|field| bridge_path(&bridge.id, field)).collect();
    let mut rows = signature_field_rows(base, sig, &paths)?;
    rows.extend(signature_remove_row(base, sig, "thermalBridges", index, "Remove thermal bridge", "Wärmebrücke entfernen")?);
    group_row(format!("{base}.bridge.{}", bridge.id), format!("{} · ψ {} W/(m·K) · {} m", bridge.id, cx.num(bridge.psi, 3), cx.num(bridge.length_m, 1)), index == 0, rows)
}

/// 🪟️ The thermal bridge window: the table twin, the surcharge switches and the bridge groups.
pub fn render(cx: &Cx<'_>, tree: &DslValue, body_key: &str, windows: &TreeWindows<'_>) -> UiAssemblyResult<BuiltNode> {
    let sig = cx.signature(tree);
    let twin = cx
        .document
        .thermal_bridges
        .iter()
        .map(|bridge| signature_table_row(format!("{body_key}.twin.{}", bridge.id), &bridge.id, &[format!("ψ {} W/(m·K)", cx.num(bridge.psi, 3)), format!("l {} m", cx.num(bridge.length_m, 1)), format!("ψ·l {} W/K", cx.num(bridge.psi * bridge.length_m, 2)), category_name(cx, &bridge.bb2_type)]))
        .collect::<UiAssemblyResult<Vec<_>>>()?;
    let switches: Vec<String> = ["bb2DetailsConform", "airtightnessN50"].iter().map(|path| (*path).to_owned()).collect();
    let mut rows = Vec::new();
    for (index, bridge) in cx.document.thermal_bridges.iter().enumerate().take(BRIDGE_ROWS) {
        rows.push(bridge_group(cx, &sig, body_key, index, bridge)?);
    }
    rows.extend(add_row(cx.controller, cx.locale, body_key, "thermalBridges", cx.document.thermal_bridges.len(), "Add thermal bridge", "Wärmebrücke hinzufügen")?);
    let mut verdict = switches_group(cx, &sig, body_key, &switches)?;
    verdict.rows.insert(0, signature_table_row(format!("{body_key}.surcharge"), &cx.say("Thermal bridge surcharge", "Wärmebrückenzuschlag"), &[surcharge_line(cx)])?);
    let groups = vec![
        verdict,
        SignatureGroup { key: format!("{body_key}.twin"), title: cx.say(&format!("Table of the bridges ({})", cx.document.thermal_bridges.len()), &format!("Tabelle der Wärmebrücken ({})", cx.document.thermal_bridges.len())), rows: twin },
        SignatureGroup { key: format!("{body_key}.bridges"), title: cx.say("Edit thermal bridges", "Wärmebrücken bearbeiten"), rows },
    ];
    render_signature_window(body_key, &cx.say("Thermal bridges ψ", "Wärmebrücken ψ"), &alternative(cx), groups, &[], cx.controller, windows, cx.locale)
}

fn switches_group(cx: &Cx<'_>, sig: &semio_s_plugin_norm_app_surface::SignatureContext<'_>, body_key: &str, paths: &[String]) -> UiAssemblyResult<SignatureGroup> {
    Ok(SignatureGroup { key: format!("{body_key}.switches"), title: cx.say("Surcharge ΔU_WB (Beiblatt 2)", "Zuschlag ΔU_WB (Beiblatt 2)"), rows: signature_field_rows(body_key, sig, paths)? })
}
