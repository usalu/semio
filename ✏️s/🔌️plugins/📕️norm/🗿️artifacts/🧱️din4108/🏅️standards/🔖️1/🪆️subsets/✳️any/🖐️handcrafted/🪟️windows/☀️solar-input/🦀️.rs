//! ☀️ The solar input panel: the solar input value S of every thermal zone against the permissible value S_zul, the construction inputs of the followed zone (floor area, thermal heaviness, night ventilation) and its windows (area, g, F_C, orientation, inclination) with insert and remove of windows.
//!
//! 🔗️ DIN 4108-2 §8 (Sommerlicher Wärmeschutz), Tabelle 7 (Anforderungswerte).

use crate::handcrafted::Cx;
use semio_s_plugin_norm_app_surface::blocks::{add_row, group_row};
use semio_framework_value::DslValue;
use semio_plugin::{BuiltNode, TreeWindows, UiAssemblyResult};
use semio_s_artifact_norm_din4108_model::{ThermalZone, ZoneWindow};
use semio_s_plugin_norm_app_surface::{render_signature_window, signature_field_rows, signature_remove_row, signature_table_row, SignatureGroup};

/// 🔢️ The windows shown as editable groups; the outliner lists every window.
pub const WINDOW_ROWS: usize = 8;

/// 📐️ The path of a field of the zone `zone`.
pub fn zone_path(zone: &str, field: &str) -> String {
    format!("zones[id={zone}].{field}")
}

/// 📐️ The path of the window list of the zone `zone`.
pub fn windows_path(zone: &str) -> String {
    format!("zones[id={zone}].windows")
}

/// ☀️ The S line of a zone: S as it is, S_zul and the status of its verification.
pub fn s_line(cx: &Cx<'_>, zone: &ThermalZone) -> String {
    match cx.check(&format!("din4108-2.summer.{}", zone.id)) {
        Some(check) => format!("S = {} · S_zul = {} · {}", cx.num(check.computed.value, 3), cx.num(check.limit.value, 3), cx.check_line(check)),
        None => cx.say("not verified", "nicht nachgewiesen"),
    }
}

/// 📝️ The text alternative of the panel: every zone with its S, S_zul and verdict.
pub fn alternative(cx: &Cx<'_>) -> String {
    if cx.document.zones.is_empty() {
        return cx.say("The model has no thermal zone yet.", "Das Modell hat noch keine Zone.");
    }
    let zones: Vec<String> = cx.document.zones.iter().map(|zone| format!("{} {} m²: {}", zone.id, cx.num(zone.floor_area_m2, 0), s_line(cx, zone))).collect();
    format!("{} {}", cx.say("Solar input value S per zone against the permissible value:", "Sonneneintragskennwert S je Zone gegen den zulässigen Wert:"), zones.join("; "))
}

fn orientation_word(cx: &Cx<'_>, wire: &str) -> String {
    let (en, de) = match wire {
        "N" => ("North", "Nord"),
        "NE" => ("Northeast", "Nordost"),
        "E" => ("East", "Ost"),
        "SE" => ("Southeast", "Südost"),
        "S" => ("South", "Süd"),
        "SW" => ("Southwest", "Südwest"),
        "W" => ("West", "West"),
        "NW" => ("Northwest", "Nordwest"),
        _ => return wire.to_owned(),
    };
    cx.say(en, de)
}

fn window_group(cx: &Cx<'_>, sig: &semio_s_plugin_norm_app_surface::SignatureContext<'_>, base: &str, zone: &ThermalZone, index: usize, window: &ZoneWindow) -> UiAssemblyResult<BuiltNode> {
    let paths: Vec<String> = ["areaM2", "gValue", "shadingFc", "orientation", "inclinationDeg"].iter().map(|field| format!("zones[id={}].windows[id={}].{field}", zone.id, window.id)).collect();
    let mut rows = vec![signature_table_row(format!("{base}.twin.{}", window.id), &cx.say("Characteristic values", "Kennwerte"), &[format!("A {} m²", cx.num(window.area_m2, 1)), format!("g {}", cx.num(window.g_value, 2)), format!("F_C {}", cx.num(window.shading_fc, 2)), format!("{} {}", cx.say("orientation", "Orientierung"), orientation_word(cx, &window.orientation))])?];
    rows.extend(signature_field_rows(base, sig, &paths)?);
    rows.extend(signature_remove_row(base, sig, &windows_path(&zone.id), index, "Remove window", "Fenster entfernen")?);
    group_row(format!("{base}.window.{}", window.id), format!("{} · {} · {} m²", window.id, orientation_word(cx, &window.orientation), cx.num(window.area_m2, 1)), index == 0, rows)
}

/// 🪟️ The solar input window: the S overview of all zones and the inputs of the followed zone.
pub fn render(cx: &Cx<'_>, tree: &DslValue, body_key: &str, windows: &TreeWindows<'_>) -> UiAssemblyResult<BuiltNode> {
    let sig = cx.signature(tree);
    let overview = cx.document.zones.iter().map(|zone| signature_table_row(format!("{body_key}.zone.{}", zone.id), &format!("{} · {} m²", zone.id, cx.num(zone.floor_area_m2, 0)), &[s_line(cx, zone)])).collect::<UiAssemblyResult<Vec<_>>>()?;
    let climate: Vec<String> = vec!["climateZone".to_owned()];
    let mut groups = vec![
        SignatureGroup { key: format!("{body_key}.climate"), title: cx.say("Summer climate region (DIN 4108-2, figure 1)", "Sommerklimaregion (DIN 4108-2, Bild 1)"), rows: signature_field_rows(body_key, &sig, &climate)? },
        SignatureGroup { key: format!("{body_key}.zones"), title: cx.say(&format!("Thermal zones ({})", cx.document.zones.len()), &format!("Thermische Zonen ({})", cx.document.zones.len())), rows: overview },
    ];
    if let Some(zone) = cx.zone() {
        let paths: Vec<String> = ["floorAreaM2", "heaviness", "nightVentilation"].iter().map(|field| zone_path(&zone.id, field)).collect();
        groups.push(SignatureGroup { key: format!("{body_key}.construction"), title: cx.say(&format!("Construction of {}", zone.id), &format!("Bauweise von {}", zone.id)), rows: signature_field_rows(body_key, &sig, &paths)? });
        let mut rows = Vec::new();
        for (index, window) in zone.windows.iter().enumerate().take(WINDOW_ROWS) {
            rows.push(window_group(cx, &sig, body_key, zone, index, window)?);
        }
        rows.extend(add_row(cx.controller, cx.locale, body_key, &windows_path(&zone.id), zone.windows.len(), "Add window", "Fenster hinzufügen")?);
        groups.push(SignatureGroup { key: format!("{body_key}.windows"), title: cx.say(&format!("Windows of {} ({})", zone.id, zone.windows.len()), &format!("Fenster von {} ({})", zone.id, zone.windows.len())), rows });
    }
    render_signature_window(body_key, &cx.say("Solar input value S", "Sonneneintragskennwert S"), &alternative(cx), groups, &[], cx.controller, windows, cx.locale)
}
