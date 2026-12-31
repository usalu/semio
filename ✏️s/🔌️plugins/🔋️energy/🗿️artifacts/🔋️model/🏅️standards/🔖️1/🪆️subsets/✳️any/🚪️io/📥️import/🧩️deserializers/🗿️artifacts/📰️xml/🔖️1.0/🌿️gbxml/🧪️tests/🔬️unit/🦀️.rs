use super::*;
use semio_framework_pack_json::{parse, JsonMemberPolicy, Value};

const IMPERIAL: &str = include_str!("../🧫️fixtures/imperial-two-rooms.xml");
const EXPECTED: &str = include_str!("../🧫️fixtures/expected.json");

fn expected() -> Value {
    parse(EXPECTED, JsonMemberPolicy::Reject).expect("expected.json")
}

fn number(value: &Value, key: &str) -> f64 {
    value.get(key).and_then(Value::as_f64).unwrap_or_else(|| panic!("{key} is missing"))
}

fn close(actual: f64, expected: f64, what: &str) {
    assert!((actual - expected).abs() <= 1e-5 * expected.abs().max(1.0), "{what}: {actual} != {expected}");
}

fn matches_the_independent_reading(text: &str, case: &str) -> (Model, Vec<Notice>) {
    let (model, notices) = decode_model(text).expect("decode");
    let expected = expected();
    let facts = expected.get(case).expect("case");
    let openings: f64 = model.fenestrations.iter().map(|window| window.area_m2).sum();
    let surfaces: f64 = model.surfaces.iter().map(|surface| area(&surface.vertices_m)).sum();
    for (key, actual) in [
        ("zones", model.zones.len() as f64),
        ("spaces", model.spaces.len() as f64),
        ("surfaces", model.surfaces.len() as f64),
        ("surfaceAreaM2", surfaces),
        ("windows", model.fenestrations.len() as f64),
        ("windowAreaM2", openings),
        ("shades", model.shading_surfaces.len() as f64),
        ("volumeM3", model.zones.iter().map(|zone| zone.volume_m3).sum()),
        ("floorAreaM2", model.spaces.iter().map(|space| space.floor_area_m2).sum()),
    ] {
        close(actual, number(facts, key), &format!("{case} {key}"));
    }
    assert!(model.validate().is_ok(), "{case}: {:?}", model.validate().err());
    (model, notices)
}

#[test]
fn imperial_quantities_arrive_in_si_units() {
    let (model, _) = matches_the_independent_reading(IMPERIAL, "imperial-two-rooms");
    let expected = expected();
    let quantities = expected.get("quantities").expect("quantities");
    let brick = model.materials.iter().find(|material| material.name == "Brick").expect("brick");
    close(brick.thickness_m, number(quantities, "brickThicknessM"), "thickness");
    close(brick.conductivity_w_m_k, number(quantities, "brickConductivityWMK"), "conductivity");
    close(brick.density_kg_m3, number(quantities, "brickDensityKgM3"), "density");
    close(brick.specific_heat_j_kg_k, number(quantities, "brickSpecificHeatJKgK"), "specific heat");
    let insulation = model.materials.iter().find(|material| material.name == "Batt R13").expect("insulation");
    close(insulation.thickness_m / insulation.conductivity_w_m_k, number(quantities, "insulationResistanceM2KW"), "resistance");
    let window = &model.fenestrations[0];
    close(window.u_value_w_m2k, number(quantities, "windowUWM2K"), "window U");
    close(window.vlt, number(quantities, "visibleTransmittance"), "visible transmittance");
    close(window.sill_height_m, number(quantities, "windowSillM"), "sill");
    close(window.height_m, number(quantities, "windowHeightM"), "height");
    close(model.lighting[0].watts_per_area, number(quantities, "lightingWM2"), "lighting");
    close(model.people[0].people_per_area, number(quantities, "peoplePerM2"), "people");
    let activity = model.schedules.constant_value(model.people[0].activity_schedule_id).expect("activity");
    close(activity, number(quantities, "personHeatW"), "person heat");
    let thermostat = &model.thermostats[0];
    close(model.schedules.constant_value(thermostat.heating_setpoint_schedule_id).expect("heating"), number(quantities, "heatingSetpointC"), "heating setpoint");
    close(model.schedules.constant_value(thermostat.cooling_setpoint_schedule_id).expect("cooling"), number(quantities, "coolingSetpointC"), "cooling setpoint");
    close(model.ideal_loads[0].outdoor_air_per_person_m3_s, number(quantities, "outdoorAirPerPersonM3S"), "outdoor air");
    close(model.site.elevation_m, number(quantities, "elevationM"), "elevation");
    assert_eq!((model.site.latitude_deg, model.site.north_axis_deg, model.site.time_zone_hours), (39.75, 15.0, -7.0));
}

