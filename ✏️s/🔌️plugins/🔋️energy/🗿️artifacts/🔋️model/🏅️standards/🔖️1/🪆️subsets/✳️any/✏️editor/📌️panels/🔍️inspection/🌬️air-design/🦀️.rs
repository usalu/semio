//! 🌬️ Editable central-air controls for the selected loop.

use super::*;
use crate::{editor_commands::SET_ENTITY_FIELD_ACTION_ID as ACTION, editor_interaction::catalogue, model::{AirEconomizerDesign, AirHeatingCoilDesign, AirTerminalDesign, HeatSourceKind}, snapshot::state::{EnergyModelView, StateAirSystemDesign}};

pub(super) fn button(field: &str, label: &str, id: &str) -> UiAssemblyResult<BuiltNode> {
    let field_name = format!("air-design:{field}");
    let mut args = UiMapBuilder::try_new().ok_or_else(|| ui_error("ui.value.map"))?;
    for (key, value) in [("field", field_name.as_str()), ("target", id), ("value", "")] {
        args.push(key.into(), ui_value_text(value)?).map_err(|_| ui_error("ui.value.map.entry"))?;
    }
    let action = energy_model_action(ACTION, Some(UiValue::Map(args.finish())))?;
    action_button(&format!("{ROOT}.air-design.edit.{field}"), label, action)
}

fn measure(field: &str, label: &str, dimension: Dimension, value: f64, step: f64, id: &str, system: UnitSystem) -> UiAssemblyResult<BuiltNode> {
    units::number_row(&format!("air-design.edit.{field}"), label, dimension, value, step, Trigger::Commit,
        units::Target { system, action: ACTION, field: &format!("air-design:{field}"), id: Some(id) })
}

fn scalar(field: &str, label: &str, value: f64, step: f64, id: &str) -> UiAssemblyResult<BuiltNode> {
    let row_id = format!("{ROOT}.air-design.edit.{field}");
    let input = ui::input(InputKind::Number).value(ui_text(value.to_string())?).step(step).commit(ui_text("blur")?);
    let input = ui_id(input, format!("{row_id}.input"))?;
    let input = ui_build(bind_on(input, Trigger::Commit, ACTION, &format!("air-design:{field}"), id)?)?;
    control_row(&row_id, label, input)
}

fn choice(field: &str, label: &str, value: &str, options: &[(&str, &str)], id: &str) -> UiAssemblyResult<BuiltNode> {
    let options = options.iter().map(|(value, label)| (value.to_string(), label.to_string())).collect();
    select_row(&format!("air-design.edit.{field}"), label, value, options, ACTION, &format!("air-design:{field}"), id)
}

fn heating_rows(field: &str, label: &str, coil: Option<AirHeatingCoilDesign>, id: &str, locale: Locale, system: UnitSystem) -> UiAssemblyResult<UiFixedList<BuiltNode>> {
    let options = [
        ("none", say(locale, "None", "Keine")),
        ("electricity", say(locale, "Electric", "Elektrisch")),
        ("naturalGas", say(locale, "Natural gas", "Erdgas")),
        ("heatPump", say(locale, "Heat pump", "Wärmepumpe")),
    ];
    let source = match coil.map(|coil| coil.source) {
        None => "none",
        Some(HeatSourceKind::Electricity) => "electricity",
        Some(HeatSourceKind::NaturalGas) => "naturalGas",
        Some(HeatSourceKind::HeatPump) => "heatPump",
    };
    let mut rows = UiFixedList::default();
    push(&mut rows, choice(&format!("{field}.source"), label, source, &options, id))?;
    if let Some(coil) = coil {
        push(&mut rows, measure(&format!("{field}.capacity"), say(locale, "Heating capacity", "Heizleistung"), Dimension::Capacity, coil.capacity_w, 100.0, id, system))?;
        let label = if coil.source == HeatSourceKind::HeatPump { say(locale, "Heating COP", "Heizleistungszahl") }
            else { say(locale, "Heating efficiency", "Heizwirkungsgrad") };
        push(&mut rows, scalar(&format!("{field}.efficiency"), label, coil.efficiency, 0.01, id))?;
    }
    Ok(rows)
}

fn terminal_row(terminal: &AirTerminalDesign, view: &EnergyModelView<'_>, balance: bool, id: &str, locale: Locale, system: UnitSystem) -> UiAssemblyResult<BuiltNode> {
    let zone_id = terminal.zone_id.0;
    let domain = format!("terminal.{zone_id}");
    let label = view.zones.iter().find(|zone| zone.id == terminal.zone_id).map(|zone| zone.name.get().clone())
        .unwrap_or_else(|| format!("{} {zone_id}", say(locale, "Zone", "Zone")));
    let mut item = ui_id(ui::tree_item(ui_label(&label)?).default_open(false), format!("{ROOT}.air-design.edit.{domain}"))?;
    if balance {
        let label = say(locale, "Supply flow (balances other terminals)", "Zuluftstrom (gleicht andere Auslässe ab)");
        item = item.try_child(measure(&format!("{domain}.flow"), label, Dimension::AirFlow, terminal.supply_flow_m3_s, 0.01, id, system)?)
            .map_err(|_| ui_error("ui.control.binding"))?;
    }
    for row in heating_rows(&format!("{domain}.reheat"), say(locale, "Reheat", "Nacherwärmung"), terminal.reheat, id, locale, system)? {
        item = item.try_child(row).map_err(|_| ui_error("ui.control.binding"))?;
    }
    ui_build(item)
}

