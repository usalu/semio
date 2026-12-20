//! 🧪 Proves the native image shards and the full-image recovery against the Python-oracled corpora of the shard and relief modules, against the vectors the TypeScript modules dump (`lanes-shards-oracle.ts` of the ticket), against the `regex` and `sha2` crates and against real files.
//! @see ../../🧬️schema/shards.json

use super::*;
use serde_json::json;

fn native() -> PathBuf { Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..") }
fn framework() -> PathBuf { native().join("../../../../../../..") }
fn image() -> PathBuf { framework().join("🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image") }
fn read(path: PathBuf) -> Value { serde_json::from_slice(&std::fs::read(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))).expect("json") }
fn vectors() -> Value { read(native().join("🖼️image-shards/🧪️tests/🧫️fixtures/🔣️.json")) }
fn corpus() -> Value { read(image().join("🧩️shard/🧪️tests/🔣️.json")) }
fn relief_corpus() -> Value { read(image().join("🪫️relief/🧪️tests/🔣️.json")) }
fn scratch(name: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!("semio-shards-{name}-{}-{}", std::process::id(), semio_framework_repo_cargo_lanes::now_ms()));
    std::fs::create_dir_all(&path).unwrap();
    path
}
fn ok_i64(value: &Value) -> Option<i64> { value.as_i64() }
fn rule_of(value: &Value) -> Rule { require_rule(value).unwrap_or_else(|error| panic!("{error}: {value}")) }
fn live_of(rows: &Value) -> BTreeMap<String, Record> {
    rows.as_array().unwrap().iter().map(|row| (row["id"].as_str().unwrap().to_owned(), Record { id: row["id"].as_str().unwrap().to_owned(), key: row["key"].as_str().unwrap().to_owned(), root: row["root"].as_i64().unwrap(), path: format!("u/l/{}", row["key"].as_str().unwrap()), capacity_bytes: row["capacityBytes"].as_i64().unwrap() })).collect()
}

#[test]
fn every_definition_equals_the_definition_of_the_same_name_in_its_typescript_schema() {
    let ours = &SCHEMA["definitions"];
    let shard = read(image().join("🧩️shard/🧬️schema/🔣️.json"));
    for name in ["Protocol", "Root", "Rule", "Event"] { assert_eq!(ours[name], shard["definitions"][name], "{name}"); }
    assert_eq!(ours["Relief"], read(image().join("🪫️relief/🧬️schema/🔣️.json"))["definitions"]["Protocol"]);
    let unit = read(framework().join("🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧬️schema/🔣️.json"));
    let churn = read(framework().join("🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🔁️failure-churn/🔣️.json"));
    assert_eq!(recovery()["outOfSpaceRetries"], unit["definitions"]["Policy"]["const"]["gc"]["outOfSpaceRetries"]);
    assert_eq!(recovery()["retrySuffixes"], churn["retrySuffixes"]);
    let owner = std::fs::read_to_string(native().join("🖼️image-shards/🦀️.rs")).unwrap();
    assert!(owner.contains(recovery()["snapshotRecoveryResource"].as_str().unwrap()));
}

#[test]
fn the_keys_equal_the_independent_oracle() {
    let corpus = corpus();
    let rule = rule_of(&corpus["rule"]);
    for row in corpus["keys"].as_array().unwrap() {
        let found = key_of(&rule.roots, row["path"].as_str().unwrap());
        match (found, row["key"].as_str()) {
            (Some(hit), Some(key)) => assert_eq!((hit.root as i64, hit.key.as_str(), hit.id.as_str()), (row["root"].as_i64().unwrap(), key, row["id"].as_str().unwrap()), "{}", row["path"]),
            (None, None) => {}
            (found, key) => panic!("{}: {found:?} {key:?}", row["path"]),
        }
    }
}

#[test]
fn the_capacities_sizes_and_growth_targets_equal_the_independent_oracle() {
    let corpus = corpus();
    let rule = rule_of(&corpus["rule"]);
    for row in corpus["capacity"].as_array().unwrap() {
        let got = capacity(row["platform"].as_str().unwrap(), &rule, row["need"].as_i64().unwrap(), row["hostFreeBytes"].as_i64().unwrap(), None, None).ok();
        assert_eq!(got, ok_i64(&row["capacityBytes"]), "{row}");
    }
    for row in corpus["sizing"].as_array().unwrap() { assert_eq!(sized_bytes(row["platform"].as_str().unwrap(), &rule, row["need"].as_i64().unwrap(), ok_i64(&row["measuredBytes"])), row["sizedBytes"].as_i64().unwrap(), "{row}"); }
    for row in corpus["growth"].as_array().unwrap() {
        let got = grow_target(row["platform"].as_str().unwrap(), &rule, row["capacityBytes"].as_i64().unwrap(), row["usedBytes"].as_i64().unwrap(), ok_i64(&row["measuredBytes"]), row["hostFreeBytes"].as_i64().unwrap(), ok_i64(&row["budgetRoomBytes"]));
        assert_eq!(got, ok_i64(&row["targetBytes"]), "{}", row["name"]);
    }
}

#[test]
fn the_decision_for_a_path_equals_the_independent_oracle_with_and_without_a_commitment_budget() {
    let corpus = corpus();
    for row in corpus["selection"].as_array().unwrap() {
        let mut declared = corpus["rule"].clone();
        declared["enabled"] = row["enabled"].clone();
        let (rule, live) = (rule_of(&declared), live_of(&row["live"]));
        let decision = select(&Selection { rule: &rule, platform: row["platform"].as_str().unwrap(), live: &live, path: row["path"].as_str().unwrap(), host_free_bytes: row["hostFreeBytes"].as_i64().unwrap(), budget_bytes: None, host_room_bytes: None });
        assert_eq!(decision.to_json(), row["decision"], "{}", row["path"]);
    }
    for row in corpus["commitment"].as_array().unwrap() {
        let (rule, live) = (rule_of(&corpus["rule"]), live_of(&row["live"]));
        let decision = select(&Selection { rule: &rule, platform: "darwin", live: &live, path: row["path"].as_str().unwrap(), host_free_bytes: row["hostFreeBytes"].as_i64().unwrap(), budget_bytes: ok_i64(&row["budgetBytes"]), host_room_bytes: None });
        assert_eq!(decision.to_json(), row["decision"], "{}", row["name"]);
    }
}

