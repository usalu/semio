use super::*;
use crate::editor::rewriting::examples::{document, growing_rule, oscillating_rule};
use crate::editor::rewriting::commands::preview_controls::{apply_answers, may_apply, navigate};
use crate::editor::rewriting::messages::Message;
use crate::editor::rewriting::TrinityRewritingCommand;
use semio_s_artifact_stdio_semio_graph::schema::snapshot::{GraphNodeId, SemioGraphNode};
use std::time::{Duration, Instant};

#[test]
fn fingerprint_preserves_the_utf8_byte_stream_across_fragment_boundaries() {
    use std::fmt::Write;
    let vectors: serde_json::Value = serde_json::from_str(include_str!("fingerprint.json")).unwrap();
    for vector in vectors.as_array().unwrap() {
        let mut digest = Fingerprint::new();
        for part in vector["parts"].as_array().unwrap() {
            digest.write_str(part.as_str().unwrap()).unwrap();
        }
        assert_eq!(format!("{:016x}", digest.0), vector["digest"].as_str().unwrap());
    }
}

fn graph(count: usize) -> Arc<SemioGraphSnapshot> {
    let mut graph = SemioGraphSnapshot::default();
    graph.nodes = (0..count).map(|index| {
        let mut node = SemioGraphNode { id: GraphNodeId::new(format!("n{index:06}")), kind: "Piece".into(), label: format!("{index}"), width: 80.0, height: 40.0, ..Default::default() };
        node.position.x = index as f64;
        node.position.y = 10.0;
        node
    }).collect();
    Arc::new(graph)
}

fn request(rule: Rule, graph: Arc<SemioGraphSnapshot>, digest: u64) -> PreviewRequest {
    PreviewRequest { rule, layout: Default::default(), bindings: Properties::new(), selected: None, graph, digest }
}

fn settle(store: &mut PreviewStore) -> Outcome {
    for _ in 0..1_000_000 {
        store.advance(4_096);
        if !store.owes_work() {
            break;
        }
    }
    store.shown().unwrap().outcome.clone().unwrap()
}

fn limited(mut rule: Rule, steps: u32, elements: u32) -> Rule {
    rule.strategy.limits.steps = steps;
    rule.strategy.limits.elements = elements;
    rule
}

#[test]
fn growing_rules_stop_at_the_step_or_size_limit() {
    for (rule, expected) in [(limited(growing_rule(), 5, 10_000), Outcome::StepLimit), (limited(growing_rule(), 10_000, 20), Outcome::SizeLimit)] {
        let mut store = PreviewStore::default();
        store.request(request(rule, graph(3), 1));
        assert_eq!(settle(&mut store), expected);
    }
}

#[test]
fn an_oscillating_rule_is_named_as_a_cycle_with_its_period() {
    let mut store = PreviewStore::default();
    store.request(request(oscillating_rule(), graph(1), 1));
    assert_eq!(settle(&mut store), Outcome::Cycle { start: 0, period: 2 });
}

#[test]
fn a_new_request_supersedes_the_running_one_and_the_old_result_stays_until_then() {
    let mut store = PreviewStore::default();
    store.request(request(limited(growing_rule(), 4, 10_000), graph(2), 1));
    settle(&mut store);
    store.request(request(limited(growing_rule(), 6, 10_000), graph(2), 2));
    assert!(store.outdated());
    assert!(apply_answers(&store) && may_apply(&store, true) == Err(Message::ApplyNotReady), "an apply waits for the result on its way");
    assert_eq!(store.shown().unwrap().digest, 1);
    settle(&mut store);
    assert!(!store.outdated());
    assert_eq!(store.shown().unwrap().steps.len(), 6);
}

#[test]
fn active_session_shares_the_wanted_request_and_replaces_it_on_new_input() {
    let mut store = PreviewStore::default();
    store.request(request(limited(growing_rule(), 20, 1000), graph(200), 1));
    store.advance(1);
    let first = store.wanted.as_ref().unwrap().clone();
    assert!(Arc::ptr_eq(&first, &store.session.as_ref().unwrap().request));
    store.request(request(limited(growing_rule(), 3, 100), graph(1), 2));
    assert!(store.session.is_none());
    store.advance(1);
    let second = store.wanted.as_ref().unwrap();
    assert!(Arc::ptr_eq(second, &store.session.as_ref().unwrap().request));
    assert!(!Arc::ptr_eq(&first, second));
    assert_eq!(settle(&mut store), Outcome::StepLimit);
}

