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
fn repeated_rule_selection_targets_are_deleted_only_once() {
    let mut state = fixture_rule_state();
    for target in ["b", "a"] {
        let edge = connect(&state.rule, RuleSide::Left, ("a", ""), (target, "")).unwrap();
        run(&mut state, edge);
    }
    let fixture: serde_json::Value = serde_json::from_str(include_str!("delete-repeated-target.json")).unwrap();
    let expected = fixture["mutations"].as_u64().unwrap() as usize;
    let targets = |name: &str| fixture[name].as_array().unwrap().iter().map(|value| value.as_str().unwrap().to_owned()).collect::<Vec<_>>();
    let edit = delete(&state.rule, RuleSide::Right, &targets("nodes"), &targets("edges")).unwrap();
    assert_eq!(edit.len(), expected);
    run(&mut state, edit);
    assert_eq!(role(&state, "r"), Some(RuleRole::Delete));
    for var in ["a", "e", "e2"] {
        assert_eq!(role(&state, var), Some(RuleRole::Preserve));
    }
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
fn deleting_adjacent_nodes_on_replace_follows_the_current_incident_roles() {
    let mut state = fixture_rule_state();
    let grown = insert_connected(&state.rule, RuleSide::Right, ("a", ANY_OUTPUT), true, None, 1.0, 2.0).unwrap();
    run(&mut state, grown);
    let loop_edge = connect(&state.rule, RuleSide::Left, ("b", ""), ("b", "")).unwrap();
    run(&mut state, loop_edge);
    let fixture: serde_json::Value = serde_json::from_str(include_str!("delete-adjacent-nodes.json")).unwrap();
    let selected = fixture["selected"].as_array().unwrap().iter().map(|value| value.as_str().unwrap().to_owned()).collect::<Vec<_>>();
    let edit = delete(&state.rule, RuleSide::Right, &selected, &[]).unwrap();
    run(&mut state, edit);
    for var in fixture["marked"].as_array().unwrap() {
        assert_eq!(role(&state, var.as_str().unwrap()), Some(RuleRole::Delete));
    }
    for var in fixture["removed"].as_array().unwrap() {
        assert_eq!(role(&state, var.as_str().unwrap()), None);
    }
    assert_eq!(role(&state, "n"), Some(RuleRole::Create));
    assert!(state.rule.assignments.is_empty());
}

#[test]
fn an_already_preserved_node_does_not_hide_the_edit_to_its_created_edge() {
    let mut state = fixture_rule_state();
    let created = connect(&state.rule, RuleSide::Right, ("a", ""), ("b", "")).unwrap();
    run(&mut state, created);
    let fixture: serde_json::Value = serde_json::from_str(include_str!("role-projection-noop.json")).unwrap();
    let selection = fixture["selected"].as_array().unwrap().iter().map(|value| value.as_str().unwrap().to_owned()).collect::<Vec<_>>();
    let edit = set_role(&state.rule, &selection, RuleRole::Preserve).unwrap();
    assert_eq!(edit.len(), fixture["mutations"].as_u64().unwrap() as usize);
    run(&mut state, edit);
    assert_eq!(role(&state, &selection[0]), Some(RuleRole::Preserve));
    assert_eq!(role(&state, &selection[1]), Some(RuleRole::Preserve));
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

#[test]
fn dense_replace_matches_the_sequential_planner() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("delete-dense-replace.json")).unwrap();
    let mut state = fixture_rule_state();
    let original = state.rule.edges[0].clone();
    for index in 2..=fixture["edgeCount"].as_u64().unwrap() {
        let mut edge = original.clone();
        edge.var = format!("e{index}");
        state.rule.edges.push(edge);
    }
    let names = fixture["selectedNodes"].as_array().unwrap().iter().map(|name| name.as_str().unwrap()).collect::<Vec<_>>();
    let nodes = names.iter().map(|name| state.rule.node(name).unwrap()).collect::<Vec<_>>();
    let edges = state.rule.edges.iter().collect::<Vec<_>>();
    assert!(dense_replace(&state.rule, &nodes, &edges[..edges.len() - 1]).is_none());
    let repeated = vec![nodes[0], nodes[0]];
    assert!(dense_replace(&state.rule, &repeated, &edges).is_none());
    let mut current = state.rule.clone();
    let mut expected = Vec::new();
    for edge in &mut current.edges {
        expected.push(change_rule_edge::change_rule_edge::<RewriteRuleMutation>(RuleEdge { role: RuleRole::Delete, ..edge.clone() }));
        edge.role = RuleRole::Delete;
    }
    for name in &names {
        expected.extend(set_node_role(&current, name, RuleRole::Delete).unwrap());
        preview_roles(&mut current, name, RuleRole::Delete);
    }
    let fast = dense_replace(&state.rule, &nodes, &edges).expect("dense preserved selection is eligible");
    assert_eq!(format!("{fast:?}"), format!("{expected:?}"));
    let mut actual_state = state.clone();
    let mut expected_state = state;
    run(&mut actual_state, fast);
    run(&mut expected_state, expected);
    assert_eq!(format!("{:?}", actual_state.rule), format!("{:?}", expected_state.rule));
    assert_eq!(actual_state.rule.edges.len(), fixture["edgeCount"].as_u64().unwrap() as usize);
    assert!(actual_state.rule.edges.iter().all(|edge| edge.role == RuleRole::Delete));
    let mixed_nodes = actual_state.rule.nodes.iter().collect::<Vec<_>>();
    let mixed_edges = actual_state.rule.edges.iter().collect::<Vec<_>>();
    assert!(dense_replace(&actual_state.rule, &mixed_nodes, &mixed_edges).is_none());
}
