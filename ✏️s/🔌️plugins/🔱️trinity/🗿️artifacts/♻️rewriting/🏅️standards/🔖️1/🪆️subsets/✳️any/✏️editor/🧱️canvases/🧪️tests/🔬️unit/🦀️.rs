use super::*;
use crate::editor::rewriting::examples::growing_rule;
use crate::editor::rewriting::preview::PreviewRequest;
use semio_s_trinity_port_graph_rewriting::{Explanation, MissReason};
use semio_s_artifact_stdio_semio_graph::schema::snapshot::{GraphNodeId, SemioGraphNode};

fn finished() -> (SemioGraphSnapshot, PreviewStore) {
    let mut graph = SemioGraphSnapshot::default();
    graph.nodes = vec![SemioGraphNode { id: GraphNodeId::new("x"), kind: "Piece".into(), label: "x".into(), ..Default::default() }];
    let mut rule = growing_rule();
    rule.strategy.limits.steps = 2;
    let mut store = PreviewStore::default();
    store.request(PreviewRequest { rule, bindings: Default::default(), selected: None, graph: std::sync::Arc::new(graph.clone()), digest: 1 });
    while store.owes_work() {
        store.advance(4_096);
    }
    (graph, store)
}

#[test]
fn replaying_steps_marks_added_elements_and_scrubbing_back_removes_them() {
    let (graph, store) = finished();
    let shown = store.shown().unwrap();
    let (nodes, edges) = working_records(&graph);
    let (all_nodes, all_edges, marks) = replay(nodes.clone(), edges.clone(), shown.steps_until(None), Locale::En);
    assert_eq!((all_nodes.len(), all_edges.len()), (3, 2));
    assert_eq!(marks.iter().filter(|mark| mark.tone == NodeGraphMarkTone::Added).count(), 4);
    let (none_nodes, none_edges, marks) = replay(nodes, edges, shown.steps_until(Some(0)), Locale::En);
    assert_eq!((none_nodes.len(), none_edges.len(), marks.len()), (1, 0, 0));
}

#[test]
fn the_selected_match_is_focused_and_the_others_only_marked() {
    let (_, store) = finished();
    let shown = store.shown().unwrap();
    assert!(match_marks(shown, None, Locale::En).iter().all(|mark| mark.tone == NodeGraphMarkTone::Matched));
    assert!(match_marks(shown, Some(0), Locale::De).iter().any(|mark| mark.tone == NodeGraphMarkTone::Focused));
}

#[test]
fn every_outcome_is_said_in_both_languages_with_its_remedy() {
    let (_, store) = finished();
    for locale in [Locale::En, Locale::De] {
        let words = outcome::status_words(&store, locale);
        assert!(words.contains('2') && words.len() > 30, "{words}");
    }
}

#[test]
fn without_a_match_the_reason_is_said_and_the_partial_match_marked() {
    let result = PreviewResult {
        matches_complete: true,
        explanation: Some(Explanation { partial: semio_s_trinity_port_graph_rewriting::Match { nodes: [("a".to_owned(), "x".to_owned())].into_iter().collect(), edges: Default::default(), ..Default::default() }, element: Some("b".into()), reason: MissReason::NotConnected }),
        ..PreviewResult::default()
    };
    let marks = match_marks(&result, None, Locale::En);
    assert_eq!(marks.iter().map(|mark| (mark.target.as_str(), mark.tone)).collect::<Vec<_>>(), [("x", NodeGraphMarkTone::Matched)]);
    let reasons = [MissReason::NoCandidate, MissReason::KindMissing, MissReason::PortMissing, MissReason::NotConnected, MissReason::NotInjective, MissReason::ConditionFalse, MissReason::Forbidden { group: "g".into() }, MissReason::Dangling, MissReason::Inadmissible];
    for reason in reasons {
        let explanation = Explanation { partial: Default::default(), element: Some("b".into()), reason };
        for locale in [Locale::En, Locale::De] {
            let words = outcome::miss_words(&explanation, locale);
            assert!(!words.is_empty() && !words.contains('{'), "{words}");
        }
    }
}

#[test]
fn run_warnings_are_said_next_to_the_outcome_in_both_languages() {
    let warning = semio_s_trinity_port_graph_rewriting::Diagnostic { code: semio_s_trinity_port_graph_rewriting::DiagnosticCode::InvalidFieldValue, element: Some("a".into()), severity: semio_s_trinity_port_graph_rewriting::Severity::Warning };
    for locale in [Locale::En, Locale::De] {
        let words = outcome::diagnostic_words(&warning, locale);
        assert!(words.starts_with("a:") && !words.contains('{'), "{words}");
    }
}
