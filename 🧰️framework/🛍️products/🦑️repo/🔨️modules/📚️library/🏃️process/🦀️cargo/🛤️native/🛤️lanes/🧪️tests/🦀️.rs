//! 🧪 Proves the retention receipts of the native lanes against the vectors of the unit cache (the Python-oracled retention model) and the trees the TypeScript retention leaves behind (`lanes-retention-oracle.ts` of the ticket).
//! @see ../🧬️schema/retention.json

use super::retention::{self, Retained};
use serde_json::Value;
use std::path::{Path, PathBuf};

fn native() -> PathBuf { Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..") }
fn unit_cache() -> PathBuf { native().join("../../../⚡️caching/🦀️cargo/🗃️unit-cache") }
fn read(path: &Path) -> Value { serde_json::from_slice(&std::fs::read(path).expect("file")).expect("json") }
fn vectors() -> Value { read(&native().join("🛤️lanes/🧪️tests/🧫️fixtures/🔣️.json")) }
fn model() -> Value { read(&unit_cache().join("🧵️lane/📤️retention/🧪️tests/📤️retention-model/🔣️.json")) }
fn scratch(name: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!("semio-retention-{name}-{}-{}", std::process::id(), super::now_ms()));
    std::fs::create_dir_all(&path).unwrap();
    path.canonicalize().unwrap()
}
fn put(directory: &Path, files: &Value) {
    std::fs::create_dir_all(directory).unwrap();
    for (name, body) in files.as_object().unwrap() {
        match body.as_str() {
            Some(text) => std::fs::write(directory.join(name), text).unwrap(),
            None => std::fs::File::create(directory.join(name)).unwrap().set_len(body["sparse"].as_u64().unwrap()).unwrap(),
        }
    }
}
fn listing(directory: &Path) -> Value {
    let Ok(entries) = std::fs::read_dir(directory) else { return Value::Null };
    let mut names: Vec<String> = entries.flatten().map(|entry| entry.file_name().to_string_lossy().into_owned()).collect();
    names.sort();
    Value::Object(names.into_iter().map(|name| { let text = match std::fs::read(directory.join(&name)) { Ok(bytes) if bytes.len() > 4096 => "sha".to_owned(), Ok(bytes) => String::from_utf8_lossy(&bytes).into_owned(), Err(_) => "<not a file>".to_owned() }; (name, Value::String(text)) }).collect())
}
fn third_party_sha(bytes: &[u8]) -> String { use sha2::Digest; sha2::Sha256::digest(bytes).iter().map(|byte| format!("{byte:02x}")).collect() }

#[test]
fn the_retention_policy_is_the_one_of_the_typescript_schema() {
    let full = read(&unit_cache().join("🧬️schema/🔣️.json"));
    let mut rules = retention::rules().clone();
    for extra in ["ledgerParts", "exclusiveRetries", "markerMaximumBytes"] { rules.as_object_mut().unwrap().remove(extra); }
    assert_eq!(rules, full["definitions"]["Policy"]["const"]["retention"]);
    for name in ["lanes", "target", "destination"] { assert_eq!(retention::layout(name), full["definitions"]["Policy"]["const"]["layout"][name].as_str().unwrap()); }
    assert_eq!(*retention::message("retentionConflict"), full["definitions"]["Messages"]["const"]["retentionConflict"]);
    let target = read(&native().join("../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🔒️lease/🎯️target/🧬️schema/🔣️.json"));
    assert_eq!(retention::limit("markerMaximumBytes"), target["definitions"]["Protocol"]["const"]["maximumReceiptBytes"].as_u64().unwrap());
}

#[test]
fn receipt_names_equal_the_policy_pattern_of_the_regex_crate() {
    let pattern = regex::Regex::new(retention::rules()["ledgerPattern"].as_str().unwrap()).unwrap();
    let long = format!("cargo-unit-provenance-{}.json", "a".repeat(200));
    let too_long = format!("cargo-unit-provenance-{}.json", "a".repeat(201));
    for name in ["cargo-unit-provenance-a.json", "cargo-unit-provenance-.json", "cargo-unit-provenance-a.json.json", "cargo-unit-provenance-a b.json", "cargo-unit-provenance-é.json", "x-cargo-unit-provenance-a.json", "cargo-unit-provenance-a.jsonx", "cargo-unit-provenance-A_z.9-.json", "cargo-unit-provenance-.json.json", &long, &too_long, "", ".json"] {
        assert_eq!(retention::ledger_name(name), pattern.is_match(name), "{name:?}");
    }
}

