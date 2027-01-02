//! 🧪️ Catalogue laws: one id space, every family creatable and deletable, refusals that follow the mutations, live
//! problems that agree with `Model::validate`, and library entries that carry their sources' values.

use super::*;
use crate::model::{EntityId, Model, Surface, Zone};
use protocol::{ColdMutation as _, Mutation as _};

fn law() -> serde_json::Value {
    serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).expect("the catalogue fixture is JSON")
}

fn snapshot_of(model: &Model) -> EnergyModelSnapshot {
    EnergyModelSnapshot::from_model(model).expect("admissible fixture model")
}

fn demo() -> Model {
    crate::examples::demo::model()
}

#[test]
fn fan_efficiency_edit_uses_percent_and_preserves_the_original() {
    let snapshot = snapshot_of(&crate::examples::bestest_650::model());
    let before = plain(&snapshot);
    for (text, valid) in [("0", false), ("-1", false), ("101", false), ("NaN", false), ("0.1", true), ("60", true), ("100", true)] {
        assert_eq!(fan_efficiency_admissible(text), valid, "{text}");
    }
    assert_eq!(plain(&snapshot), before);
    let next = apply(&snapshot, &set(&snapshot.model.read(), "64", "fan_total_efficiency", "75").unwrap());
    assert_eq!(plain(&next)["mechanical_ventilations"][0]["fan_total_efficiency"].as_f64(), Some(0.75));
    assert_eq!(plain(&snapshot), before);
}

fn plain(snapshot: &EnergyModelSnapshot) -> serde_json::Value {
    serde_json::from_str::<serde_json::Value>(&semio_framework_pack_json::to_json_string(snapshot)).expect("the snapshot is JSON")["model"].clone()
}

fn apply(snapshot: &EnergyModelSnapshot, steps: &[EnergyModelMutation]) -> EnergyModelSnapshot {
    let mut next = snapshot.clone();
    for step in steps {
        let outcome = step.diff(&next);
        assert!(outcome.messages().iter().all(|message| message.code.0.as_str() == "mutation.cascade"), "the step applies cleanly: {:?}", outcome.messages());
        next = protocol::apply_diff_cold(outcome.diff(), &next).expect("diff applies");
    }
    next
}

fn created(snapshot: &EnergyModelSnapshot, family: &str, parent: &str) -> EnergyModelSnapshot {
    let steps = create(&snapshot.model.read(), family, "", parent).unwrap_or_else(|refusal| panic!("{family}: {refusal:?}"));
    apply(snapshot, &steps)
}

/// ⏰ An individual hour produces one atomic replacement and preserves the other 23 authored values.
#[test]
fn daily_hour_edit_preserves_the_remaining_profile() {
    let snapshot = created(&snapshot_of(&demo()), "daily", "");
    let view = snapshot.model.read();
    let family = families().iter().find(|family| family.family == "daily").unwrap();
    let index = count(&view, "daily") - 1;
    let held = row(&view, "daily", index).unwrap();
    let target = target_id(family, &held, index);
    for (field, value) in [("hourly_values:24", "0"), ("hourly_values:-1", "0"), ("hourly_values:8", "NaN")] {
        assert!(set(&view, &target, field, value).is_err());
    }
    let steps = set(&view, &target, "hourly_values:8", "0").unwrap();
    assert_eq!(steps.len(), 1);
    let result = apply(&snapshot, &steps);
    let mut expected = plain(&snapshot)["schedules"]["daily"][index]["hourly_values"].as_array().unwrap().clone();
    expected[8] = serde_json::json!(0.0);
    assert_eq!(plain(&result)["schedules"]["daily"][index]["hourly_values"], serde_json::Value::Array(expected));
}

