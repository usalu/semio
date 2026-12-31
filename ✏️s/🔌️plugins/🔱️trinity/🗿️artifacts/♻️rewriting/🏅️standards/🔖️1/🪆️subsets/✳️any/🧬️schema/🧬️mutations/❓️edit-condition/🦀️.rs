//! ❓️ Rewriting mutation `edit-condition`: writes or clears the condition that filters matches, or the condition of one forbidden group.
use crate::standards::v1::subsets::any::schema::diff::RewritingDiff;
use crate::standards::v1::subsets::any::schema::snapshot::RewritingSnapshot;

//#region 🔖️Mutation
/// ❓️ `edit-condition` payload.
#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslReceiving, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase")]
#[dsl(keyword = "edit-condition")]
pub struct EditCondition {
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub group: Option<String>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub new_condition: Option<String>,
}

/// 🏗️ Builder of `edit-condition` for any aggregate that wraps it.
pub fn edit_condition<Op>(group: Option<String>, new_condition: Option<String>) -> Op
where
    Op: From<EditCondition>,
{
    Op::from(EditCondition { group, new_condition })
}

impl<Op> protocol::MutationKind<RewritingSnapshot, Op> for EditCondition
where
    Op: protocol::Mutation<RewritingSnapshot, Diff = RewritingDiff> + From<EditCondition>,
{
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "edit", entity: "condition", kind: "edit-condition", record: "EditedCondition" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        match &self.group {
            None => semio_ui_locale::LocalizedLabel::native("Edit rule condition", "Regelbedingung bearbeiten"),
            Some(group) => semio_ui_locale::LocalizedLabel::native(&format!("Edit condition of forbidden group \"{group}\""), &format!("Bedingung der Verbotsgruppe \"{group}\" bearbeiten")),
        }
    }
    fn target(&self) -> Vec<String> {
        match &self.group {
            None => vec!["condition".to_string()],
            Some(group) => vec!["groups".to_string(), group.clone()],
        }
    }
}

impl<Op> protocol::ColdMutationKind<RewritingSnapshot, Op> for EditCondition
where
    Op: protocol::ColdMutation<RewritingSnapshot, ReferenceDiff = RewritingDiff> + From<EditCondition>,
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
    //! 🔺️ Sparse diff of `edit-condition`.
    use crate::standards::v1::subsets::any::schema::diff::{RewritingDiff, RulePatch};
    use crate::standards::v1::subsets::any::schema::snapshot::RewritingSnapshot;
    use crate::standards::v1::subsets::any::schema::rule::RuleGroup;
    use replication::MapDelta;

    //#region 🔖️Diff
    pub fn diff(payload: &super::EditCondition, base: &RewritingSnapshot) -> protocol::MutationOutcome<RewritingDiff> {
        let current = match &payload.group {
            None => base.rule.condition.as_deref(),
            Some(group) => base.rule.group_condition(group),
        };
        if current == payload.new_condition.as_deref() {
            return protocol::MutationOutcome::empty().warning("mutation.no-op", "The condition is already up to date.");
        }
        let patch = match &payload.group {
            None => RulePatch { condition: Some(payload.new_condition.clone()), ..Default::default() },
            Some(group) => {
                if payload.new_condition.is_some() && !base.rule.forbidden_groups().contains(group.as_str()) {
                    return protocol::MutationOutcome::error("mutation.target-missing", format!("The rule has no forbidden group \"{group}\"."), [group.clone()]);
                }
                let delta = match &payload.new_condition {
                    Some(text) => MapDelta::set(group.clone(), RuleGroup { name: group.clone(), condition: Some(text.clone()) }),
                    None => MapDelta::remove(group.clone()),
                };
                RulePatch { groups: Some(delta), ..Default::default() }
            }
        };
        protocol::MutationOutcome::new(RewritingDiff { rule: Some(patch), ..Default::default() })
    }
    //#endregion 🔖️Diff
}


pub mod inverse {
    //! ↩️ Inverse of `edit-condition`: concrete mutations built from the base, listed so that replay in reverse order restores it.
    use crate::standards::v1::subsets::any::schema::mutations::edit_condition::edit_condition;
    use crate::standards::v1::subsets::any::schema::snapshot::RewritingSnapshot;

    //#region 🔖️Inverse
    pub fn inverse<Op>(payload: &super::EditCondition, base: &RewritingSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
    where
        Op: From<crate::standards::v1::subsets::any::schema::mutations::edit_condition::EditCondition>,
    {
        if protocol::DiffAlgebra::<RewritingSnapshot>::is_empty(super::diff::diff(payload, base).diff()) {
            return Ok(Vec::new());
        }
        let previous = match &payload.group {
            None => base.rule.condition.clone(),
            Some(group) => base.rule.group_condition(group).map(str::to_owned),
        };
        Ok(vec![edit_condition(payload.group.clone(), previous)])
    }
    //#endregion 🔖️Inverse
}
