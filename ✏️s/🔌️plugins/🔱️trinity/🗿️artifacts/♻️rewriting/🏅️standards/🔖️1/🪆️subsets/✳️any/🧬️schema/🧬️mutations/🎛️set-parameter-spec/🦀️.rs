//! 🎛️ Rewriting mutation `set-parameter-spec`: declares a parameter or changes its type and default.
use crate::standards::v1::subsets::any::schema::diff::RewritingDiff;
use crate::standards::v1::subsets::any::schema::snapshot::RewritingSnapshot;

//#region 🔖️Mutation
/// 🎛️ `set-parameter-spec` payload.
#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslReceiving, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase")]
#[dsl(keyword = "set-parameter-spec")]
pub struct SetParameterSpec {
    pub parameter: crate::standards::v1::subsets::any::schema::rule::ParameterSpec,
}

/// 🏗️ Builder of `set-parameter-spec` for any aggregate that wraps it.
pub fn set_parameter_spec<Op>(parameter: crate::standards::v1::subsets::any::schema::rule::ParameterSpec) -> Op
where
    Op: From<SetParameterSpec>,
{
    Op::from(SetParameterSpec { parameter })
}

impl<Op> protocol::MutationKind<RewritingSnapshot, Op> for SetParameterSpec
where
    Op: protocol::Mutation<RewritingSnapshot, Diff = RewritingDiff> + From<SetParameterSpec> + From<crate::standards::v1::subsets::any::schema::mutations::remove_parameter_spec::RemoveParameterSpec>,
{
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "set", entity: "parameter-spec", kind: "set-parameter-spec", record: "SetParameterSpec" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native(&format!("Set rule parameter \"{}\"", self.parameter.name), &format!("Regelparameter \"{}\" setzen", self.parameter.name))
    }
    fn target(&self) -> Vec<String> {
        vec![self.parameter.name.clone()]
    }
}

impl<Op> protocol::ColdMutationKind<RewritingSnapshot, Op> for SetParameterSpec
where
    Op: protocol::ColdMutation<RewritingSnapshot, ReferenceDiff = RewritingDiff> + From<SetParameterSpec> + From<crate::standards::v1::subsets::any::schema::mutations::remove_parameter_spec::RemoveParameterSpec>,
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
    //! 🔺️ Sparse diff of `set-parameter-spec`.
    use crate::standards::v1::subsets::any::schema::diff::{RewritingDiff, RulePatch};
    use crate::standards::v1::subsets::any::schema::snapshot::RewritingSnapshot;
    use crate::standards::v1::subsets::any::schema::mutations::support;
    use crate::standards::v1::subsets::any::schema::rule::keyed;
    use replication::MapDelta;

    //#region 🔖️Diff
    pub fn diff(payload: &super::SetParameterSpec, base: &RewritingSnapshot) -> protocol::MutationOutcome<RewritingDiff> {
        let parameter = &payload.parameter;
        if let Some(fault) = support::property_fault(&parameter.name) {
            return protocol::MutationOutcome::fatal("mutation.invariant", fault, [parameter.name.clone()]);
        }
        if keyed(&base.rule.parameters, &parameter.name) == Some(parameter) {
            return protocol::MutationOutcome::empty().warning("mutation.no-op", format!("Parameter \"{}\" is already up to date.", parameter.name));
        }
        protocol::MutationOutcome::new(RewritingDiff { rule: Some(RulePatch { parameters: Some(MapDelta::set(parameter.name.clone(), parameter.clone())), ..Default::default() }), ..Default::default() })
    }
    //#endregion 🔖️Diff
}


pub mod inverse {
    //! ↩️ Inverse of `set-parameter-spec`: concrete mutations built from the base, listed so that replay in reverse order restores it.
    use crate::standards::v1::subsets::any::schema::mutations::set_parameter_spec::set_parameter_spec;
    use crate::standards::v1::subsets::any::schema::mutations::remove_parameter_spec::remove_parameter_spec;
    use crate::standards::v1::subsets::any::schema::snapshot::RewritingSnapshot;
    use crate::standards::v1::subsets::any::schema::rule::keyed;

    //#region 🔖️Inverse
    pub fn inverse<Op>(payload: &super::SetParameterSpec, base: &RewritingSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
    where
        Op: From<crate::standards::v1::subsets::any::schema::mutations::set_parameter_spec::SetParameterSpec> + From<crate::standards::v1::subsets::any::schema::mutations::remove_parameter_spec::RemoveParameterSpec>,
    {
        if protocol::DiffAlgebra::<RewritingSnapshot>::is_empty(super::diff::diff(payload, base).diff()) {
            return Ok(Vec::new());
        }
        Ok(vec![match keyed(&base.rule.parameters, &payload.parameter.name) {
            Some(old) => set_parameter_spec(old.clone()),
            None => remove_parameter_spec(payload.parameter.name.clone()),
        }])
    }
    //#endregion 🔖️Inverse
}
