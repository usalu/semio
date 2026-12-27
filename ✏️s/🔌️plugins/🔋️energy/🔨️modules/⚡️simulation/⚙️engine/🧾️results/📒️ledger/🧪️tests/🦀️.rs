use super::*;

fn law() -> serde_json::Value {
    serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).expect("ledger fixture")
}

fn number(value: &serde_json::Value) -> f64 {
    value.as_f64().expect("fixture number")
}

fn line(rule: &serde_json::Value, hour: u32) -> f64 {
    number(&rule["base"]) + number(&rule["step"]) * f64::from(hour)
}

fn close(actual: f64, expected: &serde_json::Value, what: &str) {
    let expected = number(expected);
    assert!((actual - expected).abs() <= 1e-4 * expected.abs().max(1.0), "{what}: {actual} != {expected}");
}

fn peak(actual: Peak, expected: &serde_json::Value, what: &str) {
    close(actual.watts, &expected["watts"], what);
    assert_eq!(u64::from(actual.hour), expected["hour"].as_u64().expect("hour"), "{what}");
}

fn plan(law: &serde_json::Value) -> LedgerPlan {
    let zones: Vec<ZoneSpec> = law["zones"]
        .as_array()
        .expect("zones")
        .iter()
        .map(|zone| ZoneSpec { id: number(&zone["id"]) as u32, name: zone["name"].as_str().expect("name").into(), floor_area_m2: number(&zone["floorAreaM2"]), multiplier: number(&zone["multiplier"]) as u32, counts_floor_area: true, ideal: zone["ideal"].as_bool().expect("ideal") })
        .collect();
    let mut series = vec![SeriesSpec { quantity: Quantity::OutdoorTemperature, zone: None, period: Period::Hour }];
    series.extend((0..zones.len() as u16).map(|zone| SeriesSpec { quantity: Quantity::AirTemperature, zone: Some(zone), period: Period::Day }));
    let start = law["start"].as_array().expect("start");
    LedgerPlan { zones, series, ignored_outputs: vec!["Zone Magic".into()], approximations: vec![Approximation::new("ventilation-fan", true, vec!["Office #3".into()])], location: "Zürich".into(), synthetic_weather: true, start: (number(&start[0]) as u16, number(&start[1]) as u8, number(&start[2]) as u8), hours: number(&law["hours"]) as u32, sizing: None, faces: 0 }
}

fn run(law: &serde_json::Value, hours: u32) -> Ledger {
    let plan = plan(law);
    let mut ledger = Ledger::admit(&plan).expect("admitted");
    for hour in 0..hours {
        ledger.begin_hour(date_of(plan.start, hour).1, f64::from(hour));
        for (index, zone) in law["zones"].as_array().expect("zones").iter().enumerate() {
            let heating_w = line(&zone["heatingW"], hour);
            let unmet = if f64::from(hour) >= number(&zone["unmetHeatingFrom"]) { 50.0 } else { 0.0 };
            ledger.record_zone(
                index,
                ZoneHour {
                    air_temperature_c: line(&zone["airC"], hour),
                    radiant_temperature_c: line(&zone["radiantC"], hour),
                    humidity_ratio: 0.006,
                    pressure_pa: 101_325.0,
                    heating_w,
                    cooling_w: line(&zone["coolingW"], hour),
                    internal_gains_w: 100.0,
                    convective_gains_w: 40.0,
                    equipment_heating_w: heating_w * number(&zone["equipmentHeatShare"]),
                    equipment_cooling_w: 0.0,
                    unmet_heating_w: unmet,
                    unmet_cooling_w: 0.0,
                    heating_setpoint_c: Some(20.0),
                    cooling_setpoint_c: Some(26.0),
                },
            );
            for (end_use, key) in [(EndUse::InteriorLighting, "lightingW"), (EndUse::InteriorEquipment, "equipmentW"), (EndUse::Fans, "fanW")] {
                ledger.book(Carrier::Electricity, end_use, line(&zone[key], hour) * number(&zone["multiplier"]));
            }
            ledger.book(Carrier::Electricity, EndUse::Heating, heating_w * number(&zone["equipmentHeatShare"]) * number(&zone["multiplier"]));
        }
        let imported = law["zones"].as_array().expect("zones").iter().map(|zone| number(&zone["multiplier"]) * (["lightingW", "equipmentW", "fanW"].into_iter().map(|key| line(&zone[key], hour)).sum::<f64>() + line(&zone["heatingW"], hour) * number(&zone["equipmentHeatShare"]))).sum();
        ledger.record_flow(Flow::Import, imported);
        ledger.end_hour();
    }
    ledger
}

