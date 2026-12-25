use super::*;
use crate::standards::v1::subsets::any::schema::rule::RuleNode;
use crate::standards::v1::subsets::any::schema::test_support::fixture_rule;

#[test]
fn every_clause_of_a_rule_is_written() {
    let mut rule = fixture_rule();
    rule.nodes.push(RuleNode { var: "c".into(), role: RuleRole::Create, ..RuleNode::default() });
    rule.nodes.push(RuleNode { var: "n".into(), role: RuleRole::Forbid, group: Some("g".into()), ..RuleNode::default() });
    let text = rule_text(&rule);
    for line in ["MATCH (a:Piece)-[r:Connection]->(b:Piece)", "WHERE a.name = ", " AND NOT EXISTS (n)", "CREATE (c)", "SET a.label = $label"] {
        assert!(text.contains(line), "{text}");
    }
}

#[test]
fn unfinished_text_is_shown_as_typed() {
    let mut rule = fixture_rule();
    rule.condition = Some("a.name =".into());
    assert!(rule_text(&rule).contains("WHERE a.name ="));
}

#[test]
fn a_rule_that_matches_nothing_has_no_empty_clause_and_one_where() {
    let mut rule = fixture_rule();
    rule.nodes.retain(|_| false);
    rule.edges.retain(|_| false);
    rule.assignments.clear();
    rule.nodes.push(RuleNode { var: "n".into(), role: RuleRole::Forbid, ..RuleNode::default() });
    let text = rule_text(&rule);
    assert!(text.starts_with("WHERE ") && text.matches("WHERE").count() == 1 && !text.contains("MATCH"), "{text}");
    assert_eq!(rule_text(&Default::default()), "");
}

#[test]
fn second_wave_fields_and_group_conditions_are_written() {
    use crate::standards::v1::subsets::any::schema::rule::{RuleGroup, RuleMode, RulePort, RulePortRole};
    let mut rule = fixture_rule();
    let port = |id: &str| RulePort { id: id.into(), ..RulePort::default() };
    rule.nodes[0].new_kind = Some("Core".into());
    rule.nodes[0].ports = vec![RulePort { role: Some(RulePortRole::Delete), ..port("x") }, RulePort { role: Some(RulePortRole::Create), ..port("y") }, RulePort { any: Some(true), free: Some(true), ..port("z") }];
    rule.nodes.push(RuleNode { var: "n".into(), role: RuleRole::Forbid, group: Some("g".into()), ..RuleNode::default() });
    rule.groups = vec![RuleGroup { name: "g".into(), condition: Some("n.x > 1".into()) }];
    rule.strategy.mode = RuleMode::Exhaustive;
    rule.strategy.times = Some(2);
    let text = rule_text(&rule);
    for line in ["PORT a.z ANY FREE", "AND NOT EXISTS { (n) WHERE n.x > 1 }", "REMOVE PORT a.x", "ADD PORT a.y", "SET a:Core", "TIMES 2"] {
        assert!(text.contains(line), "{line}: {text}");
    }
}
