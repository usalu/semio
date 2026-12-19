//! 🪨️ The unit peak floor, the warden hold and the compressed and swap pressure of the Rust twin, on the shared vectors and the same shipped policy as the TypeScript test.

use super::evaluate;
use semio_framework_capacity_decision::{admission_host, committed_megabytes};
use serde_json::{json, Value};

fn fixture() -> Value { serde_json::from_str(include_str!("🧫️fixtures.json")).unwrap() }

fn shipped() -> Value {
    let mut policy = serde_json::from_str::<Value>(include_str!("../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json")).unwrap()["hostCapacity"].clone();
    policy.as_object_mut().unwrap().remove("lightLane");
    policy
}

fn plain() -> Value {
    let mut policy = shipped();
    let memory = policy["memory"].as_object_mut().unwrap();
    memory.remove("pressureCharge");
    memory.remove("unitPeak");
    policy
}

fn host(fixture: &Value, over: &Value) -> Value {
    let mut host = fixture["host"].clone();
    for (key, value) in over.as_object().into_iter().flatten() { host[key] = value.clone(); }
    host
}

fn verdict(fixture: &Value, policy: &Value, host: &Value, ledger: &[Value], per_job: u64) -> (String, String) {
    let mut waiter = fixture["waiter"].clone();
    waiter["request"]["perJobMegabytes"] = json!(per_job);
    let row = evaluate(policy, host, ledger, &[waiter], fixture["host"]["atMs"].as_f64().unwrap(), &|| false).unwrap()["decisions"][0].clone();
    (row["verdict"].as_str().unwrap().into(), row["reason"].as_str().unwrap().into())
}

fn expected(row: &Value) -> (String, String) { (row["verdict"].as_str().unwrap().into(), row["reason"].as_str().unwrap().into()) }

#[test]
fn every_charge_stays_above_the_unit_peak_floor() {
    let fixture = fixture();
    let policy = shipped();
    for case in fixture["charges"].as_array().unwrap() {
        let mut grant = case["grant"].clone();
        grant["admittedAtMs"] = json!(10000);
        let now = 10000. + case["ageMs"].as_f64().unwrap();
        assert_eq!(committed_megabytes(&policy["memory"], 4096., &grant, now), case["expected"].as_f64().unwrap(), "{}", case["name"]);
    }
}

#[test]
fn a_shrunk_charge_plus_a_unit_spike_leads_to_no_over_admission() {
    let fixture = fixture();
    let spike = &fixture["spike"];
    let mut bare = spike["grant"].clone();
    bare["admittedAtMs"] = json!(fixture["host"]["atMs"].as_i64().unwrap() - 1_000_000);
    let mut peaked = bare.clone();
    peaked["unitPeakMegabytes"] = spike["unitPeakMegabytes"].clone();
    let sample = host(&fixture, &json!({}));
    assert_eq!(verdict(&fixture, &shipped(), &sample, &[bare], 5200), expected(&spike["withoutPeak"]));
    assert_eq!(verdict(&fixture, &shipped(), &sample, &[peaked], 5200), expected(&spike["withPeak"]));
}

#[test]
fn while_the_warden_holds_a_subject_nothing_new_is_admitted() {
    let fixture = fixture();
    let held = &fixture["held"];
    let over = |extra: Value| { let mut sample = host(&fixture, &held["hostOverride"]); for (key, value) in extra.as_object().into_iter().flatten() { sample[key] = value.clone(); } sample };
    assert_eq!(verdict(&fixture, &shipped(), &over(json!({})), &[], 1024), expected(&held["free"]));
    assert_eq!(verdict(&fixture, &shipped(), &over(json!({"wardenHeldSubjects":held["held"]["wardenHeldSubjects"]})), &[], 1024), expected(&held["held"]));
    assert_eq!(verdict(&fixture, &shipped(), &over(json!({"wardenHeldSubjects":0})), &[], 1024), expected(&held["none"]));
}

