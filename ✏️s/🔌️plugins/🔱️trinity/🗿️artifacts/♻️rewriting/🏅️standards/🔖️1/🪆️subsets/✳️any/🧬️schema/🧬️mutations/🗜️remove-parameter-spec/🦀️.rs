//! 🗜️ Rewriting mutation `remove-parameter-spec`: removes a declared parameter.
use crate::standards::v1::subsets::any::schema::diff::RewritingDiff;
use crate::standards::v1::subsets::any::schema::snapshot::RewritingSnapshot;

//#region 🔖️Mutation
/// 🗜️ `remove-parameter-spec` payload.
#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslReceiving, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase")]
#[dsl(keyword = "remove-parameter-spec")]
pub struct RemoveParameterSpec {
    pub name: String,
}

/// 🏗️ Builder of `remove-parameter-spec` for any aggregate that wraps it.
pub fn remove_parameter_spec<Op>(name: String) -> Op
where
    Op: From<RemoveParameterSpec>,
{
    Op::from(RemoveParameterSpec { name })
}

impl<Op> protocol::MutationKind<RewritingSnapshot, Op> for RemoveParameterSpec
where
    Op: protocol::Mutation<RewritingSnapshot, Diff = RewritingDiff> + From<RemoveParameterSpec> + From<crate::standards::v1::subsets::any::schema::mutations::set_parameter_spec::SetParameterSpec>,
{
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "remove", entity: "parameter-spec", kind: "remove-parameter-spec", record: "RemovedParameterSpec" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native(&format!("Remove rule parameter \"{}\"", self.name), &format!("Regelparameter \"{}\" entfernen", self.name))
    }
    fn target(&self) -> Vec<String> {
        vec![self.name.clone()]
    }
}

impl<Op> protocol::ColdMutationKind<RewritingSnapshot, Op> for RemoveParameterSpec
where
    Op: protocol::ColdMutation<RewritingSnapshot, ReferenceDiff = RewritingDiff> + From<RemoveParameterSpec> + From<crate::standards::v1::subsets::any::schema::mutations::set_parameter_spec::SetParameterSpec>,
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
    //! 🔺️ Sparse diff of `remove-parameter-spec`.
    use crate::standards::v1::subsets::any::schema::diff::{RewritingDiff, RulePatch};
    use crate::standards::v1::subsets::any::schema::snapshot::RewritingSnapshot;
    use crate::standards::v1::subsets::any::schema::rule::keyed;
    use replication::MapDelta;

    //#region 🔖️Diff
    pub fn diff(payload: &super::RemoveParameterSpec, base: &RewritingSnapshot) -> protocol::MutationOutcome<RewritingDiff> {
        let name = &payload.name;
        if keyed(&base.rule.parameters, name).is_none() {
            return protocol::MutationOutcome::empty().warning("mutation.no-op", format!("Parameter \"{name}\" is already absent."));
        }
        protocol::MutationOutcome::new(RewritingDiff { rule: Some(RulePatch { parameters: Some(MapDelta::remove(name.clone())), ..Default::default() }), ..Default::default() })
    }
    //#endregion 🔖️Diff
}


pub mod inverse {
    //! ↩️ Inverse of `remove-parameter-spec`: concrete mutations built from the base, listed so that replay in reverse order restores it.
    use crate::standards::v1::subsets::any::schema::mutations::set_parameter_spec::set_parameter_spec;
    use crate::standards::v1::subsets::any::schema::snapshot::RewritingSnapshot;
    use crate::standards::v1::subsets::any::schema::rule::keyed;

    //#region 🔖️Inverse
    pub fn inverse<Op>(payload: &super::RemoveParameterSpec, base: &RewritingSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
    where
        Op: From<crate::standards::v1::subsets::any::schema::mutations::set_parameter_spec::SetParameterSpec>,
    {
        if protocol::DiffAlgebra::<RewritingSnapshot>::is_empty(super::diff::diff(payload, base).diff()) {
            return Ok(Vec::new());
        }
        Ok(keyed(&base.rule.parameters, &payload.name).map(|old| set_parameter_spec(old.clone())).into_iter().collect())
    }
    //#endregion 🔖️Inverse
}
