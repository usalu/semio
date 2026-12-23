//! 📋️ The named tables of the simulation results, the shared input of the csv and xlsx serializer leaves.
//!
//! @see ../../../../../../../../../🔨️modules/⚡️simulation/⚙️engine/🧾️results/🦀️.rs

use semio_s_artifact_stdio_exchange_table::{Cell, Table};
use semio_s_plugin_energy_engine_results::{Results, SummaryRow};

/// 🧱️ One envelope face's energy over the run period, in kWh, with its authored name.
#[derive(Clone, Debug, PartialEq)]
pub struct SurfaceRow {
    pub id: u32,
    pub name: String,
    pub conduction_loss_kwh: f64,
    pub conduction_gain_kwh: f64,
    pub solar_transmitted_kwh: f64,
    pub solar_absorbed_kwh: f64,
}

/// 🧱️ The per-surface table, the only one the editor holds for a running or finished simulation.
pub fn surface_table(rows: &[SurfaceRow]) -> Table {
    let mut table = Table::new("surfaces", ["id", "name", "conductionLossKwh", "conductionGainKwh", "solarTransmittedKwh", "solarAbsorbedKwh"]);
    for row in rows {
        table.push(vec![Cell::from(row.id), Cell::from(row.name.as_str()), Cell::from(row.conduction_loss_kwh), Cell::from(row.conduction_gain_kwh), Cell::from(row.solar_transmitted_kwh), Cell::from(row.solar_absorbed_kwh)]);
    }
    table
}

fn summary_table(name: &str, rows: &[SummaryRow]) -> Table {
    let mut table = Table::new(name, ["key", "value", "unit"]);
    for row in rows {
        table.push(vec![Cell::from(row.key.as_str()), Cell::from(row.value), Cell::from(row.unit.as_str())]);
    }
    table
}

fn key_value(name: &str, rows: Vec<(&str, Cell)>) -> Table {
    let mut table = Table::new(name, ["key", "value"]);
    for (key, value) in rows {
        table.push(vec![Cell::from(key), value]);
    }
    table
}

/// 📚️ Every table of a finished run, the per-surface table first. `names` answers the authored name of a surface id.
pub fn results_tables(results: &Results, names: &dyn Fn(u32) -> String) -> Vec<Table> {
    let surfaces: Vec<SurfaceRow> = results
        .per_surface
        .iter()
        .map(|row| SurfaceRow { id: row.id.0, name: names(row.id.0), conduction_loss_kwh: row.conduction_loss_kwh, conduction_gain_kwh: row.conduction_gain_kwh, solar_transmitted_kwh: row.solar_transmitted_kwh, solar_absorbed_kwh: row.solar_absorbed_kwh })
        .collect();
    let mut tables = vec![surface_table(&surfaces), summary_table("annualEnergy", &results.summaries.annual_energy)];
    let mut monthly = Table::new("monthlyEnergy", ["month", "key", "value", "unit"]);
    for (month, rows) in &results.summaries.monthly_energy {
        for row in rows {
            monthly.push(vec![Cell::from(u32::from(*month)), Cell::from(row.key.as_str()), Cell::from(row.value), Cell::from(row.unit.as_str())]);
        }
    }
    tables.push(monthly);
    tables.push(summary_table("peakLoads", &results.summaries.peak_loads));
    tables.push(summary_table("comfort", &results.summaries.comfort));
    for (name, rows) in [("zoneSizing", &results.sizing.zone_loads), ("equipmentSizing", &results.sizing.equipment)] {
        let mut table = Table::new(name, ["component", "designLoadW", "designFlowM3S", "autosized"]);
        for row in rows {
            table.push(vec![Cell::from(row.component.as_str()), Cell::from(row.design_load_w), Cell::from(row.design_flow_m3_s), Cell::from(row.autosized)]);
        }
        tables.push(table);
    }
    let mut meters = Table::new("meters", ["name", "fuel", "endUse", "energyJ", "peakDemandW", "peakDemandHour"]);
    for (_, meter) in results.meters.meters.iter() {
        meters.push(vec![Cell::from(meter.name.as_str()), Cell::from(format!("{:?}", meter.fuel)), Cell::from(format!("{:?}", meter.end_use)), Cell::from(meter.energy_j), Cell::from(meter.peak_demand_w), Cell::from(meter.peak_demand_hour)]);
    }
    tables.push(meters);
    let mut series = Table::new("timeSeries", ["series", "hour", "value", "unit"]);
    for (_, entry) in results.time_series.series.iter() {
        for (hour, value) in entry.timestamps_hours.iter().zip(&entry.values) {
            series.push(vec![Cell::from(entry.key.as_str()), Cell::from(*hour), Cell::from(*value), Cell::from(format!("{:?}", entry.unit))]);
        }
    }
    tables.push(series);
    let environmental = &results.environmental;
    tables.push(key_value("environmental", vec![("siteEnergyKwh", Cell::from(environmental.site_energy_kwh)), ("sourceEnergyKwh", Cell::from(environmental.source_energy_kwh)), ("co2Kg", Cell::from(environmental.co2_kg))]));
    let resilience = &results.resilience;
    tables.push(key_value(
        "resilience",
        vec![("hoursAboveHeatIndex32C", Cell::from(resilience.hours_above_heat_index_32c)), ("hoursBelow10C", Cell::from(resilience.hours_below_10c)), ("unmetHeatingHours", Cell::from(resilience.unmet_heating_hours)), ("unmetCoolingHours", Cell::from(resilience.unmet_cooling_hours)), ("passiveSurvivabilityHours", Cell::from(resilience.passive_survivability_hours))],
    ));
    let mut diagnostics = Table::new("diagnostics", ["severity", "context", "message"]);
    for message in &results.diagnostics.messages {
        diagnostics.push(vec![Cell::from(format!("{:?}", message.severity)), Cell::from(message.context.clone()), Cell::from(message.message.as_str())]);
    }
    tables.push(diagnostics);
    let run = &results.run_metadata;
    tables.push(key_value(
        "run",
        vec![("modelName", Cell::from(run.model_name.as_str())), ("modelVersion", Cell::from(run.model_version.as_str())), ("weatherLocation", Cell::from(run.weather_location.as_str())), ("timesteps", Cell::from(run.timesteps)), ("warmupDays", Cell::from(run.warmup_days)), ("elapsedMs", Cell::from(run.elapsed_ms as f64))],
    ));
    tables
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
pub mod tests;
