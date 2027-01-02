use super::*;
use crate::results::ledger::{Approximation, Carrier, EndUse, Flow, Ledger, LedgerPlan, SeriesSpec, ZoneHour, ZoneSpec};

fn law() -> serde_json::Value {
    serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).expect("report fixture")
}

fn number_of(value: &serde_json::Value) -> f64 {
    value.as_f64().expect("fixture number")
}

fn ledger(law: &serde_json::Value) -> Ledger {
    let zone = &law["zone"];
    let plan = LedgerPlan {
        sizing: None,
        faces: 0,
        zones: vec![ZoneSpec { id: 1, name: zone["name"].as_str().expect("name").into(), floor_area_m2: number_of(&zone["floorAreaM2"]), multiplier: 1, counts_floor_area: true, ideal: true }],
        series: vec![SeriesSpec { quantity: Quantity::AirTemperature, zone: Some(0), period: Period::Hour }],
        ignored_outputs: Vec::new(),
        approximations: vec![Approximation::new("people", false, vec!["Büro #1".into()])],
        location: "Zürich".into(),
        synthetic_weather: false,
        start: (2026, 1, 1),
        hours: number_of(&law["hours"]) as u32,
    };
    let mut ledger = Ledger::admit(&plan).expect("admitted");
    for _ in 0..plan.hours {
        ledger.begin_hour(1, 0.0);
        ledger.record_zone(0, ZoneHour { air_temperature_c: 21.0, radiant_temperature_c: 21.0, humidity_ratio: 0.006, pressure_pa: 101_325.0, heating_w: number_of(&zone["heatingW"]), ..ZoneHour::default() });
        ledger.book(Carrier::Electricity, EndUse::InteriorLighting, number_of(&zone["lightingW"]));
        ledger.book(Carrier::Electricity, EndUse::InteriorEquipment, number_of(&zone["equipmentW"]));
        ledger.record_flow(Flow::Import, number_of(&zone["lightingW"]) + number_of(&zone["equipmentW"]));
        ledger.end_hour();
    }
    ledger
}

fn prices(law: &serde_json::Value) -> Assumptions {
    let prices = &law["prices"];
    Assumptions { currency: prices["currency"].as_str().expect("currency").into(), electricity_per_kwh: number_of(&prices["electricityPerKwh"]), electricity_per_kw_month: number_of(&prices["electricityPerKwMonth"]), electricity_per_month: number_of(&prices["electricityPerMonth"]), price_presence: 0b111, ..Assumptions::default() }
}

fn close(actual: f64, expected: &serde_json::Value) {
    assert!((actual - number_of(expected)).abs() < 1e-6, "{actual} != {expected}");
}

#[test]
fn annual_figures_and_cost_match_the_hand_computed_fixture_in_both_languages() {
    let law = law();
    let ledger = ledger(&law);
    let source = ledger.bytes();
    let figures = LedgerFigures::read(&source).expect("ledger");
    let expected = &law["expected"];
    close(figures.consumed_energy_kwh(), &expected["consumedKwh"]);
    close(figures.site_energy_kwh(), &expected["siteKwh"]);
    close(figures.energy_use_intensity().expect("eui"), &expected["euiKwhM2"]);
    close(costs(&figures, &source, &prices(&law))[0].1, &expected["electricityCost"]);
    assert!(costs(&figures, &source, &Assumptions::default()).is_empty(), "no price entered, no cost shown");
    for (locale, key) in [(Locale::En, "summaryEn"), (Locale::De, "summaryDe")] {
        let table = summary_table(&figures, &source, &Assumptions::default(), Measure { system: crate::editor_config::display_units::UnitSystem::Si, locale: locale });
        for (row, expected) in table.rows.iter().zip(expected[key].as_array().expect("rows")) {
            let expected: Vec<&str> = expected.as_array().expect("row").iter().map(|cell| cell.as_str().expect("cell")).collect();
            assert!(row[0].starts_with(expected[0]), "{row:?}");
            assert_eq!([&row[1], &row[2]], [expected[1], expected[2]], "{row:?}");
        }
    }
    assert!(summary_table(&figures, &source, &Assumptions::default(), Measure { system: crate::editor_config::display_units::UnitSystem::Si, locale: Locale::En }).rows[0][0].ends_with("(approximate)"));
}

