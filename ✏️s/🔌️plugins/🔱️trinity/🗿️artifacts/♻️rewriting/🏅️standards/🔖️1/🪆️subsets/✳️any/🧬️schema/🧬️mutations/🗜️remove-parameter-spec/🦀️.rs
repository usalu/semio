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
        super::diff::diff(self, base)
    }
    fn inverse(&self, base: &RewritingSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        super::inverse::inverse(self, base)
    }
}
//#endregion 🔖️Mutation