fn carrier(name: &str) -> Carrier {
    match name {
        "electricity" => Carrier::Electricity,
        "idealHeating" => Carrier::IdealHeating,
        "idealCooling" => Carrier::IdealCooling,
        other => panic!("unexpected carrier {other}"),
    }
}

fn end_use(name: &str) -> EndUse {
    match name {
        "heating" => EndUse::Heating,
        "cooling" => EndUse::Cooling,
        "interiorLighting" => EndUse::InteriorLighting,
        "interiorEquipment" => EndUse::InteriorEquipment,
        "fans" => EndUse::Fans,
        other => panic!("unexpected end use {other}"),
    }
}

#[test]
fn published_figures_match_the_sqlite_recomputation() {
    let law = law();
    let ledger = run(&law, 48);
    let source = ledger.bytes();
    let figures = LedgerFigures::read(&source).expect("readable ledger");
    let expected = &law["expected"];
    close(figures.floor_area_m2(), &expected["floorAreaM2"], "floor area");
    close(figures.consumed_energy_kwh(), &expected["consumedKwh"], "consumed energy");
    close(figures.ideal_load_energy_kwh(), &expected["idealLoadKwh"], "ideal loads");
    close(figures.site_energy_kwh(), &expected["siteKwh"], "site energy");
    let mut factors = Factors::default();
    for (carrier, value) in [(Carrier::Electricity, 3.0), (Carrier::IdealHeating, 1.2), (Carrier::IdealCooling, 1.1)] {
        factors.set(FactorKind::PrimaryEnergy, carrier, Some(value));
    }
    close(figures.weighted(&factors, FactorKind::PrimaryEnergy).expect("every supplied carrier has a factor"), &expected["sourceKwh"], "primary energy");
    assert!(figures.weighted(&factors, FactorKind::Emission).is_err(), "no emission factor is assumed");
    close(figures.energy_use_intensity().expect("eui"), &expected["euiKwhM2"], "eui");
    let meters = expected["meters"].as_array().expect("meters");
    assert_eq!(figures.meters.len(), meters.len());
    for row in meters {
        let (carrier, end_use) = (carrier(row["carrier"].as_str().expect("carrier")), end_use(row["use"].as_str().expect("use")));
        let meter = figures.meters.iter().find(|meter| meter.carrier == carrier && meter.end_use == end_use).expect("booked meter");
        for (month, value) in meter.monthly_kwh.iter().enumerate() {
            close(*value, &row["monthlyKwh"][month], "monthly");
        }
    }
    peak(figures.load(Load::Heating).peak, &expected["heatingLoadPeak"], "heating load peak");
    peak(figures.load(Load::Cooling).peak, &expected["coolingLoadPeak"], "cooling load peak");
    peak(figures.carrier(Carrier::Electricity).peak, &expected["electricityPeak"], "electricity peak");
    for (index, (zone, row)) in figures.zones.iter().zip(expected["zones"].as_array().expect("zones")).enumerate() {
        close(zone.heating_kwh, &row["heatingKwh"], "zone heating");
        close(zone.minimum_temperature_c, &row["minimumC"], "minimum");
        close(zone.maximum_temperature_c, &row["maximumC"], "maximum");
        assert_eq!(u64::from(zone.unmet_heating_hours), row["unmetHeatingHours"].as_u64().expect("unmet"));
        peak(zone.heating_peak, &row["heatingPeak"], "zone heating peak");
        assert_eq!((zone.below_heating_setpoint_hours, zone.above_cooling_setpoint_hours), [(8, 15), (19, 16)][index]);
        let daily = figures.series_values(&source, 1 + index);
        assert_eq!(daily.len(), 2);
        for (value, expected) in daily.iter().zip(row["dailyAirC"].as_array().expect("daily")) {
            close(*value, expected, "daily mean");
        }
    }
    assert_eq!(figures.location, "Zürich");
    assert!(figures.synthetic_weather);
    assert_eq!(figures.zones[1].spec.name, "Lager Süd");
    assert_eq!(figures.months().iter().map(|month| (month.0, month.1, month.2)).collect::<Vec<_>>(), vec![(1, 0, 24), (2, 24, 24)]);
    assert!(figures.is_approximate(EndUse::Fans) && !figures.is_approximate(EndUse::Heating));
    assert_eq!(figures.approximations, plan(&law).approximations);
    assert_eq!(figures.ignored_outputs, vec!["Zone Magic".to_string()]);
    assert_eq!(figures.load_hours(&source, Load::Heating)[47], 2.0 * 1470.0 + 565.0);
}