#[test]
fn the_exports_carry_every_hour_and_the_findings_of_the_run() {
    let law = law();
    let ledger = ledger(&law);
    let source = ledger.bytes();
    let figures = LedgerFigures::read(&source).expect("ledger");
    let csv = series_csv(&figures, &source, Measure { system: crate::editor_config::display_units::UnitSystem::Si, locale: Locale::En });
    let mut lines = csv.split("\r\n");
    let header: Vec<&str> = lines.next().expect("header").splitn(9, ',').collect();
    for (actual, expected) in header.iter().zip(law["expected"]["seriesHeaderEn"].as_array().expect("header")) {
        assert_eq!(*actual, expected.as_str().expect("cell"));
    }
    let first: Vec<&str> = lines.next().expect("first").split(',').collect();
    for (actual, expected) in first.iter().zip(law["expected"]["firstSeriesRow"].as_array().expect("row")) {
        assert_eq!(*actual, expected.as_str().expect("cell"));
    }
    assert_eq!(csv.matches("\r\n").count(), 49);
    assert!(csv.contains("\"Büro, Süd: Air temperature [°C]\""));
    let german = summary_csv(&figures, &source, &prices(&law), &[], Measure { system: crate::editor_config::display_units::UnitSystem::Si, locale: Locale::De });
    assert!(german.contains("Personen werden mit Büroaktivität simuliert") && german.contains("13.90"));
    let report = report_html(&figures, &source, &prices(&law), &[], Measure { system: crate::editor_config::display_units::UnitSystem::Si, locale: Locale::En });
    assert!(report.starts_with("<!DOCTYPE html>") && report.contains("<html lang=\"en\">") && report.contains("Zürich") && report.contains("office activity"));
}

#[test]
fn every_trace_has_a_chart_and_a_table_of_the_same_window() {
    let law = law();
    let ledger = ledger(&law);
    let source = ledger.bytes();
    let figures = LedgerFigures::read(&source).expect("ledger");
    for zone in [None, Some(0)] {
        for (_, trace, label) in traces(&figures, zone, Locale::De) {
            let samples = samples(&figures, &source, trace);
            let (start, end, _) = Span::Day.window(&figures, 1);
            assert_eq!((start, end), (24, 48));
            assert_eq!(series_chart(&figures, &samples, &label, Span::Day, start, end, Locale::De).series[0].values.len(), 24);
            assert_eq!(series_table(&figures, &samples, &label, Span::Day, start, end, Locale::De).rows.len(), 24);
            assert_eq!(duration_values(&samples).len(), 48);
            assert_eq!(duration_table(&duration_values(&samples), &label, Locale::De).rows.len(), 9);
        }
    }
    assert_eq!(Span::Week.window(&figures, 9), (0, 48, 0));
    assert_eq!(monthly_table(&figures, Measure { system: crate::editor_config::display_units::UnitSystem::Si, locale: Locale::En }).rows.len(), 1);
    assert_eq!(monthly_chart(&figures, Measure { system: crate::editor_config::display_units::UnitSystem::Si, locale: Locale::En }).series.len(), 3);
}

#[test]
fn a_kept_run_is_compared_with_the_current_one() {
    let law = law();
    let ledger = ledger(&law);
    let source = ledger.bytes();
    let figures = LedgerFigures::read(&source).expect("ledger");
    let current = comparable(&figures, &source, &prices(&law));
    let mut kept = current;
    kept.values[0] -= 5.0;
    let table = comparison_table(current, &[("#1".to_string(), kept)], Measure { system: crate::editor_config::display_units::UnitSystem::Si, locale: Locale::En });
    assert_eq!(table.columns.len(), 4);
    assert_eq!(table.rows.len(), COMPARED);
    assert_eq!(table.rows[0][3], "5.0");
    assert_eq!(table.rows[1][3], "0.0");
}

