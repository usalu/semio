use super::*;
use semio_s_artifact_puzzle_5d_document_records::standards::v1::subsets::any::schema::document_records::Puzzle5dCatalogPartKind;
use engine::{JsonMemberPolicy, from_json_str};
use semio_s_artifact_puzzle_5d_mut_any_5::apply_puzzle5d_mutation;

fn fixture<T: FromValue>(key: &str) -> T {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🔣️fixture.json")).unwrap();
    from_json_str(&fixture[key].to_string(), JsonMemberPolicy::Reject).unwrap()
}

fn rewrite_puzzle5d(
    snapshot: &Puzzle5dSnapshot,
    catalog: &Puzzle5dKindCatalogs,
    rule: engine::Rule,
    bindings: Properties,
) -> Result<Vec<Puzzle5dMutation>, Puzzle5dRewriteError> {
    let mut rewrite = Puzzle5dRewrite::new(snapshot, catalog, rule, bindings)?;
    for _ in 0..100_000 {
        if let Puzzle5dTurn::Done(mutations) = rewrite.advance(32)? {
            return Ok(mutations);
        }
    }
    panic!("the rewrite did not end");
}

fn growth(mode: &str, steps: u32) -> engine::Rule {
    let rule = serde_json::json!({
        "left": {"nodes": [{"var": "a", "kind": "Part"}]},
        "right": {"nodes": [{"var": "a", "kind": "Part"}, {"var": "b", "kind": "Part"}]},
        "strategy": {"mode": mode, "limits": {"steps": steps}},
    });
    from_json_str(&rule.to_string(), JsonMemberPolicy::Reject).unwrap()
}

#[test]
fn catalog_grip_placement_preserves_independent_planar_and_spatial_geometry() {
    let input: serde_json::Value = serde_json::from_str(include_str!("🔣️grip-geometry.json")).unwrap();
    let template = from_json_str(&input["template"].to_string(), JsonMemberPolicy::Reject).unwrap();
    let catalog = Puzzle5dKindCatalogs { parts: vec![Puzzle5dCatalogPartKind { id: "kind".into(), grips: vec![template], ..Default::default() }], ..Default::default() };
    let expected: Puzzle5dGrip = from_json_str(&input["expected"].to_string(), JsonMemberPolicy::Reject).unwrap();
    let actual = grip_templates(&Puzzle5dSnapshot::default(), &catalog, "kind");
    assert_eq!(actual, vec![expected]);
}

#[test]
fn graph_edits_preserve_other_puzzle_fields() {
    let snapshot: Puzzle5dSnapshot = fixture("before");
    let catalog = Puzzle5dKindCatalogs::default();
    let graph = graph_from_puzzle5d(&snapshot).unwrap();
    assert_eq!(graph.node("a").unwrap().name, "A");
    assert_eq!(graph.edge("f").unwrap().source, Endpoint { node: "a".into(), port: Some("rim".into()) });
    let effects = [
        Effect::Rename { node: "a".into(), name: "Renamed".into() },
        Effect::Move { node: "a".into(), x: 3.0, y: 4.0 },
        Effect::SetProperty { target: Target::Edge("f".into()), property: "gap".into(), value: Some(Value::Number(7.0)) },
    ];
    let mut actual = snapshot.clone();
    for mutation in prepare_puzzle5d_effects(&snapshot, &catalog, &effects).unwrap() {
        apply_puzzle5d_mutation(&mut actual, &mutation).unwrap();
    }
    assert_eq!(actual, fixture("after"));
    assert_eq!(snapshot, fixture("before"));

    let reference: serde_json::Value = serde_json::from_str(include_str!("../🔣️fixture.json")).unwrap();
    let mut expected = reference["before"].clone();
    expected["parts"][0]["2d"]["text"] = serde_json::json!("Renamed");
    expected["parts"][0]["2d"]["x"] = serde_json::json!(3);
    expected["parts"][0]["2d"]["y"] = serde_json::json!(4);
    expected["fasteners"][0]["gap"] = serde_json::json!(7);
    assert_eq!(expected, reference["after"]);
}

#[test]
fn rejects_an_entire_effect_batch_if_an_endpoint_cannot_be_resolved() {
    let snapshot: Puzzle5dSnapshot = fixture("before");
    let effects = [
        Effect::DeleteEdge("f".into()),
        Effect::CreateEdge(Edge {
            id: "new".into(),
            kind: FASTENER.into(),
            source: Endpoint { node: "a".into(), port: Some("rim".into()) },
            target: Endpoint { node: "b".into(), port: Some("missing".into()) },
            properties: Properties::new(),
            ..Edge::default()
        }),
    ];
    assert!(prepare_puzzle5d_effects(&snapshot, &Puzzle5dKindCatalogs::default(), &effects).is_err());
    assert_eq!(snapshot, fixture("before"));
}

