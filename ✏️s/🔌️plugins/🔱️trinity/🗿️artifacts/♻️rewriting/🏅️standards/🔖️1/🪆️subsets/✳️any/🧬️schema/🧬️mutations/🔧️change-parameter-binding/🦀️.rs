//! 🔧️ Direct rewriting mutation — `ChangeParameterBinding`: upserts one key on the `parameter_bindings` map.
use crate::standards::v1::subsets::any::schema::diff::RewritingDiff;
use crate::standards::v1::subsets::any::schema::snapshot::RewritingSnapshot;
use semio_framework_graph_manifest::PropertyValue;

//#region 🔖️Mutation
/// 🔧️ `change-parameter-binding` payload.
#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslReceiving, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase")]
#[dsl(keyword = "change-parameter-binding")]
pub struct ChangeParameterBinding {
    pub key: String,
    pub new_value: PropertyValue,
}

/// 🏗️ Builder — wraps the payload in its dispatch variant.
pub fn change_parameter_binding<Op>(key: String, new_value: PropertyValue) -> Op
where
    Op: From<crate::standards::v1::subsets::any::schema::mutations::change_parameter_binding::ChangeParameterBinding>,
{
    Op::from(ChangeParameterBinding { key, new_value })
}

impl<Op> protocol::MutationKind<RewritingSnapshot, Op> for ChangeParameterBinding
where
    Op: protocol::Mutation<RewritingSnapshot, Diff = RewritingDiff> + From<ChangeParameterBinding> + From<crate::standards::v1::subsets::any::schema::mutations::remove_parameter_binding::RemoveParameterBinding>,
{
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "change", entity: "parameter-binding", kind: "change-parameter-binding", record: "ChangedParameterBinding" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native(&format!("Change parameter binding \"{}\"", self.key), &format!("Parameterbindung \"{}\" ändern", self.key))
    }
    fn target(&self) -> Vec<String> {
        vec![self.key.clone()]
    }
}

impl<Op> protocol::ColdMutationKind<RewritingSnapshot, Op> for ChangeParameterBinding
where
    Op: protocol::ColdMutation<RewritingSnapshot, ReferenceDiff = RewritingDiff> + From<ChangeParameterBinding> + From<crate::standards::v1::subsets::any::schema::mutations::remove_parameter_binding::RemoveParameterBinding>,
{
    fn diff(&self, base: &RewritingSnapshot) -> protocol::MutationOutcome<RewritingDiff> {
        diff::diff(self, base)
    }
    fn inverse(&self, base: &RewritingSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
    Ok({
        inverse::inverse(self, base)?
    
    })
}
}
//#endregion 🔖️Mutation

pub mod diff {
    //! 🔺️ Sparse diff builder for `ChangeParameterBinding`.
    use crate::standards::v1::subsets::any::schema::diff::RewritingDiff;
    use crate::standards::v1::subsets::any::schema::snapshot::RewritingSnapshot;
    use replication::MapDelta;

    //#region 🔖️Diff
    pub fn diff(payload: &super::ChangeParameterBinding, base: &RewritingSnapshot) -> protocol::MutationOutcome<RewritingDiff> {
        if base.parameter_bindings.get(&payload.key) == Some(&payload.new_value) {
            return protocol::MutationOutcome::empty().warning("mutation.no-op", format!("Parameter binding \"{}\" is already \"{:?}\".", payload.key, payload.new_value));
        }
        let bindings = MapDelta::set(payload.key.clone(), payload.new_value.clone());
        protocol::MutationOutcome::new(RewritingDiff { parameter_bindings: Some(bindings), ..Default::default() })
    }
    //#endregion 🔖️Diff

}

pub mod inverse {
    //! ↩️ Inverse for `ChangeParameterBinding` — the OLD value looked up from BASE: `change` back to it
    //! if the key existed, `remove` if it was previously absent.
    use crate::standards::v1::subsets::any::schema::mutations::change_parameter_binding::change_parameter_binding;
    use crate::standards::v1::subsets::any::schema::mutations::remove_parameter_binding::remove_parameter_binding;

    use crate::standards::v1::subsets::any::schema::snapshot::RewritingSnapshot;

    //#region 🔖️Inverse
    pub fn inverse<Op>(payload: &super::ChangeParameterBinding, base: &RewritingSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
    where
        Op: From<crate::standards::v1::subsets::any::schema::mutations::change_parameter_binding::ChangeParameterBinding> + From<crate::standards::v1::subsets::any::schema::mutations::remove_parameter_binding::RemoveParameterBinding>,
    {
        Ok((|| {
        match base.parameter_bindings.get(&payload.key) {
            Some(old) => vec![change_parameter_binding(payload.key.clone(), old.clone())],
            None => vec![remove_parameter_binding(payload.key.clone())],
        }

        })())
    }
    //#endregion 🔖️Inverse

}
