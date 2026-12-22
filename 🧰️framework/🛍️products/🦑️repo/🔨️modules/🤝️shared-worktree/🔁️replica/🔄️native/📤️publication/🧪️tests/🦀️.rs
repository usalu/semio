//! 🧪️ The publication of native binaries on scratch stores: the upgrade rule plays the fixture of the schema (the Python oracle plays the same rows), publication and staging run against real directories.
//! @see ../../🧪️tests/🧫️fixtures/🔣️.json `upgrade`

use super::*;
use super::super::binary;
use serde_json::Value;
use std::time::{SystemTime, UNIX_EPOCH};

const TARGET: &str = "darwin-aarch64";

fn temp(label: &str) -> PathBuf {
    static COUNT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let path = std::env::temp_dir().join(format!("publication-{label}-{}-{}-{}", std::process::id(), SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos(), COUNT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)));
    fs::create_dir_all(&path).unwrap();
    fs::canonicalize(path).unwrap()
}

fn program(directory: &Path, name: &str, text: &str) -> PathBuf { let path = directory.join(name); fs::write(&path, text).unwrap(); path }

fn text(value: &Value) -> Option<String> { value.as_str().map(str::to_owned) }

#[test]
fn the_upgrade_rule_gives_the_verdict_of_every_row_of_the_fixture() {
    let fixture: Value = serde_json::from_str(include_str!("../../🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    for row in fixture["upgrade"].as_array().unwrap() {
        let records: Vec<Record> = row["records"].as_array().unwrap().iter().map(|record| Record { target: record["target"].as_str().unwrap().to_owned(), sha256: record["sha256"].as_str().unwrap().to_owned(), bytes: 1, source_digest: text(&record["sourceDigest"]), generation: None, promoted: record["promoted"].as_bool().unwrap(), published_ms: record["publishedAtMs"].as_u64().unwrap(), publisher: record["publisher"].as_str().unwrap_or("g1-m01").to_owned(), release: None, directory: PathBuf::new(), withdrawn: record["withdrawn"].as_bool().unwrap().then(|| "withdrawn".to_owned()) }).filter(|record| record.target == row["target"].as_str().unwrap()).collect();
        let installed = Installed { sha256: text(&row["installed"]["sha256"]), mtime_ms: row["installed"]["mtimeMs"].as_u64(), source_digest: text(&row["installed"]["sourceDigest"]) };
        let expected = match (row["expect"]["action"].as_str().unwrap(), text(&row["expect"]["sha256"])) { ("none", _) => Upgrade::Absent, ("current", _) => Upgrade::Current, (_, Some(sha)) => Upgrade::Stage(sha), _ => panic!("a stage row names its sha256") };
        assert_eq!(upgrade(&records, &installed, row["nowMs"].as_u64().unwrap()), expected, "{}", row["name"]);
    }
}

#[test]
fn promotion_proofs_and_markers_follow_the_shared_vectors_and_a_flight_promotes_once() {
    let fixture: Value = serde_json::from_str(include_str!("../../🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    for row in fixture["proof"].as_array().unwrap() {
        assert_eq!(promotion_proof(row["target"].as_str().unwrap(), row["sha256"].as_str().unwrap(), row["sourceDigest"].as_str(), row["flight"].as_str().unwrap(), row["promotedAtMs"].as_u64().unwrap()), row["proof"].as_str().unwrap(), "{}", row["name"]);
    }
    for row in fixture["promotion"].as_array().unwrap() {
        let record = Record { target: row["record"]["target"].as_str().unwrap().to_owned(), sha256: row["record"]["sha256"].as_str().unwrap().to_owned(), bytes: 1, source_digest: text(&row["record"]["sourceDigest"]), generation: None, published_ms: 1, publisher: "g1-m01".to_owned(), release: None, directory: PathBuf::new(), promoted: false, withdrawn: None };
        assert_eq!(promotion_holds(&record, &row["marker"]), row["holds"].as_bool().unwrap(), "{}", row["name"]);
    }
    let (store, scratch) = (temp("promotion-store"), temp("promotion-source"));
    let (machine, digest) = (super::super::target(), "a".repeat(64));
    let file = program(&scratch, "repo", "native binary");
    assert_eq!(publish(&store, &machine, &file, Some(&digest), None, "g1-m01", 1000), Ok(true));
    assert!(!records(&store, &machine)[0].promoted, "a published binary is not promoted");
    assert_eq!(upgrade(&records(&store, &machine), &Installed::default(), 2000), Upgrade::Absent, "an unpromoted record is never staged");
    assert_eq!(promote(&store, &machine, None, "flight-86", 3000), Ok(true));
    assert_eq!(promote(&store, &machine, None, "flight-86", 3001), Ok(false));
    assert!(records(&store, &machine)[0].promoted);
    assert!(matches!(upgrade(&records(&store, &machine), &Installed::default(), 4000), Upgrade::Stage(_)));
    assert!(promote(&store, &machine, None, "", 1).is_err());
    assert!(promote(&store, &machine, Some(&"9".repeat(64)), "flight-86", 1).is_err());
}

#[test]
fn a_running_daemon_is_held_as_the_shared_hold_vectors_say() {
    let fixture: Value = serde_json::from_str(include_str!("../../🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    for row in fixture["hold"].as_array().unwrap() {
        let held = upgrade_hold(row["uptimeMs"].as_u64().unwrap(), row["topPublishedAtMs"].as_u64().unwrap(), row["rebaselineAgeMs"].as_u64(), row["nowMs"].as_u64().unwrap());
        assert_eq!(held, row["expect"].as_str(), "{}", row["name"]);
    }
}

#[test]
fn a_rebaseline_holds_a_takeover_for_the_bound_of_the_schema_and_not_longer() {
    let schema: Value = serde_json::from_str(include_str!("../../🧬️schema/🔣️.json")).unwrap();
    let bound = schema["definitions"]["Publication"]["const"]["rebaselineHoldMaximumMilliseconds"].as_u64().unwrap();
    assert_eq!(upgrade_hold(bound * 5, 0, Some(bound - 1), bound * 5), Some("rebaseline"));
    assert_eq!(upgrade_hold(bound * 5, 0, Some(bound), bound * 5), None);
}

#[test]
fn a_running_daemon_promotes_its_record_as_the_shared_verify_vectors_say() {
    let fixture: Value = serde_json::from_str(include_str!("../../🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    for row in fixture["verify"].as_array().unwrap() {
        let due = promotion_due(row["uptimeMs"].as_u64().unwrap(), row["running"].as_str(), row["sha256"].as_str().unwrap(), row["healthy"].as_bool().unwrap(), row["promoted"].as_bool().unwrap(), row["rebaselineAgeMs"].as_u64());
        assert_eq!(due, row["expect"].as_bool().unwrap(), "{}", row["name"]);
    }
}

#[test]
fn the_age_of_a_rebaseline_is_the_time_since_its_marker_and_none_once_resynced() {
    let worktree = temp("rebaseline");
    assert_eq!(rebaseline_age(&worktree, 10_000), None);
    let boot = worktree.join(".cache/f/boot");
    fs::create_dir_all(&boot).unwrap();
    fs::write(boot.join("rebaseline.json"), "{}").unwrap();
    let marked = fs::metadata(boot.join("rebaseline.json")).unwrap().modified().unwrap().duration_since(UNIX_EPOCH).unwrap().as_millis() as u64;
    assert_eq!(rebaseline_age(&worktree, marked + 7000), Some(7000));
    assert_eq!(rebaseline_age(&worktree, marked.saturating_sub(5000)), Some(0));
    fs::write(boot.join("resynced.json"), "{}").unwrap();
    assert_eq!(rebaseline_age(&worktree, marked + 7000), None);
    fs::remove_dir_all(worktree).unwrap();
}

#[test]
fn a_daemon_promotes_only_the_binary_it_runs_after_its_dwell_and_never_during_a_rebaseline() {
    let (store, entry, scratch) = (temp("store"), temp("entry"), temp("source"));
    let source = "b".repeat(64);
    let file = program(&scratch, "repo", "running binary");
    stage(&entry, &file, &source, &|_| Ok(())).unwrap();
    let started = fs::metadata(binary(&entry)).unwrap().modified().unwrap().duration_since(UNIX_EPOCH).unwrap().as_millis() as u64;
    publish(&store, TARGET, &file, Some(&source), None, "g1-m01", started + 1).unwrap();
    let dwell = ROOT["definitions"]["Publication"]["const"]["promotionDwellMilliseconds"].as_u64().unwrap();
    let hold = |uptime_ms, rebaseline_age_ms| Hold { uptime_ms, rebaseline_age_ms };
    let now = started + dwell + 5;
    assert_eq!(promote_running(&entry, &store, TARGET, now, hold(dwell - 1, None), "dwell:g1-m01"), Ok(false));
    assert_eq!(promote_running(&entry, &store, TARGET, now, hold(dwell + 1, Some(5)), "dwell:g1-m01"), Ok(false));
    assert_eq!(promote_running(&entry, &store, TARGET, now, hold(dwell + 10, None), "dwell:g1-m01"), Ok(false), "a binary newer than the start of the daemon is not the one that runs");
    assert!(!records(&store, TARGET)[0].promoted);
    assert_eq!(promote_running(&entry, &store, TARGET, now, hold(dwell + 1, None), "dwell:g1-m01"), Ok(true));
    assert!(records(&store, TARGET)[0].promoted);
    assert_eq!(promote_running(&entry, &store, TARGET, now, hold(dwell + 1, None), "dwell:g1-m01"), Ok(false));
    for directory in [store, entry, scratch] { fs::remove_dir_all(directory).unwrap(); }
}

#[test]
fn a_published_binary_is_listed_once_and_only_the_newest_records_stay() {
    let (store, scratch) = (temp("store"), temp("source"));
    let file = program(&scratch, "repo", "one");
    assert_eq!(publish(&store, TARGET, &file, Some(&"a".repeat(64)), None, "g1-m01", 1000), Ok(true));
    assert_eq!(publish(&store, TARGET, &file, Some(&"a".repeat(64)), None, "g1-m01", 2000), Ok(false));
    let held = records(&store, TARGET);
    assert_eq!((held.len(), held[0].published_ms, held[0].source_digest.clone(), held[0].bytes), (1, 1000, Some("a".repeat(64)), 3));
    assert!(records(&store, "win32-x86_64").is_empty());
    for (index, body) in ["two", "three", "four", "five", "six"].iter().enumerate() { publish(&store, TARGET, &program(&scratch, "repo", body), None, None, "g1-m01", 3000 + index as u64).unwrap(); }
    let held = records(&store, TARGET);
    assert_eq!(held.iter().map(|record| record.published_ms).collect::<Vec<_>>(), vec![3004, 3003, 3002, 3001]);
    assert!(held.iter().all(|record| record.directory.join(binary_name()).is_file()));
    assert!(fs::read_dir(parent(&store, TARGET)).unwrap().flatten().all(|row| !row.file_name().to_string_lossy().starts_with('.')));
}

#[test]
fn a_malformed_or_oversized_record_is_skipped() {
    let (store, scratch) = (temp("store"), temp("source"));
    publish(&store, TARGET, &program(&scratch, "repo", "good"), None, None, "g1-m01", 1000).unwrap();
    let broken = parent(&store, TARGET).join("000000000000002-ffffffffffffffff");
    fs::create_dir_all(&broken).unwrap();
    fs::write(broken.join("native.json"), "{\"version\":1}").unwrap();
    let huge = parent(&store, TARGET).join("000000000000003-eeeeeeeeeeeeeeee");
    fs::create_dir_all(&huge).unwrap();
    fs::write(huge.join("native.json"), " ".repeat(8192)).unwrap();
    assert_eq!(records(&store, TARGET).len(), 1);
}

#[test]
fn a_worker_stages_the_newest_binary_of_its_target_and_records_the_source_digest() {
    let (store, entry, scratch) = (temp("store"), temp("entry"), temp("source"));
    let source = "b".repeat(64);
    publish(&store, TARGET, &program(&scratch, "repo", "new binary"), Some(&source), Some(&"c".repeat(64)), "g1-m01", 5000).unwrap();
    promote(&store, TARGET, None, "flight-test", 1).unwrap();
    stage(&entry, &program(&scratch, "old", "old binary"), &"d".repeat(64), &|_| Ok(())).unwrap();
    let old = fs::metadata(binary(&entry)).unwrap().modified().unwrap();
    assert!(old.duration_since(UNIX_EPOCH).unwrap().as_millis() as u64 > 5000, "the staged old binary is newer than the publication: a copy of a human is never replaced");
    assert_eq!(upgrade_from_store(&entry, &store, TARGET, 6000, None, &|_| Ok(None)), Ok(None));
    let now = old.duration_since(UNIX_EPOCH).unwrap().as_millis() as u64;
    let next = "f".repeat(64);
    publish(&store, TARGET, &program(&scratch, "repo", "newer binary"), Some(&next), None, "g1-m01", now + 10_000).unwrap();
    promote(&store, TARGET, None, "flight-test", 1).unwrap();
    let staged = upgrade_from_store(&entry, &store, TARGET, now + 20_000, None, &|_| Ok(Some(next.clone()))).unwrap();
    assert!(staged.is_some());
    assert_eq!(fs::read_to_string(binary(&entry)).unwrap(), "newer binary");
    assert_eq!(installed_digest(&entry), Some(next));
    assert_eq!(upgrade_from_store(&entry, &store, TARGET, now + 30_000, None, &|_| Ok(None)), Ok(None));
}

#[test]
fn a_payload_that_differs_from_its_record_or_names_other_sources_is_never_staged() {
    let (store, entry, scratch) = (temp("store"), temp("entry"), temp("source"));
    publish(&store, TARGET, &program(&scratch, "repo", "payload"), Some(&"b".repeat(64)), None, "g1-m01", 5000).unwrap();
    promote(&store, TARGET, None, "flight-test", 1).unwrap();
    let held = records(&store, TARGET);
    assert!(upgrade_from_store(&entry, &store, TARGET, 6000, None, &|_| Ok(Some("e".repeat(64)))).unwrap_err().contains("built from"));
    assert!(!binary(&entry).exists());
    assert_eq!(upgrade_from_store(&entry, &store, TARGET, 6000, None, &|_| Err("self-check failed".to_owned())), Err("self-check failed".to_owned()));
    fs::write(held[0].directory.join(binary_name()), "tampered").unwrap();
    assert!(upgrade_from_store(&entry, &store, TARGET, 6000, None, &|_| Ok(None)).unwrap_err().contains("does not match its record"));
    assert!(!binary(&entry).exists());
}

#[test]
fn the_entry_that_shipped_updaters_read_is_written_with_every_record_that_names_sources() {
    let (store, scratch) = (temp("store"), temp("source"));
    let (machine, digest) = (super::super::target(), "a".repeat(64));
    let fixture: Value = serde_json::from_str(include_str!("../../🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    for row in fixture["bootstrap"].as_array().unwrap() {
        let target = row["target"].as_str().unwrap();
        let record = Record { target: target.to_owned(), sha256: "0".repeat(64), bytes: 1, source_digest: text(&row["sourceDigest"]), generation: None, published_ms: 1, publisher: "g1-m01".to_owned(), release: None, directory: PathBuf::new(), promoted: false, withdrawn: None };
        let names: Vec<String> = row["files"].as_array().unwrap().iter().map(|name| name.as_str().unwrap().to_owned()).collect();
        assert_eq!(record.source_digest.as_ref().map(|digest| bootstrap_entry(&store, digest).strip_prefix(&store).unwrap().to_string_lossy().replace('\\', "/")), text(&row["entry"]), "{}", row["name"]);
        assert_eq!(names, if record.source_digest.is_some() { vec![super::super::snapshot_name(target)] } else { Vec::new() }, "{}", row["name"]);
    }
    let file = program(&scratch, "repo", "native binary");
    assert_eq!(publish(&store, &machine, &file, Some(&digest), None, "g1-m01", 1000), Ok(true));
    let found = super::super::offered(&store, &digest).expect("the updater of a shipped daemon finds the binary of the sources");
    assert_eq!(fs::read_to_string(found).unwrap(), "native binary");
    assert_eq!(code::verify(&bootstrap_entry(&store, &digest)), None);
    let seal: Value = serde_json::from_str(&fs::read_to_string(bootstrap_entry(&store, &digest).join("sealed.json")).unwrap()).unwrap();
    assert_eq!((seal["digest"].as_str(), seal["files"].as_array().unwrap().len(), seal["files"][0]["path"].as_str(), seal["files"][0]["executable"].as_bool()), (Some(digest.as_str()), 1, Some(super::super::snapshot_name(&machine).as_str()), Some(cfg!(unix))));
    assert_eq!(publish(&store, &machine, &file, Some(&digest), None, "g1-m01", 2000), Ok(false));
    assert_eq!(source_digests(&store), vec![digest.clone()]);
    assert!(fs::read_dir(code::store_directory(&store)).unwrap().flatten().all(|row| !row.file_name().to_string_lossy().starts_with('.')));
}

#[test]
fn a_damaged_or_missing_entry_of_an_existing_record_is_written_again_and_a_record_without_sources_writes_none() {
    let (store, scratch) = (temp("store"), temp("source"));
    let (machine, digest) = (super::super::target(), "b".repeat(64));
    let file = program(&scratch, "repo", "payload");
    publish(&store, &machine, &file, Some(&digest), None, "g1-m01", 1000).unwrap();
    let entry = bootstrap_entry(&store, &digest);
    let binary_file = super::super::snapshot_name(&machine).split('/').fold(entry.join("files"), |base, part| base.join(part));
    fs::remove_file(&binary_file).unwrap();
    fs::write(&binary_file, "tampered").unwrap();
    assert!(super::super::offered(&store, &digest).is_none());
    assert_eq!(publish(&store, &machine, &file, Some(&digest), None, "g1-m01", 2000), Ok(false));
    assert_eq!(fs::read_to_string(super::super::offered(&store, &digest).unwrap()).unwrap(), "payload");
    fs::remove_dir_all(&entry).unwrap();
    assert_eq!(publish_bootstrap(&store, &records(&store, &machine)[0]), Ok(true));
    assert_eq!(publish_bootstrap(&store, &records(&store, &machine)[0]), Ok(false));
    publish(&store, "linux-x86_64", &program(&scratch, "other", "no sources"), None, None, "g1-m01", 3000).unwrap();
    assert_eq!(fs::read_dir(code::store_directory(&store)).unwrap().flatten().count(), 1);
    fs::write(records(&store, &machine)[0].directory.join(binary_name()), "changed after the record").unwrap();
    fs::remove_dir_all(&entry).unwrap();
    assert!(publish_bootstrap(&store, &records(&store, &machine)[0]).unwrap_err().contains("differs from its record"));
    assert!(!entry.exists());
}

#[test]
fn a_source_digest_that_names_one_binary_of_a_target_names_no_other_of_it() {
    let (store, scratch) = (temp("store"), temp("source"));
    let (machine, digest) = (super::super::target(), "c".repeat(64));
    assert_eq!(publish(&store, &machine, &program(&scratch, "repo", "first build"), Some(&digest), Some(&"1".repeat(64)), "g1-server", 1000), Ok(true));
    let refused = publish(&store, &machine, &program(&scratch, "repo", "second build"), Some(&digest), Some(&"2".repeat(64)), "g1-server", 2000).unwrap_err();
    assert!(refused.contains("already names"), "{refused}");
    assert!(publish(&store, &machine, &program(&scratch, "repo", "third build"), Some(&digest), None, "g1-m02", 3000).unwrap_err().contains("already names"));
    assert_eq!(records(&store, &machine).len(), 1);
    assert_eq!(fs::read_to_string(super::super::offered(&store, &digest).unwrap()).unwrap(), "first build");
    assert_eq!(publish(&store, &machine, &program(&scratch, "repo", "first build"), Some(&digest), None, "g1-server", 4000), Ok(false));
    assert_eq!(publish(&store, &machine, &program(&scratch, "repo", "fourth build"), Some(&"d".repeat(64)), None, "g1-server", 6000), Ok(true));
}

#[test]
fn a_sealed_entry_is_never_overwritten_with_other_content() {
    let (store, scratch) = (temp("store"), temp("source"));
    let (machine, digest) = (super::super::target(), "e".repeat(64));
    publish(&store, &machine, &program(&scratch, "repo", "sealed content"), Some(&digest), None, "g1-server", 1000).unwrap();
    let mut other = records(&store, &machine)[0].clone();
    let payload = program(&scratch, "payload", "other content");
    other.directory = scratch.clone();
    fs::rename(&payload, scratch.join(binary_name())).unwrap();
    other.sha256 = sha256_hex(b"other content");
    let refused = publish_bootstrap(&store, &other).unwrap_err();
    assert!(refused.contains("sealed"), "{refused}");
    assert_eq!(fs::read_to_string(super::super::offered(&store, &digest).unwrap()).unwrap(), "sealed content");
    assert_eq!(code::verify(&bootstrap_entry(&store, &digest)), None);
}


#[test]
fn records_require_the_closed_schema_and_invalid_targets_are_refused() {
    let fixture: Value = serde_json::from_str(include_str!("🔐️records.json")).unwrap();
    let (store, scratch, entry) = (temp("closed-store"), temp("closed-source"), temp("closed-entry"));
    publish(&store, TARGET, &program(&scratch, "repo", "valid"), None, None, "g1-m01", 1000).unwrap();
    let record = records(&store, TARGET).pop().unwrap();
    let file = record.directory.join("native.json");
    let original: Value = serde_json::from_slice(&fs::read(&file).unwrap()).unwrap();
    for key in fixture["required"].as_array().unwrap() {
        let mut bad = original.clone();bad.as_object_mut().unwrap().remove(key.as_str().unwrap());
        fs::write(&file, bad.to_string()).unwrap();
        assert!(records(&store, TARGET).is_empty(), "missing {key}");
    }
    let mut extra = original.clone();extra.as_object_mut().unwrap().extend(fixture["extra"].as_object().unwrap().clone());
    fs::write(&file, extra.to_string()).unwrap();assert!(records(&store, TARGET).is_empty(), "extra field");
    fs::write(&file, original.to_string()).unwrap();assert_eq!(records(&store, TARGET).len(), 1);
    for target in fixture["invalidTargets"].as_array().unwrap() {
        let called=std::cell::Cell::new(false);
        assert!(upgrade_from_store(&entry,&store,target.as_str().unwrap(),2000, None, &|_|{called.set(true);Ok(None)}).is_err(), "{target}");
        assert!(!called.get(), "{target}");assert!(!binary(&entry).exists());
    }
    for directory in [store,scratch,entry] {fs::remove_dir_all(directory).unwrap();}
}

#[test]
fn a_self_check_that_changes_the_staged_binary_cannot_replace_the_installed_one() {
    let (store, entry, scratch) = (temp("swap-store"), temp("swap-entry"), temp("swap-source"));
    let old_digest="a".repeat(64);
    stage(&entry,&program(&scratch,"old","old binary"),&old_digest,&|_|Ok(())).unwrap();
    let baseline=fs::metadata(binary(&entry)).unwrap().modified().unwrap().duration_since(UNIX_EPOCH).unwrap().as_millis() as u64;
    publish(&store,TARGET,&program(&scratch,"new","verified binary"),None,None,"g1-m01",baseline+1000).unwrap();
    promote(&store, TARGET, None, "flight-test", 1).unwrap();
    let checked=std::cell::Cell::new(false);
    let result=upgrade_from_store(&entry,&store,TARGET,baseline+2000, None, &|fresh|{checked.set(true);fs::write(fresh,b"changed by self check").map_err(|error|error.to_string())?;Ok(None)});
    assert!(checked.get());assert!(result.is_err());
    assert_eq!(fs::read(binary(&entry)).unwrap(),b"old binary");assert_eq!(installed_digest(&entry),Some(old_digest));
    for directory in [store,entry,scratch] {fs::remove_dir_all(directory).unwrap();}
}

#[test]
fn the_hold_reasons_are_the_enum_of_the_schema_and_the_keys_of_hold() {
    let schema: Value = serde_json::from_str(include_str!("../../🧬️schema/🔣️.json")).unwrap();
    let reasons: Vec<&str> = schema["definitions"]["HoldReason"]["enum"].as_array().unwrap().iter().map(|reason| reason.as_str().unwrap()).collect();
    let mut keys: Vec<&str> = schema["definitions"]["Hold"]["const"].as_object().unwrap().keys().map(String::as_str).collect();
    keys.sort_unstable();
    let mut sorted = reasons.clone();
    sorted.sort_unstable();
    assert_eq!(keys, sorted);
    let policy = |name: &str| schema["definitions"]["Publication"]["const"][name].as_u64().unwrap();
    let (dwell, quiet) = (policy("takeoverDwellMilliseconds"), policy("takeoverQuietMilliseconds"));
    let seen = [upgrade_hold(0, 0, Some(0), 0), upgrade_hold(dwell - 1, 0, None, quiet), upgrade_hold(dwell, 1, None, quiet)];
    assert_eq!(seen.iter().map(|held| held.unwrap()).collect::<Vec<_>>(), reasons);
}

#[test]
fn pruning_and_withdrawal_markers_follow_the_shared_vectors() {
    let fixture: Value = serde_json::from_str(include_str!("../../🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    for row in fixture["prune"].as_array().unwrap() {
        let held: Vec<Record> = row["records"].as_array().unwrap().iter().map(|record| Record { sha256: record["sha256"].as_str().unwrap().to_owned(), published_ms: record["publishedAtMs"].as_u64().unwrap(), promoted: record["promoted"].as_bool().unwrap(), withdrawn: record["withdrawn"].as_bool().unwrap().then(|| "withdrawn".to_owned()), ..Record::default() }).collect();
        let stay: Vec<&str> = kept(&held, row["keep"].as_u64().unwrap() as usize).into_iter().map(|record| record.sha256.as_str()).collect();
        let expected: Vec<&str> = row["kept"].as_array().unwrap().iter().map(|sha| sha.as_str().unwrap()).collect();
        assert_eq!(stay, expected, "{}", row["name"]);
    }
    for row in fixture["withdrawal"].as_array().unwrap() {
        let record = Record { target: row["record"]["target"].as_str().unwrap().to_owned(), sha256: row["record"]["sha256"].as_str().unwrap().to_owned(), ..Record::default() };
        assert_eq!(withdrawal_holds(&record, &row["marker"]), row["holds"].as_bool().unwrap(), "{}", row["name"]);
    }
}

#[test]
fn a_burst_of_unpromoted_publications_never_prunes_the_newest_promoted_record() {
    let (store, scratch) = (temp("prune-store"), temp("prune-source"));
    publish(&store, TARGET, &program(&scratch, "repo", "promoted"), Some(&"a".repeat(64)), None, "g1-server", 1000).unwrap();
    promote(&store, TARGET, None, "dwell:g1-server", 1500).unwrap();
    let promoted = records(&store, TARGET)[0].sha256.clone();
    for (index, body) in ["two", "three", "four", "five", "six"].iter().enumerate() { publish(&store, TARGET, &program(&scratch, "repo", body), None, None, "g1-server", 2000 + index as u64).unwrap(); }
    let held = records(&store, TARGET);
    assert_eq!(held.iter().map(|record| record.published_ms).collect::<Vec<_>>(), vec![2004, 2003, 2002, 2001, 1000]);
    assert!(held[4].promoted && held[4].sha256 == promoted);
    assert!(matches!(upgrade(&held, &Installed::default(), 3000), Upgrade::Stage(sha) if sha == promoted));
    promote(&store, TARGET, None, "dwell:g1-server", 3000).unwrap();
    publish(&store, TARGET, &program(&scratch, "repo", "seven"), None, None, "g1-server", 4000).unwrap();
    assert_eq!(records(&store, TARGET).iter().map(|record| record.published_ms).collect::<Vec<_>>(), vec![4000, 2004, 2003, 2002], "a newer promotion releases the older promoted record");
    for directory in [store, scratch] { fs::remove_dir_all(directory).unwrap(); }
}

#[test]
fn a_withdrawn_record_is_never_promoted_staged_or_kept_and_its_binary_goes_back_to_the_promoted_one() {
    let (store, entry, scratch) = (temp("withdraw-store"), temp("withdraw-entry"), temp("withdraw-source"));
    let file = program(&scratch, "repo", "good");
    stage(&entry, &file, &"1".repeat(64), &|_| Ok(())).unwrap();
    let base = fs::metadata(binary(&entry)).unwrap().modified().unwrap().duration_since(UNIX_EPOCH).unwrap().as_millis() as u64;
    publish(&store, TARGET, &file, Some(&"1".repeat(64)), None, "g1-server", base - 10).unwrap();
    promote(&store, TARGET, None, "flight-good", base - 5).unwrap();
    publish(&store, TARGET, &program(&scratch, "repo", "bad"), Some(&"2".repeat(64)), None, "g1-server", base + 10).unwrap();
    let bad = records(&store, TARGET)[0].sha256.clone();
    promote(&store, TARGET, Some(&bad), "flight-bad", base + 20).unwrap();
    assert_eq!(upgrade_from_store(&entry, &store, TARGET, base + 30, None, &|_| Ok(Some("2".repeat(64)))), Ok(Some(bad.clone())));
    assert!(withdraw(&store, TARGET, &bad, "", "g1-server", base + 40).unwrap_err().contains(" / "));
    assert!(withdraw(&store, TARGET, &"9".repeat(64), "crashes", "g1-server", base + 40).unwrap_err().contains("no published"));
    assert_eq!(withdraw(&store, TARGET, &bad, "crashes on start", "g1-server", base + 40), Ok(true));
    assert_eq!(withdraw(&store, TARGET, &bad, "crashes on start", "g1-server", base + 41), Ok(false));
    let held = records(&store, TARGET);
    assert_eq!((held[0].withdrawn.as_deref(), held[0].promoted), (Some("crashes on start"), false));
    assert!(promote(&store, TARGET, Some(&bad), "flight-again", base + 50).unwrap_err().contains("never promoted"));
    let good = held[1].sha256.clone();
    assert_eq!(upgrade_from_store(&entry, &store, TARGET, base + 60, None, &|_| Ok(Some("1".repeat(64)))), Ok(Some(good.clone())), "the daemon of a withdrawn binary goes back to the promoted one");
    assert_eq!(fs::read_to_string(binary(&entry)).unwrap(), "good");
    for (index, body) in ["three", "four", "five", "six"].iter().enumerate() { publish(&store, TARGET, &program(&scratch, "repo", body), None, None, "g1-server", base + 100 + index as u64).unwrap(); }
    let held = records(&store, TARGET);
    assert_eq!(held.len(), 5);
    assert!(held.iter().all(|record| record.sha256 != bad) && held[4].sha256 == good);
    for directory in [store, entry, scratch] { fs::remove_dir_all(directory).unwrap(); }
}

#[test]
fn a_record_names_the_members_of_its_release_or_none() {
    let (store, scratch) = (temp("release-store"), temp("release-source"));
    publish(&store, TARGET, &program(&scratch, "repo", "plain"), None, None, "g1-m01", 1000).unwrap();
    let held = records(&store, TARGET);
    assert_eq!(held[0].release, None);
    let file = held[0].directory.join("release.json");
    fs::write(&file, serde_json::json!({"version": 1, "receipt": "a".repeat(64), "dispatcher": null, "inputs": "b".repeat(64)}).to_string()).unwrap();
    assert_eq!(records(&store, TARGET)[0].release, Some(Release { receipt: "a".repeat(64), dispatcher: None, inputs: "b".repeat(64) }));
    fs::write(&file, serde_json::json!({"version": 1, "receipt": "a".repeat(64), "dispatcher": "c".repeat(64), "inputs": "b".repeat(64), "extra": 1}).to_string()).unwrap();
    let held = records(&store, TARGET);
    assert_eq!((held.len(), held[0].release.clone()), (1, None), "a release file with an unknown member offers nothing and leaves the record");
    for directory in [store, scratch] { fs::remove_dir_all(directory).unwrap(); }
}
