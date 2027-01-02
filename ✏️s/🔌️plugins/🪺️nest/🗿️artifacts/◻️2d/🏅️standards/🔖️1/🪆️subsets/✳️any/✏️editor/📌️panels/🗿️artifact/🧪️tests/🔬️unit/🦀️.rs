//! 🧪️ The artifact tree and the selection topology.

use super::*;
use semio_ui_locale::{Locale, Terminology};

#[test]
fn the_topology_names_every_part_stock_and_placed_copy() {
    let document = crate::examples::cabinet_panels::document();
    let topology = interaction_topology(&document);
    assert_eq!(topology.domains[DOMAIN].ordered.len(), document.parts.len() + document.stock.len() + document.placements.len() + waiting_copies(&document, &document.placements).count());
    assert_eq!((granularity("part:a"), granularity("stock:s"), granularity("copy:a#0")), ("part", "stock", "instance"));
}

#[test]
fn topology_uses_displayed_order_with_authored_stock_and_waiting_copies() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/displayed-topology.json")).unwrap();
    let mut document = Nest2dSnapshot::default();
    document.parts.push(crate::schema::snapshot::Nest2dPart { id: "a".into(), quantity: fixture["quantity"].as_u64().unwrap() as u32, ..Default::default() });
    document.stock.push(crate::schema::snapshot::Nest2dStock { id: "s".into(), quantity: 1, ..Default::default() });
    let row = |copy| Nest2dPlacement { part_id: "a".into(), stock_id: "s".into(), copy, ..Default::default() };
    let copies = |name: &str| fixture[name].as_array().unwrap().iter().map(|value| value.as_u64().unwrap() as u32).collect::<Vec<_>>();
    document.placements = copies("committed").into_iter().map(row).collect();
    document.waiting_reservations = copies("reserved").into_iter().map(|copy| Nest2dInstanceKey { part_id: "a".into(), copy }).collect();
    let preview = copies("preview").into_iter().map(row).collect::<Vec<_>>();
    let empty = std::collections::BTreeSet::new();
    let placements = crate::scene::preview_placements(&document, &preview, &empty, &empty);
    let topology = interaction_topology_with_placements(&document, &placements);
    let ids = topology.domains[DOMAIN].ordered.iter().map(|node| node.id.as_str()).collect::<Vec<_>>();
    assert_eq!(ids, serde_json::from_value::<Vec<String>>(fixture["topology"].clone()).unwrap());
}

#[test]
fn the_tree_renders_in_both_languages() {
    let _ui_arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    for locale in [Locale::En, Locale::De] {
        let tree = render(&crate::examples::cabinet_panels::document(), &ViewModel::new(locale, Terminology::Native)).expect("tree");
        semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::ComponentTree::new(tree)).expect("projects");
    }
}

#[test]
fn waiting_projection_matches_lazy_copy_order_and_bounds_large_catalogues() {
    let mut document = crate::examples::cabinet_panels::document();
    document.parts[0].quantity = 100_000;
    let expected: Vec<_> = waiting_copies(&document, &document.placements).collect();
    let projection = WaitingProjection::new(&document);
    assert_eq!(projection.len(), expected.len());
    for index in [0, 1, expected.len() / 2, expected.len() - 1] {
        assert_eq!(projection.get(index), expected.get(index).cloned());
    }
    assert_eq!(projection.get(expected.len()), None);
    let mut small = document.clone();
    small.parts[0].quantity = 50;
    let expected: Vec<_> = waiting_copies(&small, &small.placements).collect();
    let projection = WaitingProjection::new(&small);
    assert_eq!((0..projection.len()).map(|index| projection.get(index).unwrap()).collect::<Vec<_>>(), expected);
}


#[test]
fn linear_copy_rows_show_current_placement_and_authored_pin_in_both_languages() {
    use crate::inferences::linear::Nest2dLinearPlacement;
    let case: serde_json::Value = serde_json::from_str(include_str!("../../../../🧪️tests/🧫️fixtures/linear-tree-status.json")).unwrap();
    let key = |row: &serde_json::Value| Nest2dInstanceKey { part_id: row[0].as_str().unwrap().into(), copy: u32::try_from(row[1].as_u64().unwrap()).unwrap() };
    let result = Nest2dLinearResult {
        placements: case["placements"].as_array().unwrap().iter().map(|row| Nest2dLinearPlacement {
            instance: key(row), distance: row[2].as_f64().unwrap(), translation: [0.0, 0.0], angle: 0.0,
        }).collect(),
        unplaced: case["unplaced"].as_array().unwrap().iter().map(key).collect(),
    };
    for row in case["copies"].as_array().unwrap() {
        let Nest2dInstanceKey { part_id, copy } = key(row);
        let element = Nest2dLinearElement { part_id, copy, start: [0.0, 0.0], end: [2.0, 0.0], pinned_distance: row[2].as_bool().unwrap().then_some(1.0) };
        let states = linear_states(Some(&result), std::slice::from_ref(&element));
        for (locale, index) in [(Locale::En, 3), (Locale::De, 4)] {
            let (description, icon) = linear_copy_details(&element, &states, locale);
            assert_eq!(description, row[index].as_str().unwrap());
            assert_eq!(icon, row[5].as_str().unwrap());
        }
    }
}