/// ⚖️ A day of one zone, tripled by its multiplier, heated by a limited ideal loads system and an electric
/// baseboard, with building-level hot water and refrigeration.
fn equipment_run() -> semio_s_plugin_energy_engine_results::Results {
    use crate::kernel::{SimulationConfig, SimulationEnvironment};
    use crate::model::{EntityId, RefrigerationConfig, ShwSystemConfig, Thermostat, ZoneEquipmentAssignment, ZoneEquipmentType};
    use semio_s_plugin_energy_engine_schedule::{ConstantSchedule, ScheduleId};
    let mut model = crate::model::test_model_single_zone();
    model.zones[0].multiplier = 3;
    model.ideal_loads[0].max_heating_capacity_w = Some(10.0);
    for (id, value) in [(900, 0.5), (901, 20.0), (902, 27.0)] {
        model.schedules.constants.push(ConstantSchedule { id: ScheduleId(id), value });
    }
    model.thermostats = vec![Thermostat { id: EntityId(50), zone_id: EntityId(1), heating_setpoint_schedule_id: ScheduleId(901), cooling_setpoint_schedule_id: ScheduleId(902), heating_throttle_range_k: 2.0, cooling_throttle_range_k: 2.0 }];
    model.zone_equipment.push(ZoneEquipmentAssignment { id: EntityId(92), zone_id: EntityId(1), equipment_type: ZoneEquipmentType::Baseboard, priority: 1, heating_capacity_w: 2000.0, cooling_capacity_w: 0.0 });
    model.shw_systems.push(ShwSystemConfig { id: EntityId(95), heater_capacity_w: 3000.0, storage_volume_m3: 0.2, setpoint_c: 60.0, schedule_id: ScheduleId(900) });
    model.refrigeration_systems.push(RefrigerationConfig { id: EntityId(96), case_count: 1, design_load_w: 1000.0, defrost_schedule_id: ScheduleId(900) });
    let config = SimulationConfig { warmup_days: 3, run_period_end_month: 1, run_period_end_day: 1, environment: SimulationEnvironment::HeatingDesignDay, schedules: model.schedules.clone(), ..Default::default() };
    semio_s_plugin_energy_engine_sim::testing::run_preborn(model, config).expect("the design day runs")
}

