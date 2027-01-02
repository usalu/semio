//! 🌬️ Turns one inspector edit into an atomic whole-design event.

use semio_s_plugin_energy_engine_model as model;
use semio_s_artifact_energy_model_mutations as mutations;
use semio_s_artifact_energy_model_snapshot as snapshot;
use semio_s_artifact_energy_model_editor_interaction as editor_interaction;
use semio_s_artifact_energy_model_editor_commands::refusal;
use mutations::EnergyModelMutation;

use crate::{model::{AirCoolingCoilDesign, AirEconomizerDesign, AirHeatingCoilDesign, AirSystemDesign, AirTerminalDesign, EntityId, HeatSourceKind, SetpointManagerKind}, mutations::ConfigureAirSystem, snapshot::state::{EnergyModelView, StateAirSystemDesign}};
use semio_framework::Fault;

fn invalid() -> Fault {
    crate::refusal("energy.air-design.value", "Enter a valid value for this air system.", "Geben Sie einen gültigen Wert für dieses Lüftungssystem ein.")
}

fn number(value: &str) -> Result<f64, Fault> {
    value.trim().parse::<f64>().ok().filter(|value| value.is_finite()).ok_or_else(invalid)
}

fn entity(value: &str) -> Result<EntityId, Fault> {
    value.parse().map(EntityId).map_err(|_| invalid())
}

fn saved(row: &StateAirSystemDesign) -> AirSystemDesign {
    AirSystemDesign {
        id: row.id, air_loop_id: row.air_loop_id, availability_schedule_id: row.availability_schedule_id,
        setpoint_manager_id: row.setpoint_manager_id, minimum_supply_temperature_c: row.minimum_supply_temperature_c,
        maximum_supply_temperature_c: row.maximum_supply_temperature_c, fan_pressure_pa: row.fan_pressure_pa,
        fan_efficiency: row.fan_efficiency, heating: *row.heating.get(), cooling: *row.cooling.get(),
        economizer: *row.economizer.get(), heat_recovery_effectiveness: *row.heat_recovery_effectiveness.get(),
        terminals: row.terminals.get().clone(),
    }
}

fn zone_multiplier(view: &EnergyModelView<'_>, zone: EntityId) -> Result<f64, Fault> {
    view.zones.iter().find(|row| row.id == zone).map(|row| f64::from(row.multiplier)).filter(|value| *value > 0.0).ok_or_else(invalid)
}

fn terminals(view: &EnergyModelView<'_>, air_loop_id: EntityId, previous: &[AirTerminalDesign]) -> Result<Vec<AirTerminalDesign>, Fault> {
    let air_loop = view.air_loops.iter().find(|row| row.id == air_loop_id).ok_or_else(invalid)?;
    let zones = air_loop.terminal_zone_ids.get();
    let weight = zones.iter().try_fold(0.0, |sum, zone| Ok::<_, Fault>(sum + zone_multiplier(view, *zone)?))?;
    let flow = air_loop.design_supply_air_flow_m3_s / weight;
    if weight == 0.0 || !flow.is_finite() || flow <= 0.0 { return Err(invalid()); }
    Ok(zones.iter().map(|zone_id| AirTerminalDesign {
        zone_id: *zone_id,
        supply_flow_m3_s: flow,
        reheat: previous.iter().find(|row| row.zone_id == *zone_id).and_then(|row| row.reheat),
    }).collect())
}

