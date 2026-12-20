//! 🧪️ Plays the language-agnostic fixture of the attestation (`🧫️fixtures/🔣️.json`: digests, code, verdicts, agreements, Git evidence, bucketing) against the Rust twin; the TypeScript and Python twins play the same file.

use super::*;
use crate::attester::{incomplete_check, retryable_check, Attester, GitFacts, Options, Ports, Snapshot, Tick};
use crate::{code::code_digest, fleet::{compare_checkpoints, judge_fleet}, gap::{git_path, windows_from_value}, record::*};
use semio_framework_replica_book::terms::bucket_of;
use serde_json::{json, Value};
use std::{fs, io::Write, path::PathBuf};

fn fixture() -> Value { serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap() }

fn scratch(label: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!("attest-{label}-{}-{}-{}", std::process::id(), std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos(), { static COUNT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0); COUNT.fetch_add(1, std::sync::atomic::Ordering::Relaxed) }));
    fs::create_dir_all(&path).unwrap();
    path
}

fn terms(entries: &Value) -> Vec<(String, String, String)> { entries.as_array().unwrap().iter().map(|entry| (entry["path"].as_str().unwrap().to_owned(), entry["operation"].as_str().unwrap().to_owned(), entry["value"].as_str().unwrap().to_owned())).collect() }

#[test]
fn every_manifest_digest_vector_is_reproduced() {
    for row in fixture()["digests"].as_array().unwrap() {
        let list = terms(&row["entries"]);
        assert_eq!(recompute_manifest(list.iter().map(|(a, b, c)| (a.as_str(), b.as_str(), c.as_str()))).0, row["manifest"].as_str().unwrap(), "{}", row["name"]);
    }
}

#[test]
fn every_code_digest_vector_is_reproduced() {
    for row in fixture()["code"].as_array().unwrap() {
        let root = scratch("code");
        for file in row["files"].as_array().unwrap() {
            let target = file["path"].as_str().unwrap().split('/').fold(root.clone(), |base, part| base.join(part));
            fs::create_dir_all(target.parent().unwrap()).unwrap();
            fs::write(target, file["text"].as_str().unwrap()).unwrap();
        }
        assert_eq!(code_digest(&root).unwrap(), row["code"].as_str().unwrap(), "{}", row["name"]);
        let _ = fs::remove_dir_all(&root);
    }
}

