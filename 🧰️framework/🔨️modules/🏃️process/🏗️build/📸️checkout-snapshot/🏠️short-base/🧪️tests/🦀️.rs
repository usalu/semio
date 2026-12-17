//! 🧪 Neutral checkout placement exercised through the exact native selector.

use serde_json::Value;
use std::{io::Read, path::Path};

#[path = "../🦀️.rs"]
mod short_base;

#[test]
fn short_parent_matches_the_independent_path_oracle() {
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    let mut expected = String::new();
    std::io::stdin().read_to_string(&mut expected).unwrap();
    let expected: Value = serde_json::from_str(&expected).unwrap();
    let mut matched = 0;
    for (row, want) in fixture["cases"].as_array().unwrap().iter().zip(expected.as_array().unwrap()) {
        if (row["flavor"] == "win32") != cfg!(windows) { continue; }
        let root = Path::new(row["root"].as_str().unwrap());
        let home = Path::new(row["home"].as_str().unwrap());
        let chosen = row["environment"][short_base::override_name()].as_str().map(Path::new);
        let observed_home = chosen.is_none().then_some(home);
        let actual = short_base::select_parent(root, observed_home, chosen, |path| row["devices"][path.to_str()?].as_u64()).unwrap();
        assert_eq!(actual, Path::new(want["parent"].as_str().unwrap()), "{}", row["id"]);
        matched += 1;
    }
    assert_eq!(matched, if cfg!(windows) { 2 } else { 5 });
}
