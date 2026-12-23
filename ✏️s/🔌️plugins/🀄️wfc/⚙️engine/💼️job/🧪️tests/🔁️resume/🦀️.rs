use serde_json::Value;

use super::scope::{index, list, problem, state};
use super::*;

#[derive(Debug, PartialEq)]
pub(super) struct End {
    pulse: SearchPulse,
    domains: Vec<Vec<u32>>,
    assignment: Vec<Option<u32>>,
    metrics: (u64, u64, u64),
    failure: Option<WfcFailure>,
}

pub(super) struct Run {
    pub(super) end: End,
    pub(super) snapshots: Vec<Vec<u8>>,
    drifted: bool,
}

fn config(case: &Value) -> WfcJobConfig {
    let restart = case["restart"].as_u64().map_or(RestartSchedule::Never, RestartSchedule::Fixed);
    WfcJobConfig { restart, max_attempts: u32::try_from(index(&case["attempts"])).expect("attempts"), ..WfcJobConfig::default() }
}

pub(super) fn job(case: &Value, seed: u64) -> WfcJob<GraphTopology> {
    let problem = problem(case);
    let operation = Operation::new(allocate_operation_id(), RevisionId(3), Generation(5), seed);
    WfcJob::new(operation, problem.model, problem.topology, config(case), problem.domains, problem.pins).with_scope(problem.scope)
}

/// 🔁️ Restores as a later caller does: under an operation, revision and generation of its own.
pub(super) fn restored(source: &WfcJob<GraphTopology>, case: &Value, bytes: Vec<u8>) -> WfcJob<GraphTopology> {
    let inputs = problem(case);
    let mut restore = WfcRestore::new(Operation::new(allocate_operation_id(), RevisionId(9), Generation(11), source.operation.seed), inputs.model, inputs.topology, source.config, inputs.domains, inputs.pins, bytes).expect("admitted checkpoint").with_scope(inputs.scope);
    (0..100_000)
        .find_map(|_| {
            restore.decode_one().expect("valid checkpoint decodes");
            restore.take_job()
        })
        .expect("restore ends")
}

pub(super) fn snapshot(job: &mut WfcJob<GraphTopology>) -> Vec<u8> {
    let stage = job.state.stage;
    job.begin_checkpoint(false).expect("checkpoint build");
    let bytes = loop {
        if let Some(bytes) = job.checkpoint_one().expect("checkpoint unit") {
            break bytes;
        }
    };
    job.checkpoint_build = None;
    job.state.stage = stage;
    bytes
}

fn drifted(job: &WfcJob<GraphTopology>) -> bool {
    job.state.domains.iter().zip(&job.state.domain_weight_sums).any(|(domain, sum)| domain.iter_ones().fold(0.0, |total, pattern| total + job.model.weights().w(pattern)).to_bits() != sum.to_bits())
}

pub(super) fn run(job: &mut WfcJob<GraphTopology>) -> Run {
    let mut snapshots = Vec::new();
    let mut inexact = false;
    for _ in 0..100_000 {
        let pulse = job.advance_one();
        if job.state.stage == WfcStage::CommitSlot {
            inexact |= drifted(job);
            snapshots.push(snapshot(job));
        }
        if matches!(pulse, SearchPulse::Solved | SearchPulse::Unsatisfiable) {
            let end = End { pulse, domains: state(job), assignment: job.partial_assignment(), metrics: job.metrics(), failure: job.failure() };
            return Run { end, snapshots, drifted: inexact };
        }
    }
    panic!("WFC job did not terminate");
}

#[test]
fn a_run_resumed_at_any_quiescent_checkpoint_equals_the_uninterrupted_run() {
    let fixture: Value = serde_json::from_str(include_str!("../🧫️fixtures/🔁️resume/🔣️.json")).expect("fixture");
    for case in list(&fixture["cases"]) {
        let (mut backtracked, mut inexact) = (false, false);
        for seed in 0..12 {
            let mut original = job(case, seed);
            let whole = run(&mut original);
            let context = format!("{} seed {seed}", case["id"]);
            assert_eq!(whole.end.pulse == SearchPulse::Solved, case["satisfiable"] == true, "{context}");
            backtracked |= whole.end.metrics.2 > 0;
            inexact |= whole.drifted;
            for (pause, bytes) in whole.snapshots.iter().enumerate() {
                let tail = run(&mut restored(&original, case, bytes.clone()));
                assert_eq!(tail.end, whole.end, "{context} pause {pause}");
                assert_eq!(tail.snapshots.as_slice(), &whole.snapshots[pause + 1..], "{context} pause {pause}");
            }
        }
        assert_eq!(backtracked, case["deadEnd"] == true, "{}", case["id"]);
        assert_eq!(inexact, case["drifts"] == true, "{}", case["id"]);
    }
}