#[test]
fn summary_counters_csv_and_report_state_the_ledgers_figures() {
    use crate::results::ledger::{carrier_kwh, end_use_kwh};
    let results = equipment_run();
    let source = results.ledger.as_slice();
    let figures = results.figures().expect("run figures");
    let zone = &figures.zones[0];
    let near = |actual: f64, expected: f64| assert!((actual - expected).abs() <= 1e-9 * expected.abs().max(1.0), "{actual} != {expected}");

    let electric_heating = figures.meters.iter().find(|meter| meter.carrier == Carrier::Electricity && meter.end_use == EndUse::Heating).expect("the baseboard bought electricity").annual_kwh();
    let ideal_heating = carrier_kwh(source, Carrier::IdealHeating);
    assert!(electric_heating > 0.0 && ideal_heating > 0.0, "both heaters worked");
    near(electric_heating + ideal_heating, 3.0 * zone.heating_kwh);
    near(end_use_kwh(source, EndUse::Heating), electric_heating + ideal_heating);
    near(end_use_kwh(source, EndUse::WaterSystems), 0.3 * 3000.0 * 0.5 * 24.0 / 1000.0);
    near(end_use_kwh(source, EndUse::Refrigeration), 1000.0 * 0.5 * 24.0 / 1000.0);
    near(figures.site_energy_kwh(), figures.end_uses_kwh().iter().map(|(_, kwh)| kwh).sum());
    near(figures.site_energy_kwh(), figures.consumed_energy_kwh() + figures.ideal_load_energy_kwh());

    let engine = |key: &str| results.summaries.annual_energy.iter().find(|row| row.key == key).unwrap_or_else(|| panic!("summary row {key}")).value;
    for (key, carrier) in [("Electricity", Carrier::Electricity), ("Natural Gas", Carrier::NaturalGas), ("District Heating", Carrier::DistrictHeating), ("District Cooling", Carrier::DistrictCooling), ("Other Fuel", Carrier::OtherFuel), ("Ideal Loads Heating", Carrier::IdealHeating), ("Ideal Loads Cooling", Carrier::IdealCooling)] {
        near(engine(key), carrier_kwh(source, carrier));
    }
    near(engine("Site Energy Use Intensity"), figures.site_energy_kwh() / figures.floor_area_m2());

    let summary = summary_table(&figures, &source, &Assumptions::default(), Measure { system: crate::editor_config::display_units::UnitSystem::Si, locale: Locale::En });
    let monthly = monthly_table(&figures, Measure { system: crate::editor_config::display_units::UnitSystem::Si, locale: Locale::En });
    for (column, (end_use, _)) in figures.end_uses_kwh().into_iter().enumerate() {
        let shown = number(end_use_kwh(source, end_use), 0, Locale::En);
        let row = summary.rows.iter().find(|row| row[0].starts_with(end_use_label(end_use, Locale::En))).expect("an end-use row");
        assert_eq!(row[1], shown, "{end_use:?} in the summary");
        assert_eq!(monthly.rows[0][column + 1], shown, "{end_use:?} in the only month");
    }

    let csv = summary_csv(&figures, &source, &Assumptions::default(), &[], Measure { system: crate::editor_config::display_units::UnitSystem::Si, locale: Locale::En });
    let records: Vec<Vec<String>> = csv::ReaderBuilder::new().has_headers(false).flexible(true).from_reader(csv.as_bytes()).records().map(|record| record.expect("record").iter().map(str::to_string).collect()).collect();
    let report = report_html(&figures, &source, &Assumptions::default(), &[], Measure { system: crate::editor_config::display_units::UnitSystem::Si, locale: Locale::En });
    for row in summary.rows.iter().chain(&monthly.rows) {
        assert!(records.contains(row), "CSV lacks {row:?}");
        let cells: String = row.iter().map(|cell| format!("<td>{}</td>", escape(cell))).collect();
        assert!(report.contains(&format!("<tr>{cells}</tr>")), "report lacks {row:?}");
    }

    let hourly = series_csv(&figures, &source, Measure { system: crate::editor_config::display_units::UnitSystem::Si, locale: Locale::En });
    let mut reader = csv::Reader::from_reader(hourly.as_bytes());
    let header = reader.headers().expect("header").clone();
    let column = header.iter().position(|name| name == format!("{} [W]", consumption_label(Carrier::Electricity, Locale::En))).expect("electricity column");
    let kwh: f64 = reader.records().map(|record| record.expect("record")[column].parse::<f64>().expect("watts")).sum::<f64>() / 1000.0;
    assert!((kwh - carrier_kwh(source, Carrier::Electricity)).abs() < 1e-3, "hourly electricity {kwh} kWh");
}

/// ☀️ A sunny design day of one zone tripled by its multiplier, with plug loads, a large array and a battery.
fn electricity_run() -> semio_s_plugin_energy_engine_results::Results {
    use crate::kernel::{SimulationConfig, SimulationEnvironment};
    use crate::model::{BatteryAssignment, EntityId, EquipmentGain, PhotovoltaicMounting, PvSystemAssignment, ShwSystemConfig};
    use semio_s_plugin_energy_engine_schedule::{ConstantSchedule, ScheduleId};
    let mut model = crate::model::test_model_single_zone();
    model.zones[0].multiplier = 3;
    model.schedules.constants.push(ConstantSchedule { id: ScheduleId(900), value: 0.5 });
    model.equipment.push(EquipmentGain { id: EntityId(90), zone_id: EntityId(1), schedule_id: ScheduleId(900), watts_per_area: 20.0, radiant_fraction: 0.3, latent_fraction: 0.0 });
    model.shw_systems.push(ShwSystemConfig { id: EntityId(95), heater_capacity_w: 12_000.0, storage_volume_m3: 0.2, setpoint_c: 60.0, schedule_id: ScheduleId(900) });
    model.pv_systems.push(PvSystemAssignment { id: EntityId(98), dc_capacity_w: 12_000.0, area_m2: 60.0, tilt_deg: 30.0, azimuth_deg: 180.0, module_efficiency: 0.2, inverter_efficiency: 0.96, temperature_coefficient: -0.004, faiman_heat_loss_constant_w_m2k: 25.0, faiman_heat_loss_wind_w_s_m3k: 6.84, mounting: PhotovoltaicMounting::OpenRack });
    model.battery_storage.push(BatteryAssignment { id: EntityId(99), capacity_kwh: 6.0, max_charge_w: 2500.0, max_discharge_w: 1500.0, round_trip_efficiency: 0.81 });
    let config = SimulationConfig { warmup_days: 3, run_period_end_month: 1, run_period_end_day: 1, environment: SimulationEnvironment::CoolingDesignDay, schedules: model.schedules.clone(), ..Default::default() };
    semio_s_plugin_energy_engine_sim::testing::run_preborn(model, config).expect("the design day runs")
}

