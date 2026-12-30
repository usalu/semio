//! 🌬️ Atomic whole-design authoring with an explicit position for exact restoration.
use crate::model::{AirSystemDesign, EntityId, Model};
use semio_framework_value_derive::{FromValue as FromValueDerive, ToValue as ToValueDerive};

#[path = "🌱️native-birth/🦀️.rs"]
pub mod native_birth;
#[path = "🧳️native/🦀️.rs"]
mod native;
#[path = "🔺️diff/🦀️.rs"]
mod diff;
#[path = "↩️inverse/🦀️.rs"]
mod inverse;
pub use semio_s_artifact_energy_model_native_mutations::row::air_design::validation as native_validation;

/// 🌬️ Replaces or removes one air loop's design as one semantic operation.
#[derive(Clone, Debug, PartialEq, ToValueDerive, FromValueDerive, semio_framework_value::NativeReceive, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_dsl_record_derive::DslRecord, dsl::MutationLeaf)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase")]
#[dsl(keyword = "configure-air-system")]
pub struct ConfigureAirSystem {
    pub air_loop_id: EntityId,
    pub design: Option<AirSystemDesign>,
    pub index: Option<u32>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{AirTerminalDesign, ModelAirLoop, SetpointManager, SetpointManagerKind, Zone};
    use semio_s_plugin_energy_engine_schedule::{ConstantSchedule, ScheduleId};

    fn model() -> Model {
        let mut model = Model::default();
        model.zones.push(Zone { id: EntityId(1), name: "Zone".into(), volume_m3: 50.0, multiplier: 1, conditioned: true, part_of_total_floor_area: true });
        model.schedules.constants.push(ConstantSchedule { id: ScheduleId(1), value: 1.0 });
        model.setpoint_managers.push(SetpointManager { id: EntityId(42), name: "Supply".into(), kind: SetpointManagerKind::Scheduled, schedule_id: Some(ScheduleId(1)) });
        for id in 1..=3 { model.air_loops.push(ModelAirLoop { id: EntityId(id), name: format!("Loop {id}"), supply_node_id: id, return_node_id: id + 3, design_supply_air_flow_m3_s: 0.5, terminal_zone_ids: vec![EntityId(1)] }); }
        model
    }
    fn design(loop_id: u32) -> AirSystemDesign {
        AirSystemDesign { id: EntityId(loop_id + 100), air_loop_id: EntityId(loop_id), availability_schedule_id: ScheduleId(1), setpoint_manager_id: EntityId(42), minimum_supply_temperature_c: 13.0, maximum_supply_temperature_c: 35.0, fan_pressure_pa: 600.0, fan_efficiency: 0.6, heating: None, cooling: None, economizer: None, heat_recovery_effectiveness: None, terminals: vec![AirTerminalDesign { zone_id: EntityId(1), supply_flow_m3_s: 0.5, reheat: None }] }
    }
    fn roundtrip(base: &Model, event: ConfigureAirSystem) {
        let change = event.prepare(base).unwrap().unwrap();
        let mut after = base.clone(); after.air_system_designs = change.designs;
        let inverse = change.inverse.prepare(&after).unwrap().unwrap();
        assert_eq!(inverse.designs, base.air_system_designs);
    }
    #[test]
    fn configure_create_replace_remove_and_inverse_preserve_order() {
        let mut base = model(); base.air_system_designs = vec![design(1), design(2), design(3)];
        roundtrip(&base, ConfigureAirSystem { air_loop_id: EntityId(2), design: None, index: None });
        let mut changed = design(2); changed.fan_pressure_pa = 800.0;
        roundtrip(&base, ConfigureAirSystem { air_loop_id: EntityId(2), design: Some(changed), index: None });
        base.air_system_designs.remove(1);
        roundtrip(&base, ConfigureAirSystem { air_loop_id: EntityId(2), design: Some(design(2)), index: Some(1) });
        base.air_system_designs[0].fan_pressure_pa = 0.0;
        let mut signed_zero = base.air_system_designs[0].clone(); signed_zero.fan_pressure_pa = -0.0;
        let signed_event = ConfigureAirSystem { air_loop_id: EntityId(1), design: Some(signed_zero), index: None };
        assert!(signed_event.prepare(&base).unwrap().is_some());
        let mut wrong = design(2); wrong.terminals[0].supply_flow_m3_s = 0.0;
        assert!(ConfigureAirSystem { air_loop_id: EntityId(2), design: Some(wrong), index: None }.prepare(&base).is_err());
        assert!(ConfigureAirSystem { air_loop_id: EntityId(2), design: Some(design(1)), index: None }.prepare(&base).is_err());
    }

