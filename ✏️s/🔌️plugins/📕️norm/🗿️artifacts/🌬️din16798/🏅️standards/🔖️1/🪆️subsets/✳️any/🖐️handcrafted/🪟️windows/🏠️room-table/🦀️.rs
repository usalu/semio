//! 🏠️ The room table: the rooms of the building in one section per comfort category I to IV, each room with its usage, floor area, occupants and verdict as a table row and the editable category, occupants and floor area, with insert and remove of rooms.
//!
//! 🔗️ DIN EN 16798-1 (Tabelle B.1, Kategorien I bis IV).

use crate::handcrafted::{verdict_rows, zone_path, Cx};
use super::room_name;
use semio_s_plugin_norm_app_surface::blocks::{add_row, group_row};
use semio_framework_value::DslValue;
use semio_plugin::{BuiltNode, TreeWindows, UiAssemblyResult};
use semio_s_artifact_norm_din16798_model::ZoneDocument;
use semio_s_artifact_norm_din16798_scene::{category_name, category_number};
use semio_s_plugin_norm_app_surface::{render_signature_window, signature_field_rows, signature_remove_row, signature_table_row, SignatureGroup};

/// 🔢️ The rooms shown as editable groups; the outliner lists every room.
pub const ZONE_ROWS: usize = 12;

/// 📝️ The text alternative of the table: the rooms per category in words.
pub fn alternative(cx: &Cx<'_>) -> String {
    if cx.document.zones.is_empty() {
        return cx.say("The model has no room yet; add the first room.", "Das Modell hat noch keinen Raum; den ersten Raum hinzufügen.");
    }
    let parts: Vec<String> = (1..=4u8)
        .filter_map(|category| {
            let rooms: Vec<String> = cx.document.zones.iter().filter(|zone| category_number(zone) == category).map(|zone| format!("{} ({} m², {} {})", room_name(cx, zone), cx.num(zone.floor_area_m2, 0), zone.occupants, cx.say("persons", "Personen"))).collect();
            (!rooms.is_empty()).then(|| format!("{} {}: {}", cx.say("Category", "Kategorie"), category_name(category), rooms.join(", ")))
        })
        .collect();
    format!("{} {}. {}", cx.document.zones.len(), cx.say("rooms", "Räume"), parts.join("; "))
}

fn room_group(cx: &Cx<'_>, sig: &semio_s_plugin_norm_app_surface::SignatureContext<'_>, base: &str, index: usize, zone: &ZoneDocument) -> UiAssemblyResult<BuiltNode> {
    let paths: Vec<String> = ["comfortCategory", "occupants", "floorAreaM2"].iter().map(|field| zone_path(&zone.id, field)).collect();
    let worst = cx.checks_of(zone, 1).into_iter().next();
    let mut rows = vec![signature_table_row(format!("{base}.twin.{}", zone.id), &room_name(cx, zone), &[format!("{} m²", cx.num(zone.floor_area_m2, 1)), format!("{} {}", zone.occupants, cx.say("persons", "Personen")), worst.map_or_else(|| cx.say("not verified", "nicht nachgewiesen"), |check| cx.check_line(check))])?];
    if let Some(check) = worst {
        rows.extend(verdict_rows(cx, &format!("{base}.{}", zone.id), check)?);
    }
    rows.extend(signature_field_rows(base, sig, &paths)?);
    rows.extend(signature_remove_row(base, sig, "zones", index, "Remove room", "Raum entfernen")?);
    group_row(format!("{base}.room.{}", zone.id), format!("{} · {} m²", room_name(cx, zone), cx.num(zone.floor_area_m2, 0)), false, rows)
}

/// 🪟️ The room table window: one section per comfort category with its rooms and the row that adds a room.
pub fn render(cx: &Cx<'_>, tree: &DslValue, body_key: &str, windows: &TreeWindows<'_>) -> UiAssemblyResult<BuiltNode> {
    let sig = cx.signature(tree);
    let mut groups = Vec::new();
    let mut shown = 0;
    for category in 1..=4u8 {
        let mut rows = Vec::new();
        let mut count = 0;
        for (index, zone) in cx.document.zones.iter().enumerate().filter(|(_, zone)| category_number(zone) == category) {
            count += 1;
            if shown < ZONE_ROWS {
                rows.push(room_group(cx, &sig, body_key, index, zone)?);
                shown += 1;
            }
        }
        let title = format!("{} {} – {} ({count})", cx.say("Category", "Kategorie"), category_name(category), cx.expectation(category));
        groups.push(SignatureGroup { key: format!("{body_key}.category.{}", category_name(category)), title, rows });
    }
    groups.push(SignatureGroup { key: format!("{body_key}.actions"), title: cx.say("Rooms", "Räume"), rows: add_row(cx.controller, cx.locale, body_key, "zones", cx.document.zones.len(), "Add room", "Raum hinzufügen")?.into_iter().collect() });
    render_signature_window(body_key, &cx.say("Rooms by comfort category", "Räume nach Komfortkategorie"), &alternative(cx), groups, &[], cx.controller, windows, cx.locale)
}