#[test]
fn the_aggregate_the_admission_and_the_path_budget_equal_the_independent_oracle() {
    let corpus = corpus();
    for row in corpus["aggregate"].as_array().unwrap() {
        let rows: Vec<Measure> = row["rows"].as_array().unwrap().iter().map(|item| Measure { id: item["id"].as_str().unwrap().to_owned(), volume: item["volume"].as_str().unwrap().to_owned(), capacity_bytes: item["capacityBytes"].as_i64().unwrap(), used_bytes: item["usedBytes"].as_i64().unwrap(), allocated_bytes: item["allocatedBytes"].as_i64().unwrap(), host_free_bytes: item["hostFreeBytes"].as_i64().unwrap() }).collect();
        assert_eq!(aggregate(&rows).to_json(), row["total"], "{}", row["name"]);
    }
    for row in corpus["admission"].as_array().unwrap() {
        let rows: Vec<Need> = row["rows"].as_array().unwrap().iter().map(|item| Need { id: item["id"].as_str().unwrap().to_owned(), volume: item["volume"].as_str().unwrap().to_owned(), need_bytes: item["needBytes"].as_i64().unwrap(), slack_bytes: item["slackBytes"].as_i64().unwrap(), host_free_bytes: item["hostFreeBytes"].as_i64().unwrap(), new_shard: item["newShard"].as_bool().unwrap() }).collect();
        let (volumes, shortfall) = admission(&rows, row["reserveBytes"].as_i64().unwrap(), row["slackCreditBasisPoints"].as_i64().unwrap());
        let shown: serde_json::Map<String, Value> = volumes.into_iter().map(|(volume, need)| (volume, json!({"needBytes": need.need_bytes, "hostFreeBytes": need.host_free_bytes, "shortfallBytes": need.shortfall_bytes}))).collect();
        assert_eq!((Value::Object(shown), shortfall), (row["volumes"].clone(), row["shortfallBytes"].as_i64().unwrap()), "{}", row["name"]);
    }
    for row in corpus["paths"].as_array().unwrap() {
        let got = path_budget(row["directory"].as_str().unwrap(), row["id"].as_str().unwrap(), Flavor::named(row["flavor"].as_str().unwrap()));
        assert_eq!((got.longest as i64, got.maximum_directory_characters, got.fits), (row["longest"].as_i64().unwrap(), row["maximumDirectoryCharacters"].as_i64().unwrap(), row["fits"].as_bool().unwrap()), "{row}");
    }
}

#[test]
fn the_layouts_follow_the_protocol_on_both_flavors() {
    let record = Record { id: "pcab777".into(), key: "pcab777".into(), root: 0, path: "u/l/pcab777".into(), capacity_bytes: 4 << 30 };
    let posix = shard_layout("/c/b/r", &record, Flavor::Posix);
    assert_eq!((posix.directory.as_str(), posix.image.as_str(), posix.receipt.as_str(), posix.mount_point.as_str()), ("/c/b/r/s/pcab777", "/c/b/r/s/pcab777/fixed.dmg", "/c/b/r/s/pcab777/shard.json", "/c/b/r/m/u/l/pcab777"));
    assert_eq!(posix.lease_resource, "native-fixed-image:/c/b/r/s/pcab777");
    let windows = shard_layout("C:\\c\\b\\r", &record, Flavor::Win32);
    assert_eq!((windows.image.as_str(), windows.mount_point.as_str()), ("C:\\c\\b\\r\\s\\pcab777\\fixed.dmg", "C:\\c\\b\\r\\m\\u\\l\\pcab777"));
    let home = home_layout("/c/b/r", Flavor::Posix);
    assert_eq!((home.id.as_str(), home.image.as_str(), home.mount_point.as_str(), home.key), ("home", "/c/b/r/fixed.dmg", "/c/b/r/m", None));
    let live: BTreeMap<String, Record> = [("pb".to_owned(), Record { id: "pb".into(), ..record.clone() }), ("pa".to_owned(), Record { id: "pa".into(), ..record })].into();
    assert_eq!(layouts("/c/b/r", &live, Flavor::Posix).iter().map(|row| row.id.as_str()).collect::<Vec<_>>(), ["home", "pa", "pb"]);
}

#[test]
fn the_relief_decisions_equal_the_independent_oracle() {
    let corpus = relief_corpus();
    for row in corpus["clamp"].as_array().unwrap() {
        let got = clamp(row["capacityBytes"].as_i64().unwrap(), row["usedBytes"].as_i64().unwrap(), row["availableBytes"].as_i64().unwrap());
        assert_eq!((got.inner_free_bytes, got.phantom_bytes, got.clamped, got.starved), (row["innerFreeBytes"].as_i64().unwrap(), row["phantomBytes"].as_i64().unwrap(), row["clamped"].as_bool().unwrap(), row["starved"].as_bool().unwrap()), "{row}");
    }
    for row in corpus["rightSize"].as_array().unwrap() { assert_eq!(right_size(row["capacityBytes"].as_i64().unwrap(), row["sizedBytes"].as_i64().unwrap(), row["clamped"].as_bool().unwrap()).0, row["retire"].as_bool().unwrap(), "{row}"); }
    for row in corpus["shrink"].as_array().unwrap() { assert_eq!(shrink(row["capacityBytes"].as_i64().unwrap(), row["usedBytes"].as_i64().unwrap(), row["sizedBytes"].as_i64().unwrap(), row["clamped"].as_bool().unwrap()), (row["shrink"].as_bool().unwrap(), row["targetBytes"].as_i64().unwrap()), "{row}"); }
    for row in corpus["pressure"].as_array().unwrap() {
        let images: Vec<(String, i64, i64, i64)> = row["images"].as_array().unwrap().iter().map(|image| (image["id"].as_str().unwrap().to_owned(), image["capacityBytes"].as_i64().unwrap(), image["usedBytes"].as_i64().unwrap(), image["availableBytes"].as_i64().unwrap())).collect();
        let got = pressure(row["hostFreeBytes"].as_i64().unwrap(), &images);
        assert_eq!((got.level, got.demand_bytes, json!(got.starved)), (row["level"].as_str().unwrap(), row["demandBytes"].as_i64().unwrap(), row["starved"].clone()), "{row}");
    }
    for row in corpus["backoff"].as_array().unwrap() { assert_eq!(backoff_milliseconds(row["attempt"].as_i64().unwrap()), row["milliseconds"].as_i64().unwrap()); }
    assert_eq!((backoff_milliseconds(0), backoff_milliseconds(9)), (0, 8000));
}

#[test]
fn a_rule_is_accepted_or_refused_with_the_message_of_the_typescript_module() {
    for row in vectors()["rules"].as_array().unwrap() {
        match (require_rule(&row["rule"]), row["error"].as_str()) {
            (Ok(_), None) => {}
            (Err(error), Some(message)) => assert_eq!(error, message, "{}", row["name"]),
            (outcome, message) => panic!("{}: {outcome:?} {message:?}", row["name"]),
        }
    }
}

