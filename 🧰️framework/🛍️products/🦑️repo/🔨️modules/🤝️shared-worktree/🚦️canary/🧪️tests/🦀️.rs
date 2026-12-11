//! 🧪️ Plays the language-agnostic fixture of the canary (`🧫️fixtures/🔣️.json`) and the store vectors of the TypeScript test against the Rust twin.

use super::*;

fn fixture() -> Value { serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap() }
const D: &str = "dddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddd";
const E: &str = "eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee";

fn scratch(label: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!("canary-{label}-{}-{}-{}", std::process::id(), std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos(), { static COUNT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0); COUNT.fetch_add(1, std::sync::atomic::Ordering::Relaxed) }));
    fs::create_dir_all(&path).unwrap();
    path
}

#[test]
fn every_decision_of_the_fixture_is_reproduced() {
    let fixture = fixture();
    assert!(fixture["decisions"].as_array().unwrap().len() > 30);
    for item in fixture["decisions"].as_array().unwrap() { assert_eq!(decide(&Input::from_value(&item["input"])).to_value(), item["expected"], "{}", item["name"]); }
}

#[test]
fn every_tracker_sequence_of_the_fixture_is_reproduced() {
    for item in fixture()["trackers"].as_array().unwrap() {
        let mut tracker = Tracker::new(item["freshMs"].as_u64().unwrap());
        for (index, step) in item["steps"].as_array().unwrap().iter().enumerate() {
            let peers: Vec<Peer> = step["peers"].as_array().unwrap().iter().map(Peer::from_value).collect();
            let ages = tracker.observe(item["digest"].as_str().unwrap(), item["originId"].as_str().unwrap(), &peers, step["now"].as_u64().unwrap());
            assert_eq!(json!(ages), step["expected"], "{} #{index}", item["name"]);
        }
    }
}

#[test]
fn the_waiting_texts_are_both_languages_and_name_origin_and_seconds() {
    let canary = reason(Why::Canary, Some("g1-server"), 12);
    assert!(canary.contains("12 s") && canary.contains("gesund") && canary.split(" / ").count() >= 2);
    assert!(reason(Why::Refused, Some("g1-m07"), 0).contains("abgelehnt"));
    assert!(reason(Why::Mixed, Some("g1-server"), 90).contains("no origin runs this code yet"));
}

#[test]
fn a_refusal_is_published_once_read_back_capped_and_foreign_or_torn_records_are_ignored() {
    let store = scratch("store");
    assert!(publish_refusal(&store, "g1-m01", D, "self-check failed", 1000).unwrap());
    assert!(!publish_refusal(&store, "g1-m01", D, "again", 2000).unwrap());
    assert!(publish_refusal(&store, "g1-m02", E, &"x".repeat(900), 3000).unwrap());
    assert_eq!(read_refusals_of(&store, "g1-m01").unwrap(), vec![Refusal { digest: D.into(), reason: "self-check failed".into(), wall_ms: 1000 }]);
    let all = read_refusals(&store);
    assert_eq!(all.iter().map(|item| (item.origin_id.as_str(), item.refusal.digest.as_str())).collect::<Vec<_>>(), vec![("g1-m01", D), ("g1-m02", E)]);
    assert_eq!(all[1].refusal.reason.len(), 512);
    let origins = store.join("v1").join("origins");
    fs::write(origins.join("g1-m01").join("._refused.json"), "AppleDouble").unwrap();
    for (name, body) in [("g1-m03", "{torn".to_owned()), ("g1-m04", json!({"version": 1, "originId": "g1-m04", "refused": [{"digest": D, "reason": "r", "wallMs": 1, "extra": true}]}).to_string()), ("g1-m05", json!({"version": 1, "originId": "g1-m01", "refused": [{"digest": D, "reason": "r", "wallMs": 1}]}).to_string())] {
        fs::create_dir_all(origins.join(name)).unwrap();
        fs::write(refusals_path(&store, name), body).unwrap();
    }
    assert_eq!(read_refusals(&store).iter().map(|item| item.origin_id.clone()).collect::<BTreeSet<_>>(), BTreeSet::from(["g1-m01".to_owned(), "g1-m02".to_owned()]));
    for n in 0..70u64 { publish_refusal(&store, "g1-m06", &format!("{n:064x}"), "r", n).unwrap(); }
    let kept = read_refusals_of(&store, "g1-m06").unwrap();
    assert_eq!((kept.len(), kept[0].wall_ms, kept[63].wall_ms), (64, 6, 69));
    assert!(withdraw_refusal(&store, "g1-m01", D).unwrap());
    assert!(!withdraw_refusal(&store, "g1-m01", D).unwrap());
    let _ = fs::remove_dir_all(&store);
}

#[test]
fn a_transient_refusal_waits_its_back_off_and_doubles_it() {
    let store = scratch("transient");
    assert!(publish_refusal(&store, "g1-m01", D, "the daemon was not ready after 10 s", 0).unwrap());
    assert_eq!(read_refusals_of(&store, "g1-m01").unwrap()[0].reason, "the daemon was not ready after 10 s [transient 1]");
    assert!(!publish_refusal(&store, "g1-m01", D, "the daemon was not ready after 10 s", 299_999).unwrap());
    assert!(publish_refusal(&store, "g1-m01", D, "the daemon was not ready after 10 s", 300_000).unwrap());
    assert_eq!(transient_count(&read_refusals_of(&store, "g1-m01").unwrap()[0].reason), 2);
    assert_eq!((transient_backoff(1), transient_backoff(2), transient_backoff(3), transient_backoff(9)), (300_000, 600_000, 1_200_000, 1_800_000));
    let _ = fs::remove_dir_all(&store);
}

#[test]
fn a_failed_start_and_a_watchdog_end_blame_the_new_code_and_an_older_judge_does_not() {
    assert!(blames_start("the worktree code does not start: exit 1") && !blames_start("the code on disk ran before and was superseded"));
    assert!(blames_check("self-check exited with 1: SyntaxError"));
    for reason in ["self-check timed out after 180000 ms", "self-check cancelled", "self-check could not start: ENOENT"] { assert!(!blames_check(reason)); }
    let window = 1_800_000;
    assert!(blames_watchdog(Some(1000), Some(61_000), window, true) && blames_watchdog(Some(1000), Some(1000 + window), window, true));
    assert!(!blames_watchdog(Some(1000), Some(1001 + window), window, true) && !blames_watchdog(Some(5000), Some(4000), window, true));
    assert!(!blames_watchdog(None, Some(4000), window, true) && !blames_watchdog(Some(5000), None, window, true) && !blames_watchdog(Some(1000), Some(61_000), window, false));
    let supervisor = b"supervisor of the new code";
    let own = sha256_hex(supervisor);
    assert!(judged_by(Some(&own), Some(supervisor)) && !judged_by(None, Some(supervisor)) && !judged_by(Some(&sha256_hex(b"older supervisor")), Some(supervisor)) && !judged_by(Some(&own), None));
}
