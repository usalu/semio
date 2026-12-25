//! 🧪️ Runs the simulation service over BESTEST 600 and holds its January loads to the EnergyPlus run of the same case.

use super::*;
use semio_framework_job::StepBudget;
use semio_framework_value::retained_clone::RetainedCloneGrant;
use semio_plugin::{WireArtifactInferenceBudget, WireArtifactInferenceCacheMode};

const GRANT: RetainedCloneGrant = RetainedCloneGrant { maximum_items: 1 << 20, maximum_copy_bytes: 1 << 28, maximum_capacity_bytes: 1 << 28, maximum_release_bytes: 1 << 28, maximum_depth: 64 };

fn fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).expect("fixture")
}

fn document() -> Vec<u8> {
    let snapshot = EnergyModelSnapshot::from_model(&crate::examples::bestest_600::model()).expect("snapshot");
    pack::snapshot::ArtifactPack::encode_pack(&snapshot)
}

/// ⏱️ A clock that moves past the partial result interval on every reading.
static TICK: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

fn turn<T>(sequence: &mut u64, call: impl FnOnce(&mut StepContext<'_>) -> T) -> T {
    let mut progress = RetainedCloneProgress::default();
    let mut cx = StepContext::new(OperationId(1), Generation(1), StepBudget::new(4096, u64::MAX, GRANT), semio_framework_job::root_cancel_token(), || Some(TICK.fetch_add(1_000_000, std::sync::atomic::Ordering::Relaxed)), sequence, &mut progress);
    call(&mut cx)
}

/// 🧵️ Drives one run to its end and closes it.
fn run(parameters: &str, cancelled: bool) -> Result<(serde_json::Value, Vec<serde_json::Value>), String> {
    let budgets = WireArtifactInferenceBudget { allocation_bytes: 1 << 28, work_units: 1 << 40, recursion_depth: 64 };
    let dependencies = vec![(semio_framework::INFERENCE_DOCUMENT_DEPENDENCY.to_string(), document())];
    let request = ArtifactInferenceExecutionRequest { operation: 1, generation: 1, cancelled, policy: &[], budgets: &budgets, retained: GRANT, cancellation_id: "bestest", previous_state: None, requested_cache_mode: WireArtifactInferenceCacheMode::Cold, canonical_payload: parameters.as_bytes(), dependencies: &dependencies };
    let mut route = SimulationRoute::default();
    let (mut sequence, mut outcome, mut partials) = (0, None, Vec::new());
    for _ in 0..10_000_000 {
        match turn(&mut sequence, |cx| route.step(&request, RevisionId(0), cx)) {
            Ok(step) => {
                if let Some(payload) = step.execution.and_then(|execution| execution.canonical_payload) {
                    let value: serde_json::Value = serde_json::from_slice(&payload).expect("json");
                    if step.terminal {
                        outcome = Some(Ok(value));
                    } else {
                        partials.push(value);
                    }
                }
                if step.terminal {
                    break;
                }
            }
            Err(error) => {
                outcome = Some(Err(error.to_string()));
                break;
            }
        }
    }
    for _ in 0..10_000_000 {
        if route.terminal_is_empty() {
            break;
        }
        turn(&mut sequence, |cx| route.close_step(cx)).expect("close");
    }
    assert!(route.terminal_is_empty(), "the run did not close");
    outcome.expect("a terminal turn").map(|result| (result, partials))
}

#[test]
fn january_of_bestest_600_matches_energyplus() {
    let fixture = fixture();
    let weather = include_str!("../../../🧪️tests/🧫️fixtures/🌦️denver-tmy/🌦️.epw");
    let parameters = serde_json::json!({ "weatherEpw": weather, "zoneTimestepMinutes": fixture["zoneTimestepMinutes"], "startMonth": fixture["month"], "endMonth": fixture["month"] }).to_string();
    let (result, partials) = run(&parameters, false).expect("the case runs");
    let reference: serde_json::Value = serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/🏛️bestest-600/🔮️energyplus.json")).expect("EnergyPlus reference");
    let hours = fixture["hours"].as_u64().expect("hours") as usize;
    for (field, series) in [("heatingKwh", "heatingW"), ("coolingKwh", "coolingW")] {
        let expected: f64 = reference["hourly"][series].as_array().expect("series")[..hours].iter().map(|value| value.as_f64().expect("number")).sum::<f64>() / 1000.0;
        let actual = result[field].as_f64().expect("number");
        let tolerance = fixture["relativeTolerance"][field].as_f64().expect("tolerance");
        assert!((actual - expected).abs() <= tolerance * expected, "{field}: {actual} kWh instead of {expected} kWh");
    }
    assert_eq!(result["completedTimesteps"], result["totalTimesteps"]);
    let mut completed = 0;
    for partial in &partials {
        let next = partial["completedTimesteps"].as_u64().expect("completed");
        assert!(next > completed, "partial results advance");
        completed = next;
    }
}

#[test]
fn weather_runs_without_weather_and_cancelled_runs_are_refused() {
    assert!(run("{}", false).expect_err("no weather").contains("weatherEpw"));
    assert!(run("{}", true).is_err());
}
