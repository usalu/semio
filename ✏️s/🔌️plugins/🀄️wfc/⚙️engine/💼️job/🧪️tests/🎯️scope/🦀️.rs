use serde_json::Value;

use super::*;
use crate::bitset::PatternSet;

pub(super) struct Problem {
    pub(super) model: CompiledModel,
    pub(super) topology: GraphTopology,
    pub(super) domains: Option<Vec<PatternSet>>,
    pub(super) pins: Vec<(NodeId, PatternId)>,
    pub(super) scope: Option<Vec<NodeId>>,
}

pub(super) fn index(value: &Value) -> usize {
    usize::try_from(value.as_u64().expect("index")).expect("index")
}

pub(super) fn list(value: &Value) -> &[Value] {
    value.as_array().expect("array")
}

pub(super) fn problem(case: &Value) -> Problem {
    let mut model = ModelBuilder::new();
    let patterns: Vec<PatternId> = list(&case["weights"]).iter().map(|weight| model.add_pattern(weight.as_f64().expect("weight"))).collect();
    let adjacent = model.add_relation("adjacent");
    for pair in list(&case["allowed"]) {
        model.allow_mirrored(adjacent, patterns[index(&pair[0])], patterns[index(&pair[1])]);
    }
    let model = model.compile().expect("model");
    let nodes = index(&case["nodes"]);
    let mut topology = GraphTopologyBuilder::new(nodes);
    for edge in list(&case["edges"]) {
        let (a, b) = (NodeId::from_index(index(&edge[0])), NodeId::from_index(index(&edge[1])));
        topology.arc(a, b, adjacent);
        topology.arc(b, a, adjacent);
    }
    let domains = case["domains"].as_array().map(|domains| {
        domains.iter().map(|domain| {
            let Some(members) = domain.as_array() else { return PatternSet::new_full(model.pattern_count()) };
            let mut set = PatternSet::new_empty(model.pattern_count());
            for member in members {
                set.set(PatternId::from_index(index(member)), true);
            }
            set
        }).collect()
    });
    let pins = list(&case["pins"]).iter().map(|pin| (NodeId::from_index(index(&pin[0])), PatternId::from_index(index(&pin[1])))).collect();
    let scope = case["scope"].as_array().map(|nodes| nodes.iter().map(|node| NodeId::from_index(index(node))).collect());
    Problem { model, topology: topology.build().expect("topology"), domains, pins, scope }
}

fn job(case: &Value, seed: u64) -> WfcJob<GraphTopology> {
    let problem = problem(case);
    let operation = Operation::new(allocate_operation_id(), RevisionId(3), Generation(5), seed);
    WfcJob::new(operation, problem.model, problem.topology, WfcJobConfig::default(), problem.domains, problem.pins).with_scope(problem.scope)
}

fn finish(job: &mut WfcJob<GraphTopology>) -> SearchPulse {
    (0..100_000).map(|_| job.advance_one()).find(|pulse| matches!(pulse, SearchPulse::Solved | SearchPulse::Unsatisfiable)).expect("terminal pulse")
}

pub(super) fn state(job: &WfcJob<GraphTopology>) -> Vec<Vec<u32>> {
    job.domain_masks().iter().map(|domain| domain.iter_ones().map(PatternId::get).collect()).collect()
}

fn fixture() -> Value {
    serde_json::from_str(include_str!("../🧫️fixtures/🎯️scope/🔣️.json")).expect("fixture")
}

fn case_named(id: &str) -> Value {
    list(&fixture()["cases"]).iter().find(|case| case["id"] == id).expect("case").clone()
}

#[test]
fn scoped_outcomes_match_the_fixture_for_many_seeds() {
    for case in list(&fixture()["cases"]) {
        let outcomes: Vec<Vec<Vec<u32>>> = serde_json::from_value(case["outcomes"].clone()).expect("outcomes");
        for seed in 0..32 {
            let mut job = job(case, seed);
            let pulse = finish(&mut job);
            let context = format!("{} seed {seed}", case["id"]);
            if outcomes.is_empty() {
                assert_eq!(pulse, SearchPulse::Unsatisfiable, "{context}");
                assert!(job.failure().is_some(), "{context}");
                assert!(job.commit().is_none(), "{context}");
                assert!(job.partial_assignment().iter().all(Option::is_none), "{context}");
                if case["contradiction"].is_u64() {
                    assert_eq!(job.activity().contradiction, Some(NodeId::from_index(index(&case["contradiction"]))), "{context}");
                }
                continue;
            }
            assert_eq!(pulse, SearchPulse::Solved, "{context}");
            let state = state(&job);
            assert!(outcomes.contains(&state), "{context}: {state:?}");
            let singletons: Vec<Option<u32>> = state.iter().map(|domain| (domain.len() == 1).then(|| domain[0])).collect();
            assert_eq!(job.partial_assignment(), singletons, "{context}");
            assert_eq!(job.commit().map(|commit| commit.assignment), singletons.iter().copied().collect::<Option<Vec<_>>>(), "{context}");
        }
    }
}