#[test]
fn adjacency_orientation_and_schedules_are_kept() {
    let (model, _) = decode_model(IMPERIAL).expect("decode");
    for surface in &model.surfaces {
        if let OutsideBoundary::Interzone(partner) = surface.outside_boundary_condition {
            let other = model.surfaces.iter().find(|candidate| candidate.id == partner).expect("partner");
            assert_eq!(other.outside_boundary_condition, OutsideBoundary::Interzone(surface.id));
            assert!(dot(newell(&surface.vertices_m), newell(&other.vertices_m)) < 0.0, "the two sides face each other");
        }
    }
    let north = model.surfaces.iter().find(|surface| surface.name == "b-north").expect("b-north");
    assert!(newell(&north.vertices_m)[1] > 0.0, "an inward wound wall is turned outward");
    assert_eq!(model.zones.iter().map(|zone| zone.conditioned).collect::<Vec<_>>(), vec![true, false]);
    assert_eq!(model.schedules.weekly.len(), 1, "weekdays and weekend differ");
    assert_eq!(model.lighting[0].schedule_id, model.schedules.weekly[0].id);
}

#[test]
fn every_loss_is_noticed_with_type_and_name() {
    let (_, notices) = decode_model(IMPERIAL).expect("decode");
    let about: Vec<(String, String, String)> = notices.iter().map(|notice| (notice.code.as_str().to_string(), crate::export::report::object_of(notice).0.to_string(), crate::export::report::object_of(notice).1.to_string())).collect();
    for (code, kind, name) in [
        ("gbxml.opening.skipped", "Opening", "East door"),
        ("gbxml.surface.construction-assumed", "Surface", "a-roof"),
        ("gbxml.element.ignored", "gbXML", "document"),
        ("gbxml.name.changed", "Space", "Store; north"),
        ("gbxml.infiltration.assumed-natural", "Zone", "Office zone"),
        ("gbxml.infiltration.unset", "Zone", "Store zone"),
    ] {
        assert!(about.contains(&(code.to_string(), kind.to_string(), name.to_string())), "{code} {kind} {name} is missing from {about:?}");
    }
    assert!(notices.iter().all(|notice| !notice.text.en.is_empty() && !notice.text.de.is_empty()));
}

#[test]
fn air_change_rates_become_infiltration_weighted_by_space_volume() {
    let (model, notices) = decode_model(include_str!("../🧫️fixtures/air-changes.xml")).expect("decode");
    let expected = expected();
    let rates = expected.get("airChanges").and_then(|cases| cases.get("air-changes")).expect("rates");
    for zone in &model.zones {
        let infiltration = model.infiltrations.iter().find(|infiltration| infiltration.zone_id == zone.id);
        match rates.get(&zone.name).and_then(Value::as_f64) {
            Some(rate) => {
                let infiltration = infiltration.expect("a stated rate");
                assert_eq!(infiltration.method, InfiltrationMethod::ScheduledAch);
                close(infiltration.design_flow_ach, rate, &zone.name);
            }
            None => assert!(infiltration.is_none(), "{}: unset stays unset", zone.name),
        }
    }
    let about: Vec<(&str, &str)> = notices.iter().map(|notice| (notice.code.as_str(), crate::export::report::object_of(notice).1)).collect();
    for wanted in [("gbxml.infiltration.partly-stated", "z2"), ("gbxml.infiltration.unset", "z3"), ("gbxml.infiltration.blower-door", "e"), ("gbxml.infiltration.volume-missing", "z4"), ("gbxml.infiltration.assumed-natural", "z1")] {
        assert!(about.contains(&wanted), "{wanted:?} is missing from {about:?}");
    }
}

