use std::{collections::{BTreeMap, BTreeSet}, fs, path::PathBuf};
use semio_framework_job as framework_job;
use framework_job::{Generation, Operation, RevisionId};
use semio_s_plugin_wfc_engine_foundation::{ids::{NodeId, PatternId, RelationId}, model::ModelBuilder, topology::GraphTopologyBuilder};
use semio_s_plugin_wfc_engine_job::job::{SearchPulse, WfcJob, WfcJobConfig};
use serde_json::Value;

fn main() {
    std::thread::Builder::new().stack_size(64 * 1024 * 1024).spawn(run).unwrap().join().unwrap();
}

fn run() {
    let path = PathBuf::from(std::env::args_os().nth(1).expect("an authored 2D fixture path"));
    let cases: Vec<Value> = serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
    for case in cases {
        let expected = case["assignments"].as_array().unwrap();
        let actual = solve(&case);
        assert_eq!(solve(&case), actual, "same seed and same input reproduce the outcome");
        match actual {
            Some(assignment) => {
                let row = serde_json::to_value(&assignment).unwrap();
                assert!(expected.contains(&row), "{} escaped the independent rule solver", case["id"]);
                println!("{}: {}", case["id"], row);
            }
            None => {
                assert!(expected.is_empty(), "{} unexpectedly refused a solvable board", case["id"]);
                println!("{}: contradiction", case["id"]);
            }
        }
    }
}

fn solve(case: &Value) -> Option<BTreeMap<String, String>> {
    let slots = case["slots"].as_array().unwrap();
    let tiles = case["tiles"].as_array().unwrap();
    let edges = case["edges"].as_array().unwrap();
    let rules = case["rules"].as_array().unwrap();
    let names: BTreeSet<_> = edges.iter().map(|edge| field(edge, "relation")).collect();
    let relations: BTreeMap<_, _> = names.into_iter().enumerate()
        .map(|(index, name)| (name, RelationId::from_index(index))).collect();
    let nodes: BTreeMap<_, _> = slots.iter().enumerate()
        .map(|(index, slot)| (field(slot, "id"), NodeId::from_index(index))).collect();
    let patterns: BTreeMap<_, _> = tiles.iter().enumerate()
        .map(|(index, tile)| (field(tile, "id"), PatternId::from_index(index))).collect();

    let mut model = ModelBuilder::new();
    for tile in tiles {
        model.add_pattern(tile["weight"].as_f64().unwrap());
    }
    for name in relations.keys() {
        model.add_relation(name);
    }
    for rule in rules {
        let a = patterns[field(rule, "a")];
        let b = patterns[field(rule, "b")];
        for (name, relation) in &relations {
            if rule["relation"].as_str().is_some_and(|scope| scope != *name) {
                continue;
            }
            if rule["allowed"].as_bool().unwrap() {
                model.allow(*relation, a, b);
                model.allow(*relation, b, a);
            } else {
                model.deny(*relation, a, b);
                model.deny(*relation, b, a);
            }
        }
    }

    let mut topology = GraphTopologyBuilder::new(slots.len());
    for edge in edges {
        let from = nodes[field(edge, "from")];
        let to = nodes[field(edge, "to")];
        let relation = relations[field(edge, "relation")];
        topology.arc(from, to, relation);
        topology.arc(to, from, relation);
    }
    let fixed = slots.iter().filter_map(|slot| {
        let pin = slot["pin"].as_str()?;
        Some((nodes[field(slot, "id")], patterns[pin]))
    }).collect();
    let operation = Operation::new(framework_job::allocate_operation_id(), RevisionId(0), Generation(1), case["seed"].as_u64().unwrap());
    let mut solver = WfcJob::new(
        operation, model.compile().unwrap(), topology.build().unwrap(), WfcJobConfig::default(), None, fixed
    );
    for _ in 0..10_000 {
        match solver.advance_one() {
            SearchPulse::Solved => {
                let commit = solver.commit().expect("a solved engine result must be committable");
                assert_eq!(commit.assignment.len(), slots.len());
                return Some(slots.iter().zip(commit.assignment).map(|(slot, tile)| {
                    (field(slot, "id").into(), field(&tiles[tile as usize], "id").into())
                }).collect());
            }
            SearchPulse::Unsatisfiable => {
                assert!(solver.commit().is_none());
                return None;
            }
            _ => {}
        }
    }
    panic!("the finite 2D fixture exceeded its solver step budget")
}

fn field<'a>(value: &'a Value, key: &str) -> &'a str {
    value[key].as_str().unwrap()
}
