use super::*;

const FIXTURE: &str = include_str!("../../🧪️tests/🧭️selection/🧫️fixtures/🔣️.json");
const BASE: &str = "🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🔌️backends";

fn oracle() -> Value {
    let mut at = std::env::current_dir().unwrap();
    while !at.join(BASE).exists() { assert!(at.pop(), "workspace root not found"); }
    let base = at.join(BASE);
    let output = std::process::Command::new("python3").args(["-I", &base.join("🧪️tests/🧭️selection/🐍️.py").to_string_lossy(), &base.join("🧬️schema/🔣️.json").to_string_lossy(), &base.join("🧪️tests/🧭️selection/🧫️fixtures/🔣️.json").to_string_lossy()]).output().expect("python3 is required by the independent oracle");
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    serde_json::from_slice(&output.stdout).unwrap()
}

fn selection(row: &Value) -> Selection {
    let text = |name: &str| row[name].as_str().map(str::to_owned);
    Selection { platform: text("platform"), backend: text("backend"), require: words(&row["require"]), prefer: row.get("prefer").map(words) }
}

#[test]
fn every_row_equals_the_authored_expectation_and_the_independent_oracle() {
    let (fixture, answers): (Value, Value) = (serde_json::from_str(FIXTURE).unwrap(), oracle());
    for row in fixture["rows"].as_array().unwrap() {
        let id = row["id"].as_str().unwrap();
        let result = select(&selection(&row["selection"]), &backends());
        let ours = match &result { Ok(backend) => backend.id.clone(), Err(refusal) => format!("!{}", refusal.key) };
        assert_eq!(answers[id].as_str().unwrap(), ours, "{id}");
        match (row["expect"].as_str(), row["refusal"].as_str()) {
            (Some(expect), None) => assert_eq!(result.unwrap().id, expect, "{id}"),
            (None, Some(key)) => {
                let refusal = result.unwrap_err();
                assert_eq!(refusal.key, key, "{id}");
                assert!(refusal.message.starts_with(fixture["refusalText"][key].as_str().unwrap()), "{id}: {}", refusal.message);
            }
            _ => unreachable!(),
        }
    }
}

#[test]
fn the_declarations_follow_the_schema() {
    let declared = backends();
    assert_eq!(declared.iter().map(|row| row.id.as_str()).collect::<Vec<_>>(), ["mounted-image", "directory-partition"]);
    assert_eq!(declared[0].backing_filename, "fixed.dmg");
    assert_eq!(environment(), ["SEMIO_NATIVE_STORAGE_BACKEND", "SEMIO_NATIVE_STORAGE_REQUIRE", "SEMIO_NATIVE_STORAGE_PREFER"]);
}