pub(super) fn editor(mut builder: PanelTreeBuilder, windows: &TreeWindows<'_>, view: &EnergyModelView<'_>, design: &StateAirSystemDesign, id: &str, locale: Locale, system: UnitSystem) -> UiAssemblyResult<PanelTreeBuilder> {
    let mut rows = UiFixedList::default();
    let schedules = catalogue::targets(view, &["schedule".to_string()], locale);
    let schedule = format!("s{}", design.availability_schedule_id.0);
    push(&mut rows, reference_row(windows, "air-design.edit.availability", say(locale, "Availability schedule", "Betriebszeitplan"), &schedule, schedules, ACTION, "air-design:availability", id))?;
    let managers = view.setpoint_managers.iter().map(|row| (row.id.0.to_string(), row.name.get().clone())).collect();
    push(&mut rows, reference_row(windows, "air-design.edit.setpoint", say(locale, "Setpoint manager", "Sollwertmanager"), &design.setpoint_manager_id.0.to_string(), managers, ACTION, "air-design:setpoint", id))?;
    push(&mut rows, measure("minimum", say(locale, "Minimum supply temperature", "Minimale Zulufttemperatur"), Dimension::Temperature, design.minimum_supply_temperature_c, 0.5, id, system))?;
    push(&mut rows, measure("maximum", say(locale, "Maximum supply temperature", "Maximale Zulufttemperatur"), Dimension::Temperature, design.maximum_supply_temperature_c, 0.5, id, system))?;
    push(&mut rows, measure("pressure", say(locale, "Fan pressure", "Ventilatordruck"), Dimension::Pressure, design.fan_pressure_pa, 10.0, id, system))?;
    push(&mut rows, scalar("efficiency", say(locale, "Fan efficiency", "Ventilatorwirkungsgrad"), design.fan_efficiency, 0.01, id))?;
    for row in heating_rows("heating", say(locale, "Heating coil", "Heizregister"), *design.heating.get(), id, locale, system)? {
        push(&mut rows, Ok(row))?;
    }
    push(&mut rows, toggle_row("air-design.edit.cooling", say(locale, "Cooling coil", "Kühlregister"), design.cooling.get().is_some(), ACTION, "air-design:cooling", id))?;
    if let Some(coil) = design.cooling.get() {
        push(&mut rows, measure("cooling.capacity", say(locale, "Cooling capacity", "Kühlleistung"), Dimension::Capacity, coil.capacity_w, 100.0, id, system))?;
        push(&mut rows, scalar("cooling.cop", say(locale, "Cooling COP", "Kühlleistungszahl"), coil.cop, 0.1, id))?;
        push(&mut rows, scalar("cooling.shr", say(locale, "Sensible heat ratio", "Anteil sensibler Wärme"), coil.sensible_heat_ratio, 0.01, id))?;
    }
    let outdoor = view.outdoor_air_systems.iter().find(|outdoor| outdoor.air_loop_id == design.air_loop_id);
    if design.economizer.get().is_some() || outdoor.is_some_and(|outdoor| outdoor.economizer_enabled) {
        let value = match design.economizer.get() {
            Some(AirEconomizerDesign::DifferentialDryBulb) => "dry-bulb",
            Some(AirEconomizerDesign::DifferentialEnthalpy) => "enthalpy",
            Some(AirEconomizerDesign::FixedDryBulb { .. }) => "fixed",
            None => "none",
        };
        let choices = [
            ("dry-bulb", say(locale, "Differential dry bulb", "Differenz der Trockentemperatur")),
            ("enthalpy", say(locale, "Differential enthalpy", "Enthalpiedifferenz")),
            ("fixed", say(locale, "Fixed dry bulb", "Feste Trockentemperatur")),
        ];
        let off = [("none", say(locale, "None", "Keine"))];
        let options: &[(&str, &str)] = if outdoor.is_some_and(|outdoor| outdoor.economizer_enabled) { &choices } else { &off };
        push(&mut rows, choice("economizer", say(locale, "Economizer", "Freie Kühlung"), value, &options, id))?;
        if let Some(AirEconomizerDesign::FixedDryBulb { lockout_c }) = design.economizer.get() {
            push(&mut rows, measure("economizer.lockout", say(locale, "Outdoor air lockout", "Außenluft-Abschaltgrenze"), Dimension::Temperature, *lockout_c, 0.5, id, system))?;
        }
    }
    if outdoor.is_some() || design.heat_recovery_effectiveness.get().is_some() {
        let label = say(locale, "Heat recovery effectiveness (zero turns it off)", "Wärmerückgewinnungsgrad (bei null aus)");
        push(&mut rows, scalar("recovery", label, design.heat_recovery_effectiveness.get().unwrap_or(0.0), 0.01, id))?;
    }
    push(&mut rows, button("terminals.refresh", say(locale, "Balance terminals across loop zones", "Luftauslässe auf die Kreislaufzonen verteilen"), id))?;
    push(&mut rows, button("remove", say(locale, "Remove central air design", "Zentrale Lüftungsauslegung entfernen"), id))?;
    builder = builder.section(format!("{ROOT}.air-design.edit"), Some(ui_label(say(locale, "Edit central air design", "Zentrale Lüftungsauslegung bearbeiten"))?), true, rows)?;
    let terminals = design.terminals.get();
    builder.window_section(windows, &format!("{ROOT}.air-design.edit.terminals"), Some(ui_label(say(locale, "Edit terminals", "Luftauslässe bearbeiten"))?), false, terminals, |terminal| {
        terminal_row(terminal, view, terminals.len() > 1, id, locale, system)
    })
}
