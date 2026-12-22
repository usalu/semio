//! 🧪️ The bazel, generation, offload and sealed readers against the facts the TypeScript twin reads from the same files, and the storage and cas projections of the native status reports.

use build_state::{bazel, generation, offload};
use signals::sealed;
use semio_framework_io_ordered_json::Json;
use semio_framework_repo_fleet_status::access::Q;
use semio_framework_repo_fleet_status::obj;
use std::path::PathBuf;

fn fixture() -> Json { Json::parse(include_str!("🧫️fixtures/🔣️.json")).expect("fixture") }

fn workspace(files: &Json, label: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!("fleet-b-{label}-{}-{}", std::process::id(), std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |time| time.as_nanos())));
    for (path, content) in files.entries() {
        let target = root.join(path);
        std::fs::create_dir_all(target.parent().expect("parent")).expect("directory");
        std::fs::write(target, content.text()).expect("file");
    }
    root
}

fn normal(value: &mut Json) {
    if let Json::Obj(entries) = value {
        for (key, item) in entries.iter_mut() {
            if key == "publishedAtMs" || key == "bound" { *item = Json::Int(0); }
            if key == "reasons" { if let Json::Obj(rows) = item { rows.sort_by(|left, right| left.0.cmp(&right.0)); } }
            normal(item);
        }
    }
    if let Json::Arr(items) = value { items.iter_mut().for_each(normal); }
}

fn same(mut actual: Json, expected: &Json, name: &str) {
    let mut wanted = expected.clone();
    normal(&mut actual);
    normal(&mut wanted);
    assert_eq!(actual.pretty(), wanted.pretty(), "{name}");
}

#[test]
fn the_files_read_like_the_typescript_twin() {
    let fixture = fixture();
    let root = workspace(fixture.at("files"), "facts");
    let expected = fixture.at("expected");
    same(generation::read_facts(&root.join(".cache/b/g/m/generations")).expect("generation"), expected.at("generation"), "generation");
    same(bazel::read_slots(&root.join(".cache/b/p/m/bazel/outputs/server")), expected.at("bazel"), "bazel");
    let cache = root.join(".cache/b/r/m/u");
    same(offload::read_offload(&cache.join("s"), &cache, &root.join(".cache/f/offload-counters"), None, 0.0, &|| false).expect("offload"), expected.at("offload"), "offload");
    let (rows, trees) = sealed::entries(&root);
    assert!(trees.is_empty());
    same(obj! {"sealed" => obj! {"mode" => "sealed", "entries" => Json::Arr(rows)}}, expected.at("sealed"), "sealed");
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn a_missing_generation_pointer_reports_nothing() {
    assert_eq!(generation::read_facts(&std::env::temp_dir().join("fleet-b-absent")).expect("absent").compact(), "{}");
}

#[test]
fn the_storage_fact_projects_the_ledger_report() {
    let report = Json::parse(r#"{"partitions":[{"id":"tools","kind":"partition","state":"mounted","usedBytes":5,"capacityBytes":9,"budgetBytes":8,"source":"statfs","directory":"/x"}],"areas":[{"id":"a","over":true},{"id":"b","over":false}],"machine":{"totalBytes":10,"effectiveTotalBytes":9,"usedBytes":4,"footprintBytes":5,"overBytes":0,"evictBytes":0,"blockedBytes":0,"stores":[]}}"#).expect("report");
    let fact = build_state::storage::storage_fact(&report, Some(7), None, "default");
    assert_eq!(fact.at("storage").at("images").compact(), r#"[{"id":"tools","kind":"partition","state":"mounted","usedBytes":5,"capacityBytes":9,"budgetBytes":8,"source":"statfs"}]"#);
    assert_eq!(fact.at("storage").at("overAreas").compact(), r#"["a"]"#);
    assert_eq!(fact.at("storage").at("machine").compact(), r#"{"totalBytes":10,"effectiveTotalBytes":9,"usedBytes":4,"footprintBytes":5,"overBytes":0,"evictBytes":0,"blockedBytes":0,"source":"default"}"#);
    assert_eq!(fact.at("storage").at("hostFreeBytes").compact(), "7");
}

#[test]
fn the_cas_fact_names_the_largest_holder() {
    let report = Json::parse(r#"{"root":"/r","reserveBytes":3,"partition":{"freeBytes":8},"capBytes":100,"effectiveCapBytes":90,"highWatermarkBytes":80,"lowWatermarkBytes":70,"incrementBytes":5,"lastCollection":{"atMs":1,"bytes":2},"census":{"holders":[{"kind":"pin","label":"p","bytes":4},{"kind":"held","label":"h","bytes":9}],"classes":{"leased":{"objects":2,"bytes":6},"expired":{"objects":null,"bytes":null},"unreferenced":{"bytes":1}}}}"#).expect("report");
    let fact = build_state::cas::cas_fact(&report);
    assert_eq!(fact.at("cas").compact(), r#"{"root":"/r","reserve":{"reserveBytes":3,"freeBytes":8},"capBytes":100,"effectiveCapBytes":90,"highWatermarkBytes":80,"lowWatermarkBytes":70,"incrementBytes":5,"leases":{"leased":2,"expired":0,"leasedBytes":6,"expiredBytes":null},"lastCollection":{"atMs":1,"bytes":2},"holder":{"kind":"held","label":"h","bytes":9}}"#);
}

#[test]
#[ignore = "reads the live machine; writes the facts to the file named by SEMIO_FLEET_LIVE_OUT"]
fn live_facts_dump() {
    let Some(out) = std::env::var_os("SEMIO_FLEET_LIVE_OUT") else { return };
    let root = std::env::var("SEMIO_FLEET_LIVE_ROOT").map(PathBuf::from).unwrap_or_else(|_| std::env::current_dir().expect("directory"));
    let base = super::Base { root, language: "en".into(), now: 1_800_000_000_000, origin: None, worker_origin: None, environment: std::env::vars().collect::<std::collections::BTreeMap<_, _>>().into(), cancelled: Default::default() };
    let facts = super::collect(&base, Some(&["bazel", "storage", "sealed", "generation", "cas", "offload"]), false, std::time::Duration::from_secs(20));
    std::fs::write(out, facts.pretty()).expect("write");
}
