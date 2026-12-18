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

const ENVIRONMENT: &str = include_str!("environment.json");
const ANCHORED: &str = include_str!("../../🧪️tests/🧭️selection/🧫️fixtures/anchored.json");

#[test]
fn every_environment_row_selects_the_authored_backend() {
    let names = environment();
    for row in serde_json::from_str::<Value>(ENVIRONMENT).unwrap().as_array().unwrap() {
        let source = |name: &str| row["environment"][name].as_str().map(OsString::from);
        let lookup = |variable: &str| names.iter().position(|name| name == variable).and_then(|index| source(["backend", "require", "prefer"][index]));
        let platform = platform_for_target(row["os"].as_str().unwrap()).unwrap_or("unknown");
        assert_eq!(select_environment(platform, &lookup).map(|backend| backend.id), row["expect"].as_str().map(str::to_owned), "{}", row["name"]);
    }
}

#[test]
fn every_anchored_row_equals_the_authored_expectation_of_the_neutral_fixture() {
    for row in serde_json::from_str::<Value>(ANCHORED).unwrap().as_array().unwrap() {
        let id = row["id"].as_str().unwrap();
        let ours = select_anchored(&selection(&row["selection"]), &words(&row["anchors"]), row["reuse"].as_bool().unwrap(), &backends()).ok().map(|backend| backend.id);
        assert_eq!(ours, row["expect"].as_str().map(str::to_owned), "{id}");
    }
}

fn scratch(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!("semio-anchors-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&path);
    std::fs::create_dir_all(&path).unwrap();
    path
}

#[test]
fn the_anchors_of_one_partition_decide_its_owner() {
    let partition = scratch("partition");
    assert_eq!(observe_anchors(&partition, "darwin"), Some(vec![]));
    assert_eq!(observe_anchors(&partition.join("absent"), "darwin"), Some(vec![]));
    let nothing = |_: &str| -> Option<OsString> { None };
    assert_eq!(select_anchored_environment("darwin", &nothing, &[]).map(|backend| backend.id).as_deref(), Some("mounted-image"));
    std::fs::write(partition.join("fixed.dir"), "x").unwrap();
    let anchors = observe_anchors(&partition, "darwin").unwrap();
    assert_eq!(anchors, ["directory-partition"]);
    assert_eq!(select_anchored_environment("darwin", &nothing, &anchors).map(|backend| backend.id).as_deref(), Some("directory-partition"));
    let forced = |name: &str| (name == environment()[0]).then(|| OsString::from("mounted-image"));
    assert_eq!(select_anchored_environment("darwin", &forced, &anchors), None);
    std::fs::write(partition.join("fixed.dmg"), "x").unwrap();
    assert_eq!(observe_anchors(&partition, "darwin"), Some(vec!["mounted-image".to_owned(), "directory-partition".to_owned()]));
    assert_eq!(observe_anchors(&partition, "linux"), Some(vec!["directory-partition".to_owned()]));
    std::fs::remove_file(partition.join("fixed.dmg")).unwrap();
    std::fs::remove_file(partition.join("fixed.dir")).unwrap();
    std::fs::create_dir(partition.join("fixed.dir")).unwrap();
    assert_eq!(observe_anchors(&partition, "darwin"), None);
    let _ = std::fs::remove_dir_all(&partition);
}