fn initial(view: &EnergyModelView<'_>, air_loop_id: EntityId) -> Result<AirSystemDesign, Fault> {
    let missing = || crate::refusal("energy.air-design.prerequisites",
        "Set a positive loop supply flow and terminal zones, and add an availability schedule and usable setpoint manager.",
        "Legen Sie einen positiven Zuluftvolumenstrom und versorgte Zonen fest und fügen Sie einen Betriebszeitplan und einen nutzbaren Sollwertmanager hinzu.");
    let manager = view.setpoint_managers.iter().find(|row| !matches!(row.kind.get(), SetpointManagerKind::Scheduled) || row.schedule_id.get().is_some()).ok_or_else(missing)?;
    let availability_schedule_id = view.schedules.constants.iter().find(|row| row.value == 1.0)
        .or_else(|| view.schedules.constants.iter().find(|row| row.value > 0.0)).map(|row| row.id)
        .or_else(|| view.schedules.constants.iter().next().map(|row| row.id))
        .or(*manager.schedule_id.get())
        .or_else(|| view.schedules.annual.iter().next().map(|row| row.id))
        .or_else(|| view.schedules.weekly.iter().next().map(|row| row.id))
        .or_else(|| view.schedules.daily.iter().next().map(|row| row.id))
        .or_else(|| view.schedules.time_series.iter().next().map(|row| row.id))
        .ok_or_else(missing)?;
    let terminals = terminals(view, air_loop_id, &[]).map_err(|_| missing())?;
    let id = crate::editor_interaction::catalogue::next_entity_id(view).max(
        view.air_system_designs.iter().map(|row| row.id.0).max().unwrap_or(0).checked_add(1).ok_or_else(invalid)?
    );
    let economizer = view.outdoor_air_systems.iter().any(|row| row.air_loop_id == air_loop_id && row.economizer_enabled).then_some(AirEconomizerDesign::DifferentialDryBulb);
    Ok(AirSystemDesign {
        id: EntityId(id), air_loop_id, availability_schedule_id, setpoint_manager_id: manager.id,
        minimum_supply_temperature_c: 13.0, maximum_supply_temperature_c: 35.0, fan_pressure_pa: 600.0, fan_efficiency: 0.6,
        heating: None, cooling: None, economizer, heat_recovery_effectiveness: None, terminals,
    })
}

fn edit_heating(coil: &mut Option<AirHeatingCoilDesign>, field: &str, value: &str) -> Result<(), Fault> {
    if field == "source" {
        let (source, efficiency) = match value {
            "none" => { *coil = None; return Ok(()); }
            "electricity" => (HeatSourceKind::Electricity, 1.0),
            "naturalGas" => (HeatSourceKind::NaturalGas, 0.9),
            "heatPump" => (HeatSourceKind::HeatPump, 3.0),
            _ => return Err(invalid()),
        };
        if coil.is_some_and(|previous| previous.source == source) { return Ok(()); }
        *coil = Some(AirHeatingCoilDesign { source, efficiency, capacity_w: coil.map_or(5_000.0, |previous| previous.capacity_w) });
        return Ok(());
    }
    let coil = coil.as_mut().ok_or_else(invalid)?;
    match field {
        "capacity" => coil.capacity_w = number(value)?,
        "efficiency" => coil.efficiency = number(value)?,
        _ => return Err(invalid()),
    }
    Ok(())
}

fn balance_flow(view: &EnergyModelView<'_>, design: &mut AirSystemDesign, zone: EntityId, flow: f64) -> Result<(), Fault> {
    let air_loop = view.air_loops.iter().find(|row| row.id == design.air_loop_id).ok_or_else(invalid)?;
    let remaining = air_loop.design_supply_air_flow_m3_s - flow * zone_multiplier(view, zone)?;
    let current = design.terminals.iter().filter(|row| row.zone_id != zone).try_fold(0.0, |sum, row| {
        Ok::<_, Fault>(sum + row.supply_flow_m3_s * zone_multiplier(view, row.zone_id)?)
    })?;
    if !(flow > 0.0 && remaining > 0.0 && current > 0.0) { return Err(invalid()); }
    for row in &mut design.terminals {
        row.supply_flow_m3_s = if row.zone_id == zone { flow } else { row.supply_flow_m3_s * remaining / current };
    }
    Ok(())
}