#[test]
fn the_imports_of_a_source_are_followed_into_schemas_and_other_modules() {
    let root = scratch("closure");
    let (module, outside) = (root.join("module"), root.join("shared"));
    fs::create_dir_all(module.join("a")).unwrap();
    fs::create_dir_all(&outside).unwrap();
    fs::write(module.join("a").join("🟦️.ts"), "import x from \"./s.json\" with {type:\"json\"};\nimport {y} from '../../shared/lib.ts';\nconst z = await import(\"./late.mjs\");\nimport \"./side.js\";\nimport p from \"pkg\";\n// from \"./commented\" is read like code\n").unwrap();
    for (path, text) in [(module.join("a").join("s.json"), "{}"), (outside.join("lib.ts"), "export const y=1;"), (module.join("a").join("late.mjs"), ""), (module.join("a").join("side.js"), ""), (module.join("a").join("commented"), "")] { fs::write(path, text).unwrap(); }
    let sources = crate::code::module_sources(&module).unwrap();
    assert_eq!(sources, vec!["a/🟦️.ts".to_owned()]);
    assert_eq!(crate::code::import_closure(&module, &sources).unwrap(), vec!["../shared/lib.ts", "a/commented", "a/late.mjs", "a/s.json", "a/side.js"]);
    assert_eq!(crate::code::specifiers("x from \"./a\"; xfrom \"./no\"; import(\"./b\") import './c'"), vec!["./a", "./b", "./c"]);
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn every_fleet_verdict_vector_is_reproduced() {
    for row in fixture()["verdicts"].as_array().unwrap() {
        let mut input = json!({"now": row["now"], "heads": row["heads"], "attestations": row["attestations"], "retirements": row["retirements"]});
        if row.get("registered").is_some() { input["registered"] = row["registered"].clone(); }
        assert_eq!(judge_fleet(&input), row["expected"], "{}", row["name"]);
    }
}

#[test]
fn every_agreement_vector_is_reproduced() {
    for row in fixture()["agreements"].as_array().unwrap() {
        let input = json!({"now": row["now"], "heads": row["heads"], "attestations": row["attestations"], "retirements": row["retirements"], "windows": row["windows"]});
        assert_eq!(judge_fleet(&input), row["expected"], "{}", row["name"]);
    }
}

#[test]
fn every_git_evidence_vector_is_reproduced() {
    for row in fixture()["gitComparisons"].as_array().unwrap() {
        for (left, right) in [(&row["left"], &row["right"]), (&row["right"], &row["left"])] {
            let found = compare_checkpoints(&json!({"git": left}), &json!({"git": right}), row["left"]["wallMs"].as_u64().unwrap(), &windows_from_value(&Value::Null));
            assert_eq!(found.known.contains("git"), row["known"] == true, "{}", row["name"]);
            assert_eq!(json!(found.items.iter().map(|item| json!({"field": item.field, "same": item.same})).collect::<Vec<_>>()), row["compared"], "{}", row["name"]);
        }
    }
}

#[test]
fn every_bucketing_vector_is_reproduced() {
    let fixture = fixture();
    for row in fixture["bucketing"]["paths"].as_array().unwrap() { assert_eq!(bucket_of(row["path"].as_str().unwrap()) as u64, row["bucket"].as_u64().unwrap(), "{}", row["path"]); }
    for row in fixture["bucketing"]["gitPaths"].as_array().unwrap() { assert_eq!(git_path(row["path"].as_str().unwrap()), row["git"] == true, "{}", row["path"]); }
    for row in fixture["bucketing"]["manifests"].as_array().unwrap() {
        let list = terms(&row["entries"]);
        assert_eq!(recompute_buckets(list.iter().map(|(a, b, c)| (a.as_str(), b.as_str(), c.as_str()))), row["buckets"].as_str().unwrap(), "{}", row["name"]);
    }
    for row in fixture["bucketing"]["views"].as_array().unwrap() {
        let lines: Vec<String> = row["lines"].as_array().unwrap().iter().map(|line| line.as_str().unwrap().to_owned()).collect();
        assert_eq!(view_buckets(&lines), row["buckets"].as_str().unwrap(), "{}", row["name"]);
        assert_eq!(bucket_mask(row["pending"].as_array().unwrap().iter().map(|bucket| bucket.as_u64().unwrap() as usize)), row["mask"].as_str().unwrap());
    }
}

/// 🧺️ A replica deep in a cold join attests the most queued blobs (the uniqueness check of the validator costs a node per pair, so more than 256 exceed its 65536 nodes) and a first drift cycle without `finishedMs`; both stay inside the closed document limit instead of refusing the whole attestation.
#[test]
fn a_deep_backlog_and_a_running_first_drift_cycle_still_write_an_attestation() {
    let store = scratch("deep");
    let mut attestation = fixture()["verdicts"][0]["attestations"]["a"].clone();
    let blobs: Vec<String> = (0..256).map(|index| format!("{index:064x}")).collect();
    attestation["queue"] = json!({"incoming": 600_000, "checkout": 5_000, "blobs": blobs});
    attestation["driftAudit"] = json!({"running": true, "startedMs": 1, "cycles": 0, "checked": 0, "matched": 0, "restored": 0, "restoredTotal": 0, "pending": 0, "recent": 0, "held": 0, "skipped": 0, "bytes": 0});
    write_attestation(&store, &attestation).unwrap();
    assert!(attestation.to_string().len() < 65_536);
    attestation["queue"]["blobs"] = json!((0..257).map(|index| format!("{index:064x}")).collect::<Vec<_>>());
    assert!(write_attestation(&store, &attestation).is_err());
}

#[test]
fn the_records_of_the_store_are_closed_read_back_and_legacy_ones_are_marked() {
    let store = scratch("store");
    let attestation = fixture()["verdicts"][0]["attestations"]["a"].clone();
    write_attestation(&store, &attestation).unwrap();
    assert_eq!(read_attestation(&store, "a").unwrap(), attestation);
    assert!(write_attestation(&store, &json!({"version": 1})).is_err());
    let mut legacy = attestation.clone();
    legacy["originId"] = json!("b");
    legacy.as_object_mut().unwrap().remove("guards");
    legacy.as_object_mut().unwrap().remove("latency");
    let directory = store.join("v1").join("origins").join("b");
    fs::create_dir_all(&directory).unwrap();
    fs::write(directory.join("attest.json"), legacy.to_string()).unwrap();
    let found = read_attestation(&store, "b").unwrap();
    assert!(found["legacy"] == true && found["guards"].is_null() && found["latency"] == silent_latency());
    fs::write(directory.join("attest.json"), "{torn").unwrap();
    assert!(read_attestation(&store, "b").is_none());
    assert_eq!(read_attestations(&store).keys().collect::<Vec<_>>(), vec!["a"]);
    let retirement = json!({"version": 1, "originId": "b", "by": "a", "hlc": "0000009990000-000000-a", "wallMs": 9_990_000, "reason": "gone", "retired": true});
    write_retirement(&store, &retirement).unwrap();
    assert_eq!(read_retirement(&store, "b").unwrap(), retirement);
    assert!(read_retirement(&store, "a").is_none());
    let _ = fs::remove_dir_all(&store);
}

#[test]
fn the_digest_of_a_real_worktree_equals_the_one_the_typescript_twin_reports() {
    let (Ok(worktree), Ok(expected)) = (std::env::var("SEMIO_ATTEST_WORKTREE"), std::env::var("SEMIO_ATTEST_EXPECTED")) else { return };
    assert_eq!(code_digest(&crate::code::code_root(std::path::Path::new(&worktree))).unwrap(), expected);
}

fn native_tree(label: &str) -> PathBuf {
    let root = scratch(label);
    for (path, text) in [("Cargo.lock", "lock"), ("Cargo.toml", "[workspace]"), ("🧰️framework/a/🦀️.rs", "fn a(){}"), ("🧰️framework/a/🧬️schema/🔣️.json", "{}")] {
        let target = path.split('/').fold(root.clone(), |base, part| base.join(part));
        fs::create_dir_all(target.parent().unwrap()).unwrap();
        fs::write(target, text).unwrap();
    }
    root
}

#[test]
fn the_native_digest_is_the_sha256_of_path_length_and_bytes_that_python_computes() {
    let root = native_tree("native-vector");
    assert_eq!(crate::code::native_digest(&root).unwrap(), "58c4881bb0e7fcffb63149412cbe982eccba719c1ce1795617b082da83eea576");
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn the_native_digest_moves_with_rust_and_schemas_but_not_with_typescript_tests_or_project_metadata() {
    let root = native_tree("native-moves");
    let before = crate::code::native_digest(&root).unwrap();
    for (path, text) in [("🧰️framework/a/🟦️.ts", "export {}"), ("🧰️framework/a/🧪️tests/🦀️.rs", "fn t(){}"), ("🧰️framework/a/📋️project.json", "{}"), ("🧰️framework/a/🧫️fixtures/x.json", "{}"), ("🧰️framework/a/target/x.rs", "x"), ("🟦️.ts", "x")] {
        let target = path.split('/').fold(root.clone(), |base, part| base.join(part));
        fs::create_dir_all(target.parent().unwrap()).unwrap();
        fs::write(target, text).unwrap();
    }
    assert_eq!(crate::code::native_digest(&root).unwrap(), before);
    fs::write(root.join("🧰️framework").join("a").join("🦀️.rs"), "fn a(){1}").unwrap();
    let rust = crate::code::native_digest(&root).unwrap();
    assert_ne!(rust, before);
    fs::write(root.join("🧰️framework").join("a").join("🧬️schema").join("🔣️.json"), "{\"a\":1}").unwrap();
    assert_ne!(crate::code::native_digest(&root).unwrap(), rust);
    let mut probe = crate::code::NativeProbe::new(root.clone(), std::time::Duration::from_secs(3600));
    let held = probe.digest();
    fs::write(root.join("Cargo.lock"), "other").unwrap();
    assert_eq!(probe.digest(), held);
    let _ = fs::remove_dir_all(&root);
}

struct Quiet;

impl Ports for Quiet {
    fn now(&self) -> u64 { 1_000_000 }
    fn code(&mut self) -> Option<String> { Some("d".repeat(64)) }
    fn reachable(&mut self) -> bool { true }
    fn admit(&mut self, _digest: &str) -> Result<(), String> { Ok(()) }
    fn git(&mut self) -> Option<GitFacts> { Some(GitFacts { present: false, head: None, commit: None, index_tree: None, observation: None }) }
}

#[test]
fn the_attestation_names_the_daemon_digest_and_the_adopted_snapshot_of_the_shared_vector() {
    let vectors: Value = serde_json::from_str(include_str!("🧫️fixtures/daemon-identity.json")).unwrap();
    for row in vectors["identity"].as_array().unwrap() {
        let store = std::env::temp_dir().join(format!("attester-identity-{}-{}", std::process::id(), row["id"].as_str().unwrap().replace(' ', "-")));
        let _ = fs::remove_dir_all(&store);
        fs::create_dir_all(&store).unwrap();
        let mut options = Options::new(store.clone(), "a1", "g1", "linux");
        options.snapshot = row["snapshot"].as_str().map(str::to_owned);
        let mut attester = Attester::new(Quiet, options);
        assert!(attester.start());
        let snapshot = Snapshot { sync: true, files: 1, expected: None, unappliable: None, manifest_rows: None, manifest_digest: None, manifest_finding: None, manifest_explained: None, manifest_judged: None, drift_audit: None, publish_ground: None, manifest_basis: None, manifest_heads: None, queue_blobs: Vec::new(), manifest: "1".repeat(64), cursors: Default::default(), incoming: 0, checkout: 0, hlc: "0000001000000-000000-a1".into(), buckets: None, busy: false };
        assert_eq!(attester.tick(&snapshot), Tick::Written);
        let written = read_attestation(&store, "a1").unwrap();
        assert_eq!(written["daemonDigest"], written["code"], "{}", row["id"]);
        assert_eq!(written["daemonDigest"], json!("d".repeat(64)));
        assert_eq!(written.get("snapshot"), row["snapshot"].as_str().map(|value| json!(value)).as_ref(), "{}", row["id"]);
        let _ = fs::remove_dir_all(&store);
    }
}

#[test]
fn the_attestation_names_the_blobs_of_the_queued_puts_only_when_there_are_some() {
    let store = std::env::temp_dir().join(format!("attester-queue-blobs-{}", std::process::id()));
    let _ = fs::remove_dir_all(&store);
    fs::create_dir_all(&store).unwrap();
    let mut attester = Attester::new(Quiet, Options::new(store.clone(), "a1", "g1", "linux"));
    assert!(attester.start());
    let mut snapshot = Snapshot { sync: true, files: 1, expected: None, unappliable: None, manifest_rows: None, manifest_digest: None, manifest_finding: None, manifest_explained: None, manifest_judged: None, drift_audit: None, publish_ground: None, manifest_basis: None, manifest_heads: None, queue_blobs: vec!["a".repeat(64), "b".repeat(64)], manifest: "1".repeat(64), cursors: Default::default(), incoming: 2, checkout: 2, hlc: "0000001000000-000000-a1".into(), buckets: None, busy: false };
    assert_eq!(attester.tick(&snapshot), Tick::Written);
    assert_eq!(read_attestation(&store, "a1").unwrap()["queue"], json!({"incoming": 2, "checkout": 2, "blobs": ["a".repeat(64), "b".repeat(64)]}));
    snapshot.queue_blobs = Vec::new();
    snapshot.incoming = 0;
    snapshot.checkout = 0;
    snapshot.hlc = "0000002000000-000000-a1".into();
    let mut later = Attester::new(Quiet, Options::new(store.clone(), "a1", "g1", "linux"));
    assert!(later.start());
    assert_eq!(later.tick(&snapshot), Tick::Written);
    assert_eq!(read_attestation(&store, "a1").unwrap()["queue"], json!({"incoming": 0, "checkout": 0}));
    let _ = fs::remove_dir_all(&store);
}

#[test]
fn a_full_attestation_that_its_schema_refuses_is_replaced_by_the_plain_one_so_the_machine_stays_visible() {
    let store = scratch("plain");
    let mut attester = Attester::new(Quiet, Options::new(store.clone(), "a1", "g1", "linux"));
    assert!(attester.start());
    let snapshot = Snapshot { sync: true, files: 1, expected: None, unappliable: None, manifest_rows: Some(3), manifest_digest: Some("0".repeat(16)), manifest_finding: Some(String::new()), manifest_explained: None, manifest_judged: None, drift_audit: None, publish_ground: None, manifest_basis: None, manifest_heads: None, queue_blobs: vec!["a".repeat(64), "a".repeat(64)], manifest: "1".repeat(64), cursors: Default::default(), incoming: 5, checkout: 5, hlc: "0000001000000-000000-a1".into(), buckets: None, busy: false };
    assert_eq!(attester.tick(&snapshot), Tick::Written, "a refused full record must not leave the machine silent");
    let written = read_attestation(&store, "a1").unwrap();
    assert_eq!(written["sync"], false, "a machine whose state cannot be attested in full does not claim to be in sync");
    assert_eq!(written["queue"], json!({"incoming": 5, "checkout": 5}));
    assert_eq!(written["failures"][0]["kind"], "attest-refused");
    assert!(written.get("manifestFinding").is_none() && written.get("manifestRows").is_none());
    assert!(attester.refusal().is_some_and(|reason| !reason.is_empty()));
    assert_eq!(written["faults"][0]["kind"], "attest-refused");
    assert_eq!(written["faults"][0]["en"].as_str(), attester.refusal());
    let _ = fs::remove_dir_all(&store);
}

#[test]
fn a_self_check_that_misses_a_module_is_incomplete_and_retryable_of_the_shared_vector() {
    let vectors: Value = serde_json::from_str(include_str!("🧫️fixtures/daemon-identity.json")).unwrap();
    for row in vectors["incomplete"].as_array().unwrap() {
        let reason = row["reason"].as_str().unwrap();
        assert_eq!(incomplete_check(reason), row["incomplete"].as_bool().unwrap(), "{}", row["id"]);
        assert_eq!(retryable_check(reason), row["incomplete"].as_bool().unwrap() || reason.starts_with("self-check timed out"), "{}", row["id"]);
    }
}


#[test]
fn a_restart_directive_is_written_closed_and_read_with_one_file() {
    let store = scratch("restart");
    let directive = json!({"version": 1, "originId": "b", "by": "a", "nonce": "0123456789abcdef", "wallMs": 5, "reason": "adopt"});
    assert!(read_restart(&store, "b").is_none());
    write_restart(&store, &directive).unwrap();
    assert_eq!(read_restart(&store, "b").unwrap(), directive);
    assert!(read_restart(&store, "a").is_none());
    assert!(write_restart(&store, &json!({"version": 1, "originId": "b", "by": "a", "nonce": "zz", "wallMs": 5, "reason": "x"})).is_err());
}

#[test]
fn sweep_deferral_follows_the_shared_vectors() {
    let vectors: Value = serde_json::from_str(include_str!("🕰️reload-coalescing/🔣️.json")).unwrap();
    for row in vectors["sweepDeferral"].as_array().unwrap() {
        let got = crate::attester::sweep_deferred(row["sweeping"].as_bool().unwrap(), row["dueSeconds"].as_u64().unwrap() * 1000, row["limitSeconds"].as_u64().unwrap() * 1000);
        assert_eq!(got, row["deferred"].as_bool().unwrap());
    }
}

#[test]
fn the_build_that_embeds_the_native_digest_watches_every_file_the_digest_reads() {
    let root = native_tree("native-watched");
    let watched = crate::code::native_watched(&root);
    assert_eq!(watched, vec![root.join("Cargo.toml"), root.join("Cargo.lock"), root.join("🧰️framework")]);
    for path in crate::code::native_sources(&root).unwrap() {
        let file = path.split('/').fold(root.clone(), |base, part| base.join(part));
        assert!(watched.iter().any(|entry| file.starts_with(entry)), "{path} is read by the digest and watched by no path");
    }
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn the_retirement_authorities_follow_the_shared_vectors() {
    for row in fixture()["retirementAuthorities"].as_array().unwrap() { assert_eq!(retirement_honored(&row["record"], row["authorRetired"].as_bool().unwrap()), row["honored"].as_bool().unwrap(), "{}", row["name"]); }
}

#[test]
fn the_breach_record_of_a_retired_author_reads_as_the_record_before_it() {
    let store = scratch("authority");
    let record = |by: &str, retired: bool, ms: u64, reason: &str, extra: Value| { let mut base = json!({"version": 1, "originId": "m03", "by": by, "hlc": format!("{ms:013}-000000-{by}"), "wallMs": ms, "reason": reason, "retired": retired}); base.as_object_mut().unwrap().extend(extra.as_object().unwrap().clone()); base };
    let probation = record("g1-server", false, 1_700_000, "", json!({"probation": {"untilMs": 9_000_000}}));
    write_retirement(&store, &probation).unwrap();
    let breach = record("m06", true, 1_900_000, "probation: a put of a.ts differs from the head of its path", json!({"autoLift": true}));
    semio_framework_replica_journal::store::replace_origin_file(&store, "m03", "retired.json", &breach.to_string()).unwrap();
    assert_eq!(read_retirement(&store, "m03").unwrap(), breach, "the author m06 is not retired");
    semio_framework_replica_journal::store::replace_origin_file(&store, "m06", "retired.json", &record("g1-server", true, 1_000_000, "stale-base-write", json!({})).to_string().replace("m03", "m06")).unwrap();
    assert_eq!(read_retirement(&store, "m03").unwrap()["by"], "g1-server", "the breach of the retired m06 reads as the record before it");
    let _ = fs::remove_dir_all(&store);
}

#[test]
fn the_audit_kinds_follow_the_shared_vectors() {
    for row in fixture()["retirementAudits"].as_array().unwrap() { assert_eq!(retirement_audit_kind(&row["record"]), row["kind"].as_str().unwrap(), "{}", row["name"]); }
}

#[test]
fn every_write_of_a_retirement_record_appends_who_when_why_and_the_code_digest_before_the_record_is_replaced() {
    let store = scratch("audit");
    let record = |retired: bool, ms: u64, extra: Value| { let mut base = json!({"version": 1, "originId": "m03", "by": "g1-server", "hlc": format!("{ms:013}-000000-g1-server"), "wallMs": ms, "reason": if retired { "stale puts" } else { "" }, "retired": retired}); for (key, value) in extra.as_object().cloned().unwrap_or_default() { base[key] = value; } base };
    for (retired, ms, extra) in [(true, 1_700_000_000_000u64, json!({})), (true, 1_700_000_000_001, json!({"autoLift": true})), (false, 1_700_000_000_002, json!({"probation": {"untilMs": 1_700_003_600_000u64}}))] { write_retirement(&store, &record(retired, ms, extra)).unwrap(); }
    assert!(write_retirement(&store, &record(false, 1_700_000_000_003, json!({}))).is_err(), "a lift without probation is refused: no origin is re-admitted unwatched");
    let rows = read_retirement_audit(&store, "m03");
    assert_eq!(rows.iter().map(|row| row["kind"].as_str().unwrap()).collect::<Vec<_>>(), vec!["retire", "arm", "probation"], "the refused lift left no row");
    assert!(rows.iter().all(|row| row["record"]["by"] == "g1-server" && row["atMs"].as_u64().unwrap() > 1_700_000_000_000 && row["code"].as_str().unwrap().len() == 64));
    assert_eq!(rows[0]["record"]["reason"], "stale puts");
    assert_eq!(read_retirement(&store, "m03").unwrap()["retired"], false, "the latest record stands next to its history");
    fs::OpenOptions::new().append(true).open(retired_audit_path(&store, "m03")).unwrap().write_all(b"{torn\n").unwrap();
    assert_eq!(read_retirement_audit(&store, "m03").len(), 3, "a torn row is skipped");
    assert!(write_retirement(&store, &record(true, 1, json!({"originId": "../x"}))).is_err());
    let _ = fs::remove_dir_all(&store);
}

#[test]
fn a_retirement_is_stamped_with_the_digest_of_the_injected_code_probe() {
    let store = scratch("probe");
    let digest = "c".repeat(64);
    let calls = std::cell::Cell::new(0);
    let probe = || { calls.set(calls.get() + 1); digest.clone() };
    for ms in [1_700_000_000_000u64, 1_700_000_000_001] {
        let record = json!({"version": 1, "originId": "m03", "by": "g1-server", "hlc": format!("{ms:013}-000000-g1-server"), "wallMs": ms, "reason": "stale puts", "retired": true});
        write_retirement_with(&store, &record, &probe).unwrap();
    }
    assert_eq!(calls.get(), 2);
    assert_eq!(read_retirement_audit(&store, "m03").iter().map(|row| row["code"].as_str().unwrap().to_owned()).collect::<Vec<_>>(), vec![digest.clone(), digest]);
}

#[test]
fn the_heads_record_is_written_closed_beside_the_attestation_and_read_back_only_for_its_own_origin() {
    let store = scratch("heads");
    let record = json!({"version": 1, "originId": "g1-m02", "wallMs": 5, "cursors": {"g1-m01": {"segment": 1, "bytes": 2}}, "rows": 1, "root": "0123456789abcdef", "buckets": "0".repeat(2048), "floor": "", "sample": [{"path": "a.ts", "hlc": "1797564000000-000000-g1-m01"}]});
    write_heads(&store, &record).unwrap();
    assert_eq!(read_heads(&store, "g1-m02"), Some(record.clone()));
    assert!(heads_path(&store, "g1-m02").ends_with("origins/g1-m02/heads.json"));
    assert_eq!(read_heads(&store, "g1-m03"), None);
    for damaged in [json!({"extra": 1}), json!({"root": "xyz"}), json!({"floor": "now"}), json!({"sample": [{"path": "", "hlc": "1"}]})] {
        let mut broken = record.clone();
        for (key, value) in damaged.as_object().unwrap() { broken[key] = value.clone(); }
        assert!(write_heads(&store, &broken).is_err(), "{damaged}");
    }
    assert_eq!(read_heads(&store, "g1-m02"), Some(record), "a refused record leaves the file as it was");
}

#[test]
fn every_role_closure_vector_of_the_resilience_fixture_is_reproduced() {
    let shared: Value = serde_json::from_str(include_str!("../../🛡️resilience/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    for row in shared["roleClosure"].as_array().unwrap() {
        let root = scratch("role-closure");
        for file in row["files"].as_array().unwrap() {
            let target = file["path"].as_str().unwrap().split('/').fold(root.clone(), |base, part| base.join(part));
            fs::create_dir_all(target.parent().unwrap()).unwrap();
            fs::write(target, file["text"].as_str().unwrap()).unwrap();
        }
        let names = |value: &Value| value.as_array().unwrap().iter().map(|name| name.as_str().unwrap().to_owned()).collect::<Vec<_>>();
        let (files, holes) = crate::code::role_closure(&root, &names(&row["entries"]), &names(&row["extensions"]));
        assert_eq!(files, names(&row["expected"]["files"]), "{}", row["name"]);
        let wanted: Vec<(String, String, String)> = row["expected"]["holes"].as_array().unwrap().iter().map(|hole| (hole["kind"].as_str().unwrap().to_owned(), hole["path"].as_str().unwrap().to_owned(), hole["target"].as_str().unwrap().to_owned())).collect();
        assert_eq!(holes.iter().map(|hole| (hole.kind.to_owned(), hole.path.clone(), hole.target.clone())).collect::<Vec<_>>(), wanted, "{}", row["name"]);
        let _ = fs::remove_dir_all(&root);
    }
}

#[test]
fn a_static_import_written_without_spaces_is_found_and_a_type_only_import_is_not() {
    let text = |source: &str| crate::code::without_comments(source);
    let found = |source: &str| crate::code::static_specifiers(&text(source));
    assert_eq!(found("import{a}from\"./a.ts\";\nimport b from './b.ts';\nexport*from\"./c.ts\";\nimport\"./d.ts\";\nimport {\n  e,\n} from \"./e.ts\";"), vec!["./a.ts", "./b.ts", "./c.ts", "./d.ts", "./e.ts"]);
    assert!(found("import type {T} from \"./t.ts\";\nexport type {U} from \"./u.ts\";\nimport type{V}from\"./v.ts\";\nconst l = import(\"./l.ts\");").is_empty());
    assert!(found("/** import a from \"./a.ts\" */\n// import \"./b.ts\";\n").is_empty());
    assert_eq!(crate::code::url_reads(&text("const a = new URL(\"./x.json\", import.meta.url), b = new URL('../y.mjs');\nconst c = new URL(`./${n}.json`, u), d = new URL(\"./z.json\" + s, u), e = new URL(\"https://h/x.json\");")), vec!["./x.json", "../y.mjs"]);
}
