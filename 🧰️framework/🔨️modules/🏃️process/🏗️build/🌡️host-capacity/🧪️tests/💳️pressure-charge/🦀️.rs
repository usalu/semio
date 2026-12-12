//! 💳️ The Rust admission reads the g1-server host like the TypeScript one: the pressure charge stops at `maximumBasisPoints` of the physical memory, so 19.2 GB of parked swap never reads as no memory at all.
//! @see ./🔣️.json
use semio_framework_capacity_decision::admission_host;
use serde_json::Value;

#[test]
fn the_charge_stops_at_the_declared_share_of_the_memory() {
    let build: Value = serde_json::from_str(include_str!("../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json")).unwrap();
    let vectors: Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let policy = &build["hostCapacity"];
    assert_eq!(policy["memory"]["pressureCharge"]["maximumBasisPoints"], 750);
    let row = vectors["hosts"].as_array().unwrap().iter().find(|row| row["name"].as_str().unwrap().starts_with("g1-server")).unwrap();
    let seen = admission_host(policy, &row["host"]);
    assert_eq!(seen["availableMegabytes"].as_f64().unwrap(), 11400. - (32768_f64 * 750. / 10000.).floor());
    assert_eq!(seen["availableMegabytes"].as_f64().unwrap(), 8943.);
}
