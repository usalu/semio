//! 🔬️ The graph index refuses the same wires and reaches the same nodes as the shared cases, and walks a bounded number of wires on graphs of 2,000 nodes and 4,000 wires.

use super::*;

fn cases() -> serde_json::Value {
    serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap()
}

fn wire(index: usize, from: &str, to: &str) -> SynapseSpec {
    SynapseSpec { id: format!("w{index}"), from: from.to_string(), to: to.to_string(), from_port: "out".to_string(), to_port: "a".to_string() }
}

fn shape_wires(shape: &str) -> Vec<(usize, usize)> {
    let mut wires = Vec::new();
    match shape {
        "chain" => {
            wires.extend((0..1999).map(|at| (at, at + 1)));
            wires.extend((0..1998).map(|at| (at, at + 2)));
            wires.extend((0..3).map(|at| (at, at + 3)));
        }
        "fan" => {
            wires.extend((1..2000).map(|at| (0, at)));
            wires.extend((1..1999).map(|at| (at, 1999)));
            wires.extend((1..4).map(|at| (at, at + 1)));
        }
        _ => {
            for row in 0..40 {
                for column in 0..50 {
                    let at = row * 50 + column;
                    if column < 49 {
                        wires.push((at, at + 1));
                    }
                    if row < 39 {
                        wires.push((at, at + 50));
                    }
                }
            }
            wires.extend((0..).filter(|at| at % 50 < 49).take(90).map(|at| (at, at + 51)));
        }
    }
    wires
}

fn arranged(shape: &str, arrangement: &str) -> Vec<SynapseSpec> {
    let mut wires = shape_wires(shape);
    if arrangement == "lastFirst" {
        wires.reverse();
    }
    wires
        .into_iter()
        .enumerate()
        .map(|(index, (from, to))| {
            let (from, to) = if arrangement == "turned" && index % 200 == 199 { (to, from) } else { (from, to) };
            wire(index, &format!("n{from}"), &format!("n{to}"))
        })
        .collect()
}

fn refused(wires: &[SynapseSpec], kept: &[&SynapseSpec]) -> Vec<usize> {
    let kept: std::collections::BTreeSet<&str> = kept.iter().map(|wire| wire.id.as_str()).collect();
    wires.iter().enumerate().filter(|(_, wire)| !kept.contains(wire.id.as_str())).map(|(index, _)| index).collect()
}

fn texts(value: &serde_json::Value) -> Vec<String> {
    value.as_array().unwrap().iter().map(|entry| entry.as_str().unwrap().to_string()).collect()
}

fn numbers(value: &serde_json::Value) -> Vec<usize> {
    value.as_array().unwrap().iter().map(|entry| entry.as_u64().unwrap() as usize).collect()
}

#[test]
fn the_shared_cases_keep_the_same_wires_and_reach_the_same_nodes() {
    for row in cases()["cases"].as_array().unwrap() {
        let wires: Vec<SynapseSpec> = row["wires"].as_array().unwrap().iter().enumerate().map(|(index, ends)| wire(index, ends[0].as_str().unwrap(), ends[1].as_str().unwrap())).collect();
        let index = FlowGraphIndex::new(&[], &wires);
        assert_eq!(refused(&wires, &index.acyclic_wires()), numbers(&row["refused"]), "{}", row["name"]);
        assert_eq!(index.reach(texts(&row["start"])), texts(&row["reached"]), "{}", row["name"]);
    }
}

#[test]
fn large_graphs_stay_within_the_visit_bounds() {
    for row in cases()["shapes"].as_array().unwrap() {
        let (shape, arrangement) = (row["shape"].as_str().unwrap(), row["arrangement"].as_str().unwrap());
        let wires = arranged(shape, arrangement);
        assert_eq!(wires.len(), 4000);
        let index = FlowGraphIndex::new(&[], &wires);
        assert_eq!(refused(&wires, &index.acyclic_wires()), numbers(&row["refused"]), "{shape} {arrangement}");
        let admitted = index.visits();
        assert!(admitted <= row["admissionVisits"].as_u64().unwrap() as usize, "{shape} {arrangement}: {admitted}");
        assert_eq!(index.reach(vec!["n0".to_string()]).len(), row["reachedFromFirst"].as_u64().unwrap() as usize);
        let reached = index.visits() - admitted;
        assert!(reached <= wires.len(), "{shape} {arrangement}: {reached}");
        for node in 0..2000 {
            index.incident(&format!("n{node}"));
        }
        let touched = index.visits() - admitted - reached;
        assert!(touched <= 2 * wires.len(), "{shape} {arrangement}: {touched}");
    }
}

#[test]
fn a_list_reaches_every_neuron_behind_it_in_one_pass() {
    let channel = |name: &str, list: bool| {
        let spec = ChannelSpec::requires(name, &[] as &[&str]).with_value_types(&[if list { "list" } else { "number" }.to_string()]);
        if list { spec.with_cardinality(neural_engine::Cardinality::ZeroOrMore) } else { spec }
    };
    let kinds: HistoryFoldIndex<String, OperatorInfo> = [("source", vec![], vec![channel("out", true)]), ("each", vec![channel("a", true)], vec![channel("out", false)])]
        .into_iter()
        .map(|(id, inputs, outputs)| (id.to_string(), OperatorInfo { id: id.to_string(), inputs, outputs, ..Default::default() }))
        .collect();
    let widgets: Vec<Widget> = (0..2000)
        .map(|at| {
            let kind = if at == 0 { "source" } else { "each" };
            let value = serde_json::json!({ "kind": "neuron", "id": format!("n{at}"), "neuronKind": kind, "params": {} }).to_string();
            semio_framework_pack_json::from_json_str(&value, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap()
        })
        .collect();
    let wires = arranged("chain", "declared");
    let index = FlowGraphIndex::new(&widgets, &wires);
    assert_eq!(index.list_mapped(&kinds).len(), 1999);
    assert!(index.visits() <= 2 * wires.len(), "{}", index.visits());
    widgets.into_iter().for_each(|widget| widget.retire_cold());
}
