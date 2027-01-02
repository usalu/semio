use super::*;
use crate::editor::rewriting::examples::{growing_rule, oscillating_rule};
use crate::editor::rewriting::preview::{PreviewRequest, PreviewStore};
use crate::standards::v1::subsets::any::content::admit;
use crate::standards::v1::subsets::any::schema::operations::apply_rewrite_rule_mutation;
use crate::standards::v1::subsets::any::schema::test_support::fixture_rule_state;
use semio_s_artifact_stdio_semio_graph::schema::snapshot::SemioGraphNode;

fn graph() -> SemioGraphSnapshot {
    let mut graph = SemioGraphSnapshot::default();
    graph.nodes = ["x", "y"].iter().map(|id| {
        let mut node = SemioGraphNode { id: GraphNodeId::new(*id), kind: "Piece".into(), label: (*id).into(), ..Default::default() };
        node.position.y = 1.0;
        node
    }).collect();
    graph
}

fn result_of(rule: Rule, graph: &SemioGraphSnapshot) -> Vec<SharedStep> {
    let mut store = PreviewStore::default();
    store.request(PreviewRequest { rule, layout: Default::default(), bindings: Default::default(), selected: None, graph: Arc::new(graph.clone()), digest: 1 });
    while store.owes_work() {
        store.advance(4_096);
    }
    store.shown().unwrap().steps.clone()
}

#[test]
fn applying_and_inverting_the_leaves_restores_the_graph_exactly() {
    for (mut rule, steps) in [(growing_rule(), 3), (oscillating_rule(), 1)] {
        rule.strategy.limits.steps = steps;
        let before = graph();
        let leaves = graph_leaves(&before, &result_of(rule, &before));
        assert!(!leaves.is_empty());
        let mut after = before.clone();
        let mut inverses = Vec::new();
        for leaf in &leaves {
            inverses.push(<SemioGraphMutation as protocol::ColdMutation<SemioGraphSnapshot>>::inverse(leaf, &after).expect("an admitted leaf has an inverse"));
            assert!(admit(&mut after, leaf), "{leaf:?}");
        }
        assert_ne!(after, before);
        for inverse in inverses.into_iter().rev() {
            for leaf in inverse {
                assert!(admit(&mut after, &leaf), "{leaf:?}");
            }
        }
        assert_eq!(after, before);
    }
}

#[test]
fn a_rule_made_from_a_selection_matches_what_was_selected() {
    let mut state = fixture_rule_state();
    let work = rule_from_selection(&state.rule, &graph(), &["x".into(), "y".into()]);
    for leaf in &work {
        apply_rewrite_rule_mutation(&mut state, leaf).unwrap_or_else(|error| panic!("{leaf:?} was refused: {error:?}"));
    }
    assert_eq!(state.rule.nodes.len(), 2);
    assert!(state.rule.nodes.iter().all(|node| node.role == RuleRole::Preserve && node.kind.as_deref() == Some("Piece")));
    assert!(state.rule.parameters.is_empty() && state.rule.condition.is_none());
    assert!(rule_from_selection(&state.rule, &graph(), &[]).is_empty());
}

#[test]
fn replacing_ports_keeps_stored_values_and_connections_on_retained_ports() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("port-replacement.json")).unwrap();
    let text = |key| fixture[key].as_str().unwrap();
    let properties = vec![
        SemioValueEntry { key: "integer".into(), value: SemioValue::Int { lexeme: text("integerLexeme").into() } },
        SemioValueEntry { key: "bytes".into(), value: SemioValue::Bytes { value: serde_json::from_value(fixture["bytePayload"].clone()).unwrap() } },
    ];
    let mut before = graph();
    before.nodes[0].ports.push(SemioGraphPort { name: text("retained").into(), kind: SemioGraphPortKind::Out, category: text("beforeKind").into(), properties: properties.clone() });
    before.nodes[1].ports.push(SemioGraphPort { name: "in".into(), kind: SemioGraphPortKind::In, category: text("beforeKind").into(), properties: Vec::new() });
    before.edges.push(semio_s_artifact_stdio_semio_graph::schema::snapshot::SemioGraphEdge {
        id: GraphEdgeId::new("xy"), source: GraphNodeId::new("x"), target: GraphNodeId::new("y"),
        source_port: Some(text("retained").into()), target_port: Some("in".into()), label: "Connection".into(), ..Default::default()
    });
    let mut ports = crate::editor::rewriting::preview::working_graph::engine_node(&before.nodes[0]).ports;
    ports[0].kind = text("afterKind").into();
    ports.push(semio_s_trinity_port_graph_rewriting::Port { id: text("added").into(), direction: PortDirection::Out, ..Default::default() });
    let steps = [SharedStep::new(Step { matches: Vec::new(), effects: vec![Effect::SetPorts { node: "x".into(), ports }] })];
    let mut after = before.clone();
    for leaf in graph_leaves(&before, &steps) {
        assert!(admit(&mut after, &leaf), "{leaf:?}");
    }
    assert_eq!(after.edges, before.edges);
    assert_eq!(after.nodes[0].ports[0].category, text("afterKind"));
    assert_eq!(after.nodes[0].ports[0].properties, properties);
    assert_eq!(after.nodes[0].ports[1].name, text("added"));
    assert!(after.nodes[0].ports[1].properties.is_empty());
}

