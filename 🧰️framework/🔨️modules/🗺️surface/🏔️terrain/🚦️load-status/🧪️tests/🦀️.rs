use super::*;
use serde_json::Value;

fn fixture() -> Value {
    serde_json::from_str(include_str!("../../../../../🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗺️WorldTerrainLayer/🚦️load-status/🧪️tests/🔣️.json")).unwrap()
}

fn status(value: &Value) -> TerrainLoadStatus {
    let count = |key: &str| value[key].as_u64().unwrap() as usize;
    match value["kind"].as_str().unwrap() {
        "engine" => TerrainLoadStatus::Engine,
        "failed" => TerrainLoadStatus::Failed(match value["failure"].as_str().unwrap() {
            "data" => TerrainLoadFailure::Data,
            "engine" => TerrainLoadFailure::Engine,
            "grid" => TerrainLoadFailure::Grid,
            "source" => TerrainLoadFailure::Source,
            other => panic!("unknown failure {other}"),
        }),
        _ => TerrainLoadStatus::Tiles(TerrainTileCounts { total: count("total"), loaded: count("loaded"), failed: count("failed"), retrying: count("retrying"), stopped: value["stopped"].as_bool().unwrap(), pick: value["pick"].as_bool().unwrap(), stroke_limited: value["strokeLimited"].as_bool().unwrap_or_default() }),
    }
}

#[test]
fn every_status_reads_the_shared_english_and_german_texts_and_actions() {
    for row in fixture()["notices"].as_array().unwrap() {
        for locale in ["en", "de"] {
            let notice = terrain_load_notice(status(&row["status"]), locale);
            assert_eq!(notice.progress, row[locale]["progress"].as_str().unwrap(), "{row}");
            assert_eq!(notice.alert, row[locale]["alert"].as_str().unwrap(), "{row}");
            assert_eq!((notice.retry, notice.cancel), (row["retry"].as_bool().unwrap(), row["cancel"].as_bool().unwrap()), "{row}");
        }
    }
}
