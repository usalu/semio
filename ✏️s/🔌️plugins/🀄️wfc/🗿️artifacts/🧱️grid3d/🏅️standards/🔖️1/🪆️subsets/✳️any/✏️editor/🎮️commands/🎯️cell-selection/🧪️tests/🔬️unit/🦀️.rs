//! 🔬️ Cell-set expansion against the shared fixture, and the batch laws of the by-hand actions.

use super::*;
use crate::schema::snapshot::Grid3dAxis;

fn fixture() -> serde_json::Value {
    serde_json::from_str(semio_framework_test_fixtures::fixture_text!("../../🎮️commands/🎯️cell-selection/🧪️tests/🧫️fixtures/🔣️.json")).unwrap()
}

fn grid() -> Grid3dSnapshot {
    Grid3dSnapshot { width: 3, height: 2, depth: 2, periodic_x: true, ..crate::examples::blocks::snapshot() }
}

#[test]
fn every_fixture_row_expands_to_its_cell_set() {
    let snapshot = grid();
    for row in fixture()["layers"].as_array().unwrap() {
        let texts = |key: &str| row[key].as_array().unwrap().iter().map(|value| value.as_str().unwrap().to_string()).collect::<Vec<_>>();
        let shown: Vec<u32> = row["shown"].as_array().unwrap().iter().map(|value| value.as_u64().unwrap() as u32).collect();
        let layers = Layers { x: shown[0], y: shown[1], z: shown[2], ghost: false };
        let axis = match row["axis"].as_str().unwrap() {
            "x" => Grid3dAxis::X,
            "y" => Grid3dAxis::Y,
            _ => Grid3dAxis::Z,
        };
        let anchors = cells_of(&snapshot, &texts("anchors"), Layers::default());
        let got = match row["kind"].as_str().unwrap() {
            "layer" => layer_cells(&snapshot, axis, &anchors, layers),
            "column" => column_cells(&snapshot, axis, &anchors, layers),
            "neighbours" => neighbour_cells(&snapshot, &anchors, layers),
            _ => cells_of(&snapshot, &texts("anchors"), layers),
        };
        assert_eq!(ids(&got), texts("expect"), "{}", row["name"]);
    }
}

#[test]
fn a_pin_batch_keeps_the_restriction_refuses_an_excluded_tile_and_leaves_masked_cells_alone() {
    let mut snapshot = crate::examples::blocks::snapshot();
    let cell = (0, 1, 0);
    let (tile, other) = (snapshot.tiles[0].id.clone(), snapshot.tiles[1].id.clone());
    for mutation in restrict_batch(&snapshot, &[cell], std::slice::from_ref(&tile)).expect("nothing is pinned") {
        snapshot = vcs::apply_mutation(&snapshot, &mutation).expect("restriction applies").0;
    }
    let masked = snapshot.masked.first().map(|cell| (cell.x, cell.y, cell.z)).expect("blocks masks one cell");
    assert_eq!(pin_batch(&snapshot, &[cell, (1, 1, 0), masked], &other), Err(1), "one excluded cell refuses the whole edit");
    let batch = pin_batch(&snapshot, &[cell, masked], &tile).expect("the allowed tile pins");
    assert_eq!(batch.len(), 1);
    for mutation in batch {
        snapshot = vcs::apply_mutation(&snapshot, &mutation).expect("pin applies").0;
    }
    assert_eq!(snapshot.restricted.len(), 1, "a pin leaves the restriction alone");
    assert_eq!(pin_batch(&snapshot, &[cell], &tile), Ok(Vec::new()), "pinning twice changes nothing");
    assert_eq!(release_batch(&snapshot, &[cell]).len(), 2);
}

