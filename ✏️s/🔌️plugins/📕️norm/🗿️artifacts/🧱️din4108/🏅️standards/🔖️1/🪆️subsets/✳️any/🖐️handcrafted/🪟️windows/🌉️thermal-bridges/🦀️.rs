//! 🌉️ The thermal bridge list: every linear thermal bridge with ψ, length, ψ·l and Beiblatt 2 category as a table twin, one editable group per bridge with insert and remove, the switch that decides the limit of the surcharge ΔU_WB (details conform) with the verdict of its verification, and the airtightness entries, which are recorded here and assessed in the pressure test cases.
//!
//! 🔗️ DIN 4108 Beiblatt 2 (Wärmebrücken), DIN 4108-6 (Wärmebrückenzuschlag ΔU_WB).

use crate::handcrafted::Cx;
use semio_framework_value::DslValue;
use semio_plugin::{BuiltNode, TreeWindows, UiAssemblyResult};
use semio_s_artifact_norm_din4108_model::ThermalBridge;
use semio_s_artifact_norm_din4108_scene::choices;
use semio_s_plugin_norm_app_surface::{render_signature_window, signature_field_rows, signature_table_row, SignatureEntry, SignatureGroup, SignatureSection};

/// 📐️ The path of a field of the bridge `bridge`.
pub fn bridge_path(bridge: &str, field: &str) -> String {
    format!("thermalBridges[id={bridge}].{field}")
}

/// 🏷️ The English or German name of a Beiblatt 2 category.
pub fn category_name(cx: &Cx<'_>, bb2_type: &str) -> String {
    cx.label(choices::BB2, bb2_type)
}

/// 🌉️ The ΔU_WB line: the surcharge against its limit and the status of its verification, without the limit when nothing is compared and without a value when nothing is calculated.
pub fn surcharge_line(cx: &Cx<'_>) -> String {
    match cx.check("din4108-bb2.delta-u") {
        Some(check) if check.computed.value == 0.0 && check.limit.value == 0.0 => cx.check_line(check),
        Some(check) if check.limit.value == 0.0 => format!("ΔU_WB = {} W/(m²·K) · {}", cx.num(check.computed.value, 3), cx.check_line(check)),
        Some(check) => format!("ΔU_WB = {} W/(m²·K) · {} {} W/(m²·K) · {}", cx.num(check.computed.value, 3), cx.say("limit", "Grenzwert"), cx.num(check.limit.value, 3), cx.check_line(check)),
        None => cx.say("ΔU_WB not verified", "ΔU_WB nicht nachgewiesen"),
    }
}

/// 📝️ The text alternative of the list: the number of bridges, Σψ·l and the verdict.
pub fn alternative(cx: &Cx<'_>) -> String {
    let count = cx.document.thermal_bridges.len();
    let sum: f64 = cx.document.thermal_bridges.iter().map(|bridge| bridge.psi * bridge.length_m).sum();
    format!("{} {}, Σψ·l = {} W/K. {}", count, if count == 1 { cx.say("thermal bridge", "Wärmebrücke") } else { cx.say("thermal bridges", "Wärmebrücken") }, cx.num(sum, 2), surcharge_line(cx))
}

fn bridge_entry(cx: &Cx<'_>, base: &str, index: usize, bridge: &ThermalBridge) -> SignatureEntry<'static> {
    SignatureEntry {
        id: format!("{base}.bridge.{}", bridge.id),
        title: format!("{} · ψ {} W/(m·K) · {} m", bridge.id, cx.num(bridge.psi, 3), cx.num(bridge.length_m, 1)),
        open: index == 0,
        values: None,
        paths: ["psi", "lengthM", "bb2Type"].iter().map(|field| bridge_path(&bridge.id, field)).collect(),
        remove: Some(("thermalBridges", index, ("Remove thermal bridge", "Wärmebrücke entfernen"))),
    }
}

/// 🪟️ The thermal bridge window: the surcharge switches, the table twin and every bridge as an editable entry.
pub fn render(cx: &Cx<'_>, tree: &DslValue, body_key: &str, windows: &TreeWindows<'_>) -> UiAssemblyResult<BuiltNode> {
    let sig = cx.signature(tree, windows);
    let bridges = &cx.document.thermal_bridges;
    let switches: Vec<String> = ["bb2DetailsConform"].iter().map(|path| (*path).to_owned()).collect();
    let mut verdict = switches_group(cx, &sig, body_key, &switches)?;
    verdict.rows.insert(0, signature_table_row(format!("{body_key}.surcharge"), &cx.say("Thermal bridge surcharge", "Wärmebrückenzuschlag"), &[surcharge_line(cx)])?);
    let airtight: Vec<String> = ["airtightnessN50", "hasMechanicalVentilation"].iter().map(|path| (*path).to_owned()).collect();
    let mut airtightness = SignatureGroup { key: format!("{body_key}.airtightness"), title: cx.say("Airtightness (DIN 4108-7)", "Luftdichtheit (DIN 4108-7)"), rows: signature_field_rows(body_key, &sig, &airtight)? };
    if let Some(check) = cx.check("din4108-7.n50") {
        airtightness.rows.insert(0, signature_table_row(format!("{body_key}.airtightness.verdict"), &check.title.resolve(&cx.locale), &[cx.check_line(check)])?);
    }
    let twin = |index: usize| {
        let bridge = &bridges[index];
        signature_table_row(format!("{body_key}.twin.{}", bridge.id), &bridge.id, &[format!("ψ {} W/(m·K)", cx.num(bridge.psi, 3)), format!("l {} m", cx.num(bridge.length_m, 1)), format!("ψ·l {} W/K", cx.num(bridge.psi * bridge.length_m, 2)), category_name(cx, &bridge.bb2_type)])
    };
    let sections = vec![
        verdict.into(),
        airtightness.into(),
        SignatureSection::overview(format!("{body_key}.twin"), cx.say(&format!("Table of the bridges ({})", bridges.len()), &format!("Tabelle der Wärmebrücken ({})", bridges.len())), bridges.len(), twin),
        SignatureSection::entries(sig, body_key, format!("{body_key}.bridges"), cx.say("Edit thermal bridges", "Wärmebrücken bearbeiten"), bridges.len(), Some(("thermalBridges".to_owned(), ("Add thermal bridge", "Wärmebrücke hinzufügen"))), |index| bridge_entry(cx, body_key, index, &bridges[index]).build(body_key, &sig)),
    ];
    render_signature_window(body_key, &cx.say("Thermal bridges ψ", "Wärmebrücken ψ"), &alternative(cx), sections, &[], cx.controller, windows, cx.locale)
}

fn switches_group(cx: &Cx<'_>, sig: &semio_s_plugin_norm_app_surface::SignatureContext<'_>, body_key: &str, paths: &[String]) -> UiAssemblyResult<SignatureGroup> {
    Ok(SignatureGroup { key: format!("{body_key}.switches"), title: cx.say("Surcharge ΔU_WB (Beiblatt 2)", "Zuschlag ΔU_WB (Beiblatt 2)"), rows: signature_field_rows(body_key, sig, paths)? })
}
