use serde_json::Value;

use super::*;
use crate::bitset::PatternSet;

fn size(value: &Value) -> usize {
    usize::try_from(value.as_u64().expect("size")).expect("size")
}

fn drains(fixture: &Value, case: &Value) -> Vec<Vec<NodeId>> {
    let (free, cycle) = (size(&fixture["freeNodes"]), size(&fixture["cycleNodes"]));
    let config = WfcJobConfig { restart: RestartSchedule::Fixed(fixture["restartAfterBacktracks"].as_u64().unwrap()), max_attempts: u32::try_from(size(&fixture["maximumAttempts"])).unwrap(), ..WfcJobConfig::default() };
    let scope: Option<Vec<NodeId>> = case["scope"].as_array().map(|nodes| nodes.iter().map(|node| NodeId::from_index(size(node))).collect());
    let mut job = thrashing_job(free, cycle, fixture["seed"].as_u64().unwrap(), config).with_scope(scope.clone());
    let mut shadow: Vec<Option<PatternSet>> = vec![None; free + cycle];
    let mut drains = Vec::new();
    let mut restored = false;
    for unit in 1..50_000_000usize {
        let pulse = job.advance_one();
        let terminal = matches!(pulse, SearchPulse::Solved | SearchPulse::Unsatisfiable);
        if !terminal && !unit.is_multiple_of(size(&case["unitsPerTick"])) {
            continue;
        }
        let mut changed = Vec::new();
        job.drain_changed(&mut changed);
        let mut unique = changed.clone();
        unique.sort_unstable();
        unique.dedup();
        assert_eq!(unique.len(), changed.len(), "{case}: a node is reported once per drain");
        for node in &changed {
            let domain = job.domain(*node).expect("reported domain").clone();
            restored |= shadow[node.index()].as_ref().is_some_and(|before| domain.count_ones() > before.count_ones());
            shadow[node.index()] = Some(domain);
        }
        for node in 0..free + cycle {
            assert_eq!(shadow[node].as_ref(), job.domain(NodeId::from_index(node)), "{case}: node {node} at unit {unit}");
        }
        drains.push(changed);
        if terminal {
            break;
        }
    }
    assert!(job.failure().is_some_and(|failure| failure.attempts > 1), "{case}: the case restarts");
    assert!(restored || size(&case["unitsPerTick"]) > 1, "{case}: backtracking reports restored domains");
    let mut driver = TestJobDriver::new(job.operation.operation, job.operation.generation);
    close_job(&mut job, &mut driver);
    drains
}

#[test]
fn drained_nodes_replay_to_the_job_domains_across_backtracking_and_restarts() {
    let fixture: Value = serde_json::from_str(include_str!("../🧫️fixtures/🧮️changed/🔣️.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        assert_eq!(drains(&fixture, case), drains(&fixture, case), "{case}: the order is deterministic");
    }
}