/// 🎄️ The optional holiday reference accepts an offered daily schedule and clears again.
#[test]
fn annual_holiday_reference_round_trips_an_offered_daily_schedule() {
    let law = &law()["holidayReference"];
    let snapshot = created(&snapshot_of(&demo()), "daily", "");
    let snapshot = created(&snapshot, "annual", "");
    let view = snapshot.model.read();
    let family = families().iter().find(|family| family.family == "annual").unwrap();
    let index = count(&view, "annual") - 1;
    let row = row(&view, "annual", index).unwrap();
    let target = target_id(family, &row, index);
    let field = law["field"].as_str().unwrap();
    let input = fields(family, &row).into_iter().find(|item| item.name == field).unwrap().input.unwrap();
    assert!(input.optional);
    assert_eq!(input.references, vec![law["kind"].as_str().unwrap()]);
    let options = targets(&view, &input.references, Locale::En);
    let selected = &options.last().unwrap().0;
    let expected = parse_reference(selected).unwrap();
    let next = apply(&snapshot, &set(&view, &target, field, selected).unwrap());
    assert_eq!(plain(&next)["schedules"]["annual"][index][field].as_u64(), Some(expected.into()));
    let cleared = apply(&next, &set(&next.model.read(), &target, field, law["empty"].as_str().unwrap()).unwrap());
    assert!(plain(&cleared)["schedules"]["annual"][index][field].is_null());
}

/// 🆔️ Zones 1 and 2 with surface 3 must mint 4, checked against an independent walk over the serialised model.
#[test]
fn one_id_space_spans_every_entity_collection() {
    let law = &law()["idCollision"];
    let zone = |id: u64| Zone { id: EntityId(id as u32), name: format!("Zone {id}"), volume_m3: 30.0, multiplier: 1, conditioned: true, part_of_total_floor_area: true };
    let mut model = Model { zones: law["zones"].as_array().unwrap().iter().map(|id| zone(id.as_u64().unwrap())).collect(), ..Model::default() };
    model.surfaces = law["surfaces"].as_array().unwrap().iter().map(|id| Surface { id: EntityId(id.as_u64().unwrap() as u32), zone_id: EntityId(1), ..demo().surfaces[0].clone() }).collect();
    let snapshot = snapshot_of(&model);
    let independent = ["zones", "surfaces"].iter().flat_map(|key| plain(&snapshot)[*key].as_array().unwrap().iter().map(|row| row["id"].as_u64().unwrap()).collect::<Vec<_>>()).max().unwrap() + 1;
    let expected = law["nextEntityId"].as_u64().unwrap();
    assert_eq!(independent, expected);
    assert_eq!(u64::from(next_entity_id(&snapshot.model.read())), expected);
    let after = created(&snapshot, "zones", "");
    assert_eq!(plain(&after)["zones"].as_array().unwrap().last().unwrap()["id"].as_u64(), law["createdZoneId"].as_u64());
}

#[test]
fn every_family_has_both_authored_languages_and_both_leaves() {
    for family in families() {
        for text in [&family.label, &family.plural] {
            assert!(!text.en.is_empty() && !text.de.is_empty(), "{}", family.family);
        }
        assert!(create_leaf(&family.family).is_some(), "{} has no create mutation", family.family);
        assert!(delete_leaf(&family.family).is_some(), "{} has no delete mutation", family.family);
        assert!(groups().iter().any(|group| group.group == family.group), "{}", family.family);
    }
}

/// ➕️ Every family can be created on the demo model (table order supplies prerequisites), is then listed and
/// resolvable by its target id, and can be deleted again.
#[test]
fn every_family_is_created_listed_resolved_and_deleted() {
    let mut snapshot = snapshot_of(&demo());
    for first in ["daily", "materials", "glazing_materials", "gas_materials", "spaces", "air_loops"] {
        snapshot = created(&snapshot, first, "");
    }
    for family in families() {
        let key = family.family.as_str();
        let before = count(&snapshot.model.read(), key);
        let next = created(&snapshot, key, "");
        let view = next.model.read();
        assert_eq!(count(&view, key), before + 1, "{key} is created");
        let row = row(&view, key, before).expect("the new row");
        let target = target_id(family, &row, before);
        let (found, index) = resolve(&view, &target).unwrap_or_else(|| panic!("{key}: {target} resolves"));
        assert_eq!((found.family.as_str(), index), (key, before));
        let removed = apply(&next, &delete(&view, &target).unwrap_or_else(|refusal| panic!("{key}: {refusal:?}")));
        assert_eq!(count(&removed.model.read(), key), before, "{key} is deleted");
    }
}