#[test]
fn unchanged_input_never_restarts() {
    let mut store = PreviewStore::default();
    let asked = request(limited(growing_rule(), 3, 100), graph(1), 7);
    assert!(store.request(asked.clone()));
    settle(&mut store);
    assert!(!store.request(asked));
    assert!(!store.owes_work());
    assert_eq!(store.advance(4_096), 0);
}

#[test]
fn cancelling_keeps_the_last_valid_graph_and_stays_cancelled() {
    let mut store = PreviewStore::default();
    store.request(request(limited(growing_rule(), 1_000_000, 1_000_000), graph(1), 1));
    for _ in 0..20 {
        store.advance(256);
    }
    store.cancel();
    store.advance(256);
    assert_eq!(store.shown().unwrap().outcome, Some(Outcome::Cancelled));
    assert!(!store.owes_work() && !apply_answers(&store));
    assert_eq!(may_apply(&store, false), if store.shown().unwrap().steps.is_empty() { Err(Message::ApplyNotReady) } else { Err(Message::ApplyNeedsConfirmation) });
}

#[test]
fn matches_are_selectable_and_a_selected_one_runs_alone() {
    let mut rule = oscillating_rule();
    rule.strategy.mode = crate::standards::v1::subsets::any::schema::rule::RuleMode::All;
    let mut store = PreviewStore::default();
    store.request(request(rule.clone(), graph(3), 1));
    assert_eq!(settle(&mut store), Outcome::Converged);
    assert_eq!((store.shown().unwrap().matches.len(), store.shown().unwrap().steps[0].matches.len()), (3, 3));
    navigate(&mut store, &TrinityRewritingCommand::SelectMatch { to: "next".into() });
    let selected = store.selected_match().cloned();
    store.request(PreviewRequest { selected, ..request(rule, graph(3), 2) });
    assert_eq!(settle(&mut store), Outcome::Converged);
    assert_eq!(store.shown().unwrap().steps[0].matches.len(), 1);
    assert_eq!(may_apply(&store, false), Ok(()));
}

#[test]
fn a_rule_that_cannot_run_reports_its_diagnostic_and_owes_nothing() {
    let mut rule = oscillating_rule();
    rule.condition = Some("a.x =".into());
    let mut store = PreviewStore::default();
    store.request(request(rule, graph(1), 1));
    store.advance(64);
    assert!(!store.shown().unwrap().diagnostics.is_empty());
    assert!(!store.owes_work());
}

#[test]
fn the_step_control_scrubs_within_the_recorded_steps() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("scrub-announcement.json")).unwrap();
    let mut store = PreviewStore::default();
    store.request(request(limited(growing_rule(), fixture["steps"].as_u64().unwrap() as u32, 100), graph(1), 1));
    settle(&mut store);
    assert_eq!(store.scrub_announcement, None);
    for row in fixture["cases"].as_array().unwrap() {
        navigate(&mut store, &TrinityRewritingCommand::ScrubStep { to: row["to"].as_str().unwrap().into() });
        assert_eq!(store.step, row["step"].as_u64().map(|value| value as usize));
        let expected = row["announcement"].as_array().unwrap();
        for (locale, key) in [(semio_plugin::Locale::En, "en"), (semio_plugin::Locale::De, "de")] {
            let words = crate::editor::rewriting::messages::Message::Step.fill(locale, &[&expected[0].to_string(), &expected[1].to_string()]);
            assert_eq!(words, row[key].as_str().unwrap());
        }
        assert_eq!(store.scrub_announcement, Some((expected[0].as_u64().unwrap() as usize, expected[1].as_u64().unwrap() as usize)));
        store.advance(64);
        assert_eq!(store.scrub_announcement, Some((expected[0].as_u64().unwrap() as usize, expected[1].as_u64().unwrap() as usize)));
    }
}

#[test]
fn the_shipped_examples_load_and_compile() {
    for example in crate::editor::rewriting::examples::all() {
        let state = document(example.id).unwrap_or_else(|reason| panic!("{reason}"));
        if !state.rule.nodes.is_empty() {
            semio_s_artifact_trinity_rewriting_inferences::compile_rule(&state.rule).unwrap();
        }
    }
}