#[test]
fn the_shown_electricity_figures_balance_and_cost_applies_to_import() {
    let results = electricity_run();
    let source = results.ledger.as_slice();
    let figures = results.figures().expect("run figures");
    let annual = |flow: Flow| figures.flow(flow).annual_kwh();
    let consumption = figures.carrier(Carrier::Electricity).annual_kwh();
    assert!([Flow::Import, Flow::Export, Flow::Charge, Flow::Discharge, Flow::StorageLoss].into_iter().all(|flow| annual(flow) > 0.0), "the day uses the grid both ways and cycles the battery");
    assert!(figures.generation_kwh() > 0.0);
    let balance = consumption - figures.generation_kwh() + annual(Flow::Export) + annual(Flow::StorageLoss) + annual(Flow::StoredChange);
    assert!((annual(Flow::Import) - balance).abs() < 1e-6, "{} != {balance}", annual(Flow::Import));
    let efficiency = 0.81f64.sqrt();
    let losses = annual(Flow::Charge) * (1.0 - efficiency) + annual(Flow::Discharge) * (1.0 / efficiency - 1.0);
    assert!((annual(Flow::StorageLoss) - losses).abs() < 1e-6, "losses {} != {losses}", annual(Flow::StorageLoss));
    assert!((figures.site_energy_kwh() - figures.end_uses_kwh().iter().map(|(_, kwh)| kwh).sum::<f64>()).abs() < 1e-9, "the EUI basis is consumption");

    let table = electricity_table(&figures, Locale::En);
    let shown = |name: &str| table.rows.iter().find(|row| row[0] == name).unwrap_or_else(|| panic!("row {name}"))[1].parse::<f64>().expect("figure");
    let shown_balance = shown("Electricity consumption of the building") - shown("On-site generation") + shown("Grid export") + shown("Storage losses") + shown("Change in stored energy");
    assert!((shown("Grid import") - shown_balance).abs() <= 0.3 + 1e-9, "{} != {shown_balance}", shown("Grid import"));
    let monthly = electricity_monthly_table(&figures, Locale::En);
    let records: Vec<Vec<String>> = csv::ReaderBuilder::new().has_headers(false).flexible(true).from_reader(summary_csv(&figures, &source, &Assumptions::default(), &[], Measure { system: crate::editor_config::display_units::UnitSystem::Si, locale: Locale::En }).as_bytes()).records().map(|record| record.expect("record").iter().map(str::to_string).collect()).collect();
    let report = report_html(&figures, &source, &Assumptions::default(), &[], Measure { system: crate::editor_config::display_units::UnitSystem::Si, locale: Locale::En });
    for row in table.rows.iter().chain(&monthly.rows) {
        assert!(records.contains(row), "CSV lacks {row:?}");
        let cells: String = row.iter().map(|cell| format!("<td>{}</td>", escape(cell))).collect();
        assert!(report.contains(&format!("<tr>{cells}</tr>")), "report lacks {row:?}");
    }

    let priced = Assumptions { currency: "CHF".into(), electricity_per_kwh: 0.3, price_presence: 0b1, ..Assumptions::default() };
    let cost = costs(&figures, &source, &priced)[0].1;
    assert!((cost - 0.3 * annual(Flow::Import)).abs() < 1e-3, "cost {cost} applies to the import, not to {consumption} kWh consumed");
    assert_eq!(export_revenue(&figures, &priced), None, "no export price is assumed");
    let paid = Assumptions { electricity_export_per_kwh: 0.1, price_presence: priced.price_presence | 1 << 3, ..priced };
    assert!((export_revenue(&figures, &paid).expect("entered price") - 0.1 * annual(Flow::Export)).abs() < 1e-9);
}

