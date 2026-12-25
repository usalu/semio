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

fn result_of(rule: Rule, graph: &SemioGraphSnapshot) -> Vec<Arc<Step>> {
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
