//! 🏷️ Rewriting mutation `rename-rule-variable`: renames a node or edge variable in the graph, the condition, the assignments and the layout at once.
use crate::standards::v1::subsets::any::schema::diff::RewritingDiff;
use crate::standards::v1::subsets::any::schema::snapshot::RewritingSnapshot;

//#region 🔖️Mutation
/// 🏷️ `rename-rule-variable` payload.
#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslReceiving, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase")]
#[dsl(keyword = "rename-rule-variable")]
pub struct RenameRuleVariable {
    pub from: String,
    pub to: String,
}

/// 🏗️ Builder of `rename-rule-variable` for any aggregate that wraps it.
pub fn rename_rule_variable<Op>(from: String, to: String) -> Op
where
    Op: From<RenameRuleVariable>,
{
    Op::from(RenameRuleVariable { from, to })
}

impl<Op> protocol::MutationKind<RewritingSnapshot, Op> for RenameRuleVariable
where
    Op: protocol::Mutation<RewritingSnapshot, Diff = RewritingDiff> + From<RenameRuleVariable>,
{
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "rename", entity: "rule-variable", kind: "rename-rule-variable", record: "RenamedRuleVariable" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native(&format!("Rename rule variable \"{}\" to \"{}\"", self.from, self.to), &format!("Regelvariable \"{}\" in \"{}\" umbenennen", self.from, self.to))
    }
    fn target(&self) -> Vec<String> {
        vec![self.from.clone()]
    }
}

impl<Op> protocol::ColdMutationKind<RewritingSnapshot, Op> for RenameRuleVariable
where
    Op: protocol::ColdMutation<RewritingSnapshot, ReferenceDiff = RewritingDiff> + From<RenameRuleVariable>,
{
    fn diff(&self, base: &RewritingSnapshot) -> protocol::MutationOutcome<RewritingDiff> {
        diff::diff(self, base)
    }
    fn inverse(&self, base: &RewritingSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        inverse::inverse(self, base)
    }
}
//#endregion 🔖️Mutation


pub mod diff {
    //! 🔺️ Sparse diff of `rename-rule-variable`.
    use crate::standards::v1::subsets::any::schema::diff::{RewritingDiff, RulePatch};
    use crate::standards::v1::subsets::any::schema::snapshot::RewritingSnapshot;
    use crate::standards::v1::subsets::any::schema::mutations::support;
    use crate::standards::v1::subsets::any::schema::rule::{Keyed, RuleAssignment, RuleEdge, RuleGroup};
    use replication::MapDelta;

    //#region 🔖️Diff
    pub fn diff(payload: &super::RenameRuleVariable, base: &RewritingSnapshot) -> protocol::MutationOutcome<RewritingDiff> {
        let (from, to) = (&payload.from, &payload.to);
        if let Some(fault) = support::variable_fault(to) {
            return protocol::MutationOutcome::fatal("mutation.invariant", fault, [to.clone()]);
        }
        if !base.rule.declares(from) {
            return protocol::MutationOutcome::error("mutation.target-missing", format!("The rule declares no variable \"{from}\"."), [from.clone()]);
        }
        if from == to {
            return protocol::MutationOutcome::empty().warning("mutation.no-op", format!("The variable is already named \"{to}\"."));
        }
        if base.rule.declares(to) {
            return protocol::MutationOutcome::error("mutation.duplicate-id", format!("The rule already declares the variable \"{to}\"."), [to.clone()]);
        }
        if support::mentions(&base.rule, to) || base.rule_layout.contains_key(to) {
            return protocol::MutationOutcome::error("mutation.target-referenced", format!("The rule already refers to \"{to}\" in an expression or its layout."), [to.clone()]);
        }
        let rule = &base.rule;
        let renamed = |var: &str| if var == from.as_str() { to.clone() } else { var.to_string() };
        let mut nodes = MapDelta::default();
        if let Some(node) = rule.node(from) {
            let mut next = node.clone();
            next.var = to.clone();
            nodes.absorb(MapDelta::remove(from.clone()));
            nodes.absorb(MapDelta::set(to.clone(), next));
        }
        let mut edges: MapDelta<RuleEdge> = MapDelta::default();
        for edge in rule.edges.iter().filter(|edge| [&edge.var, &edge.source.node, &edge.target.node].contains(&from)) {
            let mut next = edge.clone();
            next.var = renamed(&edge.var);
            next.source.node = renamed(&edge.source.node);
            next.target.node = renamed(&edge.target.node);
            if next.var != edge.var {
                edges.absorb(MapDelta::remove(edge.var.clone()));
            }
            edges.absorb(MapDelta::set(next.var.clone(), next));
        }
        let mut assignments: MapDelta<RuleAssignment> = MapDelta::default();
        for assignment in &rule.assignments {
            let next = RuleAssignment { var: renamed(&assignment.var), property: assignment.property.clone(), expression: support::rename_references(&assignment.expression, from, to) };
            if &next != assignment {
                if next.var != assignment.var {
                    assignments.absorb(MapDelta::remove(assignment.key()));
                }
                assignments.absorb(MapDelta::set(next.key(), next));
            }
        }
        let condition = rule.condition.as_ref().map(|text| support::rename_references(text, from, to));
        let mut groups: MapDelta<RuleGroup> = MapDelta::default();
        for group in &rule.groups {
            let next = RuleGroup { name: group.name.clone(), condition: group.condition.as_ref().map(|text| support::rename_references(text, from, to)) };
            if &next != group {
                groups.absorb(MapDelta::set(next.name.clone(), next));
            }
        }
        let patch = RulePatch {
            groups: (!groups.is_empty()).then_some(groups),
            nodes: (!nodes.is_empty()).then_some(nodes),
            edges: (!edges.is_empty()).then_some(edges),
            condition: (condition != rule.condition).then_some(condition),
            assignments: (!assignments.is_empty()).then_some(assignments),
            ..Default::default()
        };
        let layout = base.rule_layout.get(from).map(|point| {
            let mut layout = MapDelta::remove(from.clone());
            layout.absorb(MapDelta::set(to.clone(), *point));
            layout
        });
        protocol::MutationOutcome::new(RewritingDiff { rule: Some(patch), rule_layout: layout, ..Default::default() })
    }
    //#endregion 🔖️Diff
}


pub mod inverse {
    //! ↩️ Inverse of `rename-rule-variable`: concrete mutations built from the base, listed so that replay in reverse order restores it.
    use crate::standards::v1::subsets::any::schema::mutations::rename_rule_variable::rename_rule_variable;
    use crate::standards::v1::subsets::any::schema::snapshot::RewritingSnapshot;

    //#region 🔖️Inverse
    pub fn inverse<Op>(payload: &super::RenameRuleVariable, base: &RewritingSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
    where
        Op: From<crate::standards::v1::subsets::any::schema::mutations::rename_rule_variable::RenameRuleVariable>,
    {
        if protocol::DiffAlgebra::<RewritingSnapshot>::is_empty(super::diff::diff(payload, base).diff()) {
            return Ok(Vec::new());
        }
        Ok(vec![rename_rule_variable(payload.to.clone(), payload.from.clone())])
    }
    //#endregion 🔖️Inverse
}