#[test]
fn the_plan_and_the_ownership_equal_the_authored_corpus_of_the_unit_cache() {
    let corpus = model();
    for row in corpus["plan"].as_array().unwrap() {
        let (lane, shared): (Vec<Retained>, Vec<Retained>) = (serde_json::from_value(row["lane"].clone()).unwrap(), serde_json::from_value(row["shared"].clone()).unwrap());
        assert_eq!(serde_json::to_value(retention::plan(&lane, &shared)).unwrap(), row["expect"], "{}", row["id"]);
    }
    for row in corpus["origin"].as_array().unwrap() {
        let path = |value: &Value| PathBuf::from(value.as_str().unwrap());
        let owned = retention::compiler_origin_owned(&path(&row["cacheRoot"]), &path(&row["shared"]["build"]), &path(&row["shared"]["target"]), &path(&row["origin"]["buildDirectory"]), &path(&row["origin"]["targetDirectory"]));
        assert_eq!(owned, row["expect"].as_bool().unwrap(), "{}", row["id"]);
        assert_eq!(retention::lane_build_directory_owned(&path(&row["cacheRoot"]), &path(&row["origin"]["buildDirectory"])), row["lane"].as_bool().unwrap(), "{}", row["id"]);
    }
}

#[test]
fn a_lane_over_the_file_bound_is_cut_in_name_order_and_planning_twice_publishes_nothing() {
    let maximum = retention::limit("maximumFiles") as usize;
    let lane: Vec<Retained> = (0..maximum + 3).map(|index| Retained { name: format!("cargo-unit-provenance-{:05}.json", maximum + 2 - index), sha256: "a".repeat(64), bytes: 1 }).collect();
    let planned = retention::plan(&lane, &[]);
    assert_eq!(planned.len(), maximum);
    assert!(planned.windows(2).all(|pair| pair[0].name < pair[1].name) && planned.iter().all(|row| row.action == "publish"));
    let published: Vec<Retained> = planned.iter().map(|row| Retained { name: row.name.clone(), sha256: "a".repeat(64), bytes: 1 }).collect();
    assert!(retention::plan(&lane, &published).iter().all(|row| row.action == "same"));
}

#[test]
fn retaining_a_lane_leaves_the_trees_and_lines_the_typescript_retention_leaves() {
    for row in vectors()["retains"].as_array().unwrap() {
        let base = scratch("retain");
        let (lane, shared) = (base.join("lane/b"), base.join("shared/b"));
        put(&lane.join("semio-cargo-provenance"), &row["lane"]);
        if !row["shared"].as_object().unwrap().is_empty() { put(&shared.join("semio-cargo-provenance"), &row["shared"]); }
        if row["links"].as_bool().unwrap() {
            let ledger = lane.join("semio-cargo-provenance");
            std::fs::create_dir(ledger.join("cargo-unit-provenance-dir.json")).unwrap();
            #[cfg(unix)]
            std::os::unix::fs::symlink(ledger.join("cargo-unit-provenance-ok.json"), ledger.join("cargo-unit-provenance-link.json")).unwrap();
        }
        let mut lines = Vec::new();
        let summary = retention::retain_lane_outputs(&lane, &shared, "lane1", &mut |line| lines.push(line.to_owned())).unwrap();
        assert_eq!((summary.published, summary.same, summary.refused, summary.bytes), (row["summary"]["published"].as_u64().unwrap(), row["summary"]["same"].as_u64().unwrap(), row["summary"]["refused"].as_u64().unwrap(), row["summary"]["bytes"].as_u64().unwrap()), "{}", row["name"]);
        assert_eq!(serde_json::json!(summary.conflicts), row["summary"]["conflicts"], "{}", row["name"]);
        let wanted: Vec<String> = row["lines"]["en"].as_array().unwrap().iter().zip(row["lines"]["de"].as_array().unwrap()).map(|(en, de)| format!("{} / {}", en.as_str().unwrap(), de.as_str().unwrap()).replace("<root>", &base.to_string_lossy())).collect();
        assert_eq!(lines, wanted, "{}", row["name"]);
        if cfg!(unix) || !row["links"].as_bool().unwrap() {
            assert_eq!(listing(&lane.join("semio-cargo-provenance")), row["laneAfter"], "{}", row["name"]);
            assert_eq!(listing(&shared.join("semio-cargo-provenance")), row["sharedAfter"], "{}", row["name"]);
        }
        for (name, body) in row["shared"].as_object().unwrap().iter().chain(row["lane"].as_object().unwrap()) {
            if let Some(text) = body.as_str() { assert_eq!(third_party_sha(text.as_bytes()).len(), 64, "{name}"); }
        }
        let _ = std::fs::remove_dir_all(&base);
    }
}