#[test]
fn the_bim_gbxml_exports_open() {
    for (case, text) in [
        ("bim-box", include_str!("../../../../../../../../../../../../../../../../🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🌿️gbxml/🏠️box/gbxml.xml")),
        ("bim-stack", include_str!("../../../../../../../../../../../../../../../../🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🌿️gbxml/🧱️stack/gbxml.xml")),
        ("bim-zoning", include_str!("../../../../../../../../../../../../../../../../🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🌿️gbxml/🏘️zoning/gbxml.xml")),
    ] {
        matches_the_independent_reading(text, case);
    }
}

#[test]
fn an_imported_gbxml_model_exports_to_energyplus_files() {
    let imported = deserialize_bytes(IMPERIAL.as_bytes()).expect("import");
    crate::export::epjson::serialize_noticed(&imported.value).expect("epJSON");
    crate::export::idf::serialize(&imported.value).expect("IDF");
}

#[test]
fn what_is_not_gbxml_is_refused() {
    assert!(decode_model("<html/>").is_err());
    assert!(decode_model("<gbXML/>").is_err());
    assert!(deserialize_bytes(&[0xff]).is_err());
}

/// 🌐️ A gbXML file another tool wrote. Add it beside `third-party/🔣️.json` with a row `{ "name", "file", "source", "licence" }`, run `🐍️.py` to add its independently read facts to `expected.json`, and remove the ignore.
#[test]
#[ignore = "missing check: no third-party gbXML fixture with a recorded source and licence is committed yet"]
fn third_party_gbxml_files_open() {
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../🧩️deserializers/🗿️artifacts/📰️xml/🔖️1.0/🌿️gbxml/🧪️tests/🧫️fixtures/third-party");
    let manifest = parse(&std::fs::read_to_string(folder.join("🔣️.json")).expect("manifest"), JsonMemberPolicy::Reject).expect("manifest JSON");
    let rows = manifest.get("files").and_then(Value::as_array).expect("files");
    assert!(!rows.is_empty(), "no third-party file is listed");
    for row in rows {
        let text = |key: &str| row.get(key).and_then(Value::as_str).filter(|value| !value.is_empty()).unwrap_or_else(|| panic!("a third-party row needs {key}"));
        let (name, file, _, _) = (text("name"), text("file"), text("source"), text("licence"));
        matches_the_independent_reading(&std::fs::read_to_string(folder.join(file)).expect(name), name);
    }
}

#[test]
fn routes_xml_by_its_parsed_root() {
    let cases = parse(include_str!("../🧫️fixtures/root-route.json"), JsonMemberPolicy::Reject).expect("root route fixture");
    for row in cases.as_array().expect("root cases") {
        let name = row.get("kind").and_then(Value::as_str).expect("case name");
        let text = row.get("xml").and_then(Value::as_str).expect("case XML");
        let accepted = row.get("accepted").and_then(Value::as_bool).expect("case disposition");
        let outcome = read_root(text);
        assert_eq!(outcome.is_ok(), accepted, "{name}: {outcome:?}");
        if !accepted {
            assert!(matches!(outcome, Err(GbxmlImportError::NotGbxml)), "{name}: {outcome:?}");
        }
        for little in [true, false] {
            let bytes: Vec<_> = std::iter::once(0xfeff).chain(text.encode_utf16())
                .flat_map(|unit| if little { unit.to_le_bytes() } else { unit.to_be_bytes() }).collect();
            let document = xml_document_from_bytes_if_root(&bytes, accepts_root).expect(name);
            assert_eq!(document.is_some(), accepted, "{name}, UTF-16 LE={little}");
        }
    }

    assert!(matches!(read_root("<project><unclosed"), Err(GbxmlImportError::NotGbxml)));
    assert!(matches!(read_root("<gbXML><unclosed"), Err(GbxmlImportError::Invalid(_))));
}
