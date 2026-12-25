//! 🧪️ Bundle laws: the language-neutral fixture's rows, values, shared schedules and refusals.

use super::*;
use crate::model::{EntityId, Model, Zone};

fn law() -> serde_json::Value {
    serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).expect("the bundle fixture is JSON")
}

fn selection(value: &serde_json::Value) -> Vec<String> {
    serde_json::from_value(value.clone()).expect("fixture selection")
}

/// 🏗️ The fixture's zones, one of which already holds a catalogue default load.
fn start() -> EnergyModelSnapshot {
    let law = law();
    let zone = |id: u64| Zone { id: EntityId(id as u32), name: format!("Zone {id}"), volume_m3: 30.0, multiplier: 1, conditioned: true, part_of_total_floor_area: true };
    let model = Model { zones: law["zones"].as_array().unwrap().iter().map(|id| zone(id.as_u64().unwrap())).collect(), ..Model::default() };
    let mut snapshot = EnergyModelSnapshot::from_model(&model).expect("admissible fixture model");
    let preset = &law["preset"];
    let steps = create(&snapshot.model.read(), preset["family"].as_str().unwrap(), "", &preset["zone"].to_string()).expect("preset load");
    advance(&mut snapshot, &steps).expect("preset applies");
    snapshot
}

fn number(row: &[(String, DslValue)], input: &str) -> f64 {
    row.iter().find(|(field, _)| camel(field) == input).and_then(|(_, value)| value.as_f64()).unwrap_or_else(|| panic!("{input}"))
}

fn noon_monday(view: &EnergyModelView<'_>, weekly: u32) -> f64 {
    let find = |family: &str, id: u32| (0..count(view, family)).filter_map(|index| row(view, family, index)).find(|row| number_of(row, "id") == Some(id)).expect("schedule row");
    let daily = value_of(&find("weekly", weekly), "daily_schedule_ids").and_then(DslValue::as_array).and_then(|days| days[1].as_u64()).expect("Monday") as u32;
    value_of(&find("daily", daily), "hourly_values").and_then(DslValue::as_array).and_then(|hours| hours[12].as_f64()).expect("noon")
}

#[test]
fn a_bundle_sets_every_selected_zone_once_with_shared_schedules() {
    for case in law()["cases"].as_array().unwrap() {
        let key = case["bundle"].as_str().unwrap();
        for locale in [Locale::En, Locale::De] {
            let before = start();
            let chosen = selection(&case["selection"]);
            let steps = apply(&before, key, &chosen, locale).unwrap_or_else(|refusal| panic!("{key}: {refusal:?}"));
            let mut after = before.clone();
            advance(&mut after, &steps).expect("the steps apply");
            let view = after.model.read();
            let zones: Vec<u32> = serde_json::from_value(case["zones"].clone()).unwrap();
            assert_eq!(selected_zones(&view, &chosen), zones);
            assert_eq!(problems::problems(&view), Vec::new(), "{key}");
            for zone in &zones {
                for (family, expected) in case["rowsPerZone"].as_object().unwrap() {
                    assert_eq!(of_zone(&view, family, *zone).len() as u64, expected.as_u64().unwrap(), "{key} {family} {zone}");
                }
                for (family, values) in case["values"].as_object().unwrap() {
                    let rows = of_zone(&view, family, *zone);
                    for (input, expected) in values.as_object().unwrap() {
                        assert_eq!(number(&rows[0], input), expected.as_f64().unwrap(), "{key} {input}");
                    }
                }
                if let Some(setpoints) = case.get("setpointsMondayNoonC") {
                    let thermostat = &of_zone(&view, "thermostats", *zone)[0];
                    for (at, field) in ["heating_setpoint_schedule_id", "cooling_setpoint_schedule_id"].iter().enumerate() {
                        assert_eq!(noon_monday(&view, number_of(thermostat, field).unwrap()), setpoints[at].as_f64().unwrap());
                    }
                }
            }
            for (family, added) in case["addedSchedules"].as_object().unwrap() {
                assert_eq!((count(&view, family) - count(&before.model.read(), family)) as u64, added.as_u64().unwrap(), "{key} {family}");
            }
            assert!(apply(&after, key, &chosen, locale).is_err(), "{key}: applying again changes nothing");
        }
    }
}

#[test]
fn refusals_name_the_reason_in_both_languages() {
    for case in law()["refusals"].as_array().unwrap() {
        let refusal = apply(&start(), case["bundle"].as_str().unwrap(), &selection(&case["selection"]), Locale::En).expect_err("refused");
        assert!(refusal.en.contains(case["en"].as_str().unwrap()) && refusal.de.contains(case["de"].as_str().unwrap()), "{refusal:?}");
    }
}

#[test]
fn every_bundle_names_sourced_zone_entries() {
    for bundle in bundles() {
        assert!(!bundle.label.en.is_empty() && !bundle.label.de.is_empty(), "{}", bundle.bundle);
        assert_eq!(bundle.entries().count(), bundle.items.len(), "{}", bundle.bundle);
        assert!(bundle.entries().all(|item| item.zone && !item.source.is_empty()), "{}", bundle.bundle);
    }
}