#[test]
fn primary_energy_and_emissions_appear_only_with_set_factors_and_name_their_source() {
    use crate::results::ledger::{FactorKind, FactorSource, Factors};
    let law = law();
    let ledger = ledger(&law);
    let source = ledger.bytes();
    let figures = LedgerFigures::read(&source).expect("ledger");
    let imported = figures.flow(Flow::Import).annual_kwh();
    let row = |assumptions: &Assumptions, label: &str| summary_table(&figures, &source, assumptions, Measure { system: crate::editor_config::display_units::UnitSystem::Si, locale: Locale::En }).rows.into_iter().find(|row| row[0].starts_with(label)).expect("row");

    let none = Assumptions::default();
    for kind in FactorKind::ALL {
        let missing = figures.weighted(&none.factors, kind).expect_err("no factor is assumed");
        assert_eq!(missing, vec![Carrier::Electricity, Carrier::IdealHeating]);
        assert_eq!(row(&none, weighted_label(kind, Locale::En))[1], "–");
    }

    let preset = Assumptions { factors: Factors::default().with_preset(FactorSource::GmodgAnnex4).with_preset(FactorSource::GmodgAnnex9), ..Assumptions::default() };
    for kind in FactorKind::ALL {
        assert_eq!(figures.weighted(&preset.factors, kind), Err(vec![Carrier::IdealHeating]), "no preset decides about ideal loads");
    }

    let mut chosen = preset.clone();
    chosen.factors.set(FactorKind::PrimaryEnergy, Carrier::IdealHeating, Some(1.2));
    let primary = figures.weighted(&chosen.factors, FactorKind::PrimaryEnergy).expect("complete");
    assert!((primary - (1.8 * imported + 1.2 * figures.carrier(Carrier::IdealHeating).annual_kwh())).abs() < 1e-9);
    let shown = row(&chosen, "Primary energy");
    assert_eq!(shown[1], number(primary, 0, Locale::En));
    assert!(shown[0].contains("GModG annex 4") && shown[0].contains("own value"), "{}", shown[0]);
    assert_eq!(row(&chosen, "Greenhouse gas")[1], "–");

    let report = report_html(&figures, &source, &chosen, &[], Measure { system: crate::editor_config::display_units::UnitSystem::Si, locale: Locale::De });
    assert!(report.contains("BGBl. I 2020, 1775") && report.contains("GModG Anlage 9"));
    assert!(summary_csv(&figures, &source, &chosen, &[], Measure { system: crate::editor_config::display_units::UnitSystem::Si, locale: Locale::En }).contains("Sources of the factors"));

    assert_eq!(Factors::from_text(&chosen.factors.to_text()), Some(chosen.factors));
    assert_eq!(Factors::from_text("primary.0=-1@entered"), None);
    let switched = chosen.factors.with_preset(FactorSource::EnergyPlus);
    assert_eq!(switched.get(FactorKind::PrimaryEnergy, Carrier::Electricity).map(|factor| factor.value), Some(3.167));
    assert_eq!(switched.get(FactorKind::PrimaryEnergy, Carrier::IdealHeating).map(|factor| factor.value), Some(1.2), "entered factors stay");
}
#[test]
fn duration_axis_ranks_every_hour_including_ties() {
    let law: serde_json::Value = serde_json::from_str(include_str!("duration-rank.json")).unwrap();
    let samples: Vec<(u32,u32,f64)> = serde_json::from_value(law["samples"].clone()).unwrap();
    let values = duration_values(&samples);
    assert_eq!(serde_json::json!(values), law["values"]);
    for (locale,key) in [(Locale::En,"en"),(Locale::De,"de")] {
        let chart = duration_chart(&values,"Load [kW]",locale);
        assert_eq!(chart.x_title, law["titles"][key].as_str().unwrap());
        assert_eq!(serde_json::json!(chart.x_ticks), law["ticks"]);
    }
}


