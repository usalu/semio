//! 🧪️ The replica facts equal the TypeScript twin: the fleet reading shaped by the doctor carries the oracle `backlog` facts of the shared fixture, and an empty store answers two empty lists.
//! @see ../../../../🚢️fleet-status/📥️readers/🧪️tests/🧫️fixtures/group-d.json

use super::*;

fn oracle() -> Json { Json::parse(include_str!("../../../🚢️fleet-status/📥️readers/🧪️tests/🧫️fixtures/group-d.json")).expect("fixture") }

#[test]
fn the_facts_equal_the_typescript_twin() {
    let expected = oracle().g("backlog").g("facts").clone();
    let reading = Json::obj().with("backlog", expected.clone()).with("sources", Json::Arr(vec![Json::obj().with("id", Json::str("backlog")).with("ok", Json::Bool(true))]));
    assert_eq!(facts_of(&reading).unwrap().pretty(), expected.pretty());
}

#[test]
fn nothing_over_answers_two_empty_lists() {
    assert_eq!(facts_of(&Json::obj()).unwrap().pretty(), Json::obj().with("over", Json::Arr(vec![])).with("toolOutput", Json::Arr(vec![])).pretty());
}

#[test]
fn a_failed_source_is_its_error() {
    let reading = Json::obj().with("sources", Json::Arr(vec![Json::obj().with("id", Json::str("backlog")).with("ok", Json::Bool(false)).with("error", Json::str("timed out"))]));
    assert_eq!(facts_of(&reading), Err("timed out".to_owned()));
}

#[test]
fn an_empty_store_reads_as_two_empty_lists() {
    let root = std::env::temp_dir().join(format!("dr-replica-{}", std::process::id()));
    std::fs::create_dir_all(root.join("v1").join("origins")).unwrap();
    let ctx = Ctx { root: root.clone(), cancelled: Arc::new(|| false), progress: Arc::new(|_| {}), images: Arc::new(crate::repo_cli::doctor::ports::Hdiutil) };
    let input = Input { known: vec![], deadline_ms: crate::repo_cli::session_store::now() + 20_000, requested: None };
    let Ok(Outcome::Sections(rows)) = read(&ctx, &input, &root) else { panic!("the empty store must read") };
    assert_eq!(Json::obj().with("over", rows[0].1.g("over").clone()).with("toolOutput", rows[0].1.g("toolOutput").clone()).pretty(), Json::obj().with("over", Json::Arr(vec![])).with("toolOutput", Json::Arr(vec![])).pretty());
    assert!(!rows[0].1.g("mesh").is_null());
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn the_mesh_facts_read_the_mesh_directory_the_roster_and_the_fresh_published_state() {
    let root = std::env::temp_dir().join(format!("dr-mesh-{}", std::process::id()));
    let (store, directory) = (root.join("store"), root.join("mesh"));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&directory).unwrap();
    let env_directory = directory.to_string_lossy().into_owned();
    let env = move |name: &str| (name == "SEMIO_FLEET_MESH_DIR").then(|| env_directory.clone());
    let now = 1_796_900_000_000u64;
    let empty = mesh_facts(&store, now, &env, "macos");
    assert_eq!(empty.g("provisioned").as_bool(), Some(false));
    assert!(empty.g("serveAgeSeconds").is_null() && empty.g("rosterAgeSeconds").is_null());
    let write = |path: std::path::PathBuf, text: String| { std::fs::create_dir_all(path.parent().unwrap()).unwrap(); std::fs::write(path, text).unwrap(); };
    write(directory.join("origin.json"), r#"{"version":1,"originId":"g1-a"}"#.into());
    write(directory.join("serve.json"), format!(r#"{{"atMs":{}}}"#, now - 5_000));
    let day = 86_400_000u64;
    write(directory.join("keys.json"), format!(r#"{{"version":1,"user":[{{"createdMs":{},"retiresMs":null}}],"host":[{{"createdMs":{},"retiresMs":null}},{{"createdMs":{},"retiresMs":{}}}]}}"#, now - 40 * day, now - day, now - 40 * day, now + day));
    write(store.join("v1/fleet/mesh/roster/g1-a.json"), format!(r#"{{"wallMs":{}}}"#, now - 7_200_000));
    write(store.join("v1/origins/g1-a/mesh.json"), format!(r#"{{"wallMs":{},"peers":{{"g1-b":{{"reachable":false}},"g1-c":{{"reachable":true}}}}}}"#, now - 60_000));
    let facts = mesh_facts(&store, now, &env, "macos");
    assert_eq!(facts.pretty(), Json::obj().with("provisioned", Json::Bool(true)).with("directory", Json::str(directory.to_string_lossy())).with("serveAgeSeconds", Json::Int(5)).with("rosterAgeSeconds", Json::Int(7200)).with("overdueKeys", Json::Int(1)).with("unreachable", Json::arr([Json::str("g1-b")])).pretty());
    let stale = mesh_facts(&store, now + 3_600_000, &env, "macos");
    assert_eq!(stale.g("unreachable").as_array().len(), 0);
    let home = |name: &str| (name == "HOME").then(|| "/h".to_owned());
    assert_eq!(mesh_directory(&home, "macos").unwrap(), std::path::PathBuf::from("/h/Library/Application Support/semio/fleet/mesh"));
    assert_eq!(mesh_directory(&home, "linux").unwrap(), std::path::PathBuf::from("/h/.local/share/semio/fleet/mesh"));
    let _ = std::fs::remove_dir_all(&root);
}
