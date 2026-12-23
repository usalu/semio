use super::*;
use crate::standards::v1::subsets::any::schema::rule::RuleNode;
use crate::standards::v1::subsets::any::schema::test_support::fixture_rule;

#[test]
fn every_clause_of_a_rule_is_written() {
    let mut rule = fixture_rule();
    rule.nodes.push(RuleNode { var: "c".into(), role: RuleRole::Create, ..RuleNode::default() });
    rule.nodes.push(RuleNode { var: "n".into(), role: RuleRole::Forbid, group: Some("g".into()), ..RuleNode::default() });
    let text = rule_text(&rule);
    for line in ["MATCH (a:Piece)-[r:Connection]->(b:Piece)", "WHERE a.name = ", "WHERE NOT EXISTS (n)", "CREATE (c)", "SET a.label = $label"] {
        assert!(text.contains(line), "{text}");
    }
}

#[test]
fn unfinished_text_is_shown_as_typed() {
    let mut rule = fixture_rule();
    rule.condition = Some("a.name =".into());
    assert!(rule_text(&rule).contains("WHERE a.name ="));
}