#[test]
fn compressed_memory_counts_fully_and_swap_pressure_counts_for_admission() {
    let fixture = fixture();
    for case in fixture["pressure"].as_array().unwrap() {
        let sample = host(&fixture, &case["hostOverride"]);
        let per_job = case["perJobMegabytes"].as_u64().unwrap();
        assert_eq!(admission_host(&shipped(), &sample)["availableMegabytes"], case["admittedAvailable"], "{}", case["name"]);
        let busy = [fixture["busy"].clone()];
        assert_eq!(verdict(&fixture, &plain(), &sample, &busy, per_job).0, case["plain"].as_str().unwrap(), "{}", case["name"]);
        assert_eq!(verdict(&fixture, &shipped(), &sample, &busy, per_job).0, case["charged"].as_str().unwrap(), "{}", case["name"]);
        assert_eq!(verdict(&fixture, &shipped(), &sample, &[], per_job).0, case["idle"].as_str().unwrap(), "progress: {}", case["name"]);
    }
}

#[test]
fn the_growth_of_a_grants_own_unit_counts_its_unrealized_reservation_as_room() {
    let fixture = fixture();
    let growth = &fixture["growth"];
    let sample = host(&fixture, &growth["hostOverride"]);
    let decide = |request: Value| {
        let mut waiter = fixture["waiter"].clone();
        for (key, value) in request.as_object().unwrap() { waiter["request"][key] = value.clone(); }
        waiter["request"]["perJobMegabytes"] = growth["perJobMegabytes"].clone();
        waiter["request"]["operation"] = json!("cargo-growth");
        let row = evaluate(&shipped(), &sample, &[growth["grant"].clone()], &[waiter], fixture["host"]["atMs"].as_f64().unwrap(), &|| false).unwrap()["decisions"][0].clone();
        (row["verdict"].as_str().unwrap().to_owned(), row["reason"].as_str().unwrap().to_owned())
    };
    assert_eq!(decide(json!({"id":growth["growth"]["id"],"label":growth["growth"]["label"]})), expected(&growth["growthVerdict"]));
    assert_eq!(decide(json!({"id":growth["stranger"]["id"]})), expected(&growth["strangerVerdict"]));
}

fn uncapped() -> Value {
    let mut policy = shipped();
    policy["memory"]["pressureCharge"].as_object_mut().unwrap().remove("maximumBasisPoints");
    policy
}

#[test]
fn the_charge_is_capped_and_the_oldest_request_that_fits_the_raw_room_runs_when_it_took_all_the_available_memory() {
    let fixture = fixture();
    let log = &fixture["gateLog"];
    let sample = host(&fixture, &log["hostOverride"]);
    let waiters: Vec<Value> = ["older", "newer"].iter().map(|key| {
        let mut waiter = fixture["waiter"].clone();
        waiter["request"]["id"] = log[*key]["id"].clone();
        waiter["request"]["perJobMegabytes"] = log[*key]["perJobMegabytes"].clone();
        waiter["arrivedAtMs"] = log[*key]["arrivedAtMs"].clone();
        waiter
    }).collect();
    let now = fixture["host"]["atMs"].as_f64().unwrap();
    let verdicts = |policy: &Value, ledger: &[Value]| {
        let evaluation = evaluate(policy, &sample, ledger, &waiters, now, &|| false).unwrap();
        ["older", "newer"].map(|key| { let row = evaluation["decisions"].as_array().unwrap().iter().find(|row| row["id"] == log[key]["id"]).unwrap(); (row["verdict"].as_str().unwrap().to_owned(), row["reason"].as_str().unwrap().to_owned()) })
    };
    let pair = |value: &Value| ["exec-4096", "command-993"].map(|id| (value[id]["verdict"].as_str().unwrap().to_owned(), value[id]["reason"].as_str().unwrap().to_owned()));
    assert_eq!(admission_host(&shipped(), &sample)["availableMegabytes"], log["capped"]["admittedAvailable"]);
    assert_eq!(verdicts(&shipped(), &[]), pair(&log["capped"]["verdicts"]));
    assert_eq!(verdicts(&shipped(), &[fixture["busy"].clone()]), pair(&log["capped"]["verdicts"]));
    assert_eq!(admission_host(&uncapped(), &sample)["availableMegabytes"], log["uncapped"]["admittedAvailable"]);
    assert_eq!(verdicts(&uncapped(), &[]), pair(&log["uncapped"]["idle"]));
    assert_eq!(verdicts(&uncapped(), &[fixture["busy"].clone()]), pair(&log["uncapped"]["busy"]));
}