#[test]
fn preserved_edge_keeps_authored_label_typed_properties_and_position() {
    use semio_s_artifact_stdio_semio_graph::schema::snapshot::SemioGraphEdge;
    use semio_s_trinity_port_graph_rewriting::{Edge, Effect, PropertyValue, Step, Target};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("edge-retention.json")).unwrap();
    let text = |key: &str| fixture[key].as_str().unwrap().to_owned();
    let mut before = graph();
    before.nodes.push(SemioGraphNode { id: GraphNodeId::new("z"), kind: "Other".into(), ..Default::default() });
    before.edges = fixture["edgeOrder"].as_array().unwrap().iter().map(|id| SemioGraphEdge { id: GraphEdgeId::new(id.as_str().unwrap()), source: GraphNodeId::new("x"), target: GraphNodeId::new("y"), kind: text("kindBefore"), ..Default::default() }).collect();
    before.edges[0].kind = "other".into();
    before.edges[2].kind = "other".into();
    let original = &mut before.edges[1];
    original.label = text("label");
    original.properties = vec![
        SemioValueEntry { key: "bytes".into(), value: SemioValue::Bytes { value: fixture["bytes"].as_array().unwrap().iter().map(|v| v.as_u64().unwrap() as u8).collect() } },
        SemioValueEntry { key: "changed".into(), value: SemioValue::Int { lexeme: "2".into() } },
        SemioValueEntry { key: "large".into(), value: SemioValue::Int { lexeme: text("intLexeme") } },
    ];
    let mut edge = crate::editor::rewriting::preview::working_graph::engine_edge(original);
    assert_eq!(edge.label, text("label"));
    assert_eq!(edge.origin.as_deref(), Some(text("id").as_str()));
    edge.kind = text("kindAfter");
    let mut rule = Rule::default();
    rule.nodes = ["a", "b"].into_iter().map(|var| RuleNode { var: var.into(), kind: Some("Piece".into()), role: RuleRole::Preserve, ..Default::default() }).collect();
    rule.edges = vec![RuleEdge { var: "e".into(), kind: Some(text("kindBefore")), new_kind: Some(text("kindAfter")), role: RuleRole::Preserve, directed: true, source: RuleEndpoint { node: "a".into(), port: None }, target: RuleEndpoint { node: "b".into(), port: None }, ..Default::default() }];
    rule.strategy.limits.steps = 1;
    let preview = result_of(rule, &before);
    let recreated = preview.iter().flat_map(|step| &step.effects).find_map(|effect| match effect { Effect::CreateEdge(edge) => Some(edge), _ => None }).expect("the preserved edge was re-kinded");
    assert_eq!(recreated.label, text("label"));
    assert_eq!(recreated.origin.as_deref(), Some("retained"));
    let mut applied = before.clone();
    for leaf in graph_leaves(&before, &preview) { assert!(admit(&mut applied, &leaf)); }
    assert_eq!(applied.edges[1].label, text("label"));
    assert_eq!(applied.edges[1].properties, before.edges[1].properties);
    assert_eq!(applied.edges.iter().map(|edge| edge.id.value.as_str()).collect::<Vec<_>>(), vec!["first", "retained", "last"]);
    let changed = fixture["changed"].as_f64().unwrap();
    let mut rerouted = edge.clone();
    rerouted.target.node = "z".into();
    let steps = vec![SharedStep::new(Step { matches: vec![], effects: vec![Effect::DeleteEdge(edge.id.clone()), Effect::CreateEdge(edge.clone()), Effect::SetProperty { target: Target::Edge(edge.id.clone()), property: "changed".into(), value: Some(PropertyValue::Number(changed)) }, Effect::DeleteEdge(edge.id.clone()), Effect::CreateEdge(rerouted)] })];
    let leaves = graph_leaves(&before, &steps);
    let mut after = before.clone();
    for leaf in &leaves { assert!(admit(&mut after, leaf), "{leaf:?}"); }
    assert_eq!(after.edges.iter().map(|e| e.id.value.as_str()).collect::<Vec<_>>(), vec!["first", "retained", "last"]);
    assert_eq!(after.edges[1].label, text("label"));
    assert_eq!(after.edges[1].kind, text("kindAfter"));
    assert_eq!(after.edges[1].target.value, "z");
    assert_eq!(after.edges[1].properties[0], before.edges[1].properties[0]);
    assert_eq!(after.edges[1].properties[2], before.edges[1].properties[2]);
    assert_eq!(after.edges[1].properties[1].value, SemioValue::Float { lexeme: binary64_lexeme(changed) });
    let replacement = Edge { id: text("id"), source: edge.source.clone(), target: edge.target.clone(), ..Default::default() };
    let unrelated = vec![SharedStep::new(Step { matches: vec![], effects: vec![Effect::DeleteEdge(text("id")), Effect::CreateEdge(replacement)] })];
    let leaves = graph_leaves(&before, &unrelated);
    let mut after = before.clone();
    for leaf in &leaves { assert!(admit(&mut after, leaf)); }
    let fresh = after.edges.iter().find(|e| e.id.value == text("id")).unwrap();
    assert!(fresh.label.is_empty() && fresh.properties.is_empty());
}

