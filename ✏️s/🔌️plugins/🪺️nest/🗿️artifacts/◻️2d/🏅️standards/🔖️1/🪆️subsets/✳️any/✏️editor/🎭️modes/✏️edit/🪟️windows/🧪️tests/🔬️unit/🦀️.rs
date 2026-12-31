//! 🧪️ Table rows and surfaces in both languages.

use super::*;
use crate::Nest2dSnapshot;
use semio_ui_locale::Locale;

fn document() -> Nest2dSnapshot {
    crate::examples::cabinet_panels::document()
}

#[test]
fn every_list_window_renders_in_both_languages() {
    let document = document();
    for locale in [Locale::En, Locale::De] {
        assert_eq!(parts::rows(&document, locale).len(), document.parts.len());
        assert_eq!(stock::rows(&document).len(), document.stock.len());
        for tree in [parts::render(&document, locale), stock::render(&document, locale), report::render(&document, locale)] {
            let tree = semio_plugin::ComponentTree::new(tree.expect("table surface"));
            semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(tree).expect("projects");
        }
    }
    let english = crate::scene::tables::report_rows(&document, Locale::En);
    let german = crate::scene::tables::report_rows(&document, Locale::De);
    assert_eq!(english.len(), german.len());
    assert_ne!(english[0].1[0], german[0].1[0]);
}

