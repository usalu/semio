//! 🪙️ The Rust job token function answers the hand-computed vectors of the fixture, like the TypeScript one.
//! @see ./🔣️.json
//! @see ./🟦️.ts
use super::{job_cpu_ceiling, job_tokens};
use serde_json::Value;

#[test]
fn every_vector_of_the_fixture_is_answered() {
    let fixture: Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    for row in fixture["cases"].as_array().unwrap() {
        let number = |key: &str| row[key].as_f64().unwrap();
        assert_eq!(job_tokens(number("booked") as u64, number("preferred") as u64, number("current") as u64, number("busy"), number("ceiling"), number("cpuPerJob")), row["expected"].as_u64().unwrap(), "{}", row["name"]);
    }
    for row in fixture["hostCases"].as_array().unwrap() {
        let ceiling = job_cpu_ceiling(row["logicalCores"].as_u64().unwrap(), row["availableCores"].as_u64().unwrap(), row["perCoreCeiling"].as_f64().unwrap());
        assert_eq!(ceiling, row["expectedCeiling"].as_f64().unwrap(), "{}", row["name"]);
        assert_eq!(job_tokens(1, 10, 1, row["busy"].as_f64().unwrap(), ceiling, 1.), row["expectedTokens"].as_u64().unwrap(), "{}", row["name"]);
    }
}
