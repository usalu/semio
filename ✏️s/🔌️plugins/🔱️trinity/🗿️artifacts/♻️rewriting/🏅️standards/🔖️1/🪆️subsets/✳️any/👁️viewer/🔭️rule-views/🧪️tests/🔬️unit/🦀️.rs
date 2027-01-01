use super::*;
use crate::standards::v1::subsets::any::schema::rule::{RuleEdge, RuleEndpoint, RulePort, RulePortRole};
use semio_ui_locale::Locale;

fn rule() -> Rule {
    let node = |var: &str, role| RuleNode { var: var.into(), role, group: (role == RuleRole::Forbid).then(|| "g".into()), ..RuleNode::default() };
    let edge = |var: &str, role, source: &str, target: &str| RuleEdge { var: var.into(), role, directed: true, source: RuleEndpoint { node: source.into(), port: None }, target: RuleEndpoint { node: target.into(), port: None }, ..RuleEdge::default() };
    Rule {
        nodes: vec![node("c", RuleRole::Create), node("d", RuleRole::Delete), node("f", RuleRole::Forbid), node("k", RuleRole::Preserve)],
        edges: vec![edge("new", RuleRole::Create, "k", "c"), edge("old", RuleRole::Delete, "k", "d")],
        ..Rule::default()
    }
}

fn ids(view: &RuleView) -> Vec<&str> {
    view.nodes.iter().map(|node| node.id.as_str()).chain(view.edges.iter().map(|edge| edge.id.as_str())).collect()
}

#[test]
fn each_side_draws_its_roles_with_one_mark_per_element() {
    let (rule, layout) = (rule(), RuleLayout::new());
    let left = rule_view(&rule, &layout, RuleSide::Left, Locale::En);
    let right = rule_view(&rule, &layout, RuleSide::Right, Locale::En);
    assert_eq!(ids(&left), ["d", "f", "k", "old"]);
    assert_eq!(ids(&right), ["c", "k", "new"]);
    let tone = |view: &RuleView, target: &str| view.marks.iter().find(|mark| mark.target == target).map(|mark| mark.tone);
    assert_eq!(tone(&left, "d"), Some(NodeGraphMarkTone::Removed));
    assert_eq!(tone(&left, "f"), Some(NodeGraphMarkTone::Forbidden));
    assert_eq!(tone(&left, "k"), Some(NodeGraphMarkTone::Kept));
    assert_eq!(tone(&right, "new"), Some(NodeGraphMarkTone::Added));
    assert!(left.marks.iter().chain(&right.marks).all(|mark| mark.label.as_ref().is_some_and(|label| !label.is_empty())));
}

#[test]
fn a_variable_has_one_position_on_both_sides() {
    let mut layout = RuleLayout::new();
    layout.insert("k".into(), LayoutPoint { x: 17.0, y: 23.0 });
    let at = |side| rule_view(&rule(), &layout, side, Locale::En).nodes.into_iter().find(|node| node.id == "k").map(|node| (node.x, node.y));
    assert_eq!(at(RuleSide::Left), Some((17.0, 23.0)));
    assert_eq!(at(RuleSide::Right), Some((17.0, 23.0)));
}

#[test]
fn every_sentence_exists_in_both_languages_with_the_same_placeholders() {
    for message in Message::ALL {
        let (english, german) = message.pair();
        assert!(!english.trim().is_empty() && !german.trim().is_empty(), "{message:?}");
        for index in 0..3 {
            let slot = format!("{{{index}}}");
            assert_eq!(english.contains(&slot), german.contains(&slot), "{message:?}");
        }
    }
}