#[test]
fn the_ledger_fold_and_the_birth_event_equal_the_typescript_module() {
    let vectors = vectors();
    for row in vectors["folds"].as_array().unwrap() {
        let name = row["name"].as_str().unwrap();
        let events: Option<Vec<Event>> = row["events"].as_array().unwrap().iter().map(Event::from_value).collect();
        let outcome = events.ok_or_else(|| "Closed image shard event required".to_owned()).and_then(|events| fold(&events));
        match (outcome, row["error"].as_str()) {
            (Ok(live), None) => {
                let shown: Vec<Value> = live.values().map(|record| json!({"id": record.id, "key": record.key, "root": record.root, "path": record.path, "capacityBytes": record.capacity_bytes})).collect();
                let mut wanted: Vec<Value> = row["live"].as_array().unwrap().clone();
                wanted.sort_by(|left, right| left["id"].as_str().cmp(&right["id"].as_str()));
                assert_eq!(shown, wanted, "{name}");
            }
            (Err(error), Some(message)) => assert_eq!(error, message, "{name}"),
            (outcome, message) => panic!("{name}: {outcome:?} {message:?}"),
        }
    }
    let rule = rule_of(&json!({"enabled": true, "headroomPercent": 25, "roots": [{"prefix": "u/l", "pattern": "^[a-z0-9]{1,12}$", "needBytes": 8589934592u64}, {"prefix": "j", "pattern": "^[0-9a-f]{20}$", "needBytes": 2147483648u64}]}));
    for row in vectors["births"].as_array().unwrap() {
        let input = &row["input"];
        let live = live_of(&input["live"]);
        let outcome = born_event(&Birth { rule: &rule, platform: "darwin", live: &live, key: input["key"].as_str().unwrap(), root: input["root"].as_u64().unwrap() as usize, capacity_bytes: input["capacityBytes"].as_i64().unwrap(), at_ms: 7, budget_bytes: ok_i64(&input["budgetBytes"]), host_room_bytes: ok_i64(&input["hostRoomBytes"]) });
        match (outcome, row["error"].as_str()) {
            (Ok(event), None) => assert_eq!(event.line(), row["line"].as_str().unwrap(), "{}", row["name"]),
            (Err(error), Some(message)) => assert_eq!(error, message, "{}", row["name"]),
            (outcome, message) => panic!("{}: {outcome:?} {message:?}", row["name"]),
        }
    }
}

#[test]
fn the_ledger_lines_are_the_bytes_the_typescript_module_appends_and_a_torn_last_line_is_ignored() {
    let ledger = &vectors()["ledger"];
    let events: Vec<Event> = ledger["events"].as_array().unwrap().iter().map(|event| Event::from_value(event).unwrap()).collect();
    let directory = scratch("ledger");
    for event in &events { append_event(&directory, event).unwrap(); }
    assert_eq!(std::fs::read_to_string(directory.join("shards.jsonl")).unwrap(), ledger["text"].as_str().unwrap());
    assert_eq!(read_ledger(&directory).unwrap(), events);
    std::fs::write(directory.join("shards.jsonl"), format!("{}\n{{\"type\":\"gro", events[0].line())).unwrap();
    assert_eq!(read_ledger(&directory).unwrap(), vec![events[0].clone()]);
    std::fs::write(directory.join("shards.jsonl"), "{\"type\":\"nope\"}\n").unwrap();
    assert_eq!(read_ledger(&directory).unwrap_err(), "Closed image shard event required");
    std::fs::remove_file(directory.join("shards.jsonl")).unwrap();
    assert!(read_ledger(&directory).unwrap().is_empty());
    let _ = std::fs::remove_dir_all(&directory);
}

