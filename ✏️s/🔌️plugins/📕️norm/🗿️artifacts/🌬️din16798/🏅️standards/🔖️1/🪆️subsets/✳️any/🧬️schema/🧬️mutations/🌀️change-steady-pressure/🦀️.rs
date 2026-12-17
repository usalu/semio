//! 📐️ `change-steady-pressure` replaces or clears one documented evidence record.
use super::*;

#[derive(Clone, Debug, PartialEq, dsl::MutationLeaf, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
#[mutation_leaf(contract = ::protocol)]
pub struct ChangeSteadyPressure { pub value: Option<semio_s_artifact_norm_din16798_model::SteadyPressureEvidence> }

impl<Op> protocol::MutationKind<Din16798Snapshot, Op> for ChangeSteadyPressure where Op: protocol::Mutation<Din16798Snapshot, Diff=Din16798Diff> + From<Self> {
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "change", entity: "steady-pressure", kind: "change-steady-pressure", record: "ChangeSteadyPressure" };
    fn label(&self) -> semio_ui_locale::LocalizedLabel { semio_ui_locale::LocalizedLabel::native("Change steady pressure evidence", "Nachweis zum stationären Druck ändern") }
}
impl<Op> protocol::ColdMutationKind<Din16798Snapshot, Op> for ChangeSteadyPressure where Op: protocol::ColdMutation<Din16798Snapshot, ReferenceDiff=Din16798Diff> + From<Self> {
    fn diff(&self, base: &Din16798Snapshot) -> protocol::MutationOutcome<Din16798Diff> {
        if base.steady_pressure == self.value { return protocol::MutationOutcome::empty().warning("mutation.no-op", "unchanged"); }
        protocol::MutationOutcome::new(Din16798Diff { steady_pressure: self.value.clone(), clear_steady_pressure: if self.value.is_none() { Some(true) } else { None }, ..Default::default() })
    }
    fn inverse(&self, base: &Din16798Snapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> { Ok(vec![Op::from(Self { value: base.steady_pressure.clone() } )]) }
}
