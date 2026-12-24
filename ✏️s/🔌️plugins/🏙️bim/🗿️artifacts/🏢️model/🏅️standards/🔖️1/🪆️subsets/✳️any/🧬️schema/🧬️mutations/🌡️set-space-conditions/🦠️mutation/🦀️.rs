//! 🌡️ `set-space-conditions` payload. Sparsely sets the thermal conditions of a space (occupancy type and density, heating and cooling set points, ventilation, air change rate, lighting and equipment power density, schedule profile); the first use creates the record of the space, an assigned null clears a field. The envelope, the areas and the U-values are inferred.

use semio_s_artifact_bim_model_diff::standards::v1::subsets::any::schema::diff::ModelDiff;
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot;
use protocol::{MutationKind, SemanticDescriptor};
use semio_s_artifact_bim_model_authored::standards::v1::subsets::any::schema::diff::algebra::Assigned;
use semio_s_artifact_bim_model_tests_2::standards::v1::subsets::any::schema::diff::patches::library::SpaceConditionsPatch;

#[derive(semio_framework_value::RetireOwned, Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, dsl::MutationLeaf, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
pub struct SetSpaceConditions {
    pub id: String,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub occupancy: Option<Assigned<Option<String>>>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub occupancy_density: Option<Assigned<Option<f64>>>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub heating_setpoint: Option<Assigned<Option<f64>>>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub cooling_setpoint: Option<Assigned<Option<f64>>>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub ventilation_rate: Option<Assigned<Option<f64>>>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub air_change_rate: Option<Assigned<Option<f64>>>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub lighting_power_density: Option<Assigned<Option<f64>>>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub equipment_power_density: Option<Assigned<Option<f64>>>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub schedule: Option<Assigned<Option<String>>>,
}

impl SetSpaceConditions {
    /// 🌡️ The payload that states every field of `record` (an unstated field as an assigned null): applied to a space without conditions it recreates the record exactly.
    pub fn stating(id: &str, record: &semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::SpaceConditions) -> Self {
        Self {
            id: id.to_string(),
            occupancy: Some(Assigned::new(record.occupancy.clone())),
            occupancy_density: Some(Assigned::new(record.occupancy_density.clone())),
            heating_setpoint: Some(Assigned::new(record.heating_setpoint.clone())),
            cooling_setpoint: Some(Assigned::new(record.cooling_setpoint.clone())),
            ventilation_rate: Some(Assigned::new(record.ventilation_rate.clone())),
            air_change_rate: Some(Assigned::new(record.air_change_rate.clone())),
            lighting_power_density: Some(Assigned::new(record.lighting_power_density.clone())),
            equipment_power_density: Some(Assigned::new(record.equipment_power_density.clone())),
            schedule: Some(Assigned::new(record.schedule.clone())),
        }
    }
}

impl SetSpaceConditions {
    /// 🩹 The sparse entity patch this payload names: every provided field, restated values included.
    pub fn patch(&self) -> SpaceConditionsPatch {
        SpaceConditionsPatch { occupancy: self.occupancy.clone(), occupancy_density: self.occupancy_density.clone(), heating_setpoint: self.heating_setpoint.clone(), cooling_setpoint: self.cooling_setpoint.clone(), ventilation_rate: self.ventilation_rate.clone(), air_change_rate: self.air_change_rate.clone(), lighting_power_density: self.lighting_power_density.clone(), equipment_power_density: self.equipment_power_density.clone(), schedule: self.schedule.clone() }
    }

    /// 🧩 The payload that provides exactly the fields `patch` names.
    pub fn from_patch(id: String, patch: SpaceConditionsPatch) -> Self {
        Self { id, occupancy: patch.occupancy, occupancy_density: patch.occupancy_density, heating_setpoint: patch.heating_setpoint, cooling_setpoint: patch.cooling_setpoint, ventilation_rate: patch.ventilation_rate, air_change_rate: patch.air_change_rate, lighting_power_density: patch.lighting_power_density, equipment_power_density: patch.equipment_power_density, schedule: patch.schedule }
    }
}

impl<Op> MutationKind<ModelSnapshot, Op> for SetSpaceConditions
where
    Op: protocol::Mutation<ModelSnapshot, Diff = ModelDiff> + From<SetSpaceConditions> + From<crate::standards::v1::subsets::any::schema::mutations::remove_space_conditions::RemoveSpaceConditions>,
{
    const SEMANTICS: SemanticDescriptor = SemanticDescriptor { verb: "set", entity: "space-conditions", kind: "set-space-conditions", record: "SetSpaceConditions" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native(&format!("Set conditions of space \"{}\"", self.id), &format!("Bedingungen des Raums \"{}\" setzen", self.id))
    }
    fn target(&self) -> Vec<String> {
        vec![self.id.clone()]
    }
}

impl<Op> protocol::ColdMutationKind<ModelSnapshot, Op> for SetSpaceConditions
where
    Op: protocol::ColdMutation<ModelSnapshot, ReferenceDiff = ModelDiff> + From<SetSpaceConditions> + From<crate::standards::v1::subsets::any::schema::mutations::remove_space_conditions::RemoveSpaceConditions>,
{
    fn diff(&self, base: &ModelSnapshot) -> protocol::MutationOutcome<ModelDiff> {
        crate::standards::v1::subsets::any::schema::mutations::set_space_conditions::diff::diff(self, base)
    }
    fn inverse(&self, base: &ModelSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        Ok(crate::standards::v1::subsets::any::schema::mutations::set_space_conditions::inverse::inverse(self, base))
    }
}
