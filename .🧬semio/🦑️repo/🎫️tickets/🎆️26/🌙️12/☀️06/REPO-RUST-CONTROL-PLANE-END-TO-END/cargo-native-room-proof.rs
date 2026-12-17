//! 🧪️ Runs the neutral room vectors against the native Cargo lane pool.
use semio_framework_repo_cargo_lanes as lanes;
use serde_json::{json, Value};

fn short(row: lanes::Shortage) -> Value {
    json!({"wantedBytes":row.wanted_bytes,"keptBytes":row.kept_bytes,"capacityBytes":row.capacity_bytes,
           "freeBytes":row.free_bytes,"reclaimableBytes":row.reclaimable_bytes,"growthBytes":row.growth_bytes})
}

fn main() {
    let path = std::env::args_os().nth(1).unwrap();
    let fixture: Value = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
    let bounds: lanes::PoolBounds = serde_json::from_value(fixture["bounds"].clone()).unwrap();
    let rows = fixture["room"].as_array().unwrap();
    for row in rows {
        let pool: Vec<_> = row["lanes"].as_array().unwrap().iter().map(|lane| lanes::PoolLane {
            id: lane["id"].as_str().unwrap().to_owned(),
            claimed: lane["claimed"].as_bool().unwrap_or(false),
            flavour: lane["flavour"].as_str().map(str::to_owned),
            bytes: lane["bytes"].as_u64(),
            written_bytes: lane["writtenBytes"].as_u64(),
            ..lanes::PoolLane::default()
        }).collect();
        let wanted = &row["need"];
        let requested: Vec<String> = serde_json::from_value(wanted["requested"].clone()).unwrap();
        let need = lanes::Need {
            requested: &requested,
            capacity_bytes: wanted["capacityBytes"].as_u64().unwrap(),
            flavour: wanted["flavour"].as_str(),
            wanted_bytes: wanted["wantedBytes"].as_u64().unwrap(),
            placing: wanted["placing"].as_bool().unwrap(),
            volume: wanted["volume"].as_array().map(|pair| (pair[0].as_u64().unwrap(), pair[1].as_u64().unwrap())),
            floor_bytes: wanted["floorBytes"].as_u64().unwrap(),
            host_free_bytes: wanted["hostFreeBytes"].as_u64(),
        };
        let observed = lanes::plan_room(&lanes::bounded_pool(&pool), &bounds, &need);
        assert_eq!(json!({"victims":observed.victims,"shortage":observed.shortage.map(short),
                   "waiting":observed.waiting.map(short),"cannotHold":observed.cannot_hold.map(|(need,high)|json!({"needBytes":need,"highBytes":high}))}),
                   row["expect"],"{}",row["name"]);
    }
    println!("Native Cargo lane room matched {} neutral cases",rows.len());
}
