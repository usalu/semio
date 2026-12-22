use super::{sample, reduce, Counters, Facts, SwapBaseline, Value, MIB, SCHEMA, paged_swap_bytes};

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
        let sample = reduce(&policy, facts, available, SwapBaseline::default(), None, None, 1);
        assert_eq!(sample["availableMegabytes"], row["expected"], "{platform}");
    }
}

#[test]
fn physical_sample_preserves_the_next_swap_baseline_and_stops_on_cancel() {
    let policy = &(*SCHEMA)["definitions"]["SamplingPolicy"]["const"];
    let query = |_: &str, _: &[&str]| None;
    let observed = sample(policy, SwapBaseline::default(), Some(512), Some(1), &|| 1000, &query, &|| false).unwrap();
    assert_eq!(observed.host["atMs"], 1000);
    assert_eq!(observed.host["cores"], 1);
    let total = observed.host["totalMegabytes"].as_u64().unwrap();
    assert!((1..=512).contains(&total));
    assert!(observed.host["availableMegabytes"].as_u64().unwrap() <= total);
    let counter = observed.swapped_out_megabytes;
    let previous = observed.swap_baseline();
    assert_eq!(previous.and_then(|history| history.swapped_out_megabytes), counter);
    let next = sample(policy, previous.unwrap_or_default(), Some(512), Some(1), &|| 2000, &query, &|| false).unwrap();
    let comparable = counter.zip(next.swapped_out_megabytes).is_some_and(|(first, second)| first <= second);
    assert_eq!(next.host["swapOutMegabytesPerSecond"].is_number(), comparable);
    assert!(sample(policy, previous.unwrap_or_default(), None, None, &|| panic!("cancelled clock"), &query, &|| true).is_none());
}

#[test]
fn every_physical_sample_satisfies_the_closed_host_schema() {
    let policy = &(*SCHEMA)["definitions"]["SamplingPolicy"]["const"];
    let query = |_: &str, _: &[&str]| None;
    let observed = sample(policy, SwapBaseline::default(), Some(512), Some(1), &|| 1000, &query, &|| false).unwrap();
    semio_framework_capacity_schema::Definition::Host.validator().validate_json(&observed.host.to_string()).expect("host sample shape");
    assert!(observed.host["attachedImages"].is_null());
    let counters = Counters { available: Some(MIB), images: Some(3), ..Default::default() };
    let facts = Facts { physical: 16384 * MIB, cores: 4, load: None, counters, platform: "darwin" };
    let reduced = reduce(policy, facts, MIB, SwapBaseline::default(), None, None, 1);
    semio_framework_capacity_schema::Definition::Host.validator().validate_json(&reduced.to_string()).expect("host sample shape");
    assert_eq!(reduced["attachedImages"], 3);
}

#[test]
fn swap_samples_use_the_kernel_page_unit_and_a_monotonic_baseline() {
    let fixture: Value = serde_json::from_str(include_str!("swap-baseline.json")).unwrap();
    for row in fixture["pages"].as_array().unwrap() {
        assert_eq!(paged_swap_bytes(row["page"].as_u64(), row["swapIn"].as_u64(), row["swapOut"].as_u64()),
            row["bytes"].as_u64(), "{row}");
    }
    for row in fixture["rates"].as_array().unwrap() {
        let previous = serde_json::json!({"host":{"atMs":row["oldAt"]},"swappedOutMegabytes":row["oldMib"]});
        let rate = row["mib"].as_u64()
            .and_then(|count| SwapBaseline::from_record(&previous).rate(row["at"].as_u64().unwrap(), count));
        assert_eq!(rate, row["rate"].as_f64(), "{row}");
    }
}
