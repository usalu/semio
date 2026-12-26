use super::*;
use crate::editor::rewriting::examples::growing_rule;
use crate::standards::v1::subsets::any::schema::operations::apply_rewrite_rule_mutation;
use semio_s_artifact_stdio_semio_graph::schema::snapshot::{GraphNodeId, SemioGraphNode};

fn graph() -> SemioGraphSnapshot {
    let mut graph = SemioGraphSnapshot::default();
    graph.nodes = vec![SemioGraphNode { id: GraphNodeId::new("x"), kind: "Piece".into(), label: "x".into(), ..Default::default() }];
    graph
}

fn state() -> RewritingSnapshot {
    let mut rule = growing_rule();
    rule.strategy.limits.steps = 2;
    RewritingSnapshot { rule, ..Default::default() }
}

fn settle(owner: &mut RewritingInstanceOwner) {
    while owner.preview.owes_work() {
        owner.preview.advance(4_096);
    }
}

#[test]
fn the_preview_restarts_after_a_rule_edit_its_undo_redo_and_a_remote_graph_edit() {
    let mut owner = RewritingInstanceOwner::default();
    let original = state();
    let held = graph();
    assert!(refresh_request(&mut owner, &original, &held));
    settle(&mut owner);
    assert!(!refresh_request(&mut owner, &original, &held), "an unchanged input never restarts");

    let mut edited = original.clone();
    let leaf = crate::editor::rewriting::rule_gestures::set_condition(&edited.rule, "a.name = 'x'").remove(0);
    apply_rewrite_rule_mutation(&mut edited, &leaf).unwrap();
    for (name, next) in [("edit", &edited), ("undo", &original), ("redo", &edited)] {
        assert!(refresh_request(&mut owner, next, &held), "{name}");
        assert!(owner.preview.outdated() && owner.preview.shown().is_some(), "{name} keeps the last result");
        settle(&mut owner);
        assert!(!owner.preview.outdated(), "{name}");
    }

    let mut remote = graph();
    remote.nodes[0].label = "moved on".into();
    assert!(refresh_request(&mut owner, &edited, &remote), "a remote edit publishes another working graph");
    assert!(!refresh_request(&mut owner, &edited, &remote.clone()), "equal content at another address is the same graph");
}

#[test]
fn the_run_is_started_while_work_is_owed_and_finalized_once_complete() {
    let mut owner = RewritingInstanceOwner::default();
    assert!(run_effects(&mut owner, None, None).is_empty());
    refresh_request(&mut owner, &state(), &graph());
    let start = run_effects(&mut owner, None, None);
    assert!(matches!(&start[..], [Effect::DispatchAction { action, .. }] if action == TOOL_RUN_START_ACTION_ID));
    assert!(run_effects(&mut owner, None, None).is_empty(), "a request is not asked twice");
    assert!(run_effects(&mut owner, Some(ToolRunState::Running), Some((1, 1))).is_empty());
    settle(&mut owner);
    let finalize = run_effects(&mut owner, Some(ToolRunState::Complete), Some((1, 1)));
    assert!(matches!(&finalize[..], [Effect::DispatchAction { action, .. }] if action == TOOL_RUN_FINALIZE_ACTION_ID));
    assert!(run_effects(&mut owner, Some(ToolRunState::Finalized), Some((1, 1))).is_empty(), "a settled input starts nothing");
}

#[test]
fn an_apply_right_after_an_edit_is_refused_until_the_preview_caught_up() {
    let working = graph();
    let mut owner = RewritingInstanceOwner::default();
    refresh_request(&mut owner, &state(), &working);
    settle(&mut owner);
    let mut edited = state();
    let leaf = crate::editor::rewriting::rule_gestures::set_condition(&edited.rule, "a.name = 'x'").remove(0);
    apply_rewrite_rule_mutation(&mut edited, &leaf).unwrap();
    assert!(!owner.preview.outdated(), "no poll has seen the edit");
    assert_eq!(crate::editor::rewriting::commands::preview_controls::ready(&mut owner, &edited, &working, true), Err(Message::ApplyNotReady), "a stale result is not applied");
    assert!(owner.preview.outdated() && owner.preview.owes_work(), "the preview is on its way to the edited rule");
}

#[test]
fn a_start_the_host_lost_is_asked_again() {
    let mut owner = RewritingInstanceOwner::default();
    refresh_request(&mut owner, &state(), &graph());
    assert_eq!(run_effects(&mut owner, None, None).len(), 1);
    let again = (1..=LOST_AFTER_POLLS).map(|_| run_effects(&mut owner, None, None).len()).collect::<Vec<_>>();
    assert_eq!(again, [vec![0; usize::from(LOST_AFTER_POLLS) - 1], vec![1]].concat());
}