    #[test]
    fn configure_payload_round_trips_its_nested_dsl_record() {
        use crate::model::{AirEconomizerDesign, AirHeatingCoilDesign, HeatSourceKind};
        use semio_framework_dsl_record::DslField;
        let mut row = design(1);
        row.heating = Some(AirHeatingCoilDesign { source: HeatSourceKind::NaturalGas, efficiency: 0.9, capacity_w: 20000.0 });
        row.economizer = Some(AirEconomizerDesign::FixedDryBulb { lockout_c: 19.0 });
        row.terminals[0].reheat = Some(AirHeatingCoilDesign { source: HeatSourceKind::Electricity, efficiency: 1.0, capacity_w: 1500.0 });
        for event in [ConfigureAirSystem { air_loop_id: EntityId(1), design: Some(row), index: Some(0) }, ConfigureAirSystem { air_loop_id: EntityId(1), design: None, index: None }] {
            let wire = DslField::to_value(&event);
            assert_eq!(<ConfigureAirSystem as DslField>::from_value(&wire).unwrap(), event);
        }
    }

    #[test]
    fn bounded_native_design_validation_matches_cold_reference() {
        use semio_framework_value::retained_clone::RetainedCloneGrant;
        let model = model();
        for case in 0..9 {
            let mut model = model.clone();
            let mut design = design(1);
            match case {
                1 => design.fan_efficiency = 0.0,
                2 => design.terminals[0].supply_flow_m3_s = 0.1,
                3 => design.availability_schedule_id = ScheduleId(99),
                4 => design.terminals[0].zone_id = EntityId(99),
                5 => design.terminals[0].reheat = Some(crate::model::AirHeatingCoilDesign { source: crate::model::HeatSourceKind::NaturalGas, efficiency: 1.2, capacity_w: 1000.0 }),
                6 => design.heat_recovery_effectiveness = Some(0.5),
                7 => design.economizer = Some(crate::model::AirEconomizerDesign::DifferentialEnthalpy),
                8 => model.air_loops[0].terminal_zone_ids.push(EntityId(2)),
                _ => {}
            }
            let native = crate::snapshot::original::EnergyModelSnapshot::from_model(&model).unwrap();
            let expected = design.validate(&model);
            let view = native.model.read();
            let mut validator = super::native_validation::AirDesignValidation::default();
            let mut actual = Err("test-timeout");
            for _ in 0..10000 {
                let demand = validator.demand(&view).unwrap();
                let denied = RetainedCloneGrant { maximum_items: 0, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth };
                assert_eq!(validator.step(&design, &view, denied, u64::MAX).unwrap().1, Default::default());
                let grant = RetainedCloneGrant { maximum_items: 1, ..denied };
                assert_eq!(validator.step(&design, &view, grant, 0).unwrap().1, Default::default());
                match validator.step(&design, &view, grant, u64::MAX) { Ok((true, _)) => { actual = Ok(()); break; }, Ok((false, _)) => {}, Err(code) => { actual = Err(code); break; } }
            }
            assert_eq!(actual, expected);
        }
    }

    #[test]
    fn design_equality_observes_one_terminal_per_admitted_turn() {
        use semio_framework_value::retained_clone::RetainedCloneGrant;
        let mut left = design(1); left.terminals = vec![left.terminals[0]; 1000];
        let mut right = left.clone();
        let mut equality = super::native_validation::AirDesignEquality::default();
        let demand = equality.demand();
        let denied = RetainedCloneGrant { maximum_items: 0, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth };
        assert_eq!(equality.step(&left, &right, denied, 32), Default::default());
        let grant = RetainedCloneGrant { maximum_items: 1, ..denied };
        for _ in 0..1001 { equality.step(&left, &right, grant, 32); }
        assert_eq!(equality.result(), None);
        equality.step(&left, &right, grant, 32);
        assert_eq!(equality.result(), Some(true));
        right.terminals[999].supply_flow_m3_s = 0.1;
        let mut equality = super::native_validation::AirDesignEquality::default();
        for _ in 0..1001 { equality.step(&left, &right, grant, 32); }
        assert_eq!(equality.result(), Some(false));
    }
}