#[test]
fn the_shown_result_follows_the_run_and_equals_it_at_every_turn() {
    let mut store = PreviewStore::default();
    for (digest, count, steps) in [(1, 60, 9), (2, 5, 3), (3, 60, 4)] {
        let asked = request(limited(growing_rule(), steps, 10_000), graph(count), digest);
        let mut alone = PreviewSession::new(asked.clone());
        store.request(asked);
        while store.owes_work() {
            store.advance(64);
            alone.advance(64);
            if store.shown().is_some_and(|shown| shown.digest == digest) {
                assert_eq!(format!("{:?}", store.shown().unwrap()), format!("{:?}", alone.result()), "{digest}");
            }
        }
        assert_eq!(store.shown().unwrap().digest, digest);
    }
}

/// ⏱️ The longest turn of one whole preview of a growing graph.
fn longest_preview_turn(count: usize) -> Duration {
    let mut store = PreviewStore::default();
    store.request(request(limited(growing_rule(), 200, 100_000), graph(count), 1));
    let (mut turns, mut worst, mut total, mut first) = (0_u32, Duration::ZERO, Duration::ZERO, None);
    while store.owes_work() {
        let started = Instant::now();
        let mut spent = 0;
        while spent < crate::editor::rewriting::preview::job::TURN_FUEL && store.owes_work() && started.elapsed() < Duration::from_millis(4) {
            spent += store.advance(64).max(1);
        }
        let turn = started.elapsed();
        turns += 1;
        total += turn;
        worst = worst.max(turn);
        if first.is_none() && store.shown().is_some() {
            first = Some(total);
        }
    }
    println!("preview of {count} nodes: {turns} turns, worst {worst:?}, first result after {first:?}, total {total:?}");
    worst
}

/// ⏱️ The best of three previews counts: other programs on the machine lengthen single turns.
#[test]
fn turn_time_on_large_graphs_stays_within_a_frame() {
    let frame = Duration::from_millis(if cfg!(debug_assertions) { 16 } else { 8 });
    for count in [1_000, 10_000] {
        let worst = (0..3).map(|_| longest_preview_turn(count)).min().unwrap_or_default();
        assert!(worst < frame, "{count} nodes: {worst:?}");
    }
}

#[test]
fn an_expression_draft_outlives_changes_that_do_not_concern_it() {
    let rule = growing_rule();
    let mut store = PreviewStore::default();
    store.observe_inputs(1, &rule);
    store.draft.type_text("a.name = 'mine'".into());
    let longer = limited(rule.clone(), 7, 7);
    store.observe_inputs(2, &longer);
    assert_eq!(store.draft.text.as_deref(), Some("a.name = 'mine'"));
    let mut conditioned = longer.clone();
    conditioned.condition = Some("a.name = 'theirs'".into());
    store.observe_inputs(3, &conditioned);
    assert_eq!(store.draft.text, None);
    store.draft.type_text("a.name = 'again'".into());
    let mut fewer = conditioned;
    fewer.nodes.pop();
    store.observe_inputs(4, &fewer);
    assert_eq!(store.draft.text, None);
}

#[test]
fn a_result_too_long_for_one_edit_is_applied_up_to_the_last_step_that_fits() {
    use crate::editor::rewriting::apply::graph_leaves;
    use crate::editor::rewriting::commands::preview_controls::{fitting_steps, APPLY_LEAVES};
    use semio_s_trinity_port_graph_rewriting::{Effect, Port, PortDirection};
    let base = graph(1);
    let mut store = PreviewStore::default();
    store.request(request(limited(growing_rule(), 700, 10_000), base.clone(), 1));
    settle(&mut store);
    let steps = &store.shown().unwrap().steps;
    let (count, leaves) = fitting_steps(&base, steps);
    assert!(count > 0 && count < steps.len());
    assert!(leaves.len() <= APPLY_LEAVES && graph_leaves(&base, &steps[..count + 1]).len() > APPLY_LEAVES);
    assert_eq!(leaves.len(), graph_leaves(&base, &steps[..count]).len());
    assert_eq!(fitting_steps(&base, &steps[..3]).0, 3);
    let keep = SharedStep::new(Step { matches: vec![], effects: vec![Effect::Rename { node: "n000000".into(), name: "kept".into() }] });
    let too_large = SharedStep::new(Step { matches: vec![], effects: vec![
        Effect::Rename { node: "n000000".into(), name: "excluded".into() },
        Effect::SetPorts { node: "n000000".into(), ports: (0..APPLY_LEAVES).map(|id| Port {
            id: id.to_string(), kind: String::new(), direction: PortDirection::Undirected, properties: Default::default(),
        }).collect() },
    ] });
    let (count, leaves) = fitting_steps(&base, &[keep, too_large]);
    assert_eq!((count, leaves.len()), (1, 1));
    assert!(matches!(&leaves[0], semio_s_artifact_stdio_semio_graph::schema::mutations::SemioGraphMutation::ChangeNodeLabel(change) if change.new_label == "kept"));
}

