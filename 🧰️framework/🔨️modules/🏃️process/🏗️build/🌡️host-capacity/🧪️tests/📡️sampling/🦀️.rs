use super::{sample, reduce, Counters, Facts, Value, MIB, SCHEMA};

#[test]
fn compressor_credit_matches_the_shared_platform_fixture() {
    let fixture: Value = serde_json::from_str(include_str!("compressor.json")).unwrap();
    let mut policy = (*SCHEMA)["definitions"]["SamplingPolicy"]["const"].clone();
    policy["memory"]["compressedReclaimBasisPoints"] = 5000.into();
    for row in fixture["cases"].as_array().unwrap() {
        let platform = match row["platform"].as_str().unwrap() { "darwin" => "darwin", "linux" => "linux", "win32" => "win32", _ => panic!("unknown platform") };
        let available = row["available"].as_u64().unwrap() * MIB;
        let counters = Counters { available: Some(available), compressed: Some(row["compressed"].as_u64().unwrap() * MIB), pressure: Some("normal"), ..Default::default() };
        let facts = Facts { physical: 16384 * MIB, cores: 4, load: None, counters, platform };
        let sample = reduce(&policy, facts, available, &Value::Null, None, None, 1);
        assert_eq!(sample["availableMegabytes"], row["expected"], "{platform}");
    }
}

#[test]
fn physical_sample_preserves_the_next_swap_baseline_and_stops_on_cancel() {
    let policy = &(*SCHEMA)["definitions"]["SamplingPolicy"]["const"];
    let query = |_: &str, _: &[&str]| None;
    let observed = sample(policy, &Value::Null, Some(512), Some(1), &|| 1000, &query, &|| false).unwrap();
    assert_eq!(observed.host["atMs"], 1000);
    assert_eq!(observed.host["cores"], 1);
    let total = observed.host["totalMegabytes"].as_u64().unwrap();
    assert!((1..=512).contains(&total));
    assert!(observed.host["availableMegabytes"].as_u64().unwrap() <= total);
    let counter = observed.swapped_out_megabytes;
    let record = observed.into_record();
    assert_eq!(record["swappedOutMegabytes"].as_u64(), counter);
    let next = sample(policy, &record, Some(512), Some(1), &|| 2000, &query, &|| false).unwrap();
    assert_eq!(next.host["swapOutMegabytesPerSecond"].is_number(), counter.is_some() && next.swapped_out_megabytes.is_some());
    assert!(sample(policy, &record, None, None, &|| panic!("cancelled clock"), &query, &|| true).is_none());
}

#[test]
fn every_physical_sample_satisfies_the_closed_host_schema() {
    let policy = &(*SCHEMA)["definitions"]["SamplingPolicy"]["const"];
    let query = |_: &str, _: &[&str]| None;
    let observed = sample(policy, &Value::Null, Some(512), Some(1), &|| 1000, &query, &|| false).unwrap();
    semio_framework_capacity_schema::Definition::Host.validator().validate_json(&observed.host.to_string()).expect("host sample shape");
    assert!(observed.host["attachedImages"].is_null());
    let counters = Counters { available: Some(MIB), images: Some(3), ..Default::default() };
    let facts = Facts { physical: 16384 * MIB, cores: 4, load: None, counters, platform: "darwin" };
    let reduced = reduce(policy, facts, MIB, &Value::Null, None, None, 1);
    semio_framework_capacity_schema::Definition::Host.validator().validate_json(&reduced.to_string()).expect("host sample shape");
    assert_eq!(reduced["attachedImages"], 3);
}