fn exact_fixture_value(entry: &serde_json::Value) -> Option<SemioValue> {
    use semio_s_artifact_stdio_semio_value_model::schema::snapshot::ValueId;
    if entry.is_null() {
        return None;
    }
    let text = |key| entry[key].as_str().unwrap().to_owned();
    Some(match entry["kind"].as_str().unwrap() {
        "null" => SemioValue::Null,
        "integer" => SemioValue::Int { lexeme: text("lexeme") },
        "bytes" => SemioValue::Bytes { value: serde_json::from_value(entry["bytes"].clone()).unwrap() },
        "ref" => SemioValue::Ref { id: ValueId::new(text("id")) },
        "string" => SemioValue::Str { value: text("text") },
        "list" => SemioValue::List { items: entry["items"].as_array().unwrap().iter().map(|value| exact_fixture_value(value).unwrap()).collect() },
        "map" => SemioValue::Map { entries: entry["entries"].as_object().unwrap().iter().map(|(key, value)| SemioValueEntry { key: key.clone(), value: exact_fixture_value(value).unwrap() }).collect() },
        kind => panic!("Unknown fixture value {kind}"),
    })
}

#[test]
fn preview_matches_and_apply_copy_exact_typed_graph_properties() {
    use crate::standards::v1::subsets::any::schema::rule::RuleAssignment;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("exact-property-values.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let matched = case["matches"].as_bool().unwrap();
        let mut before = graph();
        for (node, field) in before.nodes.iter_mut().zip(["left", "right"]) {
            if let Some(value) = exact_fixture_value(&case[field]) {
                node.properties.push(SemioValueEntry { key: "p".into(), value });
            }
        }
        let rule = Rule {
            nodes: ["a", "b"].into_iter().map(|var| RuleNode { var: var.into(), role: RuleRole::Preserve, ..RuleNode::default() }).collect(),
            condition: Some(match case["operation"].as_str() {
                Some("add-one") => "a.p + 1 = b.p",
                Some("square") => "a.p * a.p = b.p",
                None => "a.p = b.p",
                Some(operation) => panic!("Unknown fixture operation {operation}"),
            }.into()),
            assignments: vec![
                RuleAssignment { var: "a".into(), property: "copied".into(), expression: "a.p".into() },
                RuleAssignment { var: "a".into(), property: "matched".into(), expression: "true".into() },
            ],
            ..Rule::default()
        };
        let steps = result_of(rule, &before);
        assert_eq!(!steps.is_empty(), matched, "{name}");
        let mut after = before.clone();
        for leaf in graph_leaves(&before, &steps) {
            assert!(admit(&mut after, &leaf), "{name}: {leaf:?}");
        }
        let marked = after.nodes.iter().find(|node| node.properties.iter().any(|entry| entry.key == "matched"));
        assert_eq!(marked.is_some(), matched, "{name}");
        if let Some(node) = marked {
            let from = node.properties.iter().find(|entry| entry.key == "p").map(|entry| &entry.value);
            let copied = node.properties.iter().find(|entry| entry.key == "copied").map(|entry| &entry.value);
            assert_eq!(copied, from.filter(|value| !matches!(value, SemioValue::Null)), "{name}");
        }
    }
}
