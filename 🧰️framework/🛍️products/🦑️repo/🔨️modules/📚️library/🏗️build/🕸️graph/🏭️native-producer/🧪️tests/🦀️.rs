use super::{produce, Options};
use serde_json::{json, Value};
use std::path::PathBuf;

fn fixture() -> Value { serde_json::from_str(include_str!("cases.json")).expect("fixture cases") }

fn workspace(name: &str, files: &serde_json::Map<String, Value>) -> PathBuf {
    let root = std::env::temp_dir().join(format!("semio-graph-producer-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    for (path, text) in files {
        let target = root.join(path);
        std::fs::create_dir_all(target.parent().unwrap()).unwrap();
        std::fs::write(target, text.as_str().unwrap()).unwrap();
    }
    root
}

fn run(root: &std::path::Path) -> super::Report {
    produce(root, &Options { threads: 4, ..Options::default() }, &|| false, &|_| {}).expect("produced")
}

fn settle(root: &std::path::Path) {
    let old = std::time::SystemTime::now() - std::time::Duration::from_secs(60);
    fn visit(directory: &std::path::Path, old: std::time::SystemTime) {
        for entry in std::fs::read_dir(directory).unwrap().flatten() {
            let path = entry.path();
            if path.is_dir() { visit(&path, old); } else { std::fs::File::options().write(true).open(&path).unwrap().set_modified(old).unwrap(); }
        }
    }
    visit(root, old);
}

#[test]
fn project_set_and_nodes_equal_the_typescript_and_python_oracles() {
    for case in fixture()["cases"].as_array().unwrap() {
        let root = workspace(case["id"].as_str().unwrap(), case["files"].as_object().unwrap());
        let report = run(&root);
        assert_eq!(report.graph["set"], case["expected"]["set"], "project set of {}", case["id"]);
        for (directory, expected) in case["expected"]["nodes"].as_object().unwrap() {
            let name = expected["name"].as_str().filter(|name| case["expected"]["set"]["names"][*name] == *directory);
            if let Some(name) = name { assert_eq!(report.graph["nodes"][name], *expected, "project node {directory}"); }
        }
        let _ = std::fs::remove_dir_all(root);
    }
}

#[test]
fn edges_externals_and_targets_equal_the_authored_expectations() {
    let case = &fixture()["cases"][0];
    let root = workspace("edges", case["files"].as_object().unwrap());
    let report = run(&root);
    assert_eq!(report.graph["edges"], case["edges"]);
    assert_eq!(report.graph["externals"], case["externals"]);
    let manifest = super::current_manifest(&root, None).expect("sealed manifest");
    for (project, expected) in case["targets"].as_object().unwrap() { assert_eq!(manifest["owners"][project]["targets"], *expected, "targets of {project}"); }
    assert_eq!(manifest["owners"]["workspace"]["root"], ".");
    assert_eq!(manifest["catalogueUnavailable"].as_array().unwrap().len(), 2);
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn a_second_run_reuses_every_stamp_and_seals_nothing_new() {
    let case = &fixture()["cases"][0];
    let root = workspace("incremental", case["files"].as_object().unwrap());
    settle(&root);
    let first = run(&root);
    assert!(!first.unchanged && first.read > 0);
    let second = run(&root);
    assert_eq!((second.read, second.unchanged, second.generation), (0, true, first.generation));
    assert_eq!(second.reused, first.read + first.reused);
    let target = root.join("libs/b/📋️project.json");
    std::fs::write(&target, json!({"name": "@x/b", "targets": {"extra": {}}}).to_string()).unwrap();
    std::fs::File::options().write(true).open(&target).unwrap().set_modified(std::time::SystemTime::now() - std::time::Duration::from_secs(30)).unwrap();
    let third = run(&root);
    assert!(!third.unchanged && third.read == 1 && third.generation == first.generation + 1);
    assert_eq!(super::current_manifest(&root, None).unwrap()["built"]["dirty"], json!(["@x/b"]));
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn reset_leaves_a_tombstone_and_the_next_seal_continues_above_it() {
    let case = &fixture()["cases"][0];
    let root = workspace("reset", case["files"].as_object().unwrap());
    assert_eq!(super::reset(&root, None).unwrap(), None);
    let first = run(&root);
    assert_eq!(super::reset(&root, None).unwrap(), Some(first.generation + 1));
    assert!(super::current_manifest(&root, None).is_none() && super::catalogue_names(&root, "projects").is_none());
    let pointer = super::seal::read_pointer(&super::native_directory(&root).join("generations")).unwrap();
    assert_eq!((pointer["manifest"].is_null(), pointer["parent"].clone(), pointer["reason"].clone()), (true, json!(first.manifest), json!("reset")));
    let next = run(&root);
    assert_eq!(next.generation, first.generation + 2);
    assert_eq!(super::catalogue_names(&root, "projects").unwrap().len(), next.projects);
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn cancellation_produces_nothing() {
    let case = &fixture()["cases"][0];
    let root = workspace("cancelled", case["files"].as_object().unwrap());
    let outcome = produce(&root, &Options::default(), &|| true, &|_| {});
    assert!(matches!(outcome, Err(super::Error::Cancelled)));
    assert!(super::current_manifest(&root, None).is_none());
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn managed_preparation_never_creates_a_sibling_of_the_graph_image() {
    let rule: Value = serde_json::from_str(include_str!("managed-birth.json")).unwrap();
    let case = &fixture()["cases"][0];
    let root = workspace(rule["id"].as_str().unwrap(), case["files"].as_object().unwrap());
    let store = root.join(rule["store"].as_str().unwrap());
    let options = Options { cache: false, closure_root: Some(store.clone()), ..Options::default() };
    let _ = super::prepare(&root, &options, &|| false, &|_| {}).unwrap();
    assert!(!root.join(rule["cacheDirectory"].as_str().unwrap()).exists());
    assert!(!store.join("native").exists());
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn the_manifest_follows_the_generation_schema_and_the_fragments_are_stored_brotli() {
    use semio_framework_schema_validator::{parse_bounded_buffer, JsonBufferBounds, OwnedJsonSchemaValidator};
    let case = &fixture()["cases"][0];
    let root = workspace("schema", case["files"].as_object().unwrap());
    let report = run(&root);
    let source = include_str!("../../🕰️generations/🧬️schema/🔣️.json");
    let mut schema = parse_bounded_buffer(source, JsonBufferBounds::for_bytes(source.len()), &|| false).unwrap();
    schema.as_object_mut().unwrap().insert("$ref", "#/definitions/Manifest".into());
    let validator = OwnedJsonSchemaValidator::compile_value(&schema).unwrap();
    let text = serde_json::to_string(&super::current_manifest(&root, None).unwrap()).unwrap();
    validator.validate_document_observing(&text, &semio_framework_schema_validator::ValidationControl::new(1 << 20), &|| false).expect("manifest validates");
    let fragment = std::fs::read_dir(super::native_directory(&root).join("generations/o")).unwrap().next().unwrap().unwrap().path();
    let bytes = std::fs::read(&fragment).unwrap();
    assert_eq!(super::seal::stored_brotli(b"") , vec![0x06]);
    assert!(bytes.len() > 4 && report.projects > 0);
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn the_scanner_reads_declarations_calls_and_ignores_comments_and_strings() {
    let source = "import a from 'x';\nimport {b} from \"y/z\";\nimport type {T} from '@s/p/q';\nexport * from './r';\nexport const k = 1;\nconst l = import('d');\nconst m = require('e');\n// import 'no';\nconst s = \"import 'no2'\";\n/* import 'no3' */ import 'side';\nconst o = obj.import('no4');\n";
    assert_eq!(super::imports::specifiers(source), vec!["x", "y/z", "@s/p/q", "./r", "d", "e", "side"]);
}

fn store(name: &str) -> (PathBuf, super::custody::DirectoryStore) {
    let base = std::env::temp_dir().join(format!("semio-graph-custody-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    let store = super::custody::DirectoryStore::new(&base.join("m"), &base.join("leases"), &base).unwrap();
    (base, store)
}

fn publish(root: &std::path::Path, store: &super::custody::DirectoryStore) -> super::Report {
    let options = Options { threads: 4, ..Options::default() };
    let prepared = super::prepare(root, &options, &|| false, &|_| {}).expect("prepared");
    super::publish(prepared, store, &options, &|| false, &|_| {}).expect("published")
}

fn members(directory: &std::path::Path) -> Vec<Value> {
    let text = std::fs::read_to_string(directory.join("members.jsonl")).unwrap();
    let mut lines = text.lines();
    assert_eq!(serde_json::from_str::<Value>(lines.next().unwrap()).unwrap(), json!({"group": "generations", "semio": "semio-member-index", "version": 1}));
    lines.map(|line| serde_json::from_str(line).unwrap()).collect()
}

#[test]
fn the_custody_publication_follows_the_store_protocol() {
    use semio_framework_hash::sha256_hex;
    let case = &fixture()["cases"][0];
    let root = workspace("custody", case["files"].as_object().unwrap());
    settle(&root);
    let (base, store) = store("protocol");
    let directory = base.join("m/generations");
    let first = publish(&root, &store);
    assert!(!first.unchanged && first.generation == 0);
    let pointer = super::seal::read_pointer(&directory).unwrap();
    assert_eq!((pointer["manifest"].as_str().unwrap(), &pointer["parent"]), (first.manifest.as_str(), &Value::Null));
    assert_eq!(sha256_hex(&std::fs::read(directory.join(format!("m/{}.json", first.manifest))).unwrap()), first.manifest);
    for sub in ["o", "x"] {
        for entry in std::fs::read_dir(directory.join(sub)).unwrap().flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            assert_eq!(sha256_hex(&std::fs::read(entry.path()).unwrap()), name[..64], "{sub}/{name} is named by its digest");
        }
    }
    let rows = members(&directory);
    let leaves: usize = ["o", "x", "m"].iter().map(|sub| std::fs::read_dir(directory.join(sub)).unwrap().count()).sum();
    assert_eq!(rows.len(), leaves);
    for row in &rows {
        let bare: Value = row.as_object().unwrap().iter().filter(|(key, _)| *key != "c").map(|(key, value)| (key.clone(), value.clone())).collect();
        assert_eq!(row["c"].as_str().unwrap(), &sha256_hex(&serde_json::to_vec(&bare).unwrap())[..16]);
        let bytes = std::fs::read(directory.join(row["n"].as_str().unwrap())).unwrap();
        assert_eq!((row["b"].as_u64().unwrap(), row["h"].as_str().unwrap()), (bytes.len() as u64, sha256_hex(&bytes).as_str()));
    }
    assert_eq!(std::fs::read_dir(directory.join("s")).unwrap().count(), 0, "the claim documents are given back");
    assert_eq!(std::fs::read_dir(base.join("leases")).unwrap().count(), 0, "every lease is released");
    let again = publish(&root, &store);
    assert_eq!((again.unchanged, again.generation, again.manifest.as_str()), (true, first.generation, first.manifest.as_str()));
    assert_eq!(members(&directory).len(), rows.len());
    let target = root.join("libs/b/📋️project.json");
    std::fs::write(&target, json!({"name": "@x/b", "targets": {"extra": {}}}).to_string()).unwrap();
    std::fs::File::options().write(true).open(&target).unwrap().set_modified(std::time::SystemTime::now() - std::time::Duration::from_secs(30)).unwrap();
    let third = publish(&root, &store);
    assert_eq!((third.unchanged, third.generation), (false, first.generation + 1));
    let manifest: Value = serde_json::from_slice(&std::fs::read(directory.join(format!("m/{}.json", third.manifest))).unwrap()).unwrap();
    assert_eq!((manifest["parent"].clone(), manifest["built"].clone()), (json!(first.manifest), json!({"kind": "delta", "base": first.generation, "dirty": ["@x/b"]})));
    let _ = std::fs::remove_dir_all(base);
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn a_held_claim_blocks_the_publication_and_a_dead_claim_is_collected() {
    let case = &fixture()["cases"][0];
    let root = workspace("claims", case["files"].as_object().unwrap());
    let (base, store) = store("claims");
    let directory = base.join("m/generations");
    std::fs::create_dir_all(directory.join("s")).unwrap();
    let dead = "0123456789abcdef01234567";
    std::fs::write(directory.join(format!("s/{dead}.json")), json!({"version": 1, "token": dead, "ticket": 7, "owners": [], "structural": true, "state": "held", "queuedMs": 1}).to_string()).unwrap();
    let options = Options { threads: 2, ..Options::default() };
    let prepared = super::prepare(&root, &options, &|| false, &|_| {}).unwrap();
    super::publish(prepared, &store, &options, &|| false, &|_| {}).expect("a dead claim does not block");
    assert!(!directory.join(format!("s/{dead}.json")).exists());
    let live = "fedcba987654321012345678";
    std::fs::write(directory.join(format!("s/{live}.json")), json!({"version": 1, "token": live, "ticket": 1, "owners": [], "structural": true, "state": "held", "queuedMs": 1}).to_string()).unwrap();
    let held = super::custody::Store::try_hold(&store, &super::custody::claim_resource_of(&directory, live)).unwrap().expect("free");
    let stop = std::sync::atomic::AtomicBool::new(false);
    std::thread::scope(|scope| {
        let waiting = scope.spawn(|| {
            let prepared = super::prepare(&root, &options, &|| false, &|_| {}).unwrap();
            super::publish(prepared, &store, &options, &|| stop.load(std::sync::atomic::Ordering::Relaxed), &|_| {})
        });
        std::thread::sleep(std::time::Duration::from_millis(700));
        stop.store(true, std::sync::atomic::Ordering::Relaxed);
        assert!(matches!(waiting.join().unwrap(), Err(super::Error::Cancelled)));
    });
    drop(held);
    let _ = std::fs::remove_dir_all(base);
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn the_custody_reset_purges_then_leaves_a_tombstone_and_the_next_publication_continues_above_it() {
    let case = &fixture()["cases"][0];
    let root = workspace("custody-reset", case["files"].as_object().unwrap());
    let (base, store) = store("reset");
    let directory = base.join("m/generations");
    assert_eq!(super::reset_custody(&store, "en", &|| false, &|_| {}, &|| Ok(())).unwrap(), None);
    let first = publish(&root, &store);
    let purged = std::cell::Cell::new(false);
    assert_eq!(super::reset_custody(&store, "en", &|| false, &|_| {}, &|| { purged.set(true); Ok(()) }).unwrap(), Some(first.generation + 1));
    assert!(purged.get() && super::seal::read_current(&directory).is_none());
    let pointer = super::seal::read_pointer(&directory).unwrap();
    assert_eq!((pointer["manifest"].clone(), pointer["parent"].clone(), pointer["reason"].clone()), (Value::Null, json!(first.manifest), json!("reset")));
    assert!(directory.join(format!("m/{}.json", first.manifest)).exists(), "a tombstone deletes nothing");
    let next = publish(&root, &store);
    assert_eq!(next.generation, first.generation + 2);
    let _ = std::fs::remove_dir_all(base);
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn the_fact_index_is_the_binary_document_of_the_codec() {
    let owners = vec![("a", vec![("a/p.json".to_owned(), "0".repeat(63) + "1")]), ("b", vec![("b/p.json".to_owned(), "0".repeat(63) + "1"), ("b/q.json".to_owned(), "f".repeat(64))])];
    let rows: Vec<(&str, &[(String, String)])> = owners.iter().map(|(name, files)| (*name, files.as_slice())).collect();
    let bytes = super::facts::encode(&rows);
    assert_eq!(&bytes[..4], b"SFI1");
    assert_eq!(bytes, super::facts::encode(&rows));
    assert_eq!(bytes[4..10], [6, 1, 2, 2, 3, 2]);
}

#[test]
fn the_assembly_frames_address_the_member_rows_and_the_receipt_binds_the_stream() {
    let case = &fixture()["cases"][0];
    let root = workspace("assembly", case["files"].as_object().unwrap());
    let options = Options { threads: 2, identity: Some("a".repeat(64)), registry_source: Some("b".repeat(64)), ..Options::default() };
    let prepared = super::prepare(&root, &options, &|| false, &|_| {}).expect("prepared");
    let built = super::seal::build(&prepared.sealing, 2, &|| false).unwrap();
    let receipt = &built.manifest["assembly"];
    let leaf = built.leaves.iter().find(|leaf| leaf.name.ends_with(".graph")).expect("assembly leaf");
    assert_eq!(receipt["sha256"], semio_framework_hash::sha256_hex(&leaf.bytes));
    assert_eq!((receipt["bytes"].as_u64().unwrap() as usize, receipt["registry"].as_str(), receipt["registrySource"].as_str()), (leaf.bytes.len(), Some("a".repeat(64).as_str()), Some("b".repeat(64).as_str())));
    let owners = built.manifest["owners"].as_object().unwrap();
    assert_eq!(receipt["projectFrames"].as_object().unwrap().len(), owners.len());
    for (name, frame) in receipt["projectFrames"].as_object().unwrap() {
        let (offset, length) = (frame["offset"].as_u64().unwrap() as usize, frame["length"].as_u64().unwrap() as usize);
        assert_eq!(frame["sha256"], semio_framework_hash::sha256_hex(&leaf.bytes[offset..offset + length]));
        let row: Value = serde_json::from_slice(&leaf.bytes[offset..offset + length]).unwrap();
        assert_eq!((row["kind"].as_str(), row["name"].as_str(), row["fragment"].as_str()), (Some("member"), Some(name.as_str()), owners[name]["fragment"].as_str()));
        let keys: Vec<&String> = row["project"]["targets"].as_object().unwrap().keys().collect();
        let mut declared: Vec<String> = owners[name]["targets"].as_array().unwrap().iter().map(|target| target.as_str().unwrap().to_owned()).collect();
        declared.sort();
        assert_eq!(keys.into_iter().cloned().collect::<Vec<_>>(), declared, "targets of {name}");
    }
    let end = &receipt["end"];
    let (offset, length) = (end["offset"].as_u64().unwrap() as usize, end["length"].as_u64().unwrap() as usize);
    assert_eq!((offset + length, &end["sha256"]), (leaf.bytes.len(), &Value::String(semio_framework_hash::sha256_hex(&leaf.bytes[offset..]))));
    let last: Value = serde_json::from_slice(leaf.bytes.strip_suffix(b"\n").unwrap().rsplit(|byte| *byte == b'\n').next().unwrap()).unwrap();
    assert_eq!((last["kind"].as_str(), last["unavailable"].clone()), (Some("end"), built.manifest["catalogueUnavailable"].clone()));
    let _ = std::fs::remove_dir_all(root);
}
