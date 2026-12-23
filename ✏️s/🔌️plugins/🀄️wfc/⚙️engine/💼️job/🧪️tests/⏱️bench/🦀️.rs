use std::time::Instant;

use serde_json::Value;

use super::*;

fn number(case: &Value, key: &str) -> usize {
    case[key].as_u64().map_or(0, |value| usize::try_from(value).expect("number"))
}

pub(super) fn job(case: &Value, seed: u64) -> WfcJob<GraphTopology> {
    let (width, height, patterns, band) = (number(case, "width"), number(case, "height"), number(case, "patterns"), number(case, "band"));
    let distinct = case["model"] == "distinct";
    let mut model = ModelBuilder::new();
    let ids: Vec<PatternId> = (0..patterns).map(|pattern| model.add_pattern(1.0 + (pattern % 3) as f64)).collect();
    let adjacent = model.add_relation("adjacent");
    for a in 0..patterns {
        for b in a..patterns {
            if if distinct { a != b } else { b - a <= band } {
                model.allow_mirrored(adjacent, ids[a], ids[b]);
            }
        }
    }
    let nodes = if height == 0 { width } else { width * height };
    let mut topology = GraphTopologyBuilder::new(nodes);
    let mut link = |a: usize, b: usize| {
        topology.arc(NodeId::from_index(a), NodeId::from_index(b), adjacent);
        topology.arc(NodeId::from_index(b), NodeId::from_index(a), adjacent);
    };
    for node in 0..nodes {
        if height == 0 {
            (node + 1..nodes).for_each(|other| link(node, other));
        } else {
            if node % width + 1 < width {
                link(node, node + 1);
            }
            if node + width < nodes {
                link(node, node + width);
            }
        }
    }
    let every = number(case, "pinEvery");
    let pins = if every == 0 { Vec::new() } else { (0..nodes).step_by(every).map(|node| (NodeId::from_index(node), ids[0])).collect() };
    let config = WfcJobConfig { max_backtracks: case["maxBacktracks"].as_u64(), ..WfcJobConfig::default() };
    let operation = Operation::new(allocate_operation_id(), RevisionId(1), Generation(1), seed);
    WfcJob::new(operation, model.compile().expect("model"), topology.build().expect("topology"), config, None, pins)
}

fn digest(job: &WfcJob<GraphTopology>) -> u64 {
    let (observations, edges, backtracks) = job.metrics();
    let cells = job.domain_masks().into_iter().flat_map(|domain| domain.words().to_vec());
    cells.chain([observations, edges, backtracks]).fold(0xcbf2_9ce4_8422_2325, |hash, word| (hash ^ word).wrapping_mul(0x0000_0100_0000_01b3))
}

fn headless(case: &Value, seed: u64) -> (f64, u64, u64, (u64, u64, u64)) {
    let mut changed = Vec::new();
    let mut job = job(case, seed);
    let mut flips = Vec::new();
    let started = Instant::now();
    let mut units = 0;
    loop {
        units += 1;
        let pulse = job.advance_one();
        job.drain_visible(&mut flips);
        job.drain_changed(&mut changed);
        changed.clear();
        flips.clear();
        if matches!(pulse, SearchPulse::Solved | SearchPulse::Unsatisfiable) {
            break;
        }
    }
    (started.elapsed().as_secs_f64() * 1e3, units, digest(&job), job.metrics())
}

fn stepped(case: &Value, seed: u64) -> (f64, u64, u64, (u64, u64, u64)) {
    let mut job = job(case, seed);
    let mut driver = TestJobDriver::new(job.operation.operation, job.operation.generation);
    let started = Instant::now();
    let mut steps = 0;
    let fuel = case["turnFuel"].as_u64().unwrap_or(4_096);
    while !run_step(&mut job, &mut driver, fuel).is_terminal() {
        steps += 1;
    }
    let elapsed = started.elapsed().as_secs_f64() * 1e3;
    let (digest, metrics) = (digest(&job), job.metrics());
    close_job(&mut job, &mut driver);
    (elapsed, steps, digest, metrics)
}

#[test]
#[ignore = "benchmark: cargo test --release -- --ignored --nocapture solver_benchmark"]
fn solver_benchmark() {
    let fixture: Value = serde_json::from_str(include_str!("🔣️.json")).expect("fixture");
    let seed = fixture["seed"].as_u64().expect("seed");
    let only = std::env::var("SEMIO_BENCH_ONLY").ok();
    for case in fixture["cases"].as_array().expect("cases") {
        for (mode, run) in [("advance", headless as fn(&Value, u64) -> (f64, u64, u64, (u64, u64, u64))), ("step", stepped)] {
            let name = format!("{}:{mode}", case["id"].as_str().expect("id"));
            if (mode == "step" && case["step"] != true) || only.as_ref().is_some_and(|only| *only != name) {
                continue;
            }
            let runs: Vec<_> = (0..number(&fixture, "repeats")).map(|_| run(case, seed)).collect();
            let mut times: Vec<f64> = runs.iter().map(|run| run.0).collect();
            times.sort_by(f64::total_cmp);
            println!("bench {:<26} {mode:<8} median_ms={:>10.2} min_ms={:>10.2} units={:>9} digest={:016x} observations={} propagations={} backtracks={}", case["id"].as_str().expect("id"), times[times.len() / 2], times[0], runs[0].1, runs[0].2, runs[0].3 .0, runs[0].3 .1, runs[0].3 .2);
        }
    }
}
