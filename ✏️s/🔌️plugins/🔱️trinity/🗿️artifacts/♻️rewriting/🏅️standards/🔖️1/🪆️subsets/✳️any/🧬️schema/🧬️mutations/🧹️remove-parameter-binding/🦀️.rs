//! 🧹️ Direct rewriting mutation — `RemoveParameterBinding`: takes one key out of the `parameter_bindings`
//! map.
use crate::standards::v1::subsets::any::schema::diff::RewritingDiff;
use crate::standards::v1::subsets::any::schema::snapshot::RewritingSnapshot;

//#region 🔖️Mutation
/// 🧹️ `remove-parameter-binding` payload.
#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslReceiving, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase")]
#[dsl(keyword = "remove-parameter-binding")]
pub struct RemoveParameterBinding {
    pub key: String,
}

/// 🏗️ Builder — wraps the payload in its dispatch variant.
pub fn remove_parameter_binding<Op>(key: String) -> Op
where
    Op: From<crate::standards::v1::subsets::any::schema::mutations::remove_parameter_binding::RemoveParameterBinding>,
{
    Op::from(RemoveParameterBinding { key })
}

impl<Op> protocol::MutationKind<RewritingSnapshot, Op> for RemoveParameterBinding
where
    Op: protocol::Mutation<RewritingSnapshot, Diff = RewritingDiff> + From<RemoveParameterBinding> + From<crate::standards::v1::subsets::any::schema::mutations::change_parameter_binding::ChangeParameterBinding>,
{
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "remove", entity: "parameter-binding", kind: "remove-parameter-binding", record: "RemovedParameterBinding" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native(&format!("Remove parameter binding \"{}\"", self.key), &format!("Parameterbindung \"{}\" entfernen", self.key))
    }
    fn target(&self) -> Vec<String> {
        vec![self.key.clone()]
    }
}

impl<Op> protocol::ColdMutationKind<RewritingSnapshot, Op> for RemoveParameterBinding
where
    Op: protocol::ColdMutation<RewritingSnapshot, ReferenceDiff = RewritingDiff> + From<RemoveParameterBinding> + From<crate::standards::v1::subsets::any::schema::mutations::change_parameter_binding::ChangeParameterBinding>,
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
    //! 🔺️ Sparse diff builder for `RemoveParameterBinding` — `None` signals a clear.
    use crate::standards::v1::subsets::any::schema::diff::RewritingDiff;
    use crate::standards::v1::subsets::any::schema::snapshot::RewritingSnapshot;
    use replication::MapDelta;

    //#region 🔖️Diff
    pub fn diff(payload: &super::RemoveParameterBinding, base: &RewritingSnapshot) -> protocol::MutationOutcome<RewritingDiff> {
        if !base.parameter_bindings.contains_key(&payload.key) {
            return protocol::MutationOutcome::empty().warning("mutation.no-op", format!("Parameter binding \"{}\" is already absent.", payload.key));
        }
        let bindings = MapDelta::remove(payload.key.clone());
        protocol::MutationOutcome::new(RewritingDiff { parameter_bindings: Some(bindings), ..Default::default() })
    }
    //#endregion 🔖️Diff

}

pub mod inverse {
    //! ↩️ Inverse for `RemoveParameterBinding` — the OLD value looked up from BASE, restored via
    //! `change-parameter-binding`. Missing key ⇒ `Vec::new()`.
    use crate::standards::v1::subsets::any::schema::mutations::change_parameter_binding::change_parameter_binding;

    use crate::standards::v1::subsets::any::schema::snapshot::RewritingSnapshot;

    //#region 🔖️Inverse
    pub fn inverse<Op>(payload: &super::RemoveParameterBinding, base: &RewritingSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
    where
        Op: From<crate::standards::v1::subsets::any::schema::mutations::change_parameter_binding::ChangeParameterBinding>,
    {
        Ok((|| {
        base.parameter_bindings.get(&payload.key).map(|old| vec![change_parameter_binding(payload.key.clone(), old.clone())]).unwrap_or_default()

        })())
    }
    //#endregion 🔖️Inverse

}