#[test]
fn a_partition_is_found_from_a_path_below_its_home_mount_and_its_live_shards_are_the_mount_points() {
    let base = scratch("partition");
    let partition = base.join("b/r");
    std::fs::create_dir_all(partition.join("m/u/l/pa/t")).unwrap();
    let enclosing = partition_of(&base);
    assert_eq!(partition_of(&partition.join("m/u/l/pa/t")), enclosing);
    append_event(&partition, &Event::Born { id: "pa".into(), key: "pa".into(), root: 0, path: "u/l/pa".into(), capacity_bytes: 4 << 30, at_ms: 1 }).unwrap();
    assert_eq!(partition_of(&partition.join("m/u/l/pa/t")), Some(partition.clone()));
    assert_eq!(partition_of(&partition.join("m")), Some(partition.clone()));
    assert_eq!(partition_of(&partition.join("elsewhere")), enclosing);
    assert!(mount_point_of_shard(&partition, &partition.join("m/u/l/pa")));
    assert!(!mount_point_of_shard(&partition, &partition.join("m/u/l/pa/t")));
    assert_eq!(live_layouts(&partition).unwrap().len(), 1);
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn the_pattern_matcher_agrees_with_the_regex_crate_on_every_pattern_the_roots_use() {
    let patterns = ["^[a-z0-9]{1,12}$", "^[0-9a-f]{20}$", "^[A-Za-z][A-Za-z0-9_-]*$", "^\\d+$", "^\\w{2,}$", "^[^/]+$", "^a.c$", "^ab?c*$", "^[a-c]{2}x+$", "^x{3,}$", "^\\.hidden$", "^[\\d.]+$", "^$", "^[a\\-z]+$"];
    let inputs = ["", "a", "abc", "ab", "ac", "abcc", "abxx", "aax", "xxx", "xx", "a-b", "pcab777", "0123456789abcdef0123", "0123456789abcdef012", "UPPER", "a_B-9", "12", "1.5.2", ".hidden", "hidden", "a\nc", "aXc", "z", "-", "é", "pcab7777777777"];
    for pattern in patterns {
        let ours = Pattern::new(pattern).unwrap_or_else(|error| panic!("{pattern}: {error}"));
        let theirs = regex::Regex::new(pattern).unwrap();
        for input in inputs { assert_eq!(ours.is_match(input), theirs.is_match(input), "{pattern} on {input:?}"); }
    }
    for refused in ["[a-z]+", "^(a|b)$", "^a{1$", "^[a-$", "^a\\$", "^\\p{L}$", "^a{3,1}$"] { assert!(Pattern::new(refused).is_err(), "{refused}"); }
}

#[test]
fn the_prefix_rule_agrees_with_the_regex_of_the_schema() {
    let theirs = regex::Regex::new(SCHEMA["definitions"]["Root"]["properties"]["prefix"]["pattern"].as_str().unwrap()).unwrap();
    for prefix in ["", "a", "u/l", "a/b/c", "a//b", "/a", "a/", ".a", "a.b", "a_b-c", "a b", "é", "a/.b", "A0/B1", "-a", "a\\b"] { assert_eq!(prefix_valid(prefix), theirs.is_match(prefix), "{prefix:?}"); }
}

#[test]
fn the_image_id_equals_the_sha256_of_the_third_party_crate() {
    use sha2::{Digest, Sha256};
    for key in ["pcab777", "UPPER", "0123456789abcdef0123", "a-b", "é", "x", "abcdefghijklm", "a\"b"] {
        let digest = format!("{:x}", Sha256::digest(key.as_bytes()));
        let wanted = if regex::Regex::new("^[a-z0-9]{1,12}$").unwrap().is_match(key) { key.to_owned() } else { format!("x{}", &digest[..11]) };
        assert_eq!(id_of(key), wanted, "{key}");
    }
}

#[test]
fn the_texts_the_gib_rounding_and_the_disk_full_detection_equal_the_typescript_module() {
    let vectors = vectors();
    for row in vectors["texts"]["full"].as_array().unwrap() {
        let facts = &row["facts"];
        let got = full_text(&FullFacts { image: facts["image"].as_str().unwrap().into(), partition: facts["partition"].as_str().unwrap().into(), capacity_bytes: facts["capacityBytes"].as_i64().unwrap(), available_bytes: facts["availableBytes"].as_i64().unwrap(), inner_free_bytes: facts["innerFreeBytes"].as_i64().unwrap(), host_free_bytes: facts["hostFreeBytes"].as_i64().unwrap(), reclaimed_bytes: facts["reclaimedBytes"].as_i64().unwrap(), attempts: facts["attempts"].as_i64().unwrap() });
        assert_eq!((got.0.as_str(), got.1.as_str()), (row["en"].as_str().unwrap(), row["de"].as_str().unwrap()));
    }
    let refused = refused_text("k", "/p", "1.0 GiB", "2.0 GiB");
    assert_eq!(json!({"en": refused.0, "de": refused.1}), vectors["texts"]["refused"]);
    let over = overcommitted_text("k", "/p", "3.0 GiB", "4.0 GiB", "2.0 GiB");
    assert_eq!(json!({"en": over.0, "de": over.1}), vectors["texts"]["overcommitted"]);
    let partial = partial_text("1", "3", "/p", "a, b");
    assert_eq!(json!({"en": partial.0, "de": partial.1}), vectors["texts"]["partial"]);
    for (bytes, text) in [(0, "0.0 GiB"), (1 << 28, "0.3 GiB"), ((1u64 << 30) as i64 * 20 + (1 << 28), "20.3 GiB"), (1 << 30, "1.0 GiB"), (1 << 29, "0.5 GiB"), ((1 << 30) / 20 - 1, "0.0 GiB"), ((1 << 30) / 20 + 1, "0.1 GiB")] { assert_eq!(gib(bytes), text, "{bytes}"); }
    let theirs = regex::RegexBuilder::new("ENOSPC|EDQUOT|no space left on device|database or disk is full|SQLITE_FULL|disk quota exceeded|not enough space on the disk|\\bthe disk is full\\b|nicht genügend Speicherplatz auf dem Datenträger").case_insensitive(true).build().unwrap();
    for row in vectors["diskTexts"].as_array().unwrap() {
        let text = row["text"].as_str().unwrap();
        assert_eq!((disk_full_text(text), theirs.is_match(text)), (row["full"].as_bool().unwrap(), row["full"].as_bool().unwrap()), "{text:?}");
    }
    assert!(io_disk_full(&std::io::Error::other("write failed: No space left on device")) && !io_disk_full(&std::io::Error::other("permission denied")));
}

#[derive(Debug, PartialEq)]
struct Failure(&'static str, String);

struct Writer { facts: Option<ImageFacts>, release: Option<bool>, reclaim: Vec<Value>, retryable: bool, cancel_at: Option<usize>, checks: usize, log: Vec<String>, reclaim_index: usize }

impl ReliefPorts<Failure> for Writer {
    fn image(&self) -> String { "sealed".into() }
    fn facts(&mut self) -> Option<ImageFacts> { self.facts.clone() }
    fn release(&mut self) -> bool { match self.release { Some(freed) => { self.log.push("release".into()); freed } None => false } }
    fn reclaim(&mut self, demand: i64) -> Result<i64, String> {
        self.log.push(format!("reclaim:{demand}"));
        let next = self.reclaim.get(self.reclaim_index).cloned();
        self.reclaim_index += 1;
        match next { Some(Value::String(_)) => Err("no".into()), Some(value) => Ok(value.as_i64().unwrap()), None => Ok(0) }
    }
    fn sleep(&mut self, milliseconds: i64) { self.log.push(format!("sleep:{milliseconds}")); }
    fn say(&mut self, line: &(String, String)) { self.log.push(format!("say:{} | {}", line.0, line.1)); }
    fn check(&mut self) -> Result<(), Cancelled> { self.checks += 1; if self.cancel_at == Some(self.checks) { Err(Cancelled("cancelled".into())) } else { Ok(()) } }
    fn retryable(&self, _: &Failure) -> bool { self.retryable }
    fn full(&self, error: &Failure) -> bool { disk_full_text(&error.1) }
}

#[test]
fn a_writer_that_meets_a_full_image_relieves_it_exactly_as_the_typescript_module_does() {
    for row in vectors()["reliefRuns"].as_array().unwrap() {
        let name = row["name"].as_str().unwrap();
        let facts = row.get("facts").filter(|facts| !facts.is_null()).map(|facts| ImageFacts { partition: facts["partition"].as_str().unwrap().into(), capacity_bytes: facts["capacityBytes"].as_i64().unwrap(), available_bytes: facts["availableBytes"].as_i64().unwrap(), inner_free_bytes: facts["innerFreeBytes"].as_i64().unwrap(), host_free_bytes: facts["hostFreeBytes"].as_i64().unwrap() });
        let mut writer = Writer { facts, release: row["release"].as_bool(), reclaim: row["reclaim"].as_array().cloned().unwrap_or_default(), retryable: row["retryable"].as_bool().unwrap_or(true), cancel_at: row["cancelAt"].as_u64().map(|at| at as usize), checks: 0, log: Vec::new(), reclaim_index: 0 };
        let steps: Vec<String> = row["writes"].as_array().unwrap().iter().map(|step| step.as_str().unwrap().to_owned()).collect();
        let (mut index, mut writes) = (0, Vec::new());
        let outcome = retry_on_image_full(|| { let step = steps[index].as_str(); index += 1; writes.push(format!("write:{step}")); match step { "full" => Err(Failure("ENOSPC", "ENOSPC: no space left on device, open '/x/a.json'".into())), "other" => Err(Failure("EACCES", "EACCES: permission denied".into())), _ => Ok("done") } }, &mut writer);
        let mut log = Vec::new();
        let expected: Vec<String> = row["log"].as_array().unwrap().iter().map(|line| line.as_str().unwrap().to_owned()).collect();
        let mut writes_iter = writes.iter();
        let mut merged_index = 0;
        for line in &expected {
            if line.starts_with("write:") { log.push(writes_iter.next().unwrap().clone()); } else { log.push(writer.log[merged_index].clone()); merged_index += 1; }
        }
        assert_eq!(log, expected, "{name}");
        assert_eq!(merged_index, writer.log.len(), "{name}");
        assert!(writes_iter.next().is_none(), "{name}");
        match (&outcome, &row["outcome"]) {
            (Ok(_), expected) => assert_eq!(expected, &json!({"ok": true}), "{name}"),
            (Err(ReliefError::Failed(error)), expected) => assert_eq!(expected["error"].as_str().unwrap(), error.1, "{name}"),
            (Err(ReliefError::Cancelled(cancelled)), expected) => assert_eq!(expected["error"].as_str().unwrap(), cancelled.0, "{name}"),
            (Err(ReliefError::Full { facts, .. }), expected) => {
                assert_eq!(json!({"image": facts.image, "partition": facts.partition, "capacityBytes": facts.capacity_bytes, "availableBytes": facts.available_bytes, "innerFreeBytes": facts.inner_free_bytes, "hostFreeBytes": facts.host_free_bytes, "reclaimedBytes": facts.reclaimed_bytes, "attempts": facts.attempts}), expected["full"], "{name}");
                assert_eq!(outcome.as_ref().err().and_then(ReliefError::message).unwrap(), expected["message"].as_str().unwrap(), "{name}");
                assert_eq!(expected["code"], "ENOSPC");
            }
        }
    }
}

struct Host { frees: Vec<i64>, at: usize, collects: bool, collected: usize }

impl CriticalPorts for Host {
    fn host_free(&mut self) -> i64 { let free = self.frees[self.at.min(self.frees.len() - 1)]; self.at += 1; free }
    fn collect(&mut self) -> Result<(), String> { self.collected += 1; if self.collects { Ok(()) } else { Err("collect failed".into()) } }
}

#[test]
fn the_critical_guard_collects_once_and_refuses_with_the_message_of_the_typescript_module() {
    for row in vectors()["critical"].as_array().unwrap() {
        let mut host = Host { frees: row["frees"].as_array().unwrap().iter().map(|free| free.as_i64().unwrap()).collect(), at: 0, collects: row["collects"].as_bool().unwrap(), collected: 0 };
        let outcome = require_host_above_critical("/p", &mut host);
        assert_eq!(host.collected as i64, row["collected"].as_i64().unwrap(), "{}", row["name"]);
        match (outcome, &row["result"]) {
            (Ok(free), result) => assert_eq!(free, result["free"].as_i64().unwrap(), "{}", row["name"]),
            (Err(refused), result) => { assert_eq!(refused.to_string(), result["error"].as_str().unwrap(), "{}", row["name"]); assert_eq!(refused.free_bytes, result["freeBytes"].as_i64().unwrap()); }
        }
    }
}

struct Command(bool);

impl Execution for Command { fn full(&self) -> bool { self.0 } }

#[test]
fn a_full_command_is_collected_and_run_again_exactly_as_the_launcher_does() {
    for row in vectors()["retries"].as_array().unwrap() {
        let sequence: Vec<bool> = row["sequence"].as_array().unwrap().iter().map(|full| full.as_bool().unwrap()).collect();
        let log = std::cell::RefCell::new(Vec::new());
        let index = std::cell::Cell::new(0);
        retry_when_full(|| { let full = sequence[index.get().min(sequence.len() - 1)]; index.set(index.get() + 1); log.borrow_mut().push(format!("run:{full}")); Command(full) }, |_| { log.borrow_mut().push("collect".into()); Ok(()) }, || log.borrow_mut().push("still".into()), row["retries"].as_i64());
        assert_eq!(json!(log.into_inner()), row["log"], "{}", row["name"]);
    }
}

#[test]
fn the_lane_growth_decision_and_the_retry_budget_equal_the_typescript_launcher() {
    let vectors = vectors();
    for row in vectors["decisions"].as_array().unwrap() {
        let flag = |name: &str| row[name].as_bool().unwrap();
        let got = lane_growth_decision(flag("full"), flag("shared"), flag("fresh"), flag("lane"), row["verdict"].as_str().unwrap(), flag("remaining"));
        assert_eq!(got, flag("decision"), "{row}");
        assert_eq!(require_lane_growth(flag("full"), flag("shared"), flag("fresh"), flag("lane"), row["verdict"].as_str().unwrap(), flag("remaining")).is_err(), got);
    }
    for row in vectors["growthTraces"].as_array().unwrap() {
        let (attempts, runs) = (row["attempts"].as_i64().unwrap(), row["runs"].as_u64().unwrap());
        let seen = std::cell::RefCell::new(Vec::new());
        retry_lane_growth(attempts, |run| { let mut last = "x"; for _ in 0..runs { last = run(); } last }, |remaining| { seen.borrow_mut().push(remaining); "x" });
        assert_eq!(json!(seen.into_inner()), row["seen"]);
    }
    assert_eq!(LaneGrowthRequired::CODE, "ENOSPC");
    assert_eq!(LaneGrowthRequired.to_string(), "Cargo lane requires growth after retirement");
}

#[test]
fn a_retired_pass_is_retried_only_after_a_new_witness_and_an_admission_exactly_as_the_typescript_module_does() {
    for row in vectors()["passes"].as_array().unwrap() {
        let name = row["name"].as_str().unwrap();
        let drifts: Vec<Option<Drift>> = row["drifts"].as_array().unwrap().iter().map(|drift| drift.as_object().map(|_| Drift { path: drift["path"].as_str().unwrap().into(), expected: drift["expected"].as_str().unwrap().into(), observed: drift["observed"].as_str().unwrap().into() })).collect();
        let outcomes: Vec<i64> = row["outcomes"].as_array().unwrap().iter().map(|outcome| outcome["id"].as_i64().unwrap()).collect();
        let refuse = row["refuse"].as_bool().unwrap();
        let log = std::cell::RefCell::new(Vec::new());
        let (index, diagnosed) = (std::cell::Cell::new(0), std::cell::Cell::new(0));
        let result = run_pass_attempts(
            |suffix, may_retry| {
                let first = drifts[0].as_ref().filter(|_| may_retry.is_some()).map(|drift| may_retry.as_ref().unwrap()(drift));
                log.borrow_mut().push(format!("compile:{}:{}{}", serde_json::to_string(suffix).unwrap(), if may_retry.is_none() { "none" } else { "retry" }, first.map_or(String::new(), |allowed| format!(":{allowed}"))));
                let id = outcomes[index.get().min(outcomes.len() - 1)];
                index.set(index.get() + 1);
                id
            },
            |_| { let drift = drifts[diagnosed.get().min(drifts.len() - 1)].clone(); diagnosed.set(diagnosed.get() + 1); log.borrow_mut().push(format!("diagnose:{}", drift.as_ref().map_or("none", |found| found.path.as_str()))); drift },
            |drift, suffix| { log.borrow_mut().push(format!("admit:{}:{suffix}", drift.path)); if refuse { Err("refused".to_owned()) } else { Ok(()) } },
        );
        assert_eq!(json!(log.into_inner()), row["log"], "{name}");
        match (result, &row["result"]) {
            (Ok(id), expected) => assert_eq!(id, expected["outcome"]["id"].as_i64().unwrap(), "{name}"),
            (Err(error), expected) => assert_eq!(error, expected["error"].as_str().unwrap(), "{name}"),
        }
    }
}

#[test]
fn the_verdict_of_a_full_lane_image_equals_the_typescript_module_on_every_platform() {
    for row in vectors()["verdicts"].as_array().unwrap() {
        let facts = &row["facts"];
        let got = lane_full_verdict(&FullLane { platform: row["platform"].as_str().unwrap(), rule: &row["rule"], capacity_bytes: facts["capacityBytes"].as_i64().unwrap(), used_bytes: facts["usedBytes"].as_i64().unwrap(), peak_bytes: facts["peakBytes"].as_i64().unwrap(), host_free_bytes: facts["hostFreeBytes"].as_i64().unwrap(), host_keep_bytes: ok_i64(&facts["hostKeepBytes"]), budget_room_bytes: ok_i64(&facts["budgetRoomBytes"]) }).unwrap();
        let shown = match got { LaneVerdict::Grows { target_bytes } => json!({"kind": "grows", "targetBytes": target_bytes}), LaneVerdict::Capped { reason } => json!({"kind": "capped", "reason": reason}) };
        assert_eq!(shown, row["verdict"], "{row}");
    }
}

struct Snapshots { log: Vec<String>, frees: Vec<i64>, at: usize, partition: Option<PathBuf>, quiet: Option<u64>, cancelled: bool }

impl SnapshotWorld for Snapshots {
    fn collect_after_out_of_space(&mut self) -> Result<(), String> { self.log.push("collect".into()); Ok(()) }
    fn check(&mut self) -> Result<(), String> { if self.cancelled { Err("cancelled".into()) } else { Ok(()) } }
    fn host_free(&mut self) -> i64 { let free = self.frees[self.at.min(self.frees.len() - 1)]; self.at += 1; free }
    fn partition(&mut self) -> Option<PathBuf> { self.partition.clone() }
    fn quiet_milliseconds(&mut self) -> Option<u64> { self.quiet }
    fn prune(&mut self, backing: &Path, target: i64, quiet: u64) -> Result<(), String> { self.log.push(format!("prune:{}:{target}:{quiet}", backing.display())); Ok(()) }
}

#[test]
fn the_source_snapshot_recovery_prunes_the_backing_only_while_the_host_stays_critical() {
    let critical = number(relief(), "criticalHostFreeBytes");
    let world = |frees: Vec<i64>, partition: Option<&str>, quiet: Option<u64>, cancelled: bool| SnapshotRecovery(Snapshots { log: Vec::new(), frees, at: 0, partition: partition.map(PathBuf::from), quiet, cancelled });
    let mut healthy = world(vec![critical], Some("/b"), Some(5), false);
    assert_eq!(require_host_above_critical("/p", &mut healthy), Ok(critical));
    assert!(healthy.0.log.is_empty());
    let mut pruned = world(vec![1, 1, critical], Some("/b"), Some(5), false);
    assert_eq!(require_host_above_critical("/p", &mut pruned), Ok(critical));
    assert_eq!(pruned.0.log, ["collect".to_owned(), format!("prune:/b:{critical}:5")]);
    let mut collected = world(vec![1, critical, critical], Some("/b"), Some(5), false);
    assert!(require_host_above_critical("/p", &mut collected).is_ok());
    assert_eq!(collected.0.log, ["collect"]);
    for (partition, quiet) in [(None, Some(5)), (Some("/b"), None)] {
        let mut skipped = world(vec![1, 1, 2], partition, quiet, false);
        assert_eq!(require_host_above_critical("/p", &mut skipped).unwrap_err().free_bytes, 2);
        assert_eq!(skipped.0.log, ["collect"]);
    }
    let mut cancelled = world(vec![1, 1], Some("/b"), Some(5), true);
    assert!(require_host_above_critical("/p", &mut cancelled).is_err());
    assert_eq!(cancelled.0.log, ["collect"]);
}

#[test]
fn a_lifecycle_command_fills_the_placeholders_of_the_schema() {
    let (program, arguments) = lifecycle_command("darwin", "create", &[("megabytes", "4096".into()), ("volumeName", "semio".into()), ("seed", "/s".into()), ("image", "/i/fixed.dmg".into())]).unwrap();
    assert_eq!(program, "/usr/bin/hdiutil");
    assert_eq!(arguments, ["create", "-size", "4096m", "-format", "UDRW", "-nospotlight", "-fs", "Case-sensitive APFS", "-volname", "semio", "-srcfolder", "/s", "/i/fixed.dmg"]);
    assert!(lifecycle_command("darwin", "detach", &[]).is_none() && lifecycle_command("darwin", "forceDetach", &[]).is_none());
    assert_eq!(lifecycle_command("darwin", "attach", &[("mountPoint", "/m".into()), ("image", "/i".into())]).unwrap().0, "/usr/sbin/diskutil");
    assert!(lifecycle_command("linux", "create", &[]).is_none() && lifecycle_command("win32", "detach", &[]).is_none() && lifecycle_command("plan9", "detach", &[]).is_none());
    assert!(supported("darwin") && !supported("linux") && !supported("win32") && cap_bytes("plan9", None) == 0 && cap_bytes("win32", None) == 0 && cap_bytes("darwin", Some(8 << 30)) == 8 << 30);
}

#[test]
fn swap_reserve_and_image_budget_equal_the_fixture_of_the_independent_oracle() {
    let fixture = read(image().join("🧩️shard/🧪️tests/📏️volume/🔣️.json"));
    for row in fixture["swap"].as_array().unwrap() {
        let (volume, ram) = (row["volumeBytes"].as_i64(), row["ramBytes"].as_i64());
        let want = &row["expected"];
        assert_eq!(swap_reserve_bytes(ram), want["swapBytes"].as_i64().unwrap(), "{}", row["name"]);
        assert_eq!(image_budget_bytes(volume, ram), want["budgetBytes"].as_i64().unwrap(), "{}", row["name"]);
        assert_eq!(image_budget_now_bytes(volume, ram, row["allocatedBytes"].as_i64().unwrap(), row["hostFreeBytes"].as_i64().unwrap()), want["nowBytes"].as_i64().unwrap(), "{}", row["name"]);
    }
}

struct FakeWorld { commands: Vec<String>, holders: Vec<Vec<String>>, mounted: bool, volumes: BTreeMap<String, (i64, i64)>, slept: u64 }

impl lane_growth::World for FakeWorld {
    fn detach(&mut self, _: &Layout) -> Result<(), String> { self.commands.push("hdiutil detach".to_owned()); Ok(()) }
    fn run(&mut self, program: &str, arguments: &[String]) -> Result<(), String> { self.commands.push(format!("{} {}", program.rsplit('/').next().unwrap(), arguments.first().cloned().unwrap_or_default())); Ok(()) }
    fn holders(&mut self, _mount: &Path) -> Vec<String> { if self.holders.len() > 1 { self.holders.remove(0) } else { self.holders[0].clone() } }
    fn mounted(&mut self, _path: &Path) -> bool { self.mounted }
    fn measure(&mut self, path: &Path) -> Option<(i64, i64)> { self.volumes.get(if path.to_string_lossy().ends_with("p000001") { "p000001" } else { "" }).copied() }
    fn sleep(&mut self, milliseconds: u64) { self.slept += milliseconds; }
    fn cancelled(&mut self) -> bool { false }
}

fn lane_partition(name: &str, capacity: i64) -> (PathBuf, PathBuf) {
    let directory = scratch(name);
    let root = directory.join("m").join("u");
    std::fs::create_dir_all(root.join("l")).unwrap();
    append_event(&directory, &Event::Born { id: "p000001".into(), key: "p000001".into(), root: 0, path: "u/l/p000001".into(), capacity_bytes: capacity, at_ms: 1 }).unwrap();
    (directory, root)
}

#[test]
fn a_full_lane_image_grows_in_place_when_nothing_holds_it_and_says_who_holds_it_otherwise() {
    const GIB: i64 = 1 << 30;
    let volumes = |free: i64| BTreeMap::from([("p000001".to_owned(), (16 * GIB, free)), (String::new(), (900 * GIB, 400 * GIB))]);
    let (directory, root) = lane_partition("lane-growth", 16 * GIB);
    let mut busy = FakeWorld { commands: Vec::new(), holders: vec![vec!["zsh pid 7".into()]], mounted: true, volumes: volumes(GIB), slept: 0 };
    let outcome = lane_growth::ensure_lane_image(&root, "p000001", "darwin", 3000, &mut busy);
    assert_eq!(outcome, lane_growth::Outcome::Waiting { reason: "busy (zsh pid 7)".into() });
    assert_eq!((busy.slept, busy.commands.len()), (3000, 0));
    let mut quiet = FakeWorld { commands: Vec::new(), holders: vec![vec!["zsh pid 7".into()], Vec::new()], mounted: true, volumes: volumes(GIB), slept: 0 };
    let outcome = lane_growth::ensure_lane_image(&root, "p000001", "darwin", 3000, &mut quiet);
    assert!(matches!(outcome, lane_growth::Outcome::Grown { from_bytes, to_bytes } if from_bytes == 16 * GIB && to_bytes == 30 * GIB), "{outcome:?}");
    assert_eq!(quiet.commands, ["hdiutil detach", "hdiutil resize", "diskutil image"]);
    assert_eq!(fold(&read_ledger(&directory).unwrap()).unwrap()["p000001"].capacity_bytes, 30 * GIB);
    let mut room = FakeWorld { commands: Vec::new(), holders: vec![Vec::new()], mounted: true, volumes: volumes(14 * GIB), slept: 0 };
    assert_eq!(lane_growth::ensure_lane_image(&root, "p000001", "darwin", 0, &mut room), lane_growth::Outcome::Existing);
    assert_eq!(lane_growth::parse_holders("p9\ncsleep\np3\nczsh\np9\ncsleep\n"), ["zsh pid 3", "sleep pid 9"]);
    let _ = std::fs::remove_dir_all(&directory);
}

#[test]
fn a_lane_at_the_platform_cap_is_reported_and_a_lane_in_the_home_image_is_left_alone() {
    const GIB: i64 = 1 << 30;
    let (directory, root) = lane_partition("lane-cap", 32 * GIB);
    let mut world = FakeWorld { commands: Vec::new(), holders: vec![Vec::new()], mounted: true, volumes: BTreeMap::from([("p000001".to_owned(), (32 * GIB, GIB)), (String::new(), (900 * GIB, 400 * GIB))]), slept: 0 };
    assert_eq!(lane_growth::ensure_lane_image(&root, "p000001", "darwin", 0, &mut world), lane_growth::Outcome::Waiting { reason: "at-cap".into() });
    assert_eq!(lane_growth::ensure_lane_image(&root, "pother01", "darwin", 0, &mut world), lane_growth::Outcome::Home);
    assert!(world.commands.is_empty());
    let _ = std::fs::remove_dir_all(&directory);
}

struct BirthWorld { commands: Vec<String>, writes: Vec<(String, String)>, directories: Vec<String>, seeded: usize, removed: Vec<String>, attached: Vec<String>, home: String, partition: PathBuf, volume: i64, free: i64, occupied: bool, home_mounted: bool, fail: Option<&'static str> }

impl BirthWorld {
    fn new(partition: &Path, directory: &Path, volume: i64, free: i64) -> Self { BirthWorld { commands: Vec::new(), writes: Vec::new(), directories: Vec::new(), seeded: 0, removed: Vec::new(), attached: Vec::new(), home: directory.join("m").to_string_lossy().into_owned(), partition: partition.to_path_buf(), volume, free, occupied: false, home_mounted: true, fail: None } }
}

impl lane_growth::World for BirthWorld {
    fn run(&mut self, program: &str, arguments: &[String]) -> Result<(), String> {
        let name = format!("{} {}", program.rsplit('/').next().unwrap(), arguments.first().cloned().unwrap_or_default());
        self.commands.push(name.clone());
        if self.fail == Some("create") && name == "hdiutil create" { return Err("create refused".into()); }
        if name.starts_with("diskutil") { self.attached.push(arguments.last().cloned().unwrap_or_default()); self.attached.push(arguments[arguments.len() - 2].clone()); }
        Ok(())
    }
    fn detach(&mut self, _: &Layout) -> Result<(), String> { self.commands.push("detach".into()); Ok(()) }
    fn holders(&mut self, _mount: &Path) -> Vec<String> { Vec::new() }
    fn mounted(&mut self, path: &Path) -> bool { let text = path.to_string_lossy(); if text == self.home { self.home_mounted } else { self.attached.iter().any(|mount| mount == text.as_ref()) } }
    fn measure(&mut self, path: &Path) -> Option<(i64, i64)> { (path == self.partition).then_some((self.volume, self.free)) }
    fn sleep(&mut self, _: u64) {}
    fn cancelled(&mut self) -> bool { false }
    fn create_directory(&mut self, path: &Path) -> Result<(), String> { self.directories.push(path.to_string_lossy().into_owned()); Ok(()) }
    fn write(&mut self, path: &Path, text: &str) -> Result<(), String> { self.writes.push((path.to_string_lossy().into_owned(), text.to_owned())); Ok(()) }
    fn seed(&mut self, _: &Path) -> Result<(), String> { self.seeded += 1; Ok(()) }
    fn remove_tree(&mut self, path: &Path) { self.removed.push(path.to_string_lossy().into_owned()); }
    fn occupied(&mut self, _: &Path) -> bool { self.occupied }
}

fn birth_fixture() -> Value { read(native().join("🖼️image-shards/🧪️tests/🧫️fixtures/lane-birth.json")) }

#[test]
fn the_birth_of_a_lane_image_equals_the_independent_oracle() {
    for case in birth_fixture()["cases"].as_array().unwrap() {
        let input = &case["input"];
        let directory = scratch("lane-birth").join("r");
        let (partition, root) = (directory.parent().unwrap().to_path_buf(), directory.join("m").join("u"));
        std::fs::create_dir_all(root.join("l")).unwrap();
        let mut world = BirthWorld::new(&partition, &directory, input["volumeBytes"].as_i64().unwrap(), input["hostFreeBytes"].as_i64().unwrap());
        world.occupied = input["occupied"].as_bool().unwrap();
        world.home_mounted = input["homeMounted"].as_bool().unwrap();
        if let Some(bytes) = input["measuredBytes"].as_i64() {
            let paths = semio_framework_repo_cargo_lanes::lane_paths(&root, "p000001").unwrap();
            std::fs::create_dir_all(&paths.base).unwrap();
            std::fs::write(paths.size, json!({"bytes": bytes}).to_string()).unwrap();
        }
        let outcome = lane_growth::birth_lane_image(&root, "p000001", "darwin", &mut world);
        let want = &case["expected"];
        match want["kind"].as_str().unwrap() {
            "born" => {
                assert_eq!(outcome, lane_growth::Outcome::Born { capacity_bytes: want["capacityBytes"].as_i64().unwrap() }, "{}", case["name"]);
                assert_eq!(world.commands, ["hdiutil create", "hdiutil resize", "diskutil image"], "{}", case["name"]);
                assert_eq!(world.seeded, 1);
                let live = fold(&read_ledger(&directory).unwrap()).unwrap();
                assert_eq!(live["p000001"].capacity_bytes, want["capacityBytes"].as_i64().unwrap());
                assert_eq!(live["p000001"].path, "u/l/p000001");
                let (receipt, text) = &world.writes[0];
                assert!(receipt.ends_with("s/p000001/shard.json"), "{receipt}");
                assert_eq!(serde_json::from_str::<Value>(text).unwrap(), json!({"version": 1, "id": "p000001", "key": "p000001", "capacityBytes": want["capacityBytes"]}));
                assert!(world.directories.iter().any(|path| path.ends_with("m/u/l/p000001")), "{:?}", world.directories);
            }
            "refused" => {
                assert_eq!(outcome, lane_growth::Outcome::Refused { reason: want["reason"].as_str().unwrap().to_owned() }, "{}", case["name"]);
                assert!(world.commands.is_empty() && read_ledger(&directory).unwrap().is_empty(), "{}", case["name"]);
            }
            _ => {
                assert_eq!(outcome, lane_growth::Outcome::Home, "{}", case["name"]);
                assert!(world.commands.is_empty() && read_ledger(&directory).unwrap().is_empty(), "{}", case["name"]);
            }
        }
        let _ = std::fs::remove_dir_all(directory.parent().unwrap());
    }
}

#[test]
fn a_failed_birth_removes_what_it_made_records_the_retirement_and_leaves_the_lane_home() {
    let directory = scratch("lane-birth-failed").join("r");
    let (partition, root) = (directory.parent().unwrap().to_path_buf(), directory.join("m").join("u"));
    let mut world = BirthWorld::new(&partition, &directory, 926 << 30, 98 << 30);
    world.fail = Some("create");
    let outcome = lane_growth::prepare_lane_image(&root, "p000002", "darwin", 0, &mut world);
    assert!(matches!(&outcome, lane_growth::Outcome::Failed { reason } if reason.contains("create refused")), "{outcome:?}");
    assert!(world.removed.iter().any(|path| path.ends_with("s/p000002")));
    let events = read_ledger(&directory).unwrap();
    assert!(matches!(events.as_slice(), [Event::Born { .. }, Event::Retired { id, .. }] if id == "p000002"), "{events:?}");
    assert!(fold(&events).unwrap().is_empty());
    let _ = std::fs::remove_dir_all(directory.parent().unwrap());
}

#[test]
fn the_birth_capacity_equals_the_placement_vectors_of_the_typescript_twin() {
    let rows = read(native().join("../../../⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/📍️placement/🧪️tests/🧫️fixtures/🔣️.json"));
    for row in rows["capacity"].as_array().unwrap() {
        let input = &row["input"];
        let got = lane_growth::lane_birth_capacity(input["wantedBytes"].as_i64().unwrap(), input["hostFreeBytes"].as_i64().unwrap(), input["hostKeepBytes"].as_i64().unwrap(), input["reservePercent"].as_i64().unwrap(), input["alignBytes"].as_i64().unwrap(), input["requiredBytes"].as_i64().unwrap_or(0));
        match (row["expected"]["kind"].as_str().unwrap(), got) {
            ("fit", Ok(bytes)) => assert_eq!(bytes, row["expected"]["capacityBytes"].as_i64().unwrap(), "{}", row["name"]),
            ("short", Err(_)) => {}
            (kind, got) => panic!("{}: {kind} against {got:?}", row["name"]),
        }
    }
}

#[test]
fn the_host_volume_holds_new_lanes_only_while_lanes_get_images_of_their_own() {
    let store = Path::new("/p/.cache/b/r/m");
    assert!(lane_growth::lane_images_enabled("darwin") && !lane_growth::lane_images_enabled("linux") && !lane_growth::lane_images_enabled("win32"));
    assert_eq!(lane_growth::lane_host_volume(store, "darwin"), Some(PathBuf::from("/p/.cache/b/r")));
    assert_eq!(lane_growth::lane_host_volume(store, "linux"), None);
    assert_eq!(lane_growth::lane_host_volume(Path::new("/p/.cache/b/r/other"), "darwin"), None);
    assert_eq!(lane_growth::lane_shard_bytes(Path::new("/does/not/exist/m")), 0);
}

#[test]
fn the_enabled_budget_policy_is_a_closed_shard_rule_of_the_lane_root() {
    let rule = rule_of(&lane_growth::lane_rule("darwin", 926 << 30));
    assert!(rule.enabled && rule.host_free_reserve_percent == Some(50) && rule.roots.len() == 1 && rule.roots[0].prefix == "u/l" && rule.roots[0].need_bytes == 8 << 30);
    assert_eq!(key_of(&rule.roots, "u/l/p1f1f8").map(|hit| hit.id), Some("p1f1f8".to_owned()));
    assert!(key_of(&rule.roots, "u/sealed").is_none() && key_of(&rule.roots, "cargo").is_none());
}