#[test]
fn accessors_expose_counts_domains_entropy_and_activity() {
    let mut job = job(&case_named("empty-scope-only-propagates"), 1);
    assert_eq!(job.entropy(NodeId(0)), None);
    assert!(job.domain(NodeId(0)).is_none() && job.domain_counts().is_empty());
    assert_eq!(finish(&mut job), SearchPulse::Solved);
    assert_eq!(job.scope(), Some(&[] as &[NodeId]));
    assert_eq!(job.domain_counts(), &[1, 2, 3]);
    assert_eq!(job.domain(NodeId(1)).map(PatternSet::count_ones), Some(2));
    assert!(job.domain(NodeId(3)).is_none() && job.entropy(NodeId(3)).is_none());
    assert_eq!(job.entropy(NodeId(0)), Some(0.0));
    assert!((job.entropy(NodeId(1)).expect("entropy") - 2f64.ln()).abs() < 1e-12);
    assert!((job.entropy(NodeId(2)).expect("entropy") - 3f64.ln()).abs() < 1e-12);
    let activity = job.activity();
    assert_eq!((activity.active, activity.contradiction, activity.backtrack.len()), (None, None, 0));
    assert!(activity.wave.contains(&NodeId(0)));
    assert_eq!(job.metrics().0, 0);
}

#[test]
fn a_scoped_run_publishes_open_nodes_as_null_and_no_full_commit() {
    let mut job = job(&case_named("empty-scope-only-propagates"), 4);
    let mut driver = TestJobDriver::new(job.operation.operation, job.operation.generation);
    let Seen::Complete { output, .. } = drive(&mut job, &mut driver, 1) else { panic!("a scoped job completes") };
    let published: WfcPartialCommit = semio_framework_pack_json::from_json_str(std::str::from_utf8(&output).expect("UTF-8"), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("partial commit");
    assert_eq!(published.assignment, vec![Some(0), None, None]);
    assert!(job.take_completed_commit().is_none() && job.commit().is_none());
    close_job(&mut job, &mut driver);
}

#[test]
fn checkpoints_carry_the_scope() {
    let scope: Vec<NodeId> = [0, 5, 9, 12].map(NodeId).to_vec();
    let mut original = checkerboard(20, 71);
    original.topology = GraphTopologyBuilder::new(20).build().expect("disjoint topology");
    let mut original = original.with_scope(Some(scope.clone()));
    let mut original_driver = TestJobDriver::new(original.operation.operation, original.operation.generation);
    let bytes = checkpoint(&mut original, &mut original_driver);
    let mut restored = WfcJob::from_checkpoint(original.operation, original.model.clone(), original.topology.clone(), original.config, None, Vec::new(), &bytes, semio_framework_job::logical_now_us, test_headless_site()).expect("restore");
    assert_eq!(restored.scope(), Some(scope.as_slice()));
    let mut restored_driver = TestJobDriver::new(restored.operation.operation, restored.operation.generation);
    let terminal = terminal_checkpoint(&mut original, &mut original_driver);
    assert!(matches!(drive(&mut restored, &mut restored_driver, 7), Seen::Complete { .. }));
    assert_eq!(original.partial_assignment(), restored.partial_assignment());
    assert_eq!(restored.partial_assignment().iter().flatten().count(), 4);
    let mut finished = WfcJob::from_checkpoint(original.operation, original.model.clone(), original.topology.clone(), original.config, None, Vec::new(), &terminal, semio_framework_job::logical_now_us, test_headless_site()).expect("terminal restore");
    assert_eq!(finished.partial_assignment(), original.partial_assignment());
    let mut finished_driver = TestJobDriver::new(finished.operation.operation, finished.operation.generation);
    close_job(&mut original, &mut original_driver);
    close_job(&mut restored, &mut restored_driver);
    close_job(&mut finished, &mut finished_driver);
}

#[test]
fn scoped_restarts_are_deterministic() {
    let case = case_named("scoped-choice-backtracks");
    for seed in 0..16 {
        let mut runs = (0..2).map(|_| {
            let mut job = job(&case, seed);
            job.config.restart = RestartSchedule::Fixed(1);
            job.config.max_attempts = 64;
            let pulse = finish(&mut job);
            (pulse, job.partial_assignment(), job.metrics())
        });
        assert_eq!(runs.next(), runs.next());
    }
}