#[test]
fn displayed_steps_follow_the_scrub_and_never_replay_on_new_inputs() {
    let mut store = PreviewStore::default();
    store.request(request(limited(growing_rule(), 3, 100), graph(1), 1));
    settle(&mut store);
    assert_eq!(store.displayed_steps().len(), 3);
    assert!(store.matches_graph(&graph(1)));
    assert!(!store.matches_graph(&graph(2)));
    store.step = Some(1);
    assert_eq!(store.displayed_steps().len(), 1);
    assert_eq!(may_apply(&store, true), Ok(()));
    store.step = Some(0);
    assert!(store.displayed_steps().is_empty());
    assert_eq!(may_apply(&store, true), Err(Message::ApplyNotReady));
    store.request(request(limited(growing_rule(), 3, 100), graph(2), 2));
    assert!(store.outdated());
    assert!(store.displayed_steps().is_empty());
}

#[test]
fn graph_read_failure_invalidates_the_result_and_recovers_on_the_same_request() {
    let mut store = PreviewStore::default();
    let asked = request(limited(growing_rule(), 3, 100), graph(1), 1);
    store.request(asked.clone());
    settle(&mut store);
    store.fail_read();
    assert!(store.read_failed());
    assert!(store.shown().is_none() && !store.owes_work());
    assert_eq!(may_apply(&store, true), Err(Message::ApplyNotReady));
    assert!(store.request(asked));
    assert!(!store.read_failed());
    settle(&mut store);
    assert_eq!(store.displayed_steps().len(), 3);
}

#[test]
fn sessionless_cancel_settles_without_compiling_or_retiring_previous_result() {
    let rows: Vec<serde_json::Value> = serde_json::from_str(include_str!("sessionless-cancel.json")).unwrap();
    assert!(crate::editor::rewriting::canvases::every_match_enabled(true, 1, Some(0)));
    assert!(!crate::editor::rewriting::canvases::every_match_enabled(false, 1, Some(0)));
    assert!(!crate::editor::rewriting::canvases::every_match_enabled(true, 1, None));
    for row in rows {
        let mut store = PreviewStore::default();
        let prior = row["prior"].as_u64().unwrap();
        let wanted = row["wanted"].as_u64().unwrap();
        if row["previous"].as_bool().unwrap() {
            store.shown = Some(PreviewResult { digest: prior, matches: vec![Match::default()], outcome: Some(Outcome::Completed), ..Default::default() });
        }
        let previous = store.shown.as_ref().map(|shown| shown.matches.as_ptr());
        let mut invalid = growing_rule();
        invalid.condition = Some("a.x =".into());
        if row["selected"].as_bool().unwrap() { store.selected = Some(0); }
        let asked = PreviewRequest { selected: store.selected_match().cloned(), ..request(invalid, graph(1), wanted) };
        assert!(store.request(asked.clone()));
        store.cancel();
        assert_eq!(store.advance(1), 1);
        assert!(store.session.is_none(), "{}", row["name"]);
        assert!(!store.busy());
        assert!(!store.outdated());
        assert_eq!(store.selected_match(), asked.selected.as_ref());
        assert_eq!(crate::editor::rewriting::canvases::every_match_enabled(true, store.shown().unwrap().matches.len(), store.selected), row["everyEnabled"].as_bool().unwrap());
        let result = store.shown().unwrap();
        assert_eq!(result.digest, wanted);
        assert_eq!(result.outcome, Some(Outcome::Cancelled));
        assert!(result.diagnostics.is_empty());
        assert_eq!(store.shown.as_ref().map(|shown| shown.matches.as_ptr()), previous);
        assert_eq!(may_apply(&store, true), Err(Message::ApplyNotReady));
        assert!(!store.request(asked.clone()));
        store.restart();
        assert!(store.request(PreviewRequest { digest: wanted + 1, ..asked }));
        assert!(store.busy());
    }
}