/// ⛔️ A delete is refused exactly when the delete mutation itself refuses, and the refusal names what still refers.
#[test]
fn refusals_follow_the_delete_mutations() {
    let snapshot = snapshot_of(&demo());
    let view = snapshot.model.read();
    for family in families().iter().filter(|family| family.id_space == "entity" || family.id_space == "schedule") {
        for index in 0..count(&view, &family.family) {
            let row = row(&view, &family.family, index).expect("row");
            let leaf = delete_leaf(&family.family).expect("delete leaf");
            let step = mutation(&leaf.tag, vec![("id".into(), value_of(&row, "id").expect("id").clone())]).expect("delete mutation");
            let refused = step.diff(&snapshot).messages().iter().any(|message| message.code.0.as_str() == "mutation.target-referenced");
            let listed = !referencers(&view, family, index, Locale::En).is_empty();
            assert_eq!(listed, refused, "{} {index}: the reference scan and the mutation rule agree", family.family);
        }
    }
    for case in law()["refusals"].as_array().unwrap() {
        let refusal = delete(&view, case["target"].as_str().unwrap()).expect_err("still referenced");
        for name in case["names"].as_array().unwrap() {
            assert!(refusal.en.contains(name.as_str().unwrap()) && refusal.de.contains(name.as_str().unwrap()), "{refusal:?}");
        }
    }
}

#[test]
fn a_field_edit_becomes_one_native_mutation_in_the_shown_unit() {
    let snapshot = snapshot_of(&demo());
    let view = snapshot.model.read();
    let zone = ids(&view, "zones").next().unwrap().to_string();
    let next = apply(&snapshot, &set(&view, &zone, "volume_m3", "125.5").expect("volume edit"));
    assert_eq!(plain(&next)["zones"][0]["volume_m3"].as_f64(), Some(125.5));
    assert!(set(&view, &zone, "volume_m3", "many").is_err());
    assert!(set(&view, "999999", "volume_m3", "1").is_err());
}

fn broken(case: &str) -> Model {
    let mut model = demo();
    match case {
        "zoneVolume" => model.zones[0].volume_m3 = 0.0,
        "danglingConstruction" => model.surfaces[0].construction_id = EntityId(9_999),
        "duplicateZoneName" => {
            let mut twin = model.zones[0].clone();
            twin.id = EntityId(9_000);
            model.zones.push(twin);
        }
        "emptyConstruction" => model.constructions[0].layer_material_ids.clear(),
        "glazingOptics" => model.glazing_materials[0].solar_reflectance_front = 0.9,
        "noZones" => model = Model::default(),
        other => panic!("unknown case {other}"),
    }
    model
}

/// 🩺️ Clean examples report nothing; every broken case is reported in both languages and by `Model::validate` too.
#[test]
fn problems_agree_with_model_validate() {
    for model in [demo(), crate::examples::bestest_600::model(), crate::examples::bestest_900::model()] {
        assert!(model.validate().is_ok());
        assert_eq!(problems::problems(&snapshot_of(&model).model.read()), Vec::new());
    }
    for case in law()["problems"].as_array().unwrap() {
        let key = case["break"].as_str().unwrap();
        let model = broken(key);
        assert!(model.validate().is_err(), "{key}: the engine refuses it");
        let found = problems::problems(&snapshot_of(&model).model.read());
        assert!(found.iter().any(|problem| problem.en.contains(case["en"].as_str().unwrap()) && problem.de.contains(case["de"].as_str().unwrap())), "{key}: {found:?}");
    }
}

