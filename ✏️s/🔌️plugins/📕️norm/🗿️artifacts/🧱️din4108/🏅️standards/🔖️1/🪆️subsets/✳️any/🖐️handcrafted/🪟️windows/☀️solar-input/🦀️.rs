//! ☀️ The solar input panel: the solar input value S of every thermal zone against the permissible value S_zul, the construction inputs of the followed zone (floor area, thermal heaviness, night ventilation) and its windows (area, g, F_C, orientation, inclination) with insert and remove of windows.
//!
//! 🔗️ DIN 4108-2 §8 (Sommerlicher Wärmeschutz), Tabelle 7 (Anforderungswerte).

use crate::handcrafted::Cx;
use semio_framework_value::DslValue;
use semio_plugin::{BuiltNode, TreeWindows, UiAssemblyResult};
use semio_s_artifact_norm_din4108_model::{ThermalZone, ZoneWindow};
use semio_s_artifact_norm_din4108_scene::choices;
use semio_s_plugin_norm_app_surface::{named_entries, render_signature_window, signature_field_rows, signature_table_row, SignatureEntry, SignatureGroup, SignatureSection};

/// 📐️ The path of a field of the zone `zone`.
pub fn zone_path(zone: &str, field: &str) -> String {
    format!("zones[id={zone}].{field}")
}

/// 📐️ The path of the window list of the zone `zone`.
pub fn windows_path(zone: &str) -> String {
    format!("zones[id={zone}].windows")
}

/// ☀️ The S line of a zone: S as it is, S_zul or the note that none is recorded, and the status of its verification.
pub fn s_line(cx: &Cx<'_>, zone: &ThermalZone) -> String {
    match cx.check(&format!("din4108-2.summer.{}", zone.id)) {
        Some(check) => {
            let limit = if check.limit.value > 0.0 || check.rated_utilisation().is_some() { cx.num(check.limit.value, 3) } else { cx.say("not recorded", "nicht hinterlegt") };
            format!("S = {} · S_zul = {limit} · {}", cx.num(check.computed.value, 3), cx.check_line(check))
        }
        None => cx.say("not verified", "nicht nachgewiesen"),
    }
}

/// 📝️ The text alternative of the panel: the first zones with their S, S_zul and verdict, and how many more the list holds.
pub fn alternative(cx: &Cx<'_>) -> String {
    if cx.document.zones.is_empty() {
        return cx.say("The model has no thermal zone yet.", "Das Modell hat noch keine Zone.");
    }
    let zones = named_entries(cx.document.zones.len(), "; ", ("in the list below", "in der Liste unten"), cx.locale, |index| {
        let zone = &cx.document.zones[index];
        format!("{} {} m²: {}", zone.id, cx.num(zone.floor_area_m2, 0), s_line(cx, zone))
    });
    format!("{} {}", cx.say("Solar input value S per zone against the permissible value:", "Sonneneintragskennwert S je Zone gegen den zulässigen Wert:"), zones)
}

fn orientation_word(cx: &Cx<'_>, wire: &str) -> String {
    cx.label(choices::ORIENT, wire)
}

fn window_entry<'e>(cx: &Cx<'_>, base: &str, list: &'e str, index: usize, window: &ZoneWindow) -> SignatureEntry<'e> {
    SignatureEntry {
        id: format!("{base}.window.{}", window.id),
        title: format!("{} · {} · {} m²", window.id, orientation_word(cx, &window.orientation), cx.num(window.area_m2, 1)),
        open: index == 0,
        values: Some((
            format!("{base}.twin.{}", window.id),
            cx.say("Characteristic values", "Kennwerte"),
            vec![format!("A {} m²", cx.num(window.area_m2, 1)), format!("g {}", cx.num(window.g_value, 2)), format!("F_C {}", cx.num(window.shading_fc, 2)), format!("{} {}", cx.say("orientation", "Orientierung"), orientation_word(cx, &window.orientation))],
        )),
        paths: ["areaM2", "gValue", "shadingFc", "orientation", "inclinationDeg"].iter().map(|field| format!("{list}[id={}].{field}", window.id)).collect(),
        remove: Some((list, index, ("Remove window", "Fenster entfernen"))),
    }
}

/// 🪟️ The solar input window: the S overview of all zones and the inputs of the followed zone with every window of it.
pub fn render(cx: &Cx<'_>, tree: &DslValue, body_key: &str, windows: &TreeWindows<'_>) -> UiAssemblyResult<BuiltNode> {
    let sig = cx.signature(tree, windows);
    let zones = &cx.document.zones;
    let zone = cx.zone();
    let list = zone.map_or_else(String::new, |zone| windows_path(&zone.id));
    let climate: Vec<String> = vec!["climateZone".to_owned()];
    let mut sections = vec![
        SignatureGroup { key: format!("{body_key}.climate"), title: cx.say("Summer climate region (DIN 4108-2, figure 1)", "Sommerklimaregion (DIN 4108-2, Bild 1)"), rows: signature_field_rows(body_key, &sig, &climate)? }.into(),
        SignatureSection::overview(format!("{body_key}.zones"), cx.say(&format!("Thermal zones ({})", zones.len()), &format!("Thermische Zonen ({})", zones.len())), zones.len(), |index| {
            let zone = &zones[index];
            signature_table_row(format!("{body_key}.zone.{}", zone.id), &format!("{} · {} m²", zone.id, cx.num(zone.floor_area_m2, 0)), &[s_line(cx, zone)])
        }),
    ];
    if let Some(zone) = zone {
        let paths: Vec<String> = ["floorAreaM2", "heaviness", "nightVentilation"].iter().map(|field| zone_path(&zone.id, field)).collect();
        sections.push(SignatureGroup { key: format!("{body_key}.construction"), title: cx.say(&format!("Construction of {}", zone.id), &format!("Bauweise von {}", zone.id)), rows: signature_field_rows(body_key, &sig, &paths)? }.into());
        let title = cx.say(&format!("Windows of {} ({})", zone.id, zone.windows.len()), &format!("Fenster von {} ({})", zone.id, zone.windows.len()));
        let list = list.as_str();
        let row = move |index: usize| window_entry(cx, body_key, list, index, &zone.windows[index]).build(body_key, &sig);
        sections.push(SignatureSection::entries(sig, body_key, format!("{body_key}.windows"), title, zone.windows.len(), Some((list.to_owned(), ("Add window", "Fenster hinzufügen"))), row));
    }
    render_signature_window(body_key, &cx.say("Solar input value S", "Sonneneintragskennwert S"), &alternative(cx), sections, &[], cx.controller, windows, cx.locale)
}
