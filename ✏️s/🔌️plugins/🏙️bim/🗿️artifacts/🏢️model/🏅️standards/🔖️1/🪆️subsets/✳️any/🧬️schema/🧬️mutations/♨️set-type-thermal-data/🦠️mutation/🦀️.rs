//! ♨️ `set-type-thermal-data` payload. Sparsely sets the thermal data of a window type (U-value of the whole window, g-value and visible transmittance of the glazing, frame fraction), of a curtain wall type (the same four for the whole facade) or of a door type (U-value); an assigned null clears a field. The envelope U-values and solar gains are inferred from them.

use semio_s_artifact_bim_model_diff::standards::v1::subsets::any::schema::diff::ModelDiff;
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot;
use protocol::{MutationKind, SemanticDescriptor};
use semio_s_artifact_bim_model_authored::standards::v1::subsets::any::schema::diff::algebra::Assigned;
use semio_s_artifact_bim_model_tests_2::standards::v1::subsets::any::schema::diff::patches::library::{CurtainWallTypePatch, DoorTypePatch, WindowTypePatch};

#[derive(semio_framework_value::RetireOwned, Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, dsl::MutationLeaf, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
pub struct SetTypeThermalData {
    pub id: String,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub u_value: Option<Assigned<Option<f64>>>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub g_value: Option<Assigned<Option<f64>>>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub visible_transmittance: Option<Assigned<Option<f64>>>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub frame_fraction: Option<Assigned<Option<f64>>>,
}

impl SetTypeThermalData {
    /// 🩹 The sparse window type patch this payload names: every provided field, restated values included.
    pub fn window_patch(&self) -> WindowTypePatch {
        WindowTypePatch { u_value: self.u_value.clone(), g_value: self.g_value.clone(), visible_transmittance: self.visible_transmittance.clone(), frame_fraction: self.frame_fraction.clone(), ..Default::default() }
    }

    /// 🩹 The sparse curtain wall type patch this payload names: every provided field, restated values included.
    pub fn curtain_patch(&self) -> CurtainWallTypePatch {
        CurtainWallTypePatch { u_value: self.u_value.clone(), g_value: self.g_value.clone(), visible_transmittance: self.visible_transmittance.clone(), frame_fraction: self.frame_fraction.clone(), ..Default::default() }
    }

    /// 🩹 The sparse door type patch this payload names: the U-value, when provided.
    pub fn door_patch(&self) -> DoorTypePatch {
        DoorTypePatch { u_value: self.u_value.clone(), ..Default::default() }
    }
}

impl<Op> MutationKind<ModelSnapshot, Op> for SetTypeThermalData
where
    Op: protocol::Mutation<ModelSnapshot, Diff = ModelDiff> + From<SetTypeThermalData>,
{
    const SEMANTICS: SemanticDescriptor = SemanticDescriptor { verb: "set", entity: "type-thermal-data", kind: "set-type-thermal-data", record: "SetTypeThermalData" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native(&format!("Set thermal data of type \"{}\"", self.id), &format!("Thermische Daten des Typs \"{}\" setzen", self.id))
    }
    fn target(&self) -> Vec<String> {
        vec![self.id.clone()]
    }
}

impl<Op> protocol::ColdMutationKind<ModelSnapshot, Op> for SetTypeThermalData
where
    Op: protocol::ColdMutation<ModelSnapshot, ReferenceDiff = ModelDiff> + From<SetTypeThermalData>,
{
    fn diff(&self, base: &ModelSnapshot) -> protocol::MutationOutcome<ModelDiff> {
        crate::standards::v1::subsets::any::schema::mutations::set_type_thermal_data::diff::diff(self, base)
    }
    fn inverse(&self, base: &ModelSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        Ok(crate::standards::v1::subsets::any::schema::mutations::set_type_thermal_data::inverse::inverse(self, base))
    }
}
