use super::*;
use semio_framework_graph_manifest::PropertyValue;
use crate::standards::v1::subsets::any::schema::rule::*;
use crate::standards::v1::subsets::any::schema::test_support::fixture_rule;

fn property(var: &str, property: &str) -> engine::Expression {
    engine::Expression::Property { var: var.into(), property: property.into() }
}

#[test]
fn the_demo_rule_compiles_to_both_sides() {
    let compiled = compile_rule(&fixture_rule()).unwrap();
    assert_eq!(compiled.left.nodes.len(), 2);
    assert_eq!(compiled.right.nodes.len(), 2);
    assert_eq!(compiled.right.edges.len(), 1);
    assert_eq!(compiled.condition, Some(engine::Expression::Binary { operator: engine::BinaryOperator::Equal, left: Box::new(property("a", "name")), right: Box::new(engine::Expression::Literal(PropertyValue::String("b".into()))) }));
    assert_eq!(compiled.assignments[0].value, engine::Expression::Parameter("label".into()));
}

#[test]
fn roles_select_sides_and_groups_become_forbidden_patterns() {
    let node = |var: &str, role: RuleRole, group: Option<&str>| RuleNode { var: var.into(), role, group: group.map(Into::into), ensure: true, ..RuleNode::default() };
    let rule = Rule { nodes: vec![node("c", RuleRole::Create, None), node("d", RuleRole::Delete, None), node("f", RuleRole::Forbid, Some("one")), node("g", RuleRole::Forbid, Some("two")), node("p", RuleRole::Preserve, None)], ..Rule::default() };
    let compiled = compile_rule(&rule).unwrap();
    let names = |side: &engine::PatternGraph| side.nodes.iter().map(|node| node.var.clone()).collect::<Vec<_>>();
    assert_eq!(names(&compiled.left), ["d", "p"]);
    assert_eq!(names(&compiled.right), ["c", "p"]);
    assert_eq!(compiled.forbidden.iter().map(|forbidden| (forbidden.group.as_str(), names(&forbidden.pattern))).collect::<Vec<_>>(), [("one", vec!["f".to_string()]), ("two", vec!["g".to_string()])]);
    assert_eq!(compiled.right.nodes.iter().map(|node| node.ensure).collect::<Vec<_>>(), [true, false]);
}

#[test]
fn expression_text_maps_to_the_engine() {
    let literal = engine::Expression::Literal;
    let binary = |operator, left, right| engine::Expression::Binary { operator, left: Box::new(left), right: Box::new(right) };
    assert_eq!(parse("$label").unwrap(), engine::Expression::Parameter("label".into()));
    assert_eq!(parse("\"$label\"").unwrap(), literal(PropertyValue::String("$label".into())));
    assert_eq!(parse("2.5").unwrap(), literal(PropertyValue::Number(2.5)));
    assert_eq!(parse("a.x != $y and b.z = true").unwrap(), binary(engine::BinaryOperator::And, binary(engine::BinaryOperator::NotEqual, property("a", "x"), engine::Expression::Parameter("y".into())), binary(engine::BinaryOperator::Equal, property("b", "z"), literal(PropertyValue::Bool(true)))));
    assert!(parse("a.x = 1 return a").is_err());
    assert!(parse("1, b.c = 2").is_err());
}

#[test]
fn unfinished_text_is_a_diagnostic_on_its_element() {
    let mut rule = fixture_rule();
    rule.condition = Some("a.name =".into());
    rule.assignments[0].expression = "$".into();
    let findings = compile_rule(&rule).unwrap_err();
    assert_eq!(findings.iter().map(|finding| finding.element.as_deref()).collect::<Vec<_>>(), [None, Some("a")]);
}

#[test]
fn bindings_override_parameter_defaults() {
    let rule = fixture_rule();
    let bindings: PropertyBag = [("label".to_string(), PropertyValue::String("bound".into()))].into_iter().collect();
    assert_eq!(effective_bindings(&rule, &bindings).get("label"), Some(&PropertyValue::String("bound".into())));
    assert_eq!(effective_bindings(&rule, &PropertyBag::new()).get("label"), Some(&PropertyValue::String("nakagin-core".into())));
}