/// ↩️ A prepared replacement and the exact operation that restores its original position.
pub struct AirSystemDesignChange {
    pub designs: Vec<AirSystemDesign>,
    pub inverse: ConfigureAirSystem,
}

impl ConfigureAirSystem {
    /// 📏️ Checks source and proposed references before preparing a reversible cold change.
    pub fn prepare(&self, model: &Model) -> Result<Option<AirSystemDesignChange>, &'static str> {
        if !model.air_loops.iter().any(|row| row.id == self.air_loop_id) { return Err("air-design-missing-loop"); }
        let mut matches = model.air_system_designs.iter().enumerate().filter(|(_, row)| row.air_loop_id == self.air_loop_id);
        let previous = matches.next();
        if matches.next().is_some() { return Err("air-design-duplicate-loop"); }
        if let Some((_, row)) = previous {
            if model.air_system_designs.iter().any(|other| other.air_loop_id != self.air_loop_id && other.id == row.id) { return Err("air-design-duplicate-id"); }
            row.validate(model)?;
        }
        if let Some(row) = &self.design {
            if row.air_loop_id != self.air_loop_id { return Err("air-design-loop"); }
            if model.air_system_designs.iter().any(|other| other.air_loop_id != self.air_loop_id && other.id == row.id) { return Err("air-design-duplicate-id"); }
            row.validate(model)?;
        }
        if match (previous.map(|(_, row)| row), self.design.as_ref()) { (None, None) => true, (Some(old), Some(new)) => old.same_bits(new), _ => false } { return Ok(None); }
        let rank = previous.map(|(rank, _)| rank).or_else(|| self.index.map(|index| index as usize)).unwrap_or(model.air_system_designs.len());
        if rank > model.air_system_designs.len() { return Err("air-design-position"); }
        let inverse_rank = previous.map(|(rank, _)| u32::try_from(rank).map_err(|_| "air-design-position")).transpose()?;
        let inverse = Self { air_loop_id: self.air_loop_id, design: previous.map(|(_, row)| row.clone()), index: inverse_rank };
        let mut designs = model.air_system_designs.clone();
        if previous.is_some() { designs.remove(rank); }
        if let Some(row) = &self.design { designs.insert(rank, row.clone()); }
        Ok(Some(AirSystemDesignChange { designs, inverse }))
    }
}

impl<Op> protocol::MutationKind<crate::snapshot::reference::EnergyModelSnapshot, Op> for ConfigureAirSystem
where Op: protocol::Mutation<crate::snapshot::reference::EnergyModelSnapshot, Diff = crate::diff::ReferenceEnergyModelDiff> + From<ConfigureAirSystem> {
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "configure", entity: "air-system", kind: "configure-air-system", record: "ConfiguredAirSystem" };
    fn label(&self) -> semio_ui_locale::LocalizedLabel { semio_ui_locale::LocalizedLabel::native("Configure central air system", "Zentrales Lüftungssystem konfigurieren") }
    fn target(&self) -> Vec<String> { vec![self.air_loop_id.0.to_string()] }
}
impl<Op> protocol::ColdMutationKind<crate::snapshot::reference::EnergyModelSnapshot, Op> for ConfigureAirSystem
where Op: protocol::ColdMutation<crate::snapshot::reference::EnergyModelSnapshot, ReferenceDiff = crate::diff::ReferenceEnergyModelDiff> + From<ConfigureAirSystem> {
    fn diff(&self, base: &crate::snapshot::reference::EnergyModelSnapshot) -> protocol::MutationOutcome<crate::diff::ReferenceEnergyModelDiff> { self.reference_diff(base) }
    fn inverse(&self, base: &crate::snapshot::reference::EnergyModelSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> { Ok(self.reference_inverse(base).map(Into::into).into_iter().collect()) }
}
