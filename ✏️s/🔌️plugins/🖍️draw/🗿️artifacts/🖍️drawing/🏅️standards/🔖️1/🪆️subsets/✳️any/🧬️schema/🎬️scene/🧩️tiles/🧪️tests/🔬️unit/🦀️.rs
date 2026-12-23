use super::*;
use semio_framework_test_fixtures::fixture_text;

fn items(value: &serde_json::Value) -> Vec<TileItem> {
    value.as_array().unwrap().iter().map(|item| TileItem { bounds: serde_json::from_value(item["bounds"].clone()).unwrap(), key: item["key"].as_u64().unwrap() }).collect()
}

fn run(schedule: &mut TileSchedule, items: &[TileItem], budget: usize) -> Vec<Tile> {
    let mut tiles = Vec::new();
    loop {
        match schedule.step(items, budget) {
            TileStep::Working => {}
            TileStep::Tile(tile) => tiles.push(tile),
            TileStep::Done => return tiles,
        }
    }
}

#[test]
fn schedules_match_the_shared_cases() {
    let rows: serde_json::Value = serde_json::from_str(fixture_text!("../../../../🧪️tests/🧫️fixtures/🎬️scene/🧩️tiles/🔣️.json")).unwrap();
    for row in rows.as_array().unwrap() {
        let (size, viewport, budget) = (row["size"].as_f64().unwrap(), serde_json::from_value::<[f64; 4]>(row["viewport"].clone()).unwrap(), row["budget"].as_u64().unwrap() as usize);
        let previous = run(&mut TileSchedule::new(size, viewport, BTreeMap::new()), &items(&row["previous"]), budget).into_iter().map(|tile| (tile.at, tile.key)).collect();
        let mut schedule = TileSchedule::new(size, viewport, previous);
        let tiles: Vec<serde_json::Value> = run(&mut schedule, &items(&row["items"]), budget).into_iter().map(|tile| serde_json::json!({ "at": tile.at, "members": tile.members, "visible": tile.visible, "reused": tile.reused })).collect();
        assert_eq!(serde_json::Value::Array(tiles), row["tiles"], "{}", row["name"]);
        assert_eq!(serde_json::json!(schedule.dropped()), row["dropped"], "{}", row["name"]);
    }
}

#[test]
fn every_one_of_10000_nodes_is_painted_once_and_the_visible_tiles_come_first() {
    let items: Vec<TileItem> = (0..10_000).map(|at| TileItem { bounds: [(at % 100) as f64 * 100.0 + 10.0, (at / 100) as f64 * 100.0 + 10.0, (at % 100) as f64 * 100.0 + 90.0, (at / 100) as f64 * 100.0 + 90.0], key: at as u64 }).collect();
    let tiles = run(&mut TileSchedule::new(1000.0, [0.0, 0.0, 2000.0, 1000.0], BTreeMap::new()), &items, 512);
    assert_eq!(tiles.len(), 100);
    assert_eq!(tiles.iter().map(|tile| tile.members.len()).sum::<usize>(), 10_000);
    assert!(tiles[..2].iter().all(|tile| tile.visible) && tiles[2..].iter().all(|tile| !tile.visible));
}
