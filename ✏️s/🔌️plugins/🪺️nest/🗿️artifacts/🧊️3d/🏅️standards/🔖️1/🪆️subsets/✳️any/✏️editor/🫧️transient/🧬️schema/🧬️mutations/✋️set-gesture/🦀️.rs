//! ✋️ Sets the held copies and the measuring tape.

use super::{Nest3dTransient, Nest3dTransientDiff};

/// ✋️ Sets the held copies and the measuring tape.
#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_dsl_record_derive::DslReceiving)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
#[dsl(keyword = "set-gesture")]
#[mutation_leaf(contract = ::protocol)]
pub struct SetGesture {
    pub held: Vec<String>,
    pub measure: Vec<f64>,
}

impl<Op> protocol::MutationKind<Nest3dTransient, Op> for SetGesture
where
    Op: protocol::Mutation<Nest3dTransient, Diff = Nest3dTransientDiff> + From<SetGesture>,
{
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "set", entity: "gesture", kind: "set-gesture", record: "SetGesture" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native("Set Gesture", "Geste setzen")
    }
    fn target(&self) -> Vec<String> {
        vec!["gesture".into()]
    }
}

impl<Op> protocol::ColdMutationKind<Nest3dTransient, Op> for SetGesture
where
    Op: protocol::ColdMutation<Nest3dTransient, ReferenceDiff = Nest3dTransientDiff> + From<SetGesture>,
{
    fn diff(&self, base: &Nest3dTransient) -> protocol::MutationOutcome<Nest3dTransientDiff> {
        let diff = Nest3dTransientDiff { held: (base.held != self.held).then(|| self.held.clone()), measure: (base.measure != self.measure).then(|| self.measure.clone()), ..Default::default() };
        if protocol::DiffAlgebra::<Nest3dTransient>::is_empty(&diff) {
            return protocol::MutationOutcome::empty().warning("mutation.no-op", "The mutation changes nothing. / Die Mutation ändert nichts.");
        }
        protocol::MutationOutcome::new(diff)
    }
    fn inverse(&self, base: &Nest3dTransient) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        Ok(vec![Op::from(SetGesture { held: base.held.clone(), measure: base.measure.clone() })])
    }
}
