use super::*;
use crate::standards::v1::subsets::any::schema::operations::apply_rewrite_rule_mutation;
use crate::standards::v1::subsets::any::schema::test_support::fixture_rule_state;

fn run(state: &mut RewritingSnapshot, gesture: Vec<RewriteRuleMutation>) {
    for leaf in &gesture {
        apply_rewrite_rule_mutation(state, leaf).unwrap_or_else(|error| panic!("{leaf:?} was refused: {error:?}"));
    }
}

fn role(state: &RewritingSnapshot, var: &str) -> Option<RuleRole> {
    state.rule.node(var).map(|node| node.role).or_else(|| state.rule.edge(var).map(|edge| edge.role))
}

#[test]
fn everything_drawn_on_the_left_is_kept() {
    let mut state = fixture_rule_state();
    let inserted = insert_node(&state.rule, RuleSide::Left, Some("Piece"), 5.0, 6.0);
    run(&mut state, inserted);
    assert_eq!(role(&state, "p"), Some(RuleRole::Preserve));
    assert_eq!(state.rule_layout.get("p"), Some(&LayoutPoint { x: 5.0, y: 6.0 }));
    let wired = connect(&state.rule, RuleSide::Left, ("p", ANY_OUTPUT), ("a", "")).unwrap();
    run(&mut state, wired);
    assert_eq!(role(&state, "e"), Some(RuleRole::Preserve));
    assert_eq!(state.rule.edge("e").unwrap().source.port, None);
}

#[test]
fn a_wire_to_empty_space_creates_the_neighbour_and_the_edge() {
    let mut state = fixture_rule_state();
    let grown = insert_connected(&state.rule, RuleSide::Left, ("a", ANY_OUTPUT), true, None, 1.0, 2.0).unwrap();
    run(&mut state, grown);
    assert_eq!(role(&state, "n"), Some(RuleRole::Preserve));
    assert_eq!(state.rule.edge("e").unwrap().target.node, "n");
}

#[test]
fn everything_drawn_on_the_right_is_created() {
    let mut state = fixture_rule_state();
    let drawn = insert_node(&state.rule, RuleSide::Right, Some("Piece"), 5.0, 6.0);
    run(&mut state, drawn);
    let wired = connect(&state.rule, RuleSide::Right, ("a", ""), ("b", "")).unwrap();
    run(&mut state, wired);
    let grown = insert_connected(&state.rule, RuleSide::Right, ("a", ANY_OUTPUT), true, None, 1.0, 2.0).unwrap();
    run(&mut state, grown);
    for var in ["p", "e", "n"] {
        assert_eq!(role(&state, var), Some(RuleRole::Create), "{var}");
    }
}

#[test]
fn deleting_on_the_right_marks_and_on_the_left_removes() {
    let mut marked = fixture_rule_state();
    let gesture = delete(&marked.rule, RuleSide::Right, &["a".into()], &[]).unwrap();
    run(&mut marked, gesture);
    assert_eq!(role(&marked, "a"), Some(RuleRole::Delete));
    assert_eq!(role(&marked, "r"), Some(RuleRole::Delete));
    assert!(marked.rule.assignments.is_empty());

    let mut removed = fixture_rule_state();
    let gesture = delete(&removed.rule, RuleSide::Left, &["a".into()], &[]).unwrap();
    run(&mut removed, gesture);
    assert_eq!(role(&removed, "a"), None);
    assert_eq!(role(&removed, "r"), None);
}

#[test]
fn every_role_change_keeps_each_step_valid() {
    let roles = [RuleRole::Preserve, RuleRole::Delete, RuleRole::Create, RuleRole::Forbid];
    for element in ["a", "r"] {
        for first in roles {
            for second in roles {
                let mut state = fixture_rule_state();
                for next in [first, second] {
                    let gesture = set_role(&state.rule, &[element.to_owned()], next).unwrap();
                    run(&mut state, gesture);
                    assert_eq!(role(&state, element), Some(next), "{element} {first:?} {second:?}");
                }
            }
        }
    }
}