fn edit(view: &EnergyModelView<'_>, design: &mut AirSystemDesign, field: &str, value: &str) -> Result<(), Fault> {
    match field {
        "availability" => design.availability_schedule_id.0 = entity(value.strip_prefix('s').unwrap_or(value))?.0,
        "setpoint" => design.setpoint_manager_id = entity(value)?,
        "minimum" => design.minimum_supply_temperature_c = number(value)?,
        "maximum" => design.maximum_supply_temperature_c = number(value)?,
        "pressure" => design.fan_pressure_pa = number(value)?,
        "efficiency" => design.fan_efficiency = number(value)?,
        "cooling" => match value {
            "true" if design.cooling.is_none() => design.cooling = Some(AirCoolingCoilDesign { capacity_w: 5_000.0, cop: 3.0, sensible_heat_ratio: 0.75 }),
            "true" => {}
            "false" => design.cooling = None,
            _ => return Err(invalid()),
        },
        "cooling.capacity" => design.cooling.as_mut().ok_or_else(invalid)?.capacity_w = number(value)?,
        "cooling.cop" => design.cooling.as_mut().ok_or_else(invalid)?.cop = number(value)?,
        "cooling.shr" => design.cooling.as_mut().ok_or_else(invalid)?.sensible_heat_ratio = number(value)?,
        "economizer" => design.economizer = match value {
            "none" => None,
            "dry-bulb" => Some(AirEconomizerDesign::DifferentialDryBulb),
            "enthalpy" => Some(AirEconomizerDesign::DifferentialEnthalpy),
            "fixed" if matches!(design.economizer, Some(AirEconomizerDesign::FixedDryBulb { .. })) => design.economizer,
            "fixed" => Some(AirEconomizerDesign::FixedDryBulb { lockout_c: 23.0 }),
            _ => return Err(invalid()),
        },
        "economizer.lockout" => design.economizer = Some(AirEconomizerDesign::FixedDryBulb { lockout_c: number(value)? }),
        "recovery" => {
            let value = number(value)?;
            design.heat_recovery_effectiveness = (value != 0.0).then_some(value);
        }
        "terminals.refresh" => design.terminals = terminals(view, design.air_loop_id, &design.terminals)?,
        field if field.starts_with("heating.") => edit_heating(&mut design.heating, &field["heating.".len()..], value)?,
        field if field.starts_with("terminal.") => {
            let (zone, component) = field["terminal.".len()..].split_once('.').ok_or_else(invalid)?;
            let zone = entity(zone)?;
            let terminal = design.terminals.iter().position(|row| row.zone_id == zone).ok_or_else(invalid)?;
            if component == "flow" { balance_flow(view, design, zone, number(value)?)?; }
            else {
                edit_heating(&mut design.terminals[terminal].reheat, component.strip_prefix("reheat.").ok_or_else(invalid)?, value)?;
            }
        }
        _ => return Err(invalid()),
    }
    design.validate_components().map_err(|_| invalid())
}

/// 💾️ Commits a single valid inspector change or removes the design without affecting the loop.
pub fn set(view: &EnergyModelView<'_>, target: &str, field: &str, value: &str) -> Result<Vec<EnergyModelMutation>, Fault> {
    let air_loop_id = entity(target)?;
    let current = view.air_system_designs.iter().find(|row| row.air_loop_id == air_loop_id);
    let design = match (field, current) {
        ("create", None) => Some(initial(view, air_loop_id)?),
        ("remove", Some(_)) => None,
        ("create" | "remove", _) => return Ok(Vec::new()),
        (field, Some(current)) => {
            let mut design = saved(current);
            edit(view, &mut design, field, value)?;
            Some(design)
        }
        (_, None) => return Err(invalid()),
    };
    Ok(vec![ConfigureAirSystem { air_loop_id, design, index: None }.into()])
}

#[cfg(test)]
#[test]
fn configuring_an_air_loop_preserves_its_inactive_components_and_total_flow() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let document = semio_framework_pack_json::from_json_str(include_str!("../../../🧪️tests/🧫️fixtures/🌬️central-air/🔣️.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let snapshot = crate::snapshot::EnergyModelSnapshot::from_document(document).unwrap();
    let view = snapshot.model.read();
    let target = fixture["target"].as_str().unwrap();
    let pressure = fixture["pressure"].as_str().unwrap();
    let show = |field, value| {
        let mut edits = set(&view, target, field, value).unwrap();
        assert_eq!(edits.len(), 1);
        match edits.pop().unwrap() {
            EnergyModelMutation::ConfigureAirSystem(edit) => edit.design,
            _ => panic!("the inspector edits the whole design"),
        }
    };
    let pressure_change = show("pressure", pressure).unwrap();
    assert_eq!(pressure_change.fan_pressure_pa, pressure.parse::<f64>().unwrap());
    let original = view.air_system_designs.iter().find(|row| row.air_loop_id == entity(target).unwrap()).unwrap();
    assert_eq!(pressure_change.heating, *original.heating.get());
    assert_eq!(pressure_change.cooling, *original.cooling.get());
    let terminal = fixture["terminal"].as_str().unwrap();
    let flow = fixture["flow"].as_str().unwrap();
    let changed = show(terminal, flow).unwrap();
    let expected = fixture["expectedFlows"].as_array().unwrap();
    assert_eq!(changed.terminals.len(), expected.len());
    for (row, want) in changed.terminals.iter().zip(expected) {
        assert!((row.supply_flow_m3_s - want.as_f64().unwrap()).abs() < 1e-12);
    }
    assert_eq!(changed.terminals[0].reheat, pressure_change.terminals[0].reheat);
    assert!(set(&view, target, terminal, fixture["excessFlow"].as_str().unwrap()).is_err());
    assert!(show("remove", "").is_none());
}