#[test]
fn a_run_in_progress_publishes_only_its_filled_hours_in_the_same_extent() {
    let law = law();
    let partial = run(&law, 10);
    let source = partial.bytes();
    let figures = LedgerFigures::read(&source).expect("readable partial ledger");
    assert_eq!(figures.hours_filled, 10);
    assert_eq!(figures.series_values(&source, 0).len(), 10);
    assert_eq!(figures.series_values(&source, 1).len(), 1);
    assert_eq!(source.len(), run(&law, 48).bytes().len());
    assert_eq!(source.len(), Ledger::extent(&plan(&law)).expect("extent"));
}

#[test]
fn every_read_stays_within_the_bounded_read_size_and_truncation_is_refused() {
    struct Bounded<'a>(&'a [u8]);
    impl LedgerSource for Bounded<'_> {
        fn len(&self) -> usize {
            self.0.len()
        }
        fn read(&self, offset: usize, target: &mut [u8]) -> bool {
            assert!(target.len() <= LEDGER_READ_BYTES);
            self.0.read(offset, target)
        }
    }
    let ledger = run(&law(), 48);
    let source = Bounded(ledger.bytes());
    let figures = LedgerFigures::read(&source).expect("bounded reads");
    assert_eq!(figures.carrier_hours(&source, Carrier::Electricity).len(), 48);
    assert_eq!(LedgerFigures::read(&&ledger.bytes()[..ledger.bytes().len() - 1]), None);
    assert_eq!(LedgerFigures::read(&&b"ESF2"[..]), None);
}

#[test]
fn output_variables_choose_the_published_series() {
    use crate::model::{OutputReportFrequency, OutputVariableSpec};
    let zones = plan(&law()).zones;
    let variable = |name: &str, key: &str, reporting_frequency| OutputVariableSpec { name: name.into(), key: key.into(), reporting_frequency };
    let (series, ignored) = requested_series(&[variable("zone mean air temperature", "office", OutputReportFrequency::Daily), variable("Zone Magic", "*", OutputReportFrequency::Hourly), variable("Zone Operative Temperature", "Attic", OutputReportFrequency::Hourly)], &zones);
    assert_eq!(series, vec![SeriesSpec { quantity: Quantity::AirTemperature, zone: Some(0), period: Period::Day }]);
    assert_eq!(ignored, vec!["Zone Magic".to_string(), "Zone Operative Temperature [Attic]".to_string()]);
    let (default, ignored) = requested_series(&[], &zones);
    assert_eq!(default.len(), 1 + 4 * zones.len());
    assert!(ignored.is_empty());
}

#[test]
fn comfort_vote_is_neutral_between_the_winter_and_summer_occupant() {
    assert_eq!(comfort_vote(24.0, 24.0, 0.5), 0.0);
    assert!(comfort_vote(32.0, 32.0, 0.5) > 0.5);
    assert!(comfort_vote(14.0, 14.0, 0.5) < -0.5);
}

#[test]
fn run_hours_follow_the_calendar_across_leap_days() {
    assert_eq!(date_of((2028, 2, 28), 24), (2028, 2, 29));
    assert_eq!(date_of((2026, 12, 31), 25), (2027, 1, 1));
}

#[test]
fn envelope_totals_publish_per_zone_and_close_the_air_balance() {
    let mut ledger = run(&law(), 48);
    ledger.add_envelope(0, 7_200_000.0, 3_600_000.0, 1_800_000.0);
    ledger.add_envelope(0, 3_600_000.0, 0.0, 0.0);
    assert!(!ledger.commit_envelope(0) && !ledger.commit_envelope(1) && ledger.commit_envelope(2));
    let source = ledger.bytes();
    let figures = LedgerFigures::read(&source).expect("readable ledger");
    let zone = &figures.zones[0];
    assert_eq!((zone.surface_loss_kwh, zone.surface_gain_kwh, zone.solar_kwh), (3.0, 1.0, 0.5));
    let expected = zone.heating_kwh - zone.cooling_kwh + 48.0 * 40.0 / 1000.0 + 1.0 - 3.0;
    assert!((zone.air_balance_remainder_kwh() - expected).abs() < 1e-9);
}

#[test]
fn ideal_loads_are_never_electricity() {
    let mut law = law();
    law["zones"].as_array_mut().expect("zones").truncate(1);
    let ledger = run(&law, 48);
    let source = ledger.bytes();
    let figures = LedgerFigures::read(&source).expect("readable ledger");
    let electricity: Vec<EndUse> = figures.meters.iter().filter(|meter| meter.carrier == Carrier::Electricity).map(|meter| meter.end_use).collect();
    assert_eq!(electricity, vec![EndUse::InteriorLighting, EndUse::InteriorEquipment, EndUse::Fans]);
    assert!(figures.fuels_kwh().iter().map(|(carrier, _)| *carrier).eq([Carrier::Electricity]));
    let own: f64 = (0..48).map(|hour| 2.0 * (line(&law["zones"][0]["lightingW"], hour) + 180.0) / 1000.0).sum();
    assert!((figures.consumed_energy_kwh() - own).abs() < 1e-9);
    assert!(figures.ideal_load_energy_kwh() > 0.0 && figures.carrier(Carrier::DistrictHeating).annual_kwh() == 0.0);
}

