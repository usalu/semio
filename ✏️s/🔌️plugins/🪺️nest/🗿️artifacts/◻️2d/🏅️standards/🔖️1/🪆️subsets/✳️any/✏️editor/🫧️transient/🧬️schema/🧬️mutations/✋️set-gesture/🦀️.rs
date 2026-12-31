//! ✋️ Replaces the running drag and measure gesture of this client.

use super::{Nest2dTransient, Nest2dTransientDiff};

/// ✋️ Replaces the running drag and measure gesture of this client.
#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslReceiving, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
#[dsl(keyword = "set-gesture")]
#[mutation_leaf(contract = ::protocol)]
pub struct SetGesture {
    pub drag_keys: Vec<String>,
    pub drag_linear_base: Vec<String>,
    pub drag_linear_distances: Vec<f64>,
    pub drag_from: Vec<f64>,
    pub drag_to: Vec<f64>,
    pub measure: Vec<f64>,
    pub turn: Vec<f64>,
    pub drop: Vec<f64>,
}

impl<Op> protocol::MutationKind<Nest2dTransient, Op> for SetGesture
where
    Op: protocol::Mutation<Nest2dTransient, Diff = Nest2dTransientDiff> + From<SetGesture>,
{
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "set", entity: "gesture", kind: "set-gesture", record: "SetGesture" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native("Set Gesture", "Geste setzen")
    }
    fn target(&self) -> Vec<String> {
        vec!["gesture".into()]
    }
}

impl<Op> protocol::ColdMutationKind<Nest2dTransient, Op> for SetGesture
where
    Op: protocol::ColdMutation<Nest2dTransient, ReferenceDiff = Nest2dTransientDiff> + From<SetGesture>,
{
    fn diff(&self, base: &Nest2dTransient) -> protocol::MutationOutcome<Nest2dTransientDiff> {
        let diff = Nest2dTransientDiff { drag_linear_base: (base.drag_linear_base != self.drag_linear_base).then(|| self.drag_linear_base.clone()), drag_linear_distances: (base.drag_linear_distances != self.drag_linear_distances).then(|| self.drag_linear_distances.clone()), drag_keys: (base.drag_keys != self.drag_keys).then(|| self.drag_keys.clone()), drag_from: (base.drag_from != self.drag_from).then(|| self.drag_from.clone()), drag_to: (base.drag_to != self.drag_to).then(|| self.drag_to.clone()), measure: (base.measure != self.measure).then(|| self.measure.clone()), turn: (base.turn != self.turn).then(|| self.turn.clone()), drop: (base.drop != self.drop).then(|| self.drop.clone()), ..Nest2dTransientDiff::default() };
        if protocol::DiffAlgebra::<Nest2dTransient>::is_empty(&diff) {
            return protocol::MutationOutcome::empty().warning("mutation.no-op", "The mutation changes nothing. / Die Mutation ändert nichts.");
        }
        protocol::MutationOutcome::new(diff)
    }
    fn inverse(&self, base: &Nest2dTransient) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        Ok(vec![Op::from(SetGesture { drag_linear_base: base.drag_linear_base.clone(), drag_linear_distances: base.drag_linear_distances.clone(), drag_keys: base.drag_keys.clone(), drag_from: base.drag_from.clone(), drag_to: base.drag_to.clone(), measure: base.measure.clone(), turn: base.turn.clone(), drop: base.drop.clone() })])
    }
}