#[test]
fn part_inventory_shows_authored_area_for_curves_and_holes() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/planar-inventory-area.json")).unwrap();
    let mut document = document();
    document.parts.truncate(1);
    for row in fixture.as_array().unwrap() {
        let part = &mut document.parts[0];
        part.outline = semio_framework_pack_json::from_json_str(&row["outline"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        part.holes = semio_framework_pack_json::from_json_str(&row["holes"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        assert_eq!(parts::rows(&document, Locale::En)[0].1[3], row["area"].to_string());
    }
}

#[test]
fn only_parts_with_unplaced_copies_can_be_dragged() {
    let mut document = document();
    document.placements.clear();
    let id = format!("part:{}", document.parts[0].id);
    assert!(parts::drag_payload(&document, &id).is_some());
    assert!(parts::drag_payload(&document, "stock:x").is_none());
    document.parts.iter_mut().for_each(|part| part.quantity = 0);
    assert!(parts::drag_payload(&document, &id).is_none());
}

#[test]
fn live_inventory_tracks_preview_and_current_quantities() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️live-inventory.json")).unwrap();
    let mut document = document();
    let quantity = |row: &serde_json::Value| row[1].as_u64().unwrap() as u32;
    document.parts = fixture["parts"].as_array().unwrap().iter().map(|row| {
        let mut part = document.parts[0].clone();
        part.id = row[0].as_str().unwrap().into();
        part.quantity = quantity(row);
        part
    }).collect();
    document.stock = fixture["stock"].as_array().unwrap().iter().map(|row| {
        let mut stock = document.stock[0].clone();
        stock.id = row[0].as_str().unwrap().into();
        stock.quantity = quantity(row);
        stock
    }).collect();
    let placements = |key: &str| fixture[key].as_array().unwrap().iter().map(|row| crate::schema::snapshot::Nest2dPlacement {
        part_id: row[0].as_str().unwrap().into(),
        copy: quantity(row),
        stock_id: row[2].as_str().unwrap().into(),
        stock_copy: row[3].as_u64().unwrap() as u32,
        ..Default::default()
    }).collect::<Vec<_>>();
    document.placements = placements("base");
    let preview = placements("preview");
    let parts = parts::live_rows(&document, &preview, Locale::En);
    let stock = stock::live_rows(&document, &preview);
    for ((id, cells), part) in parts.iter().zip(&document.parts) {
        let placed = fixture["placed"][part.id.as_str()].as_u64().unwrap();
        assert_eq!(cells[2], format!("{placed}/{}", part.quantity));
        assert_eq!(parts::drag_payload(&document, id).is_some(), fixture["manual"].as_array().unwrap().iter().any(|entry| entry.as_str() == Some(part.id.as_str())));
    }
    for ((_, cells), piece) in stock.iter().zip(&document.stock) {
        let used = fixture["used"][piece.id.as_str()].as_u64().unwrap();
        assert_eq!(cells[2], format!("{used}/{}", piece.quantity));
    }
}

#[test]
fn report_uses_the_active_solver_and_retains_saved_report_when_idle() {
    let source = include_str!("../🧫️fixtures/🔣️live-report.json");
    let fixture: serde_json::Value = serde_json::from_str(source).unwrap();
    let mut document = document();
    let run = semio_framework_pack_json::from_json_str(&fixture["runtime"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let check = |rows: &[(String, Vec<String>)], expected: &serde_json::Value| {
        for (id, value) in expected.as_object().unwrap() {
            assert_eq!(rows.iter().find(|row| row.0 == *id).map(|row| row.1[1].as_str()), value.as_str());
        }
    };
    let rows = report::live_rows(&document, &run, Locale::En);
    check(&rows, &fixture["expected"]);
    assert!(rows.iter().all(|row| row.0 != "cut-length"));
    assert!(crate::scene::tables::report_rows(&document, Locale::En).iter().any(|row| row.0 == "cut-length"));
    document.rules.linear = Some(semio_framework_pack_json::from_json_str(&fixture["linear"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap());
    check(&crate::scene::tables::report_rows(&document, Locale::En), &fixture["linearExpected"]);
}

#[test]
fn live_drag_availability_matches_visible_and_pinned_rows() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/live-waiting-drag.json")).unwrap();
    let mut document = document();
    document.parts.truncate(1);
    document.parts[0].id = fixture["part"].as_str().unwrap().into();
    document.parts[0].quantity = fixture["quantity"].as_u64().unwrap() as u32;
    document.stock.truncate(1);
    document.stock[0].id = fixture["stocks"][0].as_str().unwrap().into();
    document.stock[0].quantity = 1;
    let mut other = document.stock[0].clone();
    other.id = fixture["stocks"][1].as_str().unwrap().into();
    document.stock.push(other);
    let pinned = crate::schema::snapshot::Nest2dPlacement { part_id: document.parts[0].id.clone(), copy: fixture["pinnedCopy"].as_u64().unwrap() as u32, stock_id: document.stock[0].id.clone(), stock_copy: 0, pinned: true, ..Default::default() };
    document.placements = vec![pinned.clone()];
    let mut stale = pinned.clone(); stale.stock_id = document.stock[1].id.clone();
    let mut placed = stale.clone(); placed.copy = fixture["waitingCopy"].as_u64().unwrap() as u32; placed.pinned = false;
    let preview = vec![stale.clone(), placed.clone()];
    let full = inventory::project(&document, &preview);
    assert!(!full.manual.contains(document.parts[0].id.as_str()));
    assert_eq!(full.placed.get(document.parts[0].id.as_str()), Some(&2));
    assert_eq!(full.used.get(document.stock[0].id.as_str()), Some(&1));
    assert_eq!(full.used.get(document.stock[1].id.as_str()), Some(&1));
    let selection = vec![crate::scene::interaction::copy_id(&placed.part_id, placed.copy)];
    assert!(parts::selected_waiting(&document, &full, &selection).is_none());
    let waiting = inventory::project(&document, std::slice::from_ref(&stale));
    assert!(waiting.manual.contains(document.parts[0].id.as_str()));
    assert!(waiting.used.get(document.stock[1].id.as_str()).is_none());
    assert_eq!(parts::selected_waiting(&document, &waiting, &selection), Some(placed.key()));
    let displayed = crate::scene::with_preview(&document, &preview, &Default::default());
    assert_eq!(full.occupied.len(), displayed.placements.len());
}

#[test]
fn a_reserved_copy_ignores_stale_preview_and_requires_explicit_drag_selection() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../🧪️tests/🧫️fixtures/live-copy-pin.json")).unwrap();
    let mut document = document();
    let selected = vec![fixture["waiting"].as_str().unwrap().to_string()];
    let key = crate::operations::parse_instance(&selected[0]).unwrap();
    document.waiting_reservations.push(key.clone());
    let stale = crate::schema::snapshot::Nest2dPlacement { part_id: key.part_id.clone(), copy: key.copy, stock_id: document.stock[0].id.clone(), ..Default::default() };
    let preview = [stale];
    let inventory = inventory::project(&document, &preview);
    assert_eq!(inventory.placed.get(key.part_id.as_str()), Some(&2));
    assert!(!inventory.manual.contains(key.part_id.as_str()));
    let row = format!("part:{}", key.part_id);
    assert!(parts::manual_payload(&inventory, &row, None).is_none());
    let exact = parts::selected_waiting(&document, &inventory, &selected).unwrap();
    let payload = parts::manual_payload(&inventory, &row, Some(&exact)).expect("explicit waiting copy");
    assert_eq!(payload["copy"].as_str(), fixture["waitingCopyOrdinal"].as_str());
}
