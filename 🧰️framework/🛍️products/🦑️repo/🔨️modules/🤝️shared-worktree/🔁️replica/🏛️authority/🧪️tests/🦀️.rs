//! 🧪️ Plays the language-agnostic fixtures of the authority republish (also played by `🟦️.ts` and the Python oracle) and the drop directory.
//! @see ./🧫️fixtures/🔣️.json

use super::*;
use semio_framework_schema_validator::OwnedJsonSchemaValidator;

fn scratch(label: &str) -> PathBuf {
    static COUNTER: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let path = std::env::temp_dir().join(format!("authority-{label}-{}-{}", std::process::id(), COUNTER.fetch_add(1, std::sync::atomic::Ordering::Relaxed)));
    fs::create_dir_all(&path).unwrap();
    path
}

#[test]
fn the_verdict_gives_every_expectation_of_the_fixture() {
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    let mut root = ROOT.clone();
    root["$ref"] = json!("#/definitions/Fixture");
    OwnedJsonSchemaValidator::compile(&root.to_string()).unwrap().validate_json(&fixture.to_string()).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let file = match &case["file"] { Value::Null => File::Absent, Value::String(text) if text == "other" => File::Other, Value::String(text) => File::Sha(text), other => panic!("{other}") };
        assert_eq!(verdict(case["path"].as_str().unwrap(), case["sha256"].as_str().unwrap(), case["base"].as_str().unwrap(), file, case["head"].as_str()), case["expected"].as_str().unwrap(), "{case}");
    }
}

#[test]
fn the_restore_verdict_gives_every_expectation_of_the_held_release_fixture() {
    let fixture: Value = serde_json::from_str(include_str!("../../🧷️sidecars/🚑️healer/🩹️held-release/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    let cases = fixture["restoreCases"].as_array().unwrap();
    assert!(cases.iter().any(|case| case["expected"] == "republish"));
    for case in cases { assert_eq!(held_restore_verdict(case), case["expected"].as_str().unwrap(), "{case}"); }
}

#[test]
fn the_blind_verdict_gives_every_expectation_of_the_held_release_fixture() {
    let fixture: Value = serde_json::from_str(include_str!("../../🧷️sidecars/🚑️healer/🩹️held-release/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    let cases = fixture["blindCases"].as_array().unwrap();
    assert!(cases.iter().any(|case| case["expected"] == "republish"));
    for case in cases { assert_eq!(held_blind_verdict(case), case["expected"].as_str().unwrap(), "{case}"); }
}

fn request(index: usize, at_ms: u64) -> Request {
    Request { path: format!("d/{index}.txt"), sha256: format!("{:064x}", index + 1), base: format!("{:064x}", index + 1000), hlc: "0000000000001-000000-old".into(), origin: "old".into(), at_ms }
}

#[test]
fn the_drop_directory_hands_out_at_most_a_slice_per_interval_oldest_first_and_rewrites_the_rest() {
    let tree = scratch("drop");
    let now = 1_000_000_000_000u64;
    let per_turn = number("perTurn") as usize;
    let rows: Vec<Request> = (0..per_turn + 7).map(|index| request(index, now)).collect();
    assert!(write_batch(&tree, &rows).is_some());
    assert_eq!(pending(&tree), rows.len());
    let first = take(&tree, now, per_turn);
    assert_eq!((first.len(), first[0].path.as_str()), (per_turn, "d/0.txt"));
    assert!(take(&tree, now + 1, per_turn).is_empty());
    let second = take(&tree, now + number("intervalMilliseconds"), per_turn);
    assert_eq!(second.iter().map(|row| row.path.clone()).collect::<Vec<_>>(), (per_turn..per_turn + 7).map(|index| format!("d/{index}.txt")).collect::<Vec<_>>());
    assert_eq!(fs::read_dir(directory(&tree)).unwrap().count(), 0);
    write_batch(&tree, &[request(0, now - number("maximumAgeMilliseconds") - 1)]);
    assert!(take(&tree, now + 10 * number("intervalMilliseconds"), per_turn).is_empty());
}
