//! 🧪️ The retirement watch on scratch stores: a drained origin with `autoLift` is lifted onto probation, every other record stays, and a breach retires the origin again.
//! @see ../../../../🎣️tiers/🧪️tests/🧫️fixtures/🔣️.json `retirementWatch`

use super::*;
use semio_framework_attest::record::write_attestation;
use std::{fs, time::{SystemTime, UNIX_EPOCH}};

fn store() -> std::path::PathBuf {
    static COUNT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let path = std::env::temp_dir().join(format!("retirement-watch-{}-{}-{}", std::process::id(), SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos(), COUNT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)));
    fs::create_dir_all(path.join("v1").join("origins")).unwrap();
    path
}

fn hlc(ms: u64, origin: &str) -> String { format!("{ms:013}-000000-{origin}") }

fn retire(store: &Path, origin: &str, auto_lift: bool, ms: u64) {
    let mut record = json!({"version": 1, "originId": origin, "by": "server", "hlc": hlc(ms, "server"), "wallMs": ms, "reason": "test", "retired": true});
    if auto_lift { record["autoLift"] = json!(true); }
    write_retirement(store, &record).unwrap();
}

fn attest(store: &Path, origin: &str, wall_ms: u64, incoming: u64, publish_code: Option<u64>) {
    let fixture: Value = serde_json::from_str(include_str!("../../../../🩺️attest/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    let mut attestation = fixture["verdicts"][0]["attestations"]["a"].clone();
    attestation["originId"] = json!(origin);
    attestation["wallMs"] = json!(wall_ms);
    attestation["queue"]["incoming"] = json!(incoming);
    attestation["expected"] = json!(357_000);
    attestation["daemonDigest"] = json!("a".repeat(64));
    semio_framework_attest::record::write_activity(store, &json!({"version": 1, "originId": origin, "stage": "pause", "done": 1, "total": 1, "wallMs": wall_ms, "sinceMs": wall_ms, "progressMs": wall_ms, "startedMs": wall_ms, "turnMs": 1, "stages": {}, "absorb": {"examined": 0, "left": 0, "settled": 0}})).unwrap();
    match publish_code { Some(level) => attestation["publishCode"] = json!(level), None => { attestation.as_object_mut().unwrap().remove("publishCode"); } }
    write_attestation(store, &attestation).unwrap();
}

#[test]
fn a_drained_origin_with_auto_lift_is_lifted_onto_probation_and_every_other_record_stays() {
    let (store, now) = (store(), 1_800_000_000_000u64);
    let old = now - retirement_policy("minimumRetiredMilliseconds") - 1000;
    for (origin, auto_lift, ms) in [("drained", true, old), ("busy", true, old), ("manual", false, old), ("young", true, now - 1000), ("old-code", true, old), ("silent", true, old)] { retire(&store, origin, auto_lift, ms); }
    attest(&store, "server", now, 0, Some(semio_framework_replica_tiers::minimum_publish_code()));
    attest(&store, "drained", now, 5, Some(semio_framework_replica_tiers::minimum_publish_code()));
    attest(&store, "busy", now, 500, Some(semio_framework_replica_tiers::minimum_publish_code()));
    attest(&store, "manual", now, 5, Some(semio_framework_replica_tiers::minimum_publish_code()));
    attest(&store, "young", now, 5, Some(semio_framework_replica_tiers::minimum_publish_code()));
    attest(&store, "old-code", now, 5, None);
    assert_eq!(lift_drained(&store, "server", now), vec!["drained".to_owned()]);
    let lifted = read_retirement(&store, "drained").unwrap();
    assert_eq!((lifted["retired"].as_bool(), lifted["by"].as_str(), lifted["probation"]["untilMs"].as_u64()), (Some(false), Some("server"), Some(now + retirement_policy("probationMilliseconds"))));
    assert!(lifted["hlc"].as_str().unwrap() > hlc(old, "server").as_str());
    for origin in ["busy", "manual", "young", "old-code", "silent"] { assert_eq!(read_retirement(&store, origin).unwrap()["retired"], true, "{origin}"); }
    assert!(lift_drained(&store, "server", now).is_empty(), "a lifted origin is not lifted twice");
    attest(&store, "busy", now, 200, Some(semio_framework_replica_tiers::minimum_publish_code()));
    assert_eq!(lift_drained(&store, "server", now), vec!["busy".to_owned()]);
    assert!(lift_drained(&store, "busy", now + 1).is_empty(), "a machine never lifts its own retirement");
}

#[test]
fn a_breach_retires_the_origin_again_once_and_the_record_reads_like_the_one_of_the_twin() {
    let (store, now) = (store(), 1_800_000_000_000u64);
    retire(&store, "m14", true, now - retirement_policy("minimumRetiredMilliseconds") - 1000);
    attest(&store, "server", now, 0, Some(semio_framework_replica_tiers::minimum_publish_code()));
    attest(&store, "m14", now, 0, Some(semio_framework_replica_tiers::minimum_publish_code()));
    lift_drained(&store, "server", now);
    let lifted = read_retirement(&store, "m14").unwrap();
    assert!(retire_after_breach(&store, "server", "m14", "a.txt", &hlc(now, "m14"), now + 2));
    let again = read_retirement(&store, "m14").unwrap();
    assert_eq!((again["retired"].as_bool(), again["autoLift"].as_bool(), again["probation"].is_null()), (Some(true), Some(true), true));
    assert!(again["hlc"].as_str().unwrap() > lifted["hlc"].as_str().unwrap());
    assert!(again["reason"].as_str().unwrap().contains("a.txt"));
    assert!(!retire_after_breach(&store, "server", "m14", "b.txt", &hlc(now, "m14"), now + 3), "an origin that is retired is not retired again");
    let healed = now + retirement_policy("minimumRetiredMilliseconds") + 10;
    attest(&store, "server", healed, 0, Some(semio_framework_replica_tiers::minimum_publish_code()));
    attest(&store, "m14", healed, 0, Some(semio_framework_replica_tiers::minimum_publish_code()));
    assert_eq!(lift_drained(&store, "server", healed), vec!["m14".to_owned()], "a stale-base peer is lifted by the fleet once drained, without an operator");
    assert_eq!(read_retirement(&store, "m14").unwrap()["retired"].as_bool(), Some(false));
    let real = semio_framework_replica_lock::wall_ms();
    assert!(retire_after_breach(&store, "server", "m14", "c.txt", &hlc(healed, "m14"), real));
    assert_eq!(read_retirement(&store, "m14").unwrap()["autoLift"].as_bool(), None, "a second breach within the window is a strike, not an arm");
    let level = Some(semio_framework_replica_tiers::minimum_publish_code());
    let struck = read_retirement(&store, "m14").unwrap()["wallMs"].as_u64().unwrap();
    let early = struck + retirement_policy("minimumRetiredMilliseconds") + 10;
    attest(&store, "server", early, 0, level);
    attest(&store, "m14", early, 0, level);
    assert!(lift_drained(&store, "server", early).is_empty(), "a strike is kept for the struck minimum, which is longer than the minimum");
    let late = struck + retirement_policy("struckMinimumRetiredMilliseconds") + 10;
    attest(&store, "server", late, 0, level);
    attest(&store, "m14", late, 0, level);
    assert_eq!(lift_drained(&store, "server", late), vec!["m14".to_owned()], "a strike is lifted by the fleet after its cooldown, no person needed");
}