#[test]
fn published_receipts_have_the_bytes_whose_digest_a_third_party_computes() {
    let base = scratch("digest");
    let (lane, shared) = (base.join("lane"), base.join("shared"));
    put(&lane.join("semio-cargo-provenance"), &serde_json::json!({"cargo-unit-provenance-d.json": "hello provenance"}));
    retention::retain_lane_outputs(&lane, &shared, "x", &mut |_| {}).unwrap();
    let bytes = std::fs::read(shared.join("semio-cargo-provenance/cargo-unit-provenance-d.json")).unwrap();
    assert_eq!(third_party_sha(&bytes), third_party_sha(b"hello provenance"));
    assert!(std::fs::read_dir(shared.join("semio-cargo-provenance")).unwrap().flatten().all(|entry| !entry.file_name().to_string_lossy().ends_with(".tmp")));
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn the_link_less_publication_never_replaces_a_taken_name_and_removes_a_copy_that_does_not_read_back() {
    let base = scratch("linkless");
    let (temporary, destination) = (base.join("temporary"), base.join("destination"));
    std::fs::write(&temporary, "bytes").unwrap();
    assert_eq!(retention::publish_without_link(&temporary, &destination, &third_party_sha(b"bytes")).unwrap(), "published");
    assert_eq!(retention::publish_without_link(&temporary, &destination, &third_party_sha(b"bytes")).unwrap(), "same");
    assert_eq!(retention::publish_without_link(&temporary, &destination, &third_party_sha(b"other")).unwrap(), "conflict");
    std::fs::remove_file(&destination).unwrap();
    assert!(retention::publish_without_link(&temporary, &destination, &third_party_sha(b"other")).is_err());
    assert!(!destination.exists());
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn a_retained_run_ends_like_the_typescript_one_in_every_combination_of_body_and_custody() {
    for row in vectors()["wrapped"].as_array().unwrap() {
        let store = scratch("wrapped");
        let cache = store.join("u");
        let paths = super::lane_paths(&cache, "abc12").unwrap();
        let shared = store.join("b").join("p");
        for directory in [&paths.target, &paths.build, &shared] { std::fs::create_dir_all(directory).unwrap(); }
        put(&paths.build.join("semio-cargo-provenance"), &row["lane"]);
        if !row["shared"].as_object().unwrap().is_empty() { put(&shared.join("semio-cargo-provenance"), &row["shared"]); }
        if !row["lane"].as_object().unwrap().is_empty() && !row["name"].as_str().unwrap().contains("without a recorded destination") {
            let text = |path: &Path| serde_json::to_string(&*path.to_string_lossy()).unwrap();
            std::fs::write(paths.target.join("lane.ledger"), format!("{{\"version\":1,\"targetDirectory\":{},\"sharedBuild\":{}}}\n", text(&paths.target.canonicalize().unwrap()), text(&shared))).unwrap();
        }
        let (mut lines, mut released, mut ran) = (Vec::new(), 0, false);
        let fail = row["body"] == "fail";
        let outcome = retention::with_lane_retention(&paths.target, &paths.build, "abc12", &shared, &mut |line| lines.push(line.to_owned()), || released += 1, || { ran = true; if fail { Err("body failed".to_owned()) } else { Ok("value") } });
        assert_eq!((ran, released), (row["ran"].as_bool().unwrap(), row["released"].as_u64().unwrap()), "{}", row["name"]);
        let wanted = &row["outcome"];
        match outcome {
            Ok(value) => assert_eq!(wanted["value"], value, "{}", row["name"]),
            Err(retention::Failure::Body(error)) => assert_eq!(wanted["error"]["message"], error, "{}", row["name"]),
            Err(retention::Failure::Retention(error)) => assert!(wanted["error"]["message"].as_str().is_some_and(|message| error.to_string().starts_with(message)), "{}: {error}", row["name"]),
            Err(retention::Failure::Both(body, second)) => { assert_eq!(wanted["error"]["aggregate"][0], body, "{}", row["name"]); assert!(second.to_string().starts_with(wanted["error"]["aggregate"][1].as_str().unwrap()), "{second}"); }
        }
        let recorded = std::fs::read_to_string(paths.target.join("lane.ledger")).ok().map(|text| text.replace(&*store.to_string_lossy(), "<root>"));
        assert_eq!(recorded.as_deref(), row["marker"].as_str(), "{}", row["name"]);
        assert_eq!(listing(&paths.build.join("semio-cargo-provenance")), row["laneAfter"], "{}", row["name"]);
        assert_eq!(listing(&shared.join("semio-cargo-provenance")), row["sharedAfter"], "{}", row["name"]);
        let _ = std::fs::remove_dir_all(&store);
    }
}

#[test]
fn a_destination_that_moved_hands_the_receipts_to_the_previous_ledger_before_the_body_starts() {
    let store = scratch("moved");
    let paths = super::lane_paths(&store.join("u"), "mv001").unwrap();
    let (old, new) = (store.join("b/p"), store.join("b/r"));
    for directory in [&paths.target, &paths.build, &old, &new] { std::fs::create_dir_all(directory).unwrap(); }
    retention::record_destination(&paths.target, &old).unwrap();
    assert_eq!(retention::read_destination(&paths.target).unwrap(), old);
    put(&paths.build.join("semio-cargo-provenance"), &serde_json::json!({"cargo-unit-provenance-m.json": "moved"}));
    let mut ran = false;
    retention::with_lane_retention(&paths.target, &paths.build, "mv001", &new, &mut |_| {}, || {}, || { ran = true; Ok::<_, String>(()) }).unwrap();
    assert!(ran && old.join("semio-cargo-provenance/cargo-unit-provenance-m.json").exists());
    assert_eq!(retention::read_destination(&paths.target).unwrap(), new);
    std::fs::write(paths.target.join("lane.ledger"), "{\"version\":1}").unwrap();
    assert!(retention::read_destination(&paths.target).is_err());
    let _ = std::fs::remove_dir_all(&store);
}

#[test]
fn the_target_namespace_of_a_lane_equals_the_one_the_typescript_lanes_create() {
    let layout = &vectors()["modelPolicy"]["layout"];
    assert_eq!(super::target_namespace(1, ".", layout["target"].as_str().unwrap()), layout["targetNamespace"].as_str().unwrap());
    assert_eq!(super::lane_paths(Path::new("/c"), "ab12").unwrap().target, Path::new("/c").join(layout["lanes"].as_str().unwrap()).join("ab12").join(layout["targetNamespace"].as_str().unwrap()));
}

#[test]
fn a_touched_receipt_is_still_the_receipt_and_a_replaced_one_names_what_differs() {
    let base = scratch("changes");
    let path = base.join("cargo-unit-provenance-a.json");
    std::fs::write(&path, "alpha").unwrap();
    let before = retention::observe(&path).unwrap();
    std::fs::OpenOptions::new().write(true).open(&path).unwrap().set_modified(std::time::UNIX_EPOCH).unwrap();
    assert!(retention::changes(&before, &retention::observe(&path).unwrap(), "x", "x").is_empty());
    std::fs::remove_file(&path).unwrap();
    std::fs::write(&path, "alpha-longer").unwrap();
    let changed = retention::changes(&before, &retention::observe(&path).unwrap(), "x", "y");
    assert!(changed.contains(&"size") && changed.contains(&"sha256"));
    let _ = std::fs::remove_dir_all(&base);
}

#[cfg(unix)]
#[test]
fn a_pool_that_cannot_be_written_is_reported_instead_of_waited_for() {
    use std::os::unix::fs::PermissionsExt;
    let root = std::env::temp_dir().join(format!("lanes-unwritable-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    assert!(super::unwritable(&root).is_none());
    std::fs::set_permissions(&root, std::fs::Permissions::from_mode(0o555)).unwrap();
    let refused = super::unwritable(&root.join("k")).is_some() && super::unwritable(&root).is_some();
    std::fs::set_permissions(&root, std::fs::Permissions::from_mode(0o755)).unwrap();
    let _ = std::fs::remove_dir_all(&root);
    assert!(refused);
}

#[test]
fn the_size_and_the_peak_of_a_native_lane_are_written_in_the_shape_the_typescript_pool_reads() {
    let root = scratch("size-peak");
    let paths = super::lane_paths(&root, "p000001").expect("lane paths");
    std::fs::create_dir_all(&paths.base).unwrap();
    super::write_atomic(&paths.metadata, r#"{"version":1,"id":"p000001","createdMs":1,"workspace":"w1","crateKey":"k1"}"#).unwrap();
    std::fs::write(paths.base.join("x"), vec![1u8; 4096]).unwrap();
    super::record_lane_size(&root, "p000001").expect("size");
    let size = read(&paths.size);
    assert!(size["measuredMs"].as_u64().is_some() && size["bytes"].as_u64().is_some() && size["incrementalBytes"].as_u64().is_some());
    assert!(size.get("atMs").is_none() && size.get("version").is_none());
    super::record_lane_peak(&root, "p000001", 100);
    super::record_lane_peak(&root, "p000001", 50);
    assert_eq!(read(&root.join(super::layout("peaks")))["w1/k1"].as_u64(), Some(100));
    let _ = std::fs::remove_dir_all(&root);
}

/// 🧱️ A claim never creates the cache root above its claim directory: the empty mount point of an unattached image stays empty.
#[test]
fn claim_never_creates_the_cache_root() {
    let mount = scratch("unattached-mount");
    let root = mount.join("u");
    assert!(super::try_claim(&root.join("k"), "collector", None).is_none());
    assert!(!root.exists());
    assert!(std::fs::read_dir(&mount).unwrap().next().is_none());
    std::fs::create_dir(&root).unwrap();
    let claim = super::try_claim(&root.join("k"), "collector", None).expect("claim below an existing root");
    assert!(root.join("k").is_dir());
    claim.release();
    std::fs::remove_dir_all(&mount).unwrap();
}

#[test]
fn whole_lane_removal_keeps_unresolved_custody() {
    let rows = read(&native().join("🛤️lanes/🧪️tests/🧫️fixtures/custody.json"));
    let oracle = regex::Regex::new(r"(^|/)(\.cargo-store\.json|lane\.ledger|semio-cargo-provenance)(/|$)").unwrap();
    for row in rows.as_array().unwrap() {
        let clear = !row["entries"].as_array().unwrap().iter().any(|entry| oracle.is_match(entry.as_str().unwrap()));
        assert_eq!(clear, row["remove"].as_bool().unwrap(), "{}", row["name"]);
        let root = scratch("custody"); let id = "pcustody"; let lane = super::lane_paths(&root, id).unwrap();
        std::fs::create_dir_all(&lane.base).unwrap();
        for entry in row["entries"].as_array().unwrap() { let path = lane.base.join(entry.as_str().unwrap()); std::fs::create_dir_all(path.parent().unwrap()).unwrap(); std::fs::write(path, b"evidence").unwrap(); }
        assert_eq!(super::remove_idle_lane(&root, id, super::now_ms()), row["remove"].as_bool().unwrap(), "{}", row["name"]);
        assert_eq!(lane.base.exists(), !row["remove"].as_bool().unwrap(), "{}", row["name"]);
        std::fs::remove_dir_all(root).unwrap();
    }
}

#[test]
fn a_successful_build_releases_the_pins_older_than_the_previous_build() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../⚡️caching/🦀️cargo/🗃️unit-cache/💾️store/🧪️tests/📌️lane-pins/🔣️.json")).unwrap();
    for row in fixture["release"].as_array().unwrap() {
        let root = scratch("release-pins");
        let pins = root.join(super::layout("pins"));
        std::fs::create_dir_all(&pins).unwrap();
        let names = |list: &str| -> Vec<String> { row[list].as_array().unwrap().iter().map(|name| name.as_str().unwrap().to_owned()).collect() };
        for name in names("files") { std::fs::write(pins.join(name), "").unwrap(); }
        super::release_superseded_pins(&root, row["lane"].as_str().unwrap());
        let mut kept: Vec<String> = std::fs::read_dir(&pins).unwrap().map(|entry| entry.unwrap().file_name().into_string().unwrap()).collect();
        kept.sort();
        assert_eq!(kept, names("kept"), "{}", row["name"]);
        std::fs::remove_dir_all(&root).unwrap();
    }
}