#[test]
fn supported_no_ops_emit_nothing_and_unknown_fields_are_refused() {
    let snapshot: Puzzle5dSnapshot = fixture("before");
    let catalog = Puzzle5dKindCatalogs::default();
    let unchanged = Effect::Move { node: "a".into(), x: 1.0, y: 2.0 };
    assert!(prepare_puzzle5d_effects(&snapshot, &catalog, &[unchanged]).unwrap().is_empty());
    let unsupported = Effect::SetProperty { target: Target::Node("a".into()), property: "unmapped".into(), value: Some(Value::Bool(true)) };
    assert_eq!(prepare_puzzle5d_effects(&snapshot, &catalog, &[unsupported]).unwrap_err().name, "unsupported-property");
}

#[test]
fn typed_rule_preserves_puzzle_metadata_and_composes_mutations() {
    let mut actual: Puzzle5dSnapshot = fixture("before");
    let mutations = rewrite_puzzle5d(&actual, &Puzzle5dKindCatalogs::default(), fixture("rule"), fixture("bindings")).unwrap();
    assert_eq!(mutations.len(), 4);
    for mutation in mutations {
        apply_puzzle5d_mutation(&mut actual, &mutation).unwrap();
    }
    assert_eq!(actual, fixture("after"));
}

#[test]
fn typed_rule_creates_and_connects_a_part_with_real_grip_endpoints() {
    let mut actual: Puzzle5dSnapshot = fixture("before");
    let catalog = Puzzle5dKindCatalogs::default();
    let mutations = rewrite_puzzle5d(&actual, &catalog, fixture("createRule"), Properties::new()).unwrap();
    assert!(matches!(mutations.as_slice(), [Puzzle5dMutation::DisconnectGrips(_), Puzzle5dMutation::CreatePart(_), Puzzle5dMutation::ConnectGrips(_)]), "{mutations:?}");
    for mutation in mutations {
        apply_puzzle5d_mutation(&mut actual, &mutation).unwrap();
    }
    assert_eq!(actual.parts.len(), 3);
    assert_eq!(actual.fasteners.len(), 1);
    assert_eq!(actual.fasteners[0].source, "a:rim");
    assert_eq!(actual.fasteners[0].target, format!("{}:in", actual.parts[2].id));
    assert_eq!(actual.parts[2].part_3d.label.as_deref(), Some("New world part"));
    assert_eq!(actual.fasteners[0].gap, 2.0);
    graph_from_puzzle5d(&actual).unwrap();
}

#[test]
fn creation_preserves_the_inferred_kind_template_from_a_catalogue_less_puzzle() {
    let mut snapshot: Puzzle5dSnapshot = fixture("before");
    snapshot.parts[0].part_kind = Some("Beam Section.v1".into());
    snapshot.parts[0].part_3d.mesh_url = Some("beam.glb".into());
    let catalog = Puzzle5dKindCatalogs::default();
    let rule: engine::Rule = from_json_str(
        r#"{"left":{"nodes":[{"var":"a","kind":"Beam Section.v1"}]},"right":{"nodes":[{"var":"a","kind":"Beam Section.v1"},{"var":"b","kind":"Beam Section.v1"}]}}"#,
        JsonMemberPolicy::Reject,
    ).unwrap();
    let mutations = rewrite_puzzle5d(&snapshot, &catalog, rule, Properties::new()).unwrap();
    let [Puzzle5dMutation::CreatePart(create)] = mutations.as_slice() else { panic!("expected one new part"); };
    assert_eq!(create.part.part_kind, snapshot.parts[0].part_kind);
    assert_eq!(create.part.part_3d.mesh_url, snapshot.parts[0].part_3d.mesh_url);
    assert_eq!(create.part.grips, snapshot.parts[0].grips);
}

#[test]
fn a_non_terminating_rule_and_a_cancelled_run_publish_nothing() {
    let snapshot: Puzzle5dSnapshot = fixture("before");
    let mut unlabeled = snapshot.clone();
    unlabeled.parts[0].part_kind = Some("Part".into());
    let catalog = Puzzle5dKindCatalogs::default();
    let refused = rewrite_puzzle5d(&unlabeled, &catalog, growth("exhaustive", 3), Properties::new()).unwrap_err();
    assert_eq!(refused.name, "step-limit");
    let mut rewrite = Puzzle5dRewrite::new(&unlabeled, &catalog, growth("exhaustive", 1_000), Properties::new()).unwrap();
    assert!(matches!(rewrite.advance(1).unwrap(), Puzzle5dTurn::Running { changes: 0, .. }));
    rewrite.cancel();
    assert_eq!(rewrite.advance(1).unwrap_err().name, "cancelled");
}
