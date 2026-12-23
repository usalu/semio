use serde_json::Value;

use super::resume::{job, restored, run};
use super::scope::{list, problem};
use super::*;

fn fixture() -> Value {
    serde_json::from_str(include_str!("../🧫️fixtures/🪪️binding/🔣️.json")).expect("fixture")
}

fn checkpoints() -> (WfcJob<GraphTopology>, Vec<Vec<u8>>) {
    let fixture = fixture();
    let mut original = job(&fixture["problem"], fixture["seed"].as_u64().expect("seed"));
    let snapshots = run(&mut original).snapshots;
    assert!(snapshots.len() > 1);
    (original, snapshots)
}

fn restore(case: &Value, seed: u64, bytes: Vec<u8>) -> Result<WfcJob<GraphTopology>, (String, Option<WfcRestoreRefusal>)> {
    let inputs = problem(case);
    let operation = Operation::new(allocate_operation_id(), RevisionId(9), Generation(11), seed);
    let config = WfcJobConfig { restart: case["restart"].as_u64().map_or(RestartSchedule::Never, RestartSchedule::Fixed), max_attempts: u32::try_from(case["attempts"].as_u64().expect("attempts")).expect("attempts"), ..WfcJobConfig::default() };
    let mut restore = WfcRestore::new(operation, inputs.model, inputs.topology, config, inputs.domains, inputs.pins, bytes).map_err(|error| (error, None))?;
    for _ in 0..100_000 {
        if let Err(error) = restore.decode_one() {
            return Err((error, restore.refusal()));
        }
        if let Some(job) = restore.take_job() {
            return Ok(job);
        }
    }
    panic!("restore does not end");
}

fn refused(bytes: Vec<u8>, context: &str) {
    let fixture = fixture();
    match restore(&fixture["problem"], fixture["seed"].as_u64().expect("seed"), bytes) {
        Ok(_) => panic!("{context}: damaged checkpoint accepted"),
        Err((error, _)) => assert!(error.starts_with("wfc-checkpoint-"), "{context}: {error}"),
    }
}

/// 🔏️ Recomputes the closing digest, so that a test reaches the check behind it.
pub(super) fn resealed(mut bytes: Vec<u8>) -> Vec<u8> {
    let body = bytes.len() - CHECKPOINT_TRAILER_BYTES;
    let digest = fold_checkpoint(INPUT_DIGEST_SEED, &bytes[..body]).to_le_bytes();
    bytes[body..].copy_from_slice(&digest);
    bytes
}

#[test]
fn a_checkpoint_is_bound_to_its_problem_and_not_to_the_run_that_wrote_it() {
    let fixture = fixture();
    let (source, snapshots) = checkpoints();
    for case in list(&fixture["cases"]) {
        let mut merged = fixture["problem"].clone();
        for (key, value) in case["inputs"].as_object().expect("inputs") {
            merged[key.as_str()] = value.clone();
        }
        let seed = case["inputs"]["seed"].as_u64().unwrap_or(source.operation.seed);
        let result = restore(&merged, seed, snapshots[0].clone());
        match case["outcome"].as_str().expect("outcome") {
            "resumed" => {
                let job = result.unwrap_or_else(|(error, _)| panic!("{}: {error}", case["id"]));
                assert_ne!(job.operation.operation, source.operation.operation);
            }
            kind => {
                let code = format!("wfc-checkpoint-{kind}-mismatch");
                let (error, refusal) = result.map(|_| ()).expect_err("refused");
                assert_eq!((error.as_str(), refusal.map(WfcRestoreRefusal::code)), (code.as_str(), Some(code.as_str())), "{}", case["id"]);
            }
        }
    }
    let whole = run(&mut job(&fixture["problem"], source.operation.seed));
    for (pause, bytes) in whole.snapshots.iter().enumerate() {
        let mut resumed = restored(&source, &fixture["problem"], bytes.clone());
        assert_ne!(resumed.operation.operation, source.operation.operation);
        let tail = run(&mut resumed);
        assert_eq!(tail.end, whole.end, "pause {pause}");
        assert_eq!(tail.snapshots.as_slice(), &whole.snapshots[pause + 1..], "pause {pause}");
    }
}

#[test]
fn every_damaged_checkpoint_is_refused() {
    let (_, snapshots) = checkpoints();
    let bytes = snapshots.last().expect("checkpoint").clone();
    for offset in 0..bytes.len() {
        for mask in [0x01, 0xff] {
            let mut damaged = bytes.clone();
            damaged[offset] ^= mask;
            refused(damaged, &format!("byte {offset} mask {mask}"));
        }
    }
    for length in 0..bytes.len() {
        refused(bytes[..length].to_vec(), &format!("truncated to {length}"));
    }
    let mut longer = bytes.clone();
    longer.extend_from_slice(&[0; 8]);
    refused(longer, "appended");
}

#[test]
fn a_forged_checkpoint_never_panics() {
    let fixture = fixture();
    let (source, snapshots) = checkpoints();
    let bytes = snapshots.last().expect("checkpoint");
    for offset in (CHECKPOINT_MAGIC.len()..bytes.len() - CHECKPOINT_TRAILER_BYTES).step_by(size_of::<u32>()) {
        for value in [0, 1, u32::MAX] {
            let mut forged = bytes.clone();
            forged[offset..offset + size_of::<u32>()].copy_from_slice(&value.to_le_bytes());
            if let Ok(mut job) = restore(&fixture["problem"], source.operation.seed, resealed(forged)) {
                let ends = (0..100_000).any(|_| matches!(job.advance_one(), SearchPulse::Solved | SearchPulse::Unsatisfiable));
                assert!(ends, "word at {offset} set to {value}");
            }
        }
    }
}

#[test]
fn the_integrity_digest_matches_the_oracle_vector() {
    let fixture = fixture();
    let vector: Vec<u8> = list(&fixture["digest"]["vector"]).iter().map(|byte| u8::try_from(byte.as_u64().expect("byte")).expect("byte")).collect();
    assert_eq!(fold_checkpoint(INPUT_DIGEST_SEED, &vector).to_string(), fixture["digest"]["value"].as_str().expect("digest"));
}
