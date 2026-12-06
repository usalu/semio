use super::{sample, Value};

#[test]
fn physical_sample_preserves_the_next_swap_baseline_and_stops_on_cancel() {
    let fixture: Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
    let policy = &fixture["policy"];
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