#[test]
fn real_equipment_books_purchased_energy_under_its_fuel() {
    let law = law();
    let mut ledger = run(&law, 0);
    ledger.begin_hour(1, 0.0);
    ledger.book(Carrier::NaturalGas, EndUse::Heating, 2000.0);
    ledger.book(Carrier::OtherFuel, EndUse::WaterSystems, 500.0);
    ledger.end_hour();
    let source = ledger.bytes();
    let figures = LedgerFigures::read(&source).expect("readable ledger");
    assert_eq!(figures.fuels_kwh(), vec![(Carrier::NaturalGas, 2.0), (Carrier::OtherFuel, 0.5)]);
    assert_eq!(figures.load(Load::Heating).peak.watts, 0.0);
}

#[test]
fn faces_publish_one_closed_month_after_the_other_with_their_scales() {
    let plan = LedgerPlan { zones: Vec::new(), series: Vec::new(), ignored_outputs: Vec::new(), approximations: Vec::new(), location: String::new(), synthetic_weather: true, start: (2026, 1, 31), hours: 48, sizing: None, faces: 2 };
    let mut ledger = Ledger::admit(&plan).expect("admitted");
    assert_eq!(ledger.bytes().len(), Ledger::extent(&plan).expect("extent"));
    for hour in 0..48 {
        ledger.begin_hour(date_of(plan.start, hour).1, 0.0);
        if hour % 24 == 23 {
            let total = f64::from(hour + 1) * 3_600_000.0;
            ledger.record_face(0, [total, 0.0, 0.0, 0.0]);
            ledger.record_face(1, [0.0, 0.0, 0.0, 2.0 * total]);
        }
        ledger.end_hour();
        if hour == 22 {
            assert!(FaceMonths::read(&ledger.bytes()).expect("faces").periods.is_empty());
        }
    }
    let source = ledger.bytes();
    let months = FaceMonths::read(&source).expect("faces");
    assert_eq!(months.periods, vec![(2026, 1), (2026, 2)]);
    assert_eq!(months.kwh(&source, 0, 1), Some([24.0, 0.0, 0.0, 0.0]));
    assert_eq!(months.kwh(&source, 1, 0), Some([0.0, 0.0, 0.0, 48.0]));
    assert_eq!((months.bounds[0], months.bounds[3]), ([0.0, 24.0], [0.0, 48.0]));
    assert_eq!(months.kwh(&source, 2, 0), None);
    assert!(LedgerFigures::read(&source).is_some());
}

#[test]
fn packed_readers_refuse_invalid_calendar_headers() {
    let mut plan = plan(&law());
    plan.faces = 1;
    let ledger = Ledger::admit(&plan).expect("admitted");
    let source = ledger.bytes();
    assert!(LedgerFigures::read(&source).is_some());
    assert!(FaceMonths::read(&source).is_some());
    for row in include_str!("../📅️date/🧪️tests/starts.csv").lines().skip(1) {
        let fields: [&str; 5] = row.split(',').collect::<Vec<_>>().try_into().unwrap();
        let [year, month, day, hours, valid] = fields;
        if valid == "true" { continue; }
        let mut bytes = source.to_vec();
        for (offset, field) in [(8, hours), (16, year), (20, month), (24, day)] {
            let value = field.parse::<u32>().unwrap().to_le_bytes();
            bytes[offset..offset + value.len()].copy_from_slice(&value);
        }
        assert!(LedgerFigures::read(&bytes.as_slice()).is_none(), "{row}");
        assert!(FaceMonths::read(&bytes.as_slice()).is_none(), "{row}");
    }
}

#[test]
fn design_loads_appear_zone_by_zone() {
    let law = law();
    let mut ledger = run(&law, 48);
    let sizing = ZoneSizing { heating: SizedLoad { load_w: 1000.0, flow_m3_s: 0.1 }, cooling: SizedLoad { load_w: 500.0, flow_m3_s: 0.05 } };
    ledger.record_sizing(0, sizing);
    let figures = LedgerFigures::read(&ledger.bytes()).expect("readable ledger");
    assert_eq!((figures.zones[0].sizing, figures.zones[1].sizing), (Some(sizing), None));
}