#[test]
fn a_port_and_a_kind_show_what_the_step_does_to_them() {
    let port = |id: &str| RulePort { id: id.into(), direction: Some(RulePortDirection::Out), ..RulePort::default() };
    let ports = vec![RulePort { role: Some(RulePortRole::Delete), ..port("x") }, RulePort { role: Some(RulePortRole::Create), ..port("y") }, RulePort { any: Some(true), free: Some(true), ..port("z") }];
    let rule = Rule { nodes: vec![RuleNode { var: "a".into(), kind: Some("Piece".into()), new_kind: Some("Core".into()), ports, ..RuleNode::default() }], ..Rule::default() };
    let drawn = |side| {
        let view = rule_view(&rule, &RuleLayout::new(), side, Locale::En);
        let node = &view.nodes[0];
        (node.label.clone().unwrap(), node.inputs.iter().chain(&node.outputs).filter_map(|port| port.label.clone()).filter(|label| !label.is_empty()).collect::<Vec<_>>())
    };
    assert_eq!(drawn(RuleSide::Left), ("a: Piece".to_owned(), vec!["− x".to_owned(), "z (any, free)".to_owned()]));
    assert_eq!(drawn(RuleSide::Right), ("a: Piece → Core".to_owned(), vec!["+ y".to_owned(), "z".to_owned()]));
}

#[test]
fn undirected_and_unconstrained_ports_appear_on_both_rule_sides() {
    let ports = [("both", Some(RulePortDirection::Undirected)), ("any", None), ("in", Some(RulePortDirection::In)), ("out", Some(RulePortDirection::Out))].into_iter().map(|(id, direction)| RulePort { id: id.into(), direction, ..RulePort::default() }).collect();
    let rule = Rule { nodes: vec![RuleNode { var: "a".into(), ports, ..RuleNode::default() }], ..Rule::default() };
    for side in [RuleSide::Left, RuleSide::Right] {
        let view = rule_view(&rule, &RuleLayout::new(), side, Locale::En);
        let node = &view.nodes[0];
        let ids = |ports: &[NodeGraphPortRecord]| ports.iter().map(|port| port.id.clone()).collect::<std::collections::BTreeSet<_>>();
        assert_eq!(ids(&node.inputs), ["a@", "a@any", "a@both", "a@in"].into_iter().map(str::to_owned).collect());
        assert_eq!(ids(&node.outputs), ["a@", "a@any", "a@both", "a@out"].into_iter().map(str::to_owned).collect());
    }
}

#[test]
fn rule_endpoint_projection_preserves_order_and_ports_across_sides() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("rule-endpoint-projection.json")).unwrap();
    let role = |code: &str| match code {
        "delete" => RuleRole::Delete,
        "create" => RuleRole::Create,
        "preserve" => RuleRole::Preserve,
        _ => panic!("unknown role"),
    };
    let nodes = fixture["nodes"].as_array().unwrap().iter().map(|node| RuleNode {
        var: node["id"].as_str().unwrap().into(),
        role: role(node["role"].as_str().unwrap()),
        ports: node["ports"].as_array().unwrap().iter().map(|port| RulePort {
            id: port["id"].as_str().unwrap().into(),
            role: port["role"].as_str().map(|role| match role {
                "delete" => RulePortRole::Delete,
                "create" => RulePortRole::Create,
                _ => panic!("unknown port role"),
            }),
            ..RulePort::default()
        }).collect(),
        ..RuleNode::default()
    }).collect();
    let endpoint = |node: &str, port: &str| RuleEndpoint { node: node.into(), port: (!port.is_empty()).then(|| port.into()) };
    let edges = fixture["edges"].as_array().unwrap().iter().map(|edge| {
        let [id, code, source, out, target, input]: [&str; 6] = std::array::from_fn(|i| edge[i].as_str().unwrap());
        RuleEdge { var: id.into(), role: role(code), directed: true, source: endpoint(source, out), target: endpoint(target, input), ..RuleEdge::default() }
    }).collect();
    let rule = Rule { nodes, edges, ..Rule::default() };
    for (side, key) in [(RuleSide::Left, "left"), (RuleSide::Right, "right")] {
        let view = rule_view(&rule, &RuleLayout::new(), side, Locale::En);
        let rows: Vec<_> = view.edges.iter().map(|edge| [&edge.id, &edge.source_node_id, &edge.source_port_id, &edge.target_node_id, &edge.target_port_id]).collect();
        assert_eq!(serde_json::to_value(rows).unwrap(), fixture[key]);
    }
}
