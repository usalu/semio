//! 🧪️ Plays the pack membership cases of the TypeScript gate against the Rust gate.
//! @see ../../🧪️tests/🧫️fixtures/🧷️pack-membership.json

use super::*;
use serde_json::Value;

#[path = "🧬️freshened/🦀️.rs"]
mod freshened;

fn cases() -> Vec<Value> { serde_json::from_str::<Value>(include_str!("../../🧪️tests/🧫️fixtures/🧷️pack-membership.json")).unwrap()["cases"].as_array().unwrap().clone() }

fn grants(cases: &[Value], grant: &str) -> Vec<String> { cases.iter().filter(|row| row["grant"] == grant).map(|row| row["stem"].as_str().unwrap().to_owned()).collect() }

#[test]
fn a_pack_stays_local_unless_the_fleet_holds_it_or_its_publication_is_authorised() {
    let cases = cases();
    let authorisation = Authorisation { publish: grants(&cases, "publish"), retire: grants(&cases, "retire") };
    for row in &cases {
        let stem = row["stem"].as_str().unwrap();
        let held = row["mode"] == "put";
        let path = format!("{PACK_DIRECTORY}{stem}.{}", row["extension"].as_str().unwrap());
        let local = pack_local(&path, &|pack| held && pack == format!("{PACK_DIRECTORY}{stem}.pack"), &|| true, &authorisation);
        assert_eq!(local, row["local"].as_bool().unwrap(), "{}", row["name"]);
    }
}

#[test]
fn every_pack_is_shared_until_the_fleet_holds_a_pack() {
    assert!(!pack_local(".git/objects/pack/pack-1.pack", &|_| false, &|| false, &Authorisation::default()));
    assert!(pack_local(".git/objects/pack/multi-pack-index", &|_| true, &|| false, &Authorisation::default()));
    assert!(pack_local(".git/objects/info/commit-graph", &|_| true, &|| false, &Authorisation::default()));
    assert!(pack_local(".git/objects/pack/unknown.txt", &|_| true, &|| false, &Authorisation::default()));
    assert!(!pack_local(".git/objects/ab/cdef", &|_| false, &|| true, &Authorisation::default()));
}

#[test]
fn a_deletion_below_objects_needs_a_retire_grant() {
    let granted = Authorisation { publish: vec![], retire: vec!["pack-1".into()] };
    assert!(retire_allowed(".git/objects/pack/pack-1.pack", &granted));
    assert!(retire_allowed(".git/objects/pack/pack-1.idx", &granted));
    assert!(!retire_allowed(".git/objects/pack/pack-2.pack", &granted));
    assert!(!retire_allowed(".git/objects/ab/cdef", &granted));
    assert!(retire_allowed("a.txt", &Authorisation::default()));
}

#[test]
fn the_pack_names_split_into_stem_and_extension() {
    assert_eq!(pack_parts(".git/objects/pack/pack-1.idx"), Some(("pack-1".into(), "idx".into())));
    assert_eq!(pack_parts(".git/objects/pack/multi-pack-index"), Some(("multi-pack-index".into(), "multi-pack-index".into())));
    assert_eq!(pack_parts(".git/objects/pack/tmp_pack.pack"), None);
    assert_eq!(pack_parts(".git/objects/pack/.hidden.pack"), None);
    assert_eq!(pack_parts(".git/objects/pack/dir/x.pack"), None);
}

#[test]
fn the_authorisation_reads_the_semio_packs_file() {
    let root = std::env::temp_dir().join(format!("packgate-{}", std::process::id()));
    std::fs::create_dir_all(root.join(".git")).unwrap();
    assert_eq!(read_authorisation(&root), Authorisation::default());
    std::fs::write(root.join(".git").join("semio-packs.json"), r#"{"version":1,"publish":{"a":1},"retire":{"b":2}}"#).unwrap();
    assert_eq!(read_authorisation(&root), Authorisation { publish: vec!["a".into()], retire: vec!["b".into()] });
    let _ = std::fs::remove_dir_all(&root);
}