fn one_zone() -> EnergyModelSnapshot {
    created(&snapshot_of(&Model::default()), "zones", "")
}

/// 📚️ Every entry inserts into a one-zone model, records its source, and leaves a model without problems.
#[test]
fn every_library_entry_inserts_cleanly_and_names_its_source() {
    for item in library::items() {
        assert!(!item.source.is_empty() && !item.label.en.is_empty() && !item.label.de.is_empty(), "{}", item.item);
        let snapshot = one_zone();
        let zone = ids(&snapshot.model.read(), "zones").next().unwrap().to_string();
        let steps = library::insert(&snapshot.model.read(), &item.item, &zone, Locale::En).unwrap_or_else(|refusal| panic!("{}: {refusal:?}", item.item));
        let next = apply(&snapshot, &steps);
        assert_eq!(problems::problems(&next.model.read()), Vec::new(), "{}", item.item);
    }
}

/// 🧮️ Inserted BESTEST constructions reach the layer resistances of their source tables.
#[test]
fn library_constructions_carry_their_source_resistances() {
    for case in law()["library"].as_array().unwrap() {
        let snapshot = one_zone();
        let next = apply(&snapshot, &library::insert(&snapshot.model.read(), case["item"].as_str().unwrap(), "", Locale::De).expect("insert"));
        let model = plain(&next);
        let layers = model["constructions"][0]["layer_material_ids"].as_array().unwrap();
        assert_eq!(layers.len() as u64, case["layers"].as_u64().unwrap());
        let resistance: f64 = layers.iter().map(|id| {
            let material = model["materials"].as_array().unwrap().iter().find(|material| material["id"] == *id).expect("layer material");
            material["thickness_m"].as_f64().unwrap() / material["conductivity_w_m_k"].as_f64().unwrap()
        }).sum();
        assert!((resistance - case["resistanceM2KW"].as_f64().unwrap()).abs() < 1e-5, "{resistance}");
    }
}

#[test]
fn inserting_twice_reuses_identical_entries() {
    let snapshot = one_zone();
    let once = apply(&snapshot, &library::insert(&snapshot.model.read(), "double-clear-air", "", Locale::En).expect("insert"));
    assert!(library::insert(&once.model.read(), "double-clear-air", "", Locale::En).is_err());
}

#[test]
fn the_coverage_notes_come_from_the_engine_declaration() {
    for family in families() {
        let declared = coverage_of(&family.family).map(|entry| entry.level);
        assert_eq!(family_note(&family.family, Locale::En).is_some(), declared.is_some_and(|level| level != CoverageLevel::Honoured), "{}", family.family);
        assert_eq!(family_note(&family.family, Locale::En).is_some(), family_note(&family.family, Locale::De).is_some());
    }
}

#[test]
fn output_rows_show_cadence_and_support_add_edit_delete() {
    let mut model = demo();
    model.output_variables.clear();
    let first = created(&snapshot_of(&model), "output_variables", "");
    let daily = apply(&first, &set(&first.model.read(), "o0", "reporting_frequency", "Daily").unwrap());
    let both = created(&daily, "output_variables", "");
    let view = both.model.read();
    let family = family("output_variables").unwrap();
    let input = create_leaf("output_variables").unwrap().input("reportingFrequency").unwrap();
    for (index, frequency) in ["Daily", "Hourly"].into_iter().enumerate() {
        let row = row(&view, "output_variables", index).unwrap();
        let option = input.options.iter().find(|(id, _)| id == frequency).unwrap();
        for locale in [Locale::En, Locale::De] {
            assert_eq!(title(&view, family, &row, index, locale), format!("Zone Mean Air Temperature · * · {}", option.1.get(locale)));
        }
    }
    let removed = apply(&both, &delete(&view, "o1").unwrap());
    assert_eq!(plain(&removed)["output_variables"].as_array().unwrap().len(), 1);
    assert_eq!(plain(&removed)["output_variables"][0]["reporting_frequency"], "Daily");
}
