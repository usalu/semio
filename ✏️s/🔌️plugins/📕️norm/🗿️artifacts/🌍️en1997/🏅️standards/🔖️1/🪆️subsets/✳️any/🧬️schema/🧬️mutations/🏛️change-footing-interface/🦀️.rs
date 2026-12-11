//! 🪨️ Replaces the base-interface evidence of one footing.
use semio_s_artifact_norm_en1997_diff::{En1997Diff, En1997FootingsPatch, En1997FootingsRows};
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

#[derive(Clone, Debug, PartialEq, dsl::MutationLeaf, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[mutation_leaf(contract = ::protocol)]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
pub struct ChangeFootingInterface { pub id: String, pub friction_deg: Option<f64>, pub reference: Option<String> }

impl<Op> protocol::MutationKind<En1997Snapshot, Op> for ChangeFootingInterface where Op: protocol::Mutation<En1997Snapshot, Diff = En1997Diff> + From<Self> {
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "change", entity: "footing-interface", kind: "change-footing-interface", record: "ChangeFootingInterface" };
    fn label(&self) -> semio_ui_locale::LocalizedLabel { semio_ui_locale::LocalizedLabel::native("Change footing interface evidence", "Nachweis der Sohlengrenzfläche ändern") }
    fn target(&self) -> Vec<String> { vec![self.id.clone()] }
}
impl<Op> protocol::ColdMutationKind<En1997Snapshot, Op> for ChangeFootingInterface where Op: protocol::ColdMutation<En1997Snapshot, ReferenceDiff = En1997Diff> + From<Self> {
    fn diff(&self, base: &En1997Snapshot) -> protocol::MutationOutcome<En1997Diff> {
        let Some(row) = base.footings.iter().find(|f| f.id == self.id) else { return protocol::MutationOutcome::error("mutation.target-missing", "Footing missing.", vec![self.id.clone()]); };
        if row.base_interface_friction_deg == self.friction_deg && row.base_interface_reference == self.reference { return protocol::MutationOutcome::empty().warning("mutation.no-op", "The interface evidence is unchanged."); }
        let patch = En1997FootingsPatch {
            base_interface_friction_deg: (row.base_interface_friction_deg != self.friction_deg).then_some(self.friction_deg).flatten(),
            clear_base_interface_friction_deg: (row.base_interface_friction_deg != self.friction_deg && self.friction_deg.is_none()).then_some(true),
            base_interface_reference: (row.base_interface_reference != self.reference).then(|| self.reference.clone()).flatten(),
            clear_base_interface_reference: (row.base_interface_reference != self.reference && self.reference.is_none()).then_some(true),
            ..Default::default()
        };
        protocol::MutationOutcome::new(En1997Diff { footings: Some(En1997FootingsRows::modification(&self.id, patch)), ..Default::default() })
    }
    fn inverse(&self, base: &En1997Snapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        Ok(base.footings.iter().find(|f| f.id == self.id).map(|row| vec![Op::from(Self { id: self.id.clone(), friction_deg: row.base_interface_friction_deg, reference: row.base_interface_reference.clone() })]).unwrap_or_default())
    }
}
