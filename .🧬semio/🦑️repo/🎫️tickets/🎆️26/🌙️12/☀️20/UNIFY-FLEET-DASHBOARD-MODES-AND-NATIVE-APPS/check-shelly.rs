#[path = "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🎛️console/shelly.rs"]
mod shelly;

fn now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis() as u64
}

fn main() {
    let machine: serde_json::Value = serde_json::from_slice(&std::fs::read(".cache/f/machine.json").unwrap()).unwrap();
    let rows = shelly::telemetry(&std::path::Path::new(machine["storeRoot"].as_str().unwrap()).join("v1"));
    assert!(!rows.is_empty());
    let readings = rows.iter().filter(|row| row["watts"].is_number()).count();
    let fresh = rows.iter().filter(|row| row["fresh"] == true).count();
    let declared = rows.iter().filter(|row| row["binding"] == "declared").count();
    let inferred = rows.iter().filter(|row| row["binding"] == "inferred").count();
    println!("outlets: {}, readings: {readings}, fresh: {fresh}, declared: {declared}, inferred: {inferred}", rows.len());
}
