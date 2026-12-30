//! 🏠️ The room table: the rooms of the building in one scrolling list per comfort category I to IV, each room with its usage, floor area, occupants and verdict as a table row and the editable category, occupants and floor area, with insert and remove of rooms.
//!
//! 🔗️ DIN EN 16798-1 (Tabelle B.1, Kategorien I bis IV).

use crate::handcrafted::{verdict_rows, zone_path, Cx};
use super::room_name;
use semio_s_plugin_norm_app_surface::blocks::{add_row, group_row};
use semio_framework_value::DslValue;
use semio_plugin::{BuiltNode, TreeWindows, UiAssemblyResult};
use semio_s_artifact_norm_din16798_model::ZoneDocument;
use semio_s_artifact_norm_din16798_scene::{category_name, category_number};
use semio_s_plugin_norm_app_surface::{named_entries, render_signature_window, signature_entry, signature_field_rows, signature_remove_row, signature_table_row, ui_error, SignatureContext, SignatureGroup, SignatureSection};

/// ✏️ The fields of a room its entry edits.
const ROOM_FIELDS: [&str; 3] = ["comfortCategory", "occupants", "floorAreaM2"];

/// 📝️ The text alternative of the table: the rooms per category in words.
pub fn alternative(cx: &Cx<'_>) -> String {
    if cx.document.zones.is_empty() {
        return cx.say("The model has no room yet; add the first room.", "Das Modell hat noch keinen Raum; den ersten Raum hinzufügen.");
    }
    let parts: Vec<String> = (1..=4u8)
        .filter_map(|category| {
            let rooms: Vec<&ZoneDocument> = cx.document.zones.iter().filter(|zone| category_number(zone) == category).collect();
            let named = |index: usize| {
                let zone = rooms[index];
                format!("{} ({} m², {} {})", room_name(cx, zone), cx.num(zone.floor_area_m2, 0), zone.occupants, cx.say("persons", "Personen"))
            };
            (!rooms.is_empty()).then(|| format!("{} {}: {}", cx.say("Category", "Kategorie"), category_name(category), named_entries(rooms.len(), ", ", ("in the list below", "in der Liste unten"), cx.locale, named)))
        })
        .collect();
    let count = cx.document.zones.len();
    format!("{count} {}. {}", if count == 1 { cx.say("room", "Raum") } else { cx.say("rooms", "Räume") }, parts.join("; "))
}

/// 🗂️ The room `zone`, entry `index` of the document's list: its table row, its governing verification with remedies, its fields and the row that removes it; the followed room starts open.
fn room_entry(cx: &Cx<'_>, sig: &SignatureContext<'_>, base: &str, index: usize, zone: &ZoneDocument) -> UiAssemblyResult<BuiltNode> {
    let worst = cx.checks_of(zone).into_iter().next();
    let fields = 1 + usize::from(worst.is_some());
    let total = fields + ROOM_FIELDS.len() + usize::from(cx.controller.is_some());
    let followed = cx.zone().is_some_and(|followed| followed.id == zone.id);
    let title = format!("{} · {} m²", room_name(cx, zone), cx.num(zone.floor_area_m2, 0));
    signature_entry(sig.windows, &format!("{base}.room.{}", zone.id), title, followed, total, |slot| match (slot, worst) {
        (0, _) => signature_table_row(format!("{base}.twin.{}", zone.id), &room_name(cx, zone), &[format!("{} m²", cx.num(zone.floor_area_m2, 1)), format!("{} {}", zone.occupants, cx.say("persons", "Personen")), worst.map_or_else(|| cx.say("not verified", "nicht nachgewiesen"), |check| cx.check_line(check))]),
        (1, Some(check)) => group_row(format!("{base}.governing.{}", zone.id), cx.say("Governing verification", "Maßgebender Nachweis"), true, verdict_rows(cx, &format!("{base}.{}", zone.id), check)?),
        _ => match ROOM_FIELDS.get(slot - fields) {
            Some(field) => signature_field_rows(base, sig, &[zone_path(&zone.id, field)])?.pop(),
            None => signature_remove_row(base, sig, "zones", index, "Remove room", "Raum entfernen")?,
        }
        .ok_or_else(|| ui_error("ui.node.child")),
    })
}

/// 🪟️ The room table window: one scrolling list per comfort category with its rooms and the row that adds a room.
pub fn render(cx: &Cx<'_>, tree: &DslValue, body_key: &str, windows: &TreeWindows<'_>) -> UiAssemblyResult<BuiltNode> {
    let sig = cx.signature(tree, windows);
    let mut sections: Vec<SignatureSection<'_>> = Vec::new();
    for category in 1..=4u8 {
        let rooms: Vec<(usize, &ZoneDocument)> = cx.document.zones.iter().enumerate().filter(|(_, zone)| category_number(zone) == category).collect();
        let title = format!("{} {} – {} ({})", cx.say("Category", "Kategorie"), category_name(category), cx.expectation(category), rooms.len());
        sections.push(SignatureSection::listed(format!("{body_key}.category.{}", category_name(category)), title, rooms.len(), move |at| {
            let (index, zone) = rooms[at];
            room_entry(cx, &sig, body_key, index, zone)
        }));
    }
    sections.push(SignatureGroup { key: format!("{body_key}.actions"), title: cx.say("Rooms", "Räume"), rows: add_row(cx.controller, cx.locale, body_key, "zones", cx.document.zones.len(), "Add room", "Raum hinzufügen")?.into_iter().collect() }.into());
    render_signature_window(body_key, &cx.say("Rooms by comfort category", "Räume nach Komfortkategorie"), &alternative(cx), sections, &[], cx.controller, windows, cx.locale)
}
