//! 🔬️ Scene projection laws — one instance per cell, one mesh per distinct look, and a cell's world
//! box is exactly the non-uniform offsets its own document declares.

use crate::{schema::snapshot::Grid3dSnapshot, schema::snapshot::Grid3dTile, schema::snapshot::Grid3dTileMedia};
use crate::standards::v1::subsets::any::io::text::inferences::scene_projection::*;
use semio_framework_pack_json as json;

use crate::standards::v1::subsets::any::schema::scene_internals::*;
use crate::standards::v1::subsets::any::schema::scene_internals::volume::{document_states, volume, Layers, Marks};
use crate::schema::inferences::Grid3dAssignment;

fn document() -> Grid3dSnapshot {
    crate::examples::blocks::snapshot()
}

fn row(x: u32, y: u32, z: u32, tile: &str) -> Grid3dAssignment {
    Grid3dAssignment { x, y, z, tile_id: tile.to_string() }
}

fn array_len(json_text: &str) -> usize {
    json::parse(json_text, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("payload is json").as_array().expect("payload is an array").len()
}

#[test]
fn a_cell_sits_at_the_cumulative_offsets_of_its_own_axes() {
    let snapshot = document();
    assert_eq!(cell_origin(&snapshot, 0, 0, 0), [0.0, 0.0, 0.0]);
    assert_eq!(cell_origin(&snapshot, 2, 1, 3), [3.0, 3.0, 3.0]);
    assert_eq!(cell_extent(&snapshot, 2, 1, 3), [2.0, 1.5, 2.0]);
    assert_eq!(grid_extent(&snapshot), [6.0, 5.0, 6.0]);
}

fn drawn(snapshot: &Grid3dSnapshot, layers: Layers, marks: &Marks) -> (String, String) {
    volume_json(&volume(snapshot, &document_states(snapshot), layers, marks))
}

#[test]
fn the_stacking_axis_stands_upright_and_authored_colours_reach_the_shader_as_linear_light() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🌐️world.json")).expect("fixture parses");
    let snapshot = document();
    let instances: serde_json::Value = serde_json::from_str(&drawn(&snapshot, Layers::default(), &Marks::default()).1).expect("instances parse");
    for case in fixture["cells"].as_array().expect("cells") {
        let record = instances.as_array().expect("records").iter().find(|record| record["id"] == case["id"]).expect("the cell is drawn");
        let numbers = |value: &serde_json::Value| value.as_array().expect("vector").iter().filter_map(serde_json::Value::as_f64).collect::<Vec<_>>();
        assert_eq!((numbers(&record["position"]), numbers(&record["scale"])), (numbers(&case["position"]), numbers(&case["scale"])), "{}", case["id"]);
    }
    for case in fixture["colours"].as_array().expect("colours") {
        let channel = |key: &str, at: usize| case[key][at].as_f64().expect("channel") as f32;
        let linear = linear_color([0, 1, 2, 3].map(|at| channel("authored", at) / 255.0));
        assert!((0..4).all(|at| (linear[at] - channel("linear", at)).abs() < 1e-4), "{}: {linear:?}", case["name"]);
    }
}

#[test]
fn the_volume_draws_exactly_one_instance_per_shown_cell() {
    let snapshot = document();
    let cells = (snapshot.width * snapshot.height * snapshot.depth) as usize;
    assert_eq!(array_len(&drawn(&snapshot, Layers::default(), &Marks::default()).1), cells);
    let layer = Layers { z: 1, ..Layers::default() };
    assert_eq!(array_len(&drawn(&snapshot, layer, &Marks::default()).1), (snapshot.width * snapshot.height) as usize);
    let ghosted = drawn(&snapshot, Layers { ghost: true, ..layer }, &Marks::default()).1;
    assert_eq!(array_len(&ghosted), cells, "ghosts keep the hidden cells in place");
    assert_eq!(ghosted.matches("\"disabled\":true").count(), cells - (snapshot.width * snapshot.height) as usize);
}

#[test]
fn the_volume_catalogue_holds_one_mesh_per_look_never_one_per_cell() {
    let snapshot = document();
    let meshes = array_len(&drawn(&snapshot, Layers::default(), &Marks::default()).0);
    assert!(meshes <= 4 && meshes < (snapshot.width * snapshot.height * snapshot.depth) as usize, "open, masked and pinned looks only: {meshes}");
}

#[test]
fn search_marks_and_states_change_shape_not_only_colour() {
    let snapshot = document();
    let marks = Marks { active: Some(0), wave: [1].into(), contradiction: Some(2), retracted: None, undone: [3].into() };
    let (meshes, instances) = drawn(&snapshot, Layers::default(), &marks);
    for suffix in ["|active", "|wave", "|undone", "contradiction"] {
        assert!(instances.contains(suffix) && meshes.contains(suffix), "{suffix} has its own mesh");
    }
}

#[test]
fn the_largest_grid_draws_every_cell() {
    let mut snapshot = document();
    (snapshot.width, snapshot.height, snapshot.depth) = (64, 64, 64);
    snapshot.cell_sizes_x = vec![1.0; 64];
    snapshot.cell_sizes_y = vec![1.0; 64];
    snapshot.cell_sizes_z = vec![1.0; 64];
    snapshot.pinned.clear();
    snapshot.masked.clear();
    snapshot.restricted.clear();
    let shown = volume(&snapshot, &document_states(&snapshot), Layers::default(), &Marks::default());
    assert_eq!(array_len(&volume_json(&shown).1), 64 * 64 * 64);
}

#[test]
fn the_preview_catalogue_holds_exactly_one_mesh_per_tile() {
    let snapshot = document();
    assert_eq!(array_len(&preview_meshes_json(&snapshot)), snapshot.tiles.len());
}

#[test]
fn a_preview_instance_is_emitted_only_for_a_cell_inside_the_grid() {
    let snapshot = document();
    let assignments = vec![row(0, 0, 0, "floor"), row(99, 0, 0, "wall")];
    assert_eq!(array_len(&preview_instances_json(&snapshot, &assignments)), 1);
}

#[test]
fn the_delta_names_only_what_moved_and_keeps_the_full_set_authoritative() {
    let snapshot = document();
    let previous = vec![row(0, 0, 0, "floor"), row(1, 0, 0, "wall")];
    let next = vec![row(0, 0, 0, "floor"), row(1, 0, 0, "roof")];
    let delta = json::parse(&preview_instances_delta_json(&snapshot, &previous, &next, 4), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("delta is json");
    assert_eq!(delta.get("base").and_then(json::Value::as_u64), Some(3));
    assert_eq!(delta.get("revision").and_then(json::Value::as_u64), Some(4));
    assert_eq!(delta.get("count").and_then(json::Value::as_u64), Some(2));
    assert_eq!(delta.get("changed").and_then(|value| value.as_array()).map(Vec::len), Some(1));
    assert_eq!(delta.get("removed").and_then(|value| value.as_array()).map(Vec::len), Some(0));
}

#[test]
fn a_mesh_child_tile_falls_back_to_a_placeholder_instead_of_failing_the_surface() {
    let tile = Grid3dTile { id: "child".into(), label: None, weight: 1.0, media: Grid3dTileMedia::MeshChild { child: crate::mesh_child_handle("mesh-a") } };
    let mesh = tile_mesh(&tile);
    assert_eq!(mesh.positions.len(), 24, "the placeholder is the unit box");
    assert_eq!(mesh.indices.len(), 36);
}
