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
        let device = |path: &Path| path.ancestors().find_map(|ancestor| row["devices"][ancestor.to_str()?].as_u64());
        let parent = short_base::select_parent(root, observed_home, chosen, device).unwrap();
        let base = short_base::select_snapshot_base(root, observed_home, chosen, device).unwrap();
        assert_eq!(parent, Path::new(want["parent"].as_str().unwrap()), "{}", row["id"]);
        assert_eq!(base, Path::new(want["base"].as_str().unwrap()), "{}", row["id"]);
        matched += 1;
    }
    assert_eq!(matched, if cfg!(windows) { 3 } else { 6 });
}

#[test]
fn observes_the_existing_parent_of_an_unmaterialized_path() {
    let root = std::env::current_dir().unwrap();
    let target = root.join("checkout-base-probe-never-created-a/b");
    let expected = short_base::nearest_device(&root).expect("physical test workspace device");
    assert_eq!(short_base::nearest_device(&target), Some(expected));
    let chosen = root.join(".cache");
    let expected = short_base::select_snapshot_base(&root, None, Some(&chosen), |_| panic!("override must skip device selection"));
    assert_eq!(short_base::checkout_snapshot_base(&root, None, Some(&chosen)), expected);
}