#[test]
fn a_move_places_the_variable_once_for_both_canvases() {
    let mut state = fixture_rule_state();
    let moved = move_nodes(&state, &["b".into()], 10.0, 20.0);
    assert_eq!(moved.len(), 1);
    run(&mut state, moved);
    assert_eq!(state.rule_layout.get("b"), Some(&LayoutPoint { x: 230.0, y: 20.0 }));
}

#[test]
fn renaming_and_kinds_follow_the_variable() {
    let mut state = fixture_rule_state();
    let renamed = rename(&state.rule, "a", "core").unwrap();
    run(&mut state, renamed);
    assert_eq!(state.rule.edge("r").unwrap().source.node, "core");
    assert_eq!(state.rule.assignments[0].var, "core");
    assert_eq!(rename(&state.rule, "core", "b"), Err(Message::NameTaken));
    let cleared = change_kind(&state.rule, &["core".into(), "r".into()], "");
    run(&mut state, cleared);
    assert_eq!(state.rule.node("core").unwrap().kind, None);
    assert_eq!(state.rule.edge("r").unwrap().kind, None);
}

#[test]
fn ports_assignments_condition_and_strategy_are_each_one_edit() {
    let mut state = fixture_rule_state();
    let added = add_port(&state.rule, "a", "out", RulePortDirection::Out).unwrap();
    run(&mut state, added);
    let rewired = change_rule_edge::change_rule_edge::<RewriteRuleMutation>(RuleEdge { source: end("a", "out"), ..state.rule.edge("r").unwrap().clone() });
    run(&mut state, vec![rewired]);
    let removed = remove_port(&state.rule, "a", "out").unwrap();
    run(&mut state, removed);
    assert_eq!(state.rule.edge("r").unwrap().source.port, None);
    let assigned = assign(&state.rule, "b", "x", "a.x + 1").unwrap();
    run(&mut state, assigned);
    assert_eq!(state.rule.assignments.len(), 2);
    assert_eq!(set_condition(&state.rule, "a.name = 'b'"), Vec::new());
    assert_eq!(set_condition(&state.rule, "").len(), 1);
    assert_eq!(set_strategy(&state.rule, state.rule.strategy.clone()), Vec::new());
}

#[test]
fn second_wave_fields_of_a_kept_element_are_each_one_edit() {
    use crate::editor::rewriting::commands::rule_edits::strategy_with;
    let mut state = fixture_rule_state();
    let added = add_port(&state.rule, "a", "out", RulePortDirection::Out).unwrap();
    run(&mut state, added);
    for (field, value) in [("kind", "plug"), ("newKind", "socket"), ("role", "delete"), ("any", "true"), ("free", "true")] {
        let edit = set_port(&state.rule, "a", "out", field, value).unwrap();
        assert_eq!(edit.len(), 1, "{field}");
        run(&mut state, edit);
        assert_eq!(set_port(&state.rule, "a", "out", field, value).unwrap(), Vec::new(), "{field}");
    }
    let port = &state.rule.node("a").unwrap().ports[0];
    assert_eq!((port.new_kind.as_deref(), port.role, port.is_any(), port.is_free()), (Some("socket"), Some(RulePortRole::Delete), true, true));
    let renamed = change_new_kind(&state.rule, &["a".into(), "r".into()], "Core");
    assert_eq!(renamed.len(), 2);
    run(&mut state, renamed);
    assert_eq!(state.rule.node("a").unwrap().kind_after(), Some("Core"));
    assert_eq!(state.rule.edge("r").unwrap().kind_after(), Some("Core"));
    assert_eq!(set_group_condition(&state.rule, "none", "a.x > 0"), Err(Message::Unsupported));
    for value in ["0", "-1", "2.5", "many"] {
        for field in ["steps", "elements", "matches", "times"] {
            assert_eq!(strategy_with(&state.rule.strategy, field, value), Err(Message::WholeNumber), "{field} {value}");
        }
    }
    assert_eq!(strategy_with(&state.rule.strategy, "times", "3").unwrap().times, Some(3));
    assert_eq!(strategy_with(&state.rule.strategy, "times", "").unwrap().times, None);
}
