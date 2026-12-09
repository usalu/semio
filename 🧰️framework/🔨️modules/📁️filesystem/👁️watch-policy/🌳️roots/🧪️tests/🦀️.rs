//! 🧪️ Plays the language-agnostic watch plan and acceptance vectors of the watch roots.
//! @see ./🧫️fixtures/🔣️.json

use super::*;
use serde_json::Value;

fn fixture() -> Value { serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap() }

fn layout_of(value: &Value) -> Layout {
    let names = |list: &Value| list.as_array().into_iter().flatten().map(|name| name.as_str().unwrap().to_owned()).collect::<Vec<_>>();
    Layout { excluded: names(&value["excluded"]), expanded: value["expanded"].as_object().into_iter().flatten().map(|(name, children)| (name.clone(), names(children))).collect(), nested: names(&value["nested"]) }
}

#[test]
fn plans_match_the_language_agnostic_vectors() {
    for row in fixture()["plans"].as_array().unwrap() {
        let entries: Vec<Entry> = row["entries"].as_array().unwrap().iter().map(|entry| Entry { name: entry["name"].as_str().unwrap().to_owned(), directory: entry["directory"].as_bool().unwrap() }).collect();
        let plan = plan_roots(&entries, &layout_of(&row["layout"]));
        let list = |value: &Value| value.as_array().unwrap().iter().map(|name| name.as_str().unwrap().to_owned()).collect::<Vec<_>>();
        assert_eq!((plan.shallow, plan.recursive), (list(&row["plan"]["shallow"]), list(&row["plan"]["recursive"])), "{}", row["name"]);
    }
}

#[test]
fn the_replica_layout_leaves_out_the_build_caches_and_expands_git() {
    let layout = layout("replica", BTreeMap::from([(".git".to_owned(), vec!["refs".to_owned(), "objects".to_owned()])]));
    for name in [".cache", "node_modules", "target", ".nx", "dist"] { assert!(layout.excluded.iter().any(|excluded| excluded == name), "{name}"); }
    assert!(!layout.excluded.iter().any(|excluded| excluded == ".git"));
}

#[test]
fn acceptance_matches_the_language_agnostic_vectors() {
    for row in fixture()["accepts"].as_array().unwrap() {
        let layout = layout_of(&row["layout"]);
        for (path, want) in row["paths"].as_object().unwrap() { assert_eq!(layout.accepts(path), want.as_bool().unwrap(), "{}: {path}", row["name"]); }
    }
}

#[test]
fn the_replica_layout_drops_nested_generated_folders_and_build_trees() {
    let layout = layout("replica", BTreeMap::new());
    for name in ["node_modules", "target", ".nx", ".cache", "dist"] { assert!(layout.nested.iter().any(|nested| nested == name), "{name}"); }
    assert!(!layout.accepts(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️08/T/🗑️generated/fe/t1.log"));
    assert!(!layout.accepts("🧰️framework/🔨️modules/pkg/node_modules/x/y.js"));
    assert!(layout.accepts("🧰️framework/🔨️modules/pkg/src/a.ts"));
    assert!(!layout.nested.iter().any(|nested| nested == "build"));
    for consumer in ["nx", "vite"] { assert!(super::super::nested_names(consumer).is_empty(), "{consumer}"); }
}
