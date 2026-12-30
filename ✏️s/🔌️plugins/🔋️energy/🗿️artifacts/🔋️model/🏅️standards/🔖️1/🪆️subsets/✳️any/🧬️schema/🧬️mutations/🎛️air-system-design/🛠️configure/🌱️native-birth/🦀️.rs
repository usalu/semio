//! 🌱️ Bounded original row construction and exact reverse reconstruction for an air design.
use crate::{model::{AirCoolingCoilDesign, AirEconomizerDesign, AirHeatingCoilDesign, AirSystemDesign, AirTerminalDesign}, snapshot::{original::EnergyModelSnapshot, state::{ModelSystemState, StateAirSystemDesign}}};
use semio_framework_value::{retained_clone::RetainedCloneRef, ValueError};
use semio_framework_value_persistent::list::persistent::PersistentList;
use semio_s_artifact_energy_model_native_mutations::row::{DirectBranchOutput,RowBranchPath};
use semio_s_artifact_energy_model_native_mutations_lifecycle::construction::{OwnedRowField, RowBirthSpec, RowFieldSource, RowFieldsPair, RowFieldsPreparation, RowRecreation, SealedRowField};

/// 🧭️ Searches authored designs by their loop while checking the new design identity.
pub struct AirDesignPath;
impl RowBranchPath for AirDesignPath {
    type Row = StateAirSystemDesign;
    type Branch = ModelSystemState;
    type Output = DirectBranchOutput<Self::Branch>;
    fn rows(original: RetainedCloneRef<'_, EnergyModelSnapshot>) -> RetainedCloneRef<'_, PersistentList<Self::Row>> { original.project(0, |snapshot| &snapshot.model.systems.get().air_system_designs) }
    fn branch(original: RetainedCloneRef<'_, EnergyModelSnapshot>) -> RetainedCloneRef<'_, Self::Branch> { original.project(1, |snapshot| snapshot.model.systems.get()) }
    fn rows_mut(branch: &mut Self::Branch) -> &mut PersistentList<Self::Row> { &mut branch.air_system_designs }
    fn output() -> Self::Output { DirectBranchOutput::new(|branch| { let mut diff = crate::diff::original::EnergyModelDiff::default(); diff.model.systems = Some(branch); diff }) }
}
impl semio_s_artifact_energy_model_native_mutations::row::AirDesignScanPath for AirDesignPath {
    type Payload = super::ConfigureAirSystem;
    fn air_loop_id(payload: &Self::Payload) -> u32 { payload.air_loop_id.0 }
    fn design_id(payload: &Self::Payload) -> Option<u32> { payload.design.as_ref().map(|design| design.id.0) }
    fn index(payload: &Self::Payload) -> Option<usize> { payload.index.map(|index| index as usize) }
}
impl semio_s_artifact_energy_model_native_mutations_lifecycle::air_design::AirDesignValidationPath for AirDesignPath {
    type Payload = super::ConfigureAirSystem;
    fn design(payload: &Self::Payload) -> Option<&AirSystemDesign> { payload.design.as_ref() }
    fn valid_target(payload: &Self::Payload) -> bool { payload.design.as_ref().is_none_or(|design| design.air_loop_id == payload.air_loop_id) }
}
impl semio_s_artifact_energy_model_native_mutations_lifecycle::air_design::AtomicAirDesignPath for AirDesignPath {
    type Birth = ConfigureBirth;
    type Recreation = ConfigureRecreation;
    fn loop_key(payload: RetainedCloneRef<'_, super::ConfigureAirSystem>) -> RetainedCloneRef<'_, u32> { payload.project(0, |event| &event.air_loop_id.0) }
}

macro_rules! authored_field {
    ($name:ident, $field:ident, $ty:ty, $rank:expr) => {
        pub struct $name;
        impl RowFieldSource for $name {
            type Payload = AirSystemDesign;
            type Value = $ty;
            fn field(payload: RetainedCloneRef<'_, Self::Payload>) -> RetainedCloneRef<'_, Self::Value> { payload.project($rank, |row| &row.$field) }
        }
    };
}
authored_field!(Heating, heating, Option<AirHeatingCoilDesign>, 0);
authored_field!(Cooling, cooling, Option<AirCoolingCoilDesign>, 1);
authored_field!(Economizer, economizer, Option<AirEconomizerDesign>, 2);
authored_field!(Recovery, heat_recovery_effectiveness, Option<f64>, 3);
authored_field!(Terminals, terminals, Vec<AirTerminalDesign>, 4);

type Fields = RowFieldsPair<AirSystemDesign, SealedRowField<Heating>, RowFieldsPair<AirSystemDesign, SealedRowField<Cooling>, RowFieldsPair<AirSystemDesign, SealedRowField<Economizer>, RowFieldsPair<AirSystemDesign, SealedRowField<Recovery>, SealedRowField<Terminals>>>>>;

/// 🌱️ Admits every authored component separately before sealing the original state row.
pub struct AirDesignBirth;
impl RowBirthSpec for AirDesignBirth {
    type Payload = AirSystemDesign;
    type Row = StateAirSystemDesign;
    type Context = ();
    type Fields = Fields;
    fn validate_source(payload: &Self::Payload) -> Result<(), ValueError> { payload.validate_components().map_err(|code| ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, code)) }
    fn finish(payload: RetainedCloneRef<'_, Self::Payload>, (heating, (cooling, (economizer, (heat_recovery_effectiveness, terminals)))): <Self::Fields as RowFieldsPreparation<Self::Payload>>::Fields, _: ()) -> Result<Self::Row, ValueError> {
        let row = payload.get();
        Ok(StateAirSystemDesign { id: row.id, air_loop_id: row.air_loop_id, availability_schedule_id: row.availability_schedule_id, setpoint_manager_id: row.setpoint_manager_id, minimum_supply_temperature_c: row.minimum_supply_temperature_c, maximum_supply_temperature_c: row.maximum_supply_temperature_c, fan_pressure_pa: row.fan_pressure_pa, fan_efficiency: row.fan_efficiency, heating, cooling, economizer, heat_recovery_effectiveness, terminals })
    }
}

/// 🎯️ The terminal authority is copied incrementally for an exact inverse.
pub struct OriginalTerminals;
impl RowFieldSource for OriginalTerminals {
    type Payload = StateAirSystemDesign;
    type Value = Vec<AirTerminalDesign>;
    fn field(payload: RetainedCloneRef<'_, Self::Payload>) -> RetainedCloneRef<'_, Self::Value> { payload.project(0, |row| row.terminals.get()) }
}

/// ↩️ Reconstructs every old component and terminal from the original immutable row.
pub struct AirDesignRecreation;
impl RowBirthSpec for AirDesignRecreation {
    type Payload = StateAirSystemDesign;
    type Row = AirSystemDesign;
    type Context = ();
    type Fields = OwnedRowField<OriginalTerminals>;
    fn finish(payload: RetainedCloneRef<'_, Self::Payload>, terminals: Vec<AirTerminalDesign>, _: ()) -> Result<Self::Row, ValueError> {
        let row = payload.get();
        Ok(AirSystemDesign { id: row.id, air_loop_id: row.air_loop_id, availability_schedule_id: row.availability_schedule_id, setpoint_manager_id: row.setpoint_manager_id, minimum_supply_temperature_c: row.minimum_supply_temperature_c, maximum_supply_temperature_c: row.maximum_supply_temperature_c, fan_pressure_pa: row.fan_pressure_pa, fan_efficiency: row.fan_efficiency, heating: *row.heating.get(), cooling: *row.cooling.get(), economizer: *row.economizer.get(), heat_recovery_effectiveness: *row.heat_recovery_effectiveness.get(), terminals })
    }
}

macro_rules! event_field {
    ($name:ident, $field:ident, $ty:ty, $rank:expr) => {
        pub struct $name;
        impl RowFieldSource for $name {
            type Payload = super::ConfigureAirSystem;
            type Value = $ty;
            fn field(payload: RetainedCloneRef<'_, Self::Payload>) -> RetainedCloneRef<'_, Self::Value> { payload.project($rank, |event| &event.design.as_ref().expect("validated design").$field) }
        }
    };
}
event_field!(EventHeating, heating, Option<AirHeatingCoilDesign>, 0);
event_field!(EventCooling, cooling, Option<AirCoolingCoilDesign>, 1);
event_field!(EventEconomizer, economizer, Option<AirEconomizerDesign>, 2);
event_field!(EventRecovery, heat_recovery_effectiveness, Option<f64>, 3);
event_field!(EventTerminals, terminals, Vec<AirTerminalDesign>, 4);
type EventFields = RowFieldsPair<super::ConfigureAirSystem, SealedRowField<EventHeating>, RowFieldsPair<super::ConfigureAirSystem, SealedRowField<EventCooling>, RowFieldsPair<super::ConfigureAirSystem, SealedRowField<EventEconomizer>, RowFieldsPair<super::ConfigureAirSystem, SealedRowField<EventRecovery>, SealedRowField<EventTerminals>>>>>;

/// 🌱️ A configure event prepares its nested design through the same bounded component owners.
pub struct ConfigureBirth;
impl RowBirthSpec for ConfigureBirth {
    type Payload = super::ConfigureAirSystem;
    type Row = StateAirSystemDesign;
    type Context = ();
    type Fields = EventFields;
    fn validate_source(payload: &Self::Payload) -> Result<(), ValueError> {
        let design = payload.design.as_ref().ok_or_else(|| ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, "Air design is absent"))?;
        if design.air_loop_id != payload.air_loop_id { return Err(ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, "Air design loop differs")); }
        design.validate_components().map_err(|code| ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, code))
    }
    fn finish(payload: RetainedCloneRef<'_, Self::Payload>, (heating, (cooling, (economizer, (heat_recovery_effectiveness, terminals)))): <Self::Fields as RowFieldsPreparation<Self::Payload>>::Fields, _: ()) -> Result<Self::Row, ValueError> {
        let row = payload.get().design.as_ref().ok_or_else(|| ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, "Air design is absent"))?;
        Ok(StateAirSystemDesign { id: row.id, air_loop_id: row.air_loop_id, availability_schedule_id: row.availability_schedule_id, setpoint_manager_id: row.setpoint_manager_id, minimum_supply_temperature_c: row.minimum_supply_temperature_c, maximum_supply_temperature_c: row.maximum_supply_temperature_c, fan_pressure_pa: row.fan_pressure_pa, fan_efficiency: row.fan_efficiency, heating, cooling, economizer, heat_recovery_effectiveness, terminals })
    }
}

/// ↩️ An inverse event retains the complete old design and its original insertion rank.
pub struct ConfigureRecreation;
impl RowBirthSpec for ConfigureRecreation {
    type Payload = StateAirSystemDesign;
    type Row = super::ConfigureAirSystem;
    type Context = usize;
    type Fields = OwnedRowField<OriginalTerminals>;
    fn validate_context(rank: usize) -> Result<(), ValueError> { u32::try_from(rank).map(|_| ()).map_err(|_| ValueError::new(semio_framework_value::ValueRefusalKind::OwnershipLimit, "Air design rank exceeds unsigned32")) }
    fn finish(payload: RetainedCloneRef<'_, Self::Payload>, terminals: Vec<AirTerminalDesign>, rank: usize) -> Result<Self::Row, ValueError> {
        let row = payload.get();
        let design = AirSystemDesign { id: row.id, air_loop_id: row.air_loop_id, availability_schedule_id: row.availability_schedule_id, setpoint_manager_id: row.setpoint_manager_id, minimum_supply_temperature_c: row.minimum_supply_temperature_c, maximum_supply_temperature_c: row.maximum_supply_temperature_c, fan_pressure_pa: row.fan_pressure_pa, fan_efficiency: row.fan_efficiency, heating: *row.heating.get(), cooling: *row.cooling.get(), economizer: *row.economizer.get(), heat_recovery_effectiveness: *row.heat_recovery_effectiveness.get(), terminals };
        Ok(super::ConfigureAirSystem { air_loop_id: row.air_loop_id, design: Some(design), index: Some(u32::try_from(rank).map_err(|_| ValueError::new(semio_framework_value::ValueRefusalKind::OwnershipLimit, "Air design rank exceeds unsigned32"))?) })
    }
}
impl RowRecreation for super::ConfigureAirSystem { type Spec = ConfigureRecreation; }