#[test]
fn comparison_cost_is_unavailable_until_consumed_energy_and_export_are_priced() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/comparison-cost.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let plan = LedgerPlan { sizing: None, faces: 0, zones: Vec::new(), series: Vec::new(), ignored_outputs: Vec::new(), approximations: Vec::new(), location: String::new(), synthetic_weather: false, start: (2026, 1, 1), hours: 1 };
        let mut ledger = Ledger::admit(&plan).unwrap(); ledger.begin_hour(1, 0.0);
        let value = |key: &str| case[key].as_f64().unwrap();
        ledger.book(Carrier::Electricity, EndUse::InteriorLighting, value("importW"));
        ledger.book(Carrier::NaturalGas, EndUse::Heating, value("gasW"));
        ledger.record_flow(Flow::Import, value("importW")); ledger.record_flow(Flow::Export, value("exportW")); ledger.end_hour();
        let source = ledger.bytes(); let figures = LedgerFigures::read(&source).unwrap();
        let prices = Assumptions {
            currency: case["currency"].as_str().unwrap().into(),
            electricity_per_kwh: value("electricRate"),
            natural_gas_per_kwh: value("gasRate"),
            electricity_export_per_kwh: value("exportRate"),
            price_presence: u32::try_from(case["ratePresence"].as_u64().unwrap()).unwrap(),
            ..Assumptions::default()
        };
        let actual = comparable(&figures, &source, &prices); let cost = actual.values[COMPARED - 1];
        if let Some(expected) = case["expected"].as_f64() { assert!((cost - expected).abs() < 1e-8, "{}: {cost}", case["id"]); } else { assert!(cost.is_nan(), "{}: {cost}", case["id"]); }
        for locale in [Locale::En, Locale::De] {
            let table = comparison_table(actual, &[("kept".into(), actual)], Measure { system: crate::editor_config::display_units::UnitSystem::Si, locale });
            let row = &table.rows[COMPARED - 1];
            assert!(row[0].contains(if locale == Locale::En { "prices per run" } else { "Preise je Lauf" }));
            if cost.is_nan() {
                assert_eq!(&row[1..], &["–", "–", "–"]);
                let mut priced = actual; priced.values[COMPARED - 1] = 0.25;
                let mixed = comparison_table(priced, &[("kept".into(), actual)], Measure { system: crate::editor_config::display_units::UnitSystem::Si, locale });
                assert_eq!(&mixed.rows[COMPARED - 1][2..], &["–", "–"]);
            } else {
                assert_eq!(row[3], number(0.0, 1, locale));
            }
        }
    }
}


#[test]
fn unrecorded_tariff_basis_never_produces_a_cost_difference() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/comparison-basis.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let mut current = Comparable { values: [0.0; COMPARED], basis: None }; let mut kept = current;
        current.values[COMPARED - 1] = case["current"]["cost"].as_f64().unwrap(); kept.values[COMPARED - 1] = case["kept"]["cost"].as_f64().unwrap();
        for locale in [Locale::En, Locale::De] {
            let table = comparison_table(current, &[("kept".into(), kept)], Measure { system: crate::editor_config::display_units::UnitSystem::Si, locale });
            let row = &table.rows[COMPARED - 1]; assert_eq!(row[3], "–", "{}", case["id"]);
            assert_eq!(row[1], number(current.values[COMPARED - 1], 1, locale)); assert_eq!(row[2], number(kept.values[COMPARED - 1], 1, locale));
            assert!(row[0].contains(if locale == Locale::En { "prices per run" } else { "Preise je Lauf" }));
        }
    }
}