#[test]
fn the_cell_codes_match_the_shared_fixture() {
    use crate::editor::grid3d::modes::edit::tools::fill::{code_width, pack_codes, unpack_codes};
    for row in fixture()["codes"].as_array().unwrap() {
        let codes: Vec<u32> = row["codes"].as_array().unwrap().iter().map(|value| value.as_u64().unwrap() as u32).collect();
        let (tiles, width) = (row["tiles"].as_u64().unwrap() as usize, row["width"].as_u64().unwrap() as u32);
        assert_eq!(code_width(tiles), width, "{}", row["name"]);
        assert_eq!(pack_codes(codes.iter().copied(), width), row["text"].as_str().unwrap(), "{}", row["name"]);
        assert_eq!(unpack_codes(row["text"].as_str().unwrap(), width, codes.len()), Some(codes), "{}", row["name"]);
    }
}

#[test]
fn a_cell_keeps_the_candidates_its_neighbours_still_support() {
    use crate::schema::scene_internals::volume::document_states;
    use crate::schema::snapshot::{Grid3dCell, Grid3dDirection, Grid3dPinnedCell, Grid3dRestrictedCell, Grid3dRule};
    let suite = fixture()["candidates"].clone();
    let names = |value: &serde_json::Value| value.as_array().unwrap().iter().map(|name| name.as_str().unwrap().to_string()).collect::<Vec<_>>();
    for case in suite["cases"].as_array().unwrap() {
        let mut snapshot = crate::examples::blocks::snapshot();
        (snapshot.width, snapshot.height, snapshot.depth) = (3, 1, 1);
        (snapshot.periodic_x, snapshot.periodic_y, snapshot.periodic_z) = (false, false, false);
        snapshot.tiles.truncate(3);
        for (tile, name) in snapshot.tiles.iter_mut().zip(names(&suite["tiles"])) {
            tile.id = name;
        }
        snapshot.rules = suite["rules"].as_array().unwrap().iter().enumerate().map(|(index, rule)| Grid3dRule { id: index.to_string(), tile_a_id: rule[0].as_str().unwrap().into(), tile_b_id: rule[1].as_str().unwrap().into(), direction: Grid3dDirection::Right, allowed: rule[2].as_bool().unwrap() }).collect();
        snapshot.pinned = case["pinned"].as_object().unwrap().iter().map(|(x, tile)| Grid3dPinnedCell { x: x.parse().unwrap(), y: 0, z: 0, tile_id: tile.as_str().unwrap().into() }).collect();
        snapshot.restricted = case["restricted"].as_object().unwrap().iter().map(|(x, tiles)| Grid3dRestrictedCell { x: x.parse().unwrap(), y: 0, z: 0, tile_ids: names(tiles) }).collect();
        snapshot.masked = case["masked"].as_array().unwrap().iter().map(|x| Grid3dCell { x: x.as_u64().unwrap() as u32, y: 0, z: 0 }).collect();
        let states = document_states(&snapshot);
        for (x, expected) in case["expect"].as_array().unwrap().iter().enumerate() {
            let got: Vec<String> = candidates(&snapshot, &states, (x as u32, 0, 0)).into_iter().map(|tile| snapshot.tiles[tile].id.clone()).collect();
            assert_eq!(got, names(expected), "{} cell {x}", case["name"]);
        }
    }
}

#[test]
fn every_fixture_step_moves_the_keyboard_cursor() {
    let snapshot = grid();
    for row in fixture()["steps"].as_array().unwrap() {
        let selected: Vec<String> = row["selected"].as_array().unwrap().iter().map(|value| value.as_str().unwrap().to_string()).collect();
        let shown: Vec<u32> = row["shown"].as_array().unwrap().iter().map(|value| value.as_u64().unwrap() as u32).collect();
        let layers = Layers { x: shown[0], y: shown[1], z: shown[2], ghost: false };
        let got = step(&snapshot, &selected, row["direction"].as_u64().unwrap() as usize, row["extend"].as_bool().unwrap(), layers);
        let expected: Vec<&str> = row["expect"].as_array().unwrap().iter().map(|value| value.as_str().unwrap()).collect();
        assert_eq!(ids(&got), expected, "{}", row["name"]);
    }
}
