//! 🌉️ Explicitly replace or clear the extended thermal-bridge evidence.
use semio_s_artifact_norm_din18599_diff::{Din18599Diff, ThermalBridgeCorrectionPatch};
use semio_s_artifact_norm_din18599_model::{Din18599Snapshot, ThermalBridgeCorrectionEvidence};

#[derive(Clone, Debug, PartialEq, dsl::MutationLeaf, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[mutation_leaf(contract = ::protocol)]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
pub struct ChangeThermalBridgeCorrection {
    pub new_thermal_bridge_correction: Option<ThermalBridgeCorrectionEvidence>,
}

impl<Op> protocol::MutationKind<Din18599Snapshot, Op> for ChangeThermalBridgeCorrection where Op: protocol::Mutation<Din18599Snapshot, Diff = Din18599Diff> + From<Self> {
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "change", entity: "thermal-bridge-correction", kind: "change-thermal-bridge-correction", record: "ChangedThermalBridgeCorrection" };
    fn label(&self) -> semio_ui_locale::LocalizedLabel { semio_ui_locale::LocalizedLabel::native("Change thermal bridge correction evidence", "Nachweis der Wärmebrückenkorrektur ändern") }
}

impl<Op> protocol::ColdMutationKind<Din18599Snapshot, Op> for ChangeThermalBridgeCorrection where Op: protocol::ColdMutation<Din18599Snapshot, ReferenceDiff = Din18599Diff> + From<Self> {
    fn diff(&self, base: &Din18599Snapshot) -> protocol::MutationOutcome<Din18599Diff> {
        if self.new_thermal_bridge_correction == base.thermal_bridge_correction { return protocol::MutationOutcome::empty().warning("mutation.no-op", "thermal bridge evidence is unchanged"); }
        protocol::MutationOutcome::new(Din18599Diff { thermal_bridge_correction: Some(ThermalBridgeCorrectionPatch { value: self.new_thermal_bridge_correction.clone() }), ..Default::default() })
    }
    fn inverse(&self, base: &Din18599Snapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        Ok(vec![Op::from(Self { new_thermal_bridge_correction: base.thermal_bridge_correction.clone() })])
    }
}
