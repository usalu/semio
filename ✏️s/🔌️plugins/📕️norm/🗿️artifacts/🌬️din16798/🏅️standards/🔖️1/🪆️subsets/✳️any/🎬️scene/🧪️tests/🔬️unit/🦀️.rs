use super::*;
use scene::projection_kit::test_support::{assert_golden, assert_basis_follows_annex, assert_diagram_laws, assert_handle_laws, assert_scene_laws, entity, revision};
use scene::{canonical_json, Diagram2d, Series, Validate};
use std::collections::BTreeSet;

/// 🧾️ The report as the product draws it: the units of the document, every check filed under its owner.
fn report_of(document: &Din16798Snapshot) -> CheckReport {
    norm::incremental_evaluation::evaluate_units::<checks::Din16798Units>(document)
}

fn scene_of(document: &Din16798Snapshot) -> StructuralScene {
    let report = report_of(document);
    project(&SceneInput { document, report: &report, revision: revision() })
}

fn fixtures() -> Vec<(&'static str, Din16798Snapshot)> {
    let mut two_systems = Din16798Snapshot::compliant_office();
    let mut second = two_systems.zones[0].clone();
    second.id = "zone-meeting".into();
    second.name = "Meeting room".into();
    second.comfort_category = "I".into();
    second.floor_area_m2 = 60.0;
    second.occupants = 8;
    two_systems.zones.push(second);
    vec![
        ("compliant", Din16798Snapshot::compliant_office()),
        ("residential", Din16798Snapshot::residential_method3()),
        ("noncompliant", Din16798Snapshot::noncompliant_office()),
        ("two-zones", two_systems),
        ("empty", Din16798Snapshot { zones: vec![], vent_systems: vec![], ..Din16798Snapshot::compliant_office() }),
    ]
}

#[test]
fn the_scene_of_every_fixture_validates() {
    for (name, document) in fixtures() {
        let scene = scene_of(&document);
        assert_scene_laws(&scene);
        assert_eq!(scene.validate(), Ok(()), "violations in {name}");
    }
}

#[test]
fn ids_are_unique_and_layers_exist() {
    for (name, document) in fixtures() {
        let scene = scene_of(&document);
        let ids: BTreeSet<_> = scene.entities.iter().map(|e| e.entity.id.clone()).collect();
        assert_eq!(ids.len(), scene.entities.len(), "{name}");
        let layers: BTreeSet<_> = scene.layers.iter().map(|l| l.id.as_str()).collect();
        assert!(scene.entities.iter().all(|e| layers.contains(e.layer.as_str())), "{name}");
    }
}

#[test]
fn projection_is_deterministic() {
    let document = Din16798Snapshot::noncompliant_office();
    assert_eq!(canonical_json(&scene_of(&document)), canonical_json(&scene_of(&document)));
}

#[test]
fn the_live_scene_equals_the_plain_projection() {
    for (name, document) in fixtures() {
        let report = report_of(&document);
        let (mut live, mut full) = (live_scene_of(&document, &report), full_scene_of(&document, &report));
        live.revision = SceneRevision { document_seq: 0, report_seq: 0 };
        full.revision = SceneRevision { document_seq: 0, report_seq: 0 };
        assert_eq!(canonical_json(&live), canonical_json(&full), "{name}");
    }
}

/// 🚨️ The live scene of the new document, of every shipped example under both annexes, of a document with every record and of one without a row is accepted by the validator and draws as many entities as the plain projection.
#[test]
fn no_shipped_document_is_drawn_with_a_refusal_note() {
    let mut every_record = Din16798Snapshot::compliant_office();
    unoccupied(&mut every_record);
    fan_year(&mut every_record);
    steady(&mut every_record);
    let emptied = Din16798Snapshot { zones: vec![], vent_systems: vec![], envelope_pressure_test: None, site_wind: None, steady_pressure: None, ..every_record.clone() };
    let mut documents = fixtures();
    documents.extend([("new", Din16798Snapshot::default()), ("every-record", every_record), ("emptied", emptied)]);
    for (name, document) in documents {
        for annex in [norm::AnnexChoice::En, norm::AnnexChoice::De] {
            let document = Din16798Snapshot { annex, ..document.clone() };
            let report = report_of(&document);
            let (live, plain) = (live_scene_of(&document, &report), scene_of(&document));
            assert!(live.annotations.iter().all(|note| note.id() != scene::projection::refusal::REFUSAL_NOTE_ID), "{name}, {annex:?}: {}", live.description.en);
            assert_eq!(live.entities.len(), plain.entities.len(), "{name}, {annex:?}");
            assert_eq!(live.entities.len(), 1 + document.zones.len() + document.vent_systems.len(), "{name}, {annex:?}: the site and every row are drawn");
        }
    }
}

#[test]
fn every_row_of_the_document_is_a_scene_entity() {
    for (name, document) in fixtures() {
        let scene = scene_of(&document);
        let ids: BTreeSet<_> = scene.entities.iter().map(|e| e.entity.id.as_str()).collect();
        for entity in entities_of(&document) {
            assert!(ids.contains(entity.id.as_str()), "{name}: {} is not drawn", entity.id);
        }
    }
}

#[test]
fn a_room_is_a_box_of_its_floor_area_coloured_by_its_category() {
    let mut document = Din16798Snapshot::compliant_office();
    let scene = scene_of(&document);
    let room = entity(&scene, "zone-office");
    let scene::Geometry::Solid(scene::SolidGeometry { shape: scene::SolidShape::Box { size, .. } }) = &room.geometry else { panic!("zone-office is no box") };
    assert!((size.x * size.y - document.zones[0].floor_area_m2).abs() < 1e-9, "the footprint draws the floor area");
    assert_eq!(room.appearance.role, scene::MaterialRole::Aluminium);
    for (token, role) in [("I", scene::MaterialRole::Glass), ("II", scene::MaterialRole::Aluminium), ("III", scene::MaterialRole::Timber), ("IV", scene::MaterialRole::Masonry)] {
        document.zones[0].comfort_category = token.into();
        assert_eq!(entity(&scene_of(&document), "zone-office").appearance.role, role, "category {token}");
    }
}

#[test]
fn the_failing_check_colours_its_room_and_ventilation_system() {
    let scene = scene_of(&Din16798Snapshot::noncompliant_office());
    assert_eq!(entity(&scene, "zone-office-fail").appearance.style, scene::StyleState::Error);
    assert_eq!(entity(&scene, "vent-weak").appearance.style, scene::StyleState::Error);
    let compliant = scene_of(&Din16798Snapshot::compliant_office());
    assert_eq!(entity(&compliant, "zone-office").appearance.style, scene::StyleState::Normal);
}

#[test]
fn diagrams_obey_the_laws() {
    for (name, document) in fixtures() {
        let report = report_of(&document);
        let all = diagrams(&document, &report, None);
        assert_diagram_laws(&all);
        let expected = document.zones.len() * 5 + usize::from(!document.vent_systems.is_empty());
        assert_eq!(all.len(), expected, "{name}");
    }
}

#[test]
fn the_basis_badge_follows_the_annex() {
    assert_basis_follows_annex(norm::NormFamilyId::DinEn16798, |annex| {
        let document = Din16798Snapshot { annex, ..Din16798Snapshot::compliant_office() };
        let report = report_of(&document);
        (live_scene_of(&document, &report), diagrams(&document, &report, None))
    });
}

#[test]
fn an_unknown_focus_has_no_diagrams_and_a_room_focus_has_its_own() {
    let document = Din16798Snapshot::compliant_office();
    let report = report_of(&document);
    assert!(diagrams(&document, &report, Some("nope")).is_empty());
    let own = diagrams(&document, &report, Some("zone-office"));
    for kind in ["adaptive", "operative", "ventilation", "co2", "humidity"] {
        assert!(own.iter().any(|d| d.id == format!("{kind}:zone-office")), "{kind}");
    }
    assert!(own.iter().any(|d| d.id == "capacity:building"));
}

fn series<'a>(diagram: &'a Diagram2d, id: &str) -> &'a Series {
    diagram.series.iter().find(|s| s.id() == id).unwrap_or_else(|| panic!("{} has no series {id}", diagram.id))
}

#[test]
fn the_adaptive_bands_follow_the_closed_form() {
    let document = Din16798Snapshot::compliant_office();
    let report = report_of(&document);
    let all = diagrams(&document, &report, Some("zone-office"));
    let adaptive = all.iter().find(|d| d.id == "adaptive:zone-office").expect("adaptive diagram");
    let Series::Band { lower, upper, .. } = series(adaptive, "category-II") else { panic!("band") };
    for (low, high) in lower.iter().zip(upper) {
        let centre = 0.33 * low.x + 18.8;
        assert!((low.y - (centre - 4.0)).abs() < 1e-9 && (high.y - (centre + 3.0)).abs() < 1e-9);
    }
    let running_mean = adaptive.markers.iter().find(|m| m.id == "running-mean").expect("running-mean marker");
    assert_eq!(running_mean.binding.as_ref().map(|b| b.path.as_str()), Some("thetaRmC"));
    assert!((running_mean.at.x - document.theta_rm_c).abs() < 1e-12);
}

#[test]
fn the_ventilation_bars_stack_persons_and_building_components() {
    let document = Din16798Snapshot::compliant_office();
    let zone = &document.zones[0];
    let (persons, building) = diagrams::ventilation_components(zone, checks::ComfortCategory::II);
    assert!((persons - 20.0 * 7.0 * 3.6).abs() < 1e-9);
    assert!((building - 200.0 * 0.7 * 3.6).abs() < 1e-9);
    assert!((persons + building - 1008.0).abs() < 1e-9, "the default supply equals the category II requirement");
    let report = report_of(&document);
    let all = diagrams(&document, &report, Some("zone-office"));
    let rates = all.iter().find(|d| d.id == "ventilation:zone-office").expect("ventilation diagram");
    assert_eq!(rates.table_twin.columns.len(), 4);
    let supplied = rates.markers.iter().find(|m| m.id == "supplied").expect("supplied marker");
    assert_eq!(supplied.binding.as_ref().map(|b| b.path.as_str()), Some("zones[id=zone-office].outdoorAirSuppliedM3H"));
}

#[test]
fn ventilation_diagrams_show_the_hygienic_minimum_and_system_demand() {
    let mut document = Din16798Snapshot::compliant_office();
    document.zones[0].occupants = 10;
    document.zones[0].floor_area_m2 = 10.0;
    document.zones[0].comfort_category = "IV".into();
    document.zones[0].outdoor_air_supplied_m3_h = 100.0;
    document.vent_systems[0].design_airflow_m3_h = 100.0;
    let report = report_of(&document);
    let all = diagrams(&document, &report, None);
    let rates = all.iter().find(|d| d.id == "ventilation:zone-office").unwrap();
    let Series::Limit { value, .. } = series(rates, "hygienic-minimum") else { panic!("minimum") };
    assert_eq!(*value, 144.0);
    assert_eq!(rates.table_twin.columns[1].values[3], 144.0);
    assert_eq!(rates.markers[0].tone, scene::Tone::Error);
    let capacity = all.iter().find(|d| d.id == "capacity:building").unwrap();
    assert_eq!(capacity.table_twin.columns[2].values[0], 144.0);
    assert_eq!(capacity.markers[0].tone, scene::Tone::Error);
    document.zones[0].ventilation_effectiveness = Some(0.5);
    document.zones[0].ventilation_effectiveness_reference = Some("commissioning record".into());
    let report = report_of(&document);
    let all = diagrams(&document, &report, None);
    let rates = all.iter().find(|d| d.id == "ventilation:zone-office").unwrap();
    let Series::Limit { value, .. } = series(rates, "hygienic-minimum") else { panic!("minimum") };
    assert_eq!((*value, rates.table_twin.columns[1].values[3]), (288.0, 288.0));
    assert_eq!(all.iter().find(|d| d.id == "capacity:building").unwrap().table_twin.columns[2].values[0], 288.0);
}

#[test]
fn handles_are_lawful_and_write_document_leaves() {
    let document = Din16798Snapshot::compliant_office();
    let selection: Vec<_> = entities_of(&document);
    let all = handles(&document, &selection);
    assert!(!all.is_empty());
    assert_handle_laws(&all);
    let ids: BTreeSet<_> = all.iter().map(|h| h.id.as_str()).collect();
    for id in ["zone-office:t-op-summer", "zone-office:t-op-winter", "zone-office:floor-area", "zone-office:outdoor-air", "zone-office:co2", "zone-office:occupants", "zone-office:category", "vent-central:design-airflow", "vent-central:heat-recovery", "vent-central:sfp"] {
        assert!(ids.contains(id), "{id}");
    }
    let summer = all.iter().find(|h| h.id == "zone-office:t-op-summer").expect("summer grip");
    assert_eq!(summer.writes[0].path, "zones[id=zone-office].tOpSummerC");
    assert!((summer.writes[0].value_at(summer.anchor.z) - document.zones[0].t_op_summer_c).abs() < 1e-9, "the grip rests on the stored value");
    let area = all.iter().find(|h| h.id == "zone-office:floor-area").expect("area grip");
    assert!((area.writes[0].value_at(area.anchor.x) - document.zones[0].floor_area_m2).abs() < 1e-9);
    let airflow = all.iter().find(|h| h.id == "vent-central:design-airflow").expect("airflow grip");
    let (written, stored) = (airflow.writes[0].map.base + airflow.writes[0].map.k * airflow.anchor.x, document.vent_systems[0].design_airflow_m3_h);
    assert!((written - stored).abs() < 1e-9, "the airflow grip rests on the stored value: {written} against {stored}");
}

#[test]
fn every_handle_rests_inside_its_limits() {
    for (name, document) in fixtures() {
        for handle in handles(&document, &entities_of(&document)) {
            let rest = match handle.kind {
                scene::HandleKind::ScalarAlong { axis } => handle.anchor.x * axis.x + handle.anchor.y * axis.y + handle.anchor.z * axis.z,
                _ => continue,
            };
            let limits = handle.limits.expect("limits");
            assert!(rest >= limits.min - 1e-9 && rest <= limits.max + 1e-9 || name == "noncompliant", "{name}: {} rests at {rest} outside {limits:?}", handle.id);
        }
    }
}

#[test]
fn every_check_is_drawn_on_its_row_or_the_badge() {
    for (name, document) in fixtures() {
        let report = report_of(&document);
        for check in &report.checks {
            assert!(route_of(&document, check).is_some(), "{name}: {} has no route", check.id);
        }
    }
}

fn polyline_json(points: &[scene::Vec2]) -> String {
    format!("[{}]", points.iter().map(|p| format!("[{},{}]", p.x, p.y)).collect::<Vec<_>>().join(","))
}

#[test]
fn the_independent_oracle_agrees() {
    let mut rows: Vec<String> = Vec::new();
    for (_, document) in fixtures().into_iter().filter(|(name, _)| *name != "empty") {
        let report = report_of(&document);
        let all = diagrams(&document, &report, None);
        for zone in &document.zones {
            let adaptive = all.iter().find(|d| d.id == format!("adaptive:{}", zone.id)).expect("adaptive diagram");
            let Series::Band { lower, upper, .. } = series(adaptive, &format!("category-{}", rooms::category_name(rooms::category_number(zone)))) else { panic!("band") };
            let ventilation = all.iter().find(|d| d.id == format!("ventilation:{}", zone.id)).expect("ventilation diagram");
            let categories = &ventilation.table_twin.columns[0].values;
            let totals = &ventilation.table_twin.columns[1].values;
            let co2 = all.iter().find(|d| d.id == format!("co2:{}", zone.id)).expect("co2 diagram");
            rows.push(format!(
                "{{\"category\":{},\"annex\":\"{}\",\"usage\":\"{}\",\"pollution\":\"{}\",\"occupants\":{},\"area\":{},\"outdoor_co2\":{},\"lower\":{},\"upper\":{},\"ventilation_method\":\"{}\",\"ventilation_categories\":{:?},\"ventilation_totals\":{:?},\"co2_limits\":{:?}}}",
                rooms::category_number(zone),
                if document.annex == norm::AnnexChoice::De { "de" } else { "en" },
                zone.usage_type,
                zone.pollution_class,
                zone.occupants,
                zone.floor_area_m2,
                document.outdoor_co2_ppm,
                polyline_json(lower),
                polyline_json(upper),
                zone.vent_method,
                categories,
                totals,
                co2.table_twin.columns[1].values,
            ));
        }
    }
    let input = format!("{{\"zones\":[{}]}}", rows.join(","));
    let script = concat!(env!("CARGO_MANIFEST_DIR"), "/../../🔮️oracles/🐍️.py");
    let output = norm::python_oracle::run_ok(script, &[], Some(input.as_bytes()));
    let verdict = String::from_utf8_lossy(&output.stdout);
    assert!(verdict.contains("\"ok\": true"), "oracle verdict: {verdict}");
}

fn thousand_rooms() -> Din16798Snapshot {
    let mut document = Din16798Snapshot::compliant_office();
    let template = document.zones[0].clone();
    document.zones = (0..1000).map(|i| model::ZoneDocument { id: format!("z{i}"), ..template.clone() }).collect();
    document
}

#[test]
fn a_thousand_rooms_project_to_a_lawful_scene() {
    let scene = scene_of(&thousand_rooms());
    assert!(scene.entities.len() >= 1000);
    assert_scene_laws(&scene);
}

#[test]
#[cfg_attr(debug_assertions, ignore = "latency gate: the 5.0 s budget of projecting a thousand rooms holds for a release build; run it there by name")]
fn projecting_a_thousand_rooms_stays_interactive() {
    let document = thousand_rooms();
    let report = report_of(&document);
    let started = std::time::Instant::now();
    let scene = project(&SceneInput { document: &document, report: &report, revision: revision() });
    assert!(scene.entities.len() >= 1000);
    assert!(started.elapsed() < std::time::Duration::from_secs(5), "projection took {:?}", started.elapsed());
}

type Entry = (&'static str, fn(&mut Din16798Snapshot, f64));

/// 🔢️ Every entered count, duration and quantity of a document, by field name.
const ENTRIES: [Entry; 55] = [
    ("thetaRmC", |d, v| d.theta_rm_c = v),
    ("outdoorCo2Ppm", |d, v| d.outdoor_co2_ppm = v),
    ("envelopeN50HInv", |d, v| d.envelope_n50_h_inv = v),
    ("envelopeVolumeM3", |d, v| d.envelope_volume_m3 = v),
    ("cellarAreaM2", |d, v| d.cellar_area_m2 = v),
    ("cellarVentilationM3H", |d, v| d.cellar_ventilation_m3_h = v),
    ("nightSetbackK", |d, v| d.night_setback_k = v),
    ("floorAreaM2", |d, v| d.zones[0].floor_area_m2 = v),
    ("occupants", |d, v| d.zones[0].occupants = v as u32),
    ("tOpWinterC", |d, v| d.zones[0].t_op_winter_c = v),
    ("tOpSummerC", |d, v| d.zones[0].t_op_summer_c = v),
    ("airSpeedMS", |d, v| d.zones[0].air_speed_m_s = v),
    ("clothingClo", |d, v| d.zones[0].clothing_clo = v),
    ("metabolicRateMet", |d, v| d.zones[0].metabolic_rate_met = v),
    ("rhPercent", |d, v| d.zones[0].rh_percent = v),
    ("outdoorAirSuppliedM3H", |d, v| d.zones[0].outdoor_air_supplied_m3_h = v),
    ("co2Ppm", |d, v| d.zones[0].co2_ppm = v),
    ("illuminanceLx", |d, v| d.zones[0].illuminance_lx = v),
    ("noiseDb", |d, v| d.zones[0].noise_db = v),
    ("turbulenceIntensityPercent", |d, v| d.zones[0].turbulence_intensity_percent = v),
    ("ventilationEffectiveness", |d, v| d.zones[0].ventilation_effectiveness = Some(v)),
    ("assessedAreaM2", |d, v| unoccupied(d).assessed_area_m2 = v),
    ("zoneVolumeM3", |d, v| unoccupied(d).zone_volume_m3 = v),
    ("minutesBeforeOccupancy", |d, v| unoccupied(d).minutes_before_occupancy = v),
    ("residentialDesignRateLPerSM2", |d, v| unoccupied(d).residential_design_rate_l_per_s_m2 = v),
    ("outdoorAirM3H", |d, v| unoccupied(d).outdoor_air_m3_h = v),
    ("sfpWM3S", |d, v| d.vent_systems[0].sfp_w_m3_s = v),
    ("sfpRequiredClass", |d, v| d.vent_systems[0].sfp_required_class = v as u8),
    ("heatRecoveryEta", |d, v| d.vent_systems[0].heat_recovery_eta = v),
    ("yearsSinceInspection", |d, v| d.vent_systems[0].years_since_inspection = v as u32),
    ("humidificationRequiredKgH", |d, v| d.vent_systems[0].humidification_required_kg_h = v),
    ("humidificationProvidedKgH", |d, v| d.vent_systems[0].humidification_provided_kg_h = v),
    ("fanQVM3S", |d, v| d.vent_systems[0].fan_q_v_m3_s = v),
    ("fanTRunH", |d, v| d.vent_systems[0].fan_t_run_h = v),
    ("ductTestPressurePa", |d, v| d.vent_systems[0].duct_test_pressure_pa = v),
    ("ductLeakageM3SM2", |d, v| d.vent_systems[0].duct_leakage_m3_s_m2 = v),
    ("designAirflowM3H", |d, v| d.vent_systems[0].design_airflow_m3_h = v),
    ("year", |d, v| fan_year(d).year = v as u32),
    ("m02Hours", |d, v| fan_year(d).m02_hours = Some(v)),
    ("supplyPowerKw", |d, v| fan_year(d).supply_power_kw = Some(v)),
    ("extractPowerKw", |d, v| fan_year(d).extract_power_kw = Some(v)),
    ("controlFactor", |d, v| fan_year(d).control_factor = Some(v)),
    ("referenceWindSpeedMps", |d, v| { steady(d); d.site_wind.as_mut().unwrap().reference_wind_speed_mps = v }),
    ("siteRoughnessFactor", |d, v| { steady(d); d.site_wind.as_mut().unwrap().site_roughness_factor = v }),
    ("referenceTemperatureK", |d, v| steady(d).reference_temperature_k = v),
    ("referenceDensityKgM3", |d, v| steady(d).reference_density_kg_m3 = v),
    ("outsideTemperatureK", |d, v| steady(d).outside_temperature_k = v),
    ("insideTemperatureK", |d, v| steady(d).inside_temperature_k = v),
    ("supplyKgH", |d, v| steady(d).supply_kg_h = v),
    ("extractKgH", |d, v| steady(d).extract_kg_h = v),
    ("heightM", |d, v| steady(d).paths[0].height_m = v),
    ("windPressureCoefficient", |d, v| steady(d).paths[0].wind_pressure_coefficient = v),
    ("flowCoefficientM3HPaN", |d, v| steady(d).paths[0].flow_coefficient_m3_h_pa_n = v),
    ("pressureExponent", |d, v| steady(d).paths[0].pressure_exponent = v),
    ("onSiteMeasurementCount", |d, v| d.vent_systems[0].inspection_evidence.get_or_insert_with(Default::default).on_site_measurement_count = Some(v as u32)),
];

fn unoccupied(document: &mut Din16798Snapshot) -> &mut model::UnoccupiedVentilation {
    let recorded = Din16798Snapshot::residential_method3().zones.remove(0).unoccupied_ventilation.unwrap();
    document.zones[0].unoccupied_ventilation.get_or_insert(recorded)
}

fn fan_year(document: &mut Din16798Snapshot) -> &mut model::MonthlyFanEvidence {
    let hours = Some(200.0);
    document.vent_systems[0].monthly_fan_evidence.get_or_insert(model::MonthlyFanEvidence {
        scope: "slovenianSimplified".into(), reference: "log".into(), year: 2026,
        m01_hours: hours, m02_hours: hours, m03_hours: hours, m04_hours: hours, m05_hours: hours, m06_hours: hours,
        m07_hours: hours, m08_hours: hours, m09_hours: hours, m10_hours: hours, m11_hours: hours, m12_hours: hours,
        supply_power_kw: Some(0.3), extract_power_kw: Some(0.2), control_factor: Some(1.0),
    })
}

fn steady(document: &mut Din16798Snapshot) -> &mut model::SteadyPressureEvidence {
    document.site_wind.get_or_insert(model::SiteWindEvidence {
        reference_wind_speed_mps: 4.0, site_roughness_factor: 1.0, site_topography_factor: 1.0, meteorological_roughness_factor: 1.0, meteorological_topography_factor: 1.0,
        weather_reference: "weather".into(), exposure_reference: "survey".into(),
    });
    let zone_id = document.zones[0].id.clone();
    let path = |id: &str, wind_pressure_coefficient| model::SteadyPressurePath {
        id: id.into(), kind: model::SteadyPressurePathKind::EnvelopeLeakage, height_m: 1.0, wind_pressure_coefficient, flow_coefficient_m3_h_pa_n: 30.0, pressure_exponent: 0.67, reference: "test".into(),
    };
    document.steady_pressure.get_or_insert(model::SteadyPressureEvidence {
        zone_id, reference_temperature_k: 293.15, reference_density_kg_m3: 1.2, outside_temperature_k: 278.15, inside_temperature_k: 293.15, supply_kg_h: 120.0, extract_kg_h: 110.0,
        paths: vec![path("windward", 0.5), path("leeward", -0.3)], condition_reference: "winter".into(), site_wind_weather_reference: "weather".into(),
    })
}

#[test]
fn no_entered_value_sizes_the_work_or_the_drawing() {
    let budget = std::time::Duration::from_secs(1);
    let office = Din16798Snapshot::compliant_office();
    let site_rooms_and_systems = 1 + office.zones.len() + office.vent_systems.len();
    for (field, enter) in ENTRIES {
        for value in [0.0, 1.0, 1e9, f64::MAX] {
            let mut document = Din16798Snapshot::compliant_office();
            enter(&mut document, value);
            let started = std::time::Instant::now();
            let report = report_of(&document);
            let scene = project(&SceneInput { document: &document, report: &report, revision: revision() });
            let drawn = diagrams::diagrams(&document, &report, None);
            assert!(started.elapsed() < budget, "{field} = {value:e} took {:?}", started.elapsed());
            assert!(report.checks.iter().all(|check| check.utilization.is_finite() && check.utilization >= 0.0), "{field} = {value:e}: a negative or endless utilisation");
            assert!(report.checks.len() < 100 && scene.entities.len() == site_rooms_and_systems && drawn.len() < 10, "{field} = {value:e}: {} rows, {} entities, {} diagrams", report.checks.len(), scene.entities.len(), drawn.len());
        }
    }
}

#[test]
fn every_row_is_bound_to_its_governing_check() {
    for (name, document) in fixtures() {
        let report = report_of(&document);
        let all = kit::bindings(&document, &report);
        for id in document.zones.iter().map(|zone| &zone.id).chain(document.vent_systems.iter().map(|vent| &vent.id)) {
            assert_eq!(all.get(id).cloned(), kit::binding(&document, &report, &[id.as_str()]), "{name}: {id}");
        }
    }
}

/// 📶️ Once every compared value is confirmed and met, the rows that still ask for an input stay open without a ratio; the row of the document keeps its open status and the worst ratio of the others.
#[test]
fn an_open_check_without_a_ratio_never_hides_the_worst_ratio() {
    let document = Din16798Snapshot::compliant_office();
    let mut report = report_of(&document);
    for check in &mut report.checks {
        if check.status == norm::CheckStatus::UnverifiedBasis && check.rated_utilisation().is_some() {
            check.status = norm::CheckStatus::Pass;
        }
    }
    let all = kit::bindings(&document, &report);
    for id in [&document.zones[0].id, &document.vent_systems[0].id] {
        let bound = all.get(id).expect("a binding");
        assert_eq!(Some(bound), kit::binding(&document, &report, &[id.as_str()]).as_ref(), "{id}");
        assert!(report.checks.iter().any(|check| check.subject.entity_id == *id && check.status == norm::CheckStatus::UnverifiedBasis), "{id} has an open row");
        assert!(bound.ratio.is_some_and(|ratio| ratio > 0.0), "{id}: {bound:?}");
    }
}

/// 🙈️ Every English and German text of the drawings, their tables and spoken descriptions, of complete, unlinked and wrongly filled documents: none shows a compound field name or stored choice of the document.
#[test]
fn no_text_of_a_drawing_names_an_internal_field() {
    /// 🔤️ Every string of canonical JSON with the key it stands under; a key stands under itself.
    fn strings(json: &str) -> Vec<(String, String, bool)> {
        let (mut out, mut key) = (Vec::new(), String::new());
        let mut letters = json.chars().peekable();
        while let Some(letter) = letters.next() {
            if letter != '"' {
                continue;
            }
            let mut text = String::new();
            while let Some(letter) = letters.next().filter(|letter| *letter != '"') {
                text.push(letter);
                if letter == '\\' {
                    text.extend(letters.next());
                }
            }
            let is_key = letters.peek() == Some(&':');
            if is_key {
                key.clone_from(&text);
            }
            out.push((key.clone(), text, is_key));
        }
        out
    }
    let copies = |json: &str| strings(json).into_iter().filter(|(key, _, is_key)| !is_key && (key == "en" || key == "de")).map(|(_, text, _)| text).collect::<Vec<_>>();
    assert_eq!(copies(r#"{"en":"a \"b\"","path":"zones[id=x]","de":"c"}"#), [r#"a \"b\""#, "c"]);
    let mut documents: Vec<Din16798Snapshot> = fixtures().into_iter().map(|(_, document)| document).collect();
    let mut names = BTreeSet::new();
    documents.iter().for_each(|document| names.extend(strings(&canonical_json(document)).into_iter().filter(|(_, text, is_key)| *is_key && text.contains(char::is_uppercase)).map(|(_, text, _)| text)));
    assert!(names.contains("tOpSummerC") && names.len() > 35, "{}", names.len());
    names.extend(checks::CHOICE_FIELDS.iter().flat_map(|field| field.words).map(|word| word.value).filter(|value| value.contains('_')).map(str::to_owned));
    for system in ["", "decentral_mech", "natural"] {
        let mut document = Din16798Snapshot::compliant_office();
        document.vent_systems[0].system_type = system.into();
        document.zones[0].vent_system_id = "gone".into();
        document.zones[0].usage_type = "residential_bedroom".into();
        document.zones[0].comfort_model = "adaptive".into();
        document.zones[0].vent_method = "method_2_limit_concentration".into();
        documents.push(document);
    }
    let (mut found, mut read) = (BTreeSet::new(), 0);
    for document in &documents {
        let report = report_of(document);
        let mut texts = copies(&canonical_json(&scene_of(document)));
        diagrams(document, &report, None).iter().for_each(|diagram| texts.extend(copies(&canonical_json(diagram))));
        read += texts.len();
        for text in &texts {
            let words = text.split(|letter: char| !letter.is_alphanumeric() && letter != '_');
            found.extend(words.filter(|word| names.contains(*word)).map(|name| format!("{name} in {text}")));
        }
    }
    assert!(read > 300, "{read} texts");
    assert!(found.is_empty(), "{found:#?}");
}

#[test]
fn the_golden_scene_matches_the_committed_bytes() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../🧪️tests/🧫️fixtures/🏛️scene/🔣️.json");
    assert_golden(path, &canonical_json(&scene_of(&Din16798Snapshot::compliant_office())));
}

#[test]
fn german_residential_temperature_diagram_does_not_invent_reference_values() {
    let mut document = Din16798Snapshot::residential_method3();
    document.annex = norm::AnnexChoice::De;
    document.zones[0].usage_type = "residential".into();
    document.zones[0].comfort_model = "fixed_hvac".into();
    document.zones[0].air_speed_m_s = 0.05;
    document.zones[0].unoccupied_ventilation.as_mut().unwrap().assessed_area_m2 = 251.0;
    let report = report_of(&document);
    let diagrams = diagrams::diagrams(&document, &report, Some("zone-flat"));
    let diagram = diagrams.iter().find(|diagram| diagram.id == "operative:zone-flat").unwrap();
    assert!(diagram.series.is_empty());
    for id in ["din16798-1.top.winter.zone-flat", "din16798-1.top.summer.zone-flat"] {
        assert!(report.checks.iter().any(|check| check.id == id && check.status == norm::CheckStatus::UnverifiedBasis), "{id}");
    }
    assert_diagram_laws(&diagrams);
}

#[test]
fn german_dwelling_unverified_basis_has_no_numeric_category_bars() {
    let mut document = Din16798Snapshot::residential_method3();
    document.annex = norm::AnnexChoice::De;
    document.zones[0].usage_type = "residential".into();
    document.zones[0].vent_method = "method_1_perceived_air_quality".into();
    document.zones[0].unoccupied_ventilation.as_mut().unwrap().assessed_area_m2 = 251.0;
    let report = report_of(&document);
    let diagrams = diagrams::diagrams(&document, &report, Some("zone-flat"));
    let diagram = diagrams.iter().find(|diagram| diagram.id == "ventilation:zone-flat").unwrap();
    assert!(!diagram.series.iter().any(|series| matches!(series, Series::Polygon { id, .. } if id.starts_with("required-"))));
    assert_diagram_laws(&diagrams);
}

#[test]
fn german_large_dwelling_references_are_visible_in_the_temperature_diagram() {
    let mut document = Din16798Snapshot::residential_method3();
    document.annex = norm::AnnexChoice::De;
    document.zones[0].air_speed_m_s = 0.05;
    document.zones[0].unoccupied_ventilation.as_mut().unwrap().assessed_area_m2 = 251.0;
    let report = report_of(&document);
    let diagrams = diagrams::diagrams(&document, &report, Some("zone-flat"));
    let diagram = diagrams.iter().find(|diagram| diagram.id == "operative:zone-flat").unwrap();
    for id in ["winter-minimum", "summer-maximum"] {
        assert!(diagram.series.iter().any(|series| matches!(series, Series::Scatter { id: actual, points, .. } if actual == id && points.len() == 1)), "{id}");
    }
    assert_diagram_laws(&diagrams);
}

#[test]
fn german_large_dwelling_method1_is_drawn_for_its_documented_category() {
    let mut document = Din16798Snapshot::residential_method3();
    document.annex = norm::AnnexChoice::De;
    document.zones[0].vent_method = "method_1_perceived_air_quality".into();
    document.zones[0].unoccupied_ventilation.as_mut().unwrap().assessed_area_m2 = 251.0;
    let report = report_of(&document);
    let diagrams = diagrams::diagrams(&document, &report, Some("zone-flat"));
    let diagram = diagrams.iter().find(|diagram| diagram.id == "ventilation:zone-flat").unwrap();
    assert!(diagram.series.iter().any(|series| matches!(series, Series::Polygon { id, .. } if id == "required-II")));
    assert_diagram_laws(&diagrams);
}

#[test]
fn residential_co2_limits_follow_the_documented_room() {
    for (usage, expected) in [("residential_living", vec![950.0, 1200.0, 1750.0, 1750.0]), ("residential_bedroom", vec![780.0, 950.0, 1350.0, 1350.0]), ("residential", vec![])] {
        let mut document = Din16798Snapshot::residential_method3();
        document.zones[0].usage_type = usage.into();
        let report = report_of(&document);
        let diagrams = diagrams::diagrams(&document, &report, Some("zone-flat"));
        let diagram = diagrams.iter().find(|diagram| diagram.id == "co2:zone-flat").unwrap();
        assert_eq!(diagram.series.iter().filter(|series| matches!(series, Series::Polygon { id, .. } if id.starts_with("limit-"))).count(), expected.len(), "{usage}");
        assert_eq!(diagram.table_twin.columns.get(1).map_or(Vec::new(), |column| column.values.clone()), expected, "{usage}");
        assert_diagram_laws(&diagrams);
    }
}

//#region 🌍️WebPage
fn vertices_of(scene: &StructuralScene) -> usize {
    use scene::tessellation::{Lod, Tessellate, Tolerance};
    scene.entities.iter().map(|entity| entity.geometry.mesh(Tolerance::default(), Lod::Lod2).positions.len()).sum()
}

fn shipped() -> [Din16798Snapshot; 3] {
    [Din16798Snapshot::compliant_office(), Din16798Snapshot::noncompliant_office(), Din16798Snapshot::residential_method3()]
}

fn row<'a>(report: &'a CheckReport, id: &str) -> &'a norm::CheckResult {
    report.checks.iter().find(|check| check.id == id).unwrap_or_else(|| panic!("no row {id}"))
}

/// 🌍️ The edits a visitor of the web page makes in the example that opens there, with the numbers the page must show before and after.
#[test]
fn the_edits_of_the_web_page_give_the_recorded_numbers() {
    let recorded = include_str!("../🧫️fixtures/🌍️web-edits.tsv");
    let mut found = vec![recorded.lines().next().expect("head").to_owned()];
    for line in recorded.lines().skip(1) {
        let cells: Vec<_> = line.split('\t').collect();
        let mut document = Din16798Snapshot::compliant_office();
        for (field, value) in cells[0].split(' ').zip(cells[1].split(' ')) {
            let (zone, system) = (&mut document.zones[0], &mut document.vent_systems[0]);
            match field {
                "" => {}
                "floorAreaM2" => zone.floor_area_m2 = value.parse().unwrap(),
                "comfortCategory" => zone.comfort_category = value.into(),
                "tOpSummerC" => zone.t_op_summer_c = value.parse().unwrap(),
                "outdoorAirSuppliedM3H" => zone.outdoor_air_supplied_m3_h = value.parse().unwrap(),
                "designAirflowM3H" => system.design_airflow_m3_h = value.parse().unwrap(),
                other => panic!("{other}"),
            }
        }
        let report = report_of(&document);
        let scene = live_scene_of(&document, &report);
        let room = entity(&scene, "zone-office");
        let system = entity(&scene, "vent-central");
        let scene::Geometry::Solid(scene::SolidGeometry { shape: scene::SolidShape::Box { size, .. } }) = &room.geometry else { panic!("no box") };
        let of = |id: &str, places: usize| { let check = row(&report, id); format!("{:.places$}/{:.places$}/{:?}", check.computed.value, check.limit.value, check.status) };
        let celsius = |id: &str| { let check = row(&report, id); format!("{:.1}/{:.1}/{:?}", check.computed.value - 273.15, check.limit.value - 273.15, check.status) };
        found.push([
            cells[0].to_owned(), cells[1].to_owned(),
            of("din16798-1.vent.zone-office", 0), of("din16798-1.co2.zone-office", 0), celsius("din16798-1.top.summer.zone-office"), of("din16798-1.pmv.summer.zone-office", 3), of("din16798-1.ppd.summer.zone-office", 1), of("din16798-1.noise.zone-office", 0), of("din16798-1.draught.zone-office", 1), of("din16798-1.pmv.winter.zone-office", 3), of("din16798-1.ppd.winter.zone-office", 1), celsius("din16798-1.top.winter.zone-office"),
            of("din16798-3.capacity.vent-central", 0), report.checks.iter().filter(|check| check.status == norm::CheckStatus::Fail).count().to_string(),
            format!("{:.1}", size.x), format!("{:?}", room.appearance.role), format!("{:?}", room.appearance.style), format!("{:?}", system.appearance.style),
        ].join("\t"));
    }
    let found = found.join("\n");
    assert!(found == recorded.trim_end(), "the page now shows\n{found}");
}

/// 🧊️ What a browser tab holds: every shipped example draws one room, one system and the project plate, 72 vertices; no size and no hourly year adds one, and every further room or system adds 24.
#[test]
fn every_shipped_example_has_72_vertices_and_a_room_adds_24() {
    for document in shipped() {
        assert_eq!(vertices_of(&scene_of(&document)), 72);
    }
    let mut document = Din16798Snapshot::compliant_office();
    let hour = model::HourlyComfortSample { outdoor_mean_c: 20.0, operative_c: 24.0, occupied_fraction: 1.0 };
    let year = model::HourlyComfortEvidence { simulation_validation: "validated".into(), test_reference_year: "TRY".into(), reference_point: "centre".into(), temperature_stratified: false, reference_height_m: 0.6, reference_height_justification: String::new(), adjustable_clothing: true, samples: vec![hour; 8760] };
    let plain = (report_of(&document), diagrams(&document, &report_of(&document), None));
    document.zones[0].hourly_comfort = Some(year);
    let report = report_of(&document);
    let drawn = diagrams(&document, &report, None);
    assert_eq!(report.checks.len(), plain.0.checks.len(), "a year of hours is one row");
    assert_eq!(drawn.len(), plain.1.len());
    assert!(drawn.iter().map(|diagram| canonical_json(diagram).len()).sum::<usize>() < 40_000, "no hour is drawn");
    assert_eq!(vertices_of(&scene_of(&document)), 72);
    for size in [0.0, 1e9, f64::MAX] {
        document.zones[0].floor_area_m2 = size;
        document.vent_systems[0].design_airflow_m3_h = size;
        assert_eq!(vertices_of(&scene_of(&document)), 72, "{size}");
    }
    assert_eq!(vertices_of(&scene_of(&thousand_rooms())), 24 * (1000 + 1 + 1));
}

/// ✂️ The capacity diagram draws at most its bound, keeps the most utilised systems with their numbers and says so in its title.
#[test]
fn the_capacity_diagram_is_bounded_and_says_so_in_its_title() {
    let mut document = Din16798Snapshot::compliant_office();
    let template = document.vent_systems[0].clone();
    document.vent_systems.extend((0..299).map(|index| model::VentSystemDocument { id: format!("v{index}"), name: format!("System {index}"), ..template.clone() }));
    let used = document.vent_systems[250].id.clone();
    document.zones[0].vent_system_id = used.clone();
    let of = |document: &Din16798Snapshot| diagrams(document, &report_of(document), None).into_iter().find(|diagram| diagram.id == "capacity:building").expect("capacity diagram");
    let long = of(&document);
    assert_eq!((long.markers.len(), long.series.len()), (diagrams::DRAWN_SYSTEMS, diagrams::DRAWN_SYSTEMS + 1), "only the used system has a demand to draw");
    assert!(long.markers.iter().any(|marker| marker.id == format!("design:{used}")), "the used system stays");
    assert_eq!(long.table_twin.columns[0].values, [251.0], "the table lists the system with a demand under its number");
    assert!(long.description.en.contains("63 systems without a determined demand") && long.description.de.contains("63 Anlagen ohne bestimmten Bedarf"), "{:?}", long.description);
    assert!(long.title.en.contains("(64 of 300 systems shown)") && long.title.de.contains("(64 von 300 Anlagen gezeigt)"), "{:?}", long.title);
    let short = of(&Din16798Snapshot::compliant_office());
    assert_eq!(short.title.en, "Capacity of the ventilation systems");
}

/// ⚖️ The calculator, the diagram and the verification of a room name one required flow, for every method, annex, use and with a recorded ventilation effectiveness.
#[test]
fn the_calculator_requires_what_the_verification_requires() {
    let mut compared = 0;
    for annex in [norm::AnnexChoice::En, norm::AnnexChoice::De] {
        for usage in ["office", "meeting", "classroom", "residential", "residential_living"] {
            for method in ["method_1_perceived_air_quality", "method_2_limit_concentration", "method_3_predefined_rates"] {
                for category in ["I", "II", "III", "IV"] {
                    for (occupants, effectiveness) in [(20, None), (20, Some(0.8)), (90, None)] {
                        let mut document = Din16798Snapshot { annex, ..Din16798Snapshot::compliant_office() };
                        let zone = &mut document.zones[0];
                        (zone.usage_type, zone.vent_method, zone.comfort_category, zone.occupants) = (usage.into(), method.into(), category.into(), occupants);
                        zone.ventilation_effectiveness = effectiveness;
                        zone.ventilation_effectiveness_reference = effectiveness.map(|_| "test report".to_owned());
                        let report = report_of(&document);
                        let zone = &document.zones[0];
                        let own = diagrams::required_outdoor_air(&document, zone).into_iter().find(|need| need.category == checks::parse_category(category));
                        let Some(own) = own else { continue };
                        let name = format!("{annex:?} {usage} {method} {category} {occupants} {effectiveness:?}");
                        assert!((own.required_m3_h() - row(&report, "din16798-1.vent.zone-office").limit.value).abs() < 1e-9, "{name}: {own:?}");
                        if let Some((persons, building)) = own.components {
                            assert!((persons + building - own.design_m3_h).abs() < 1e-9, "{name}: {own:?}");
                        }
                        compared += 1;
                    }
                }
            }
        }
    }
    assert!(compared > 100, "{compared} rooms compared");
}

/// 📏️ A drawing states a size or a demand only where it is the one of the document: a room wider or narrower than the drawing allows carries no width, a system without a determined demand no demand bar, and a design for the persons alone shows what method 1 asks for.
#[test]
fn a_drawing_never_states_another_number_than_the_report() {
    let widths = |area: f64| {
        let mut document = Din16798Snapshot::compliant_office();
        document.zones[0].floor_area_m2 = area;
        let scene = live_scene_of(&document, &report_of(&document));
        scene.annotations.iter().filter(|note| matches!(note, scene::Annotation::Dimension { .. })).count()
    };
    assert_eq!([5.0, 200.0, 300.0, 500.0].map(widths), [0, 1, 1, 0]);
    let mut document = Din16798Snapshot::compliant_office();
    let shows = |document: &Din16798Snapshot, name: &str| diagrams(document, &report_of(document), None).iter().flat_map(|diagram| &diagram.series).any(|series| match series {
        Series::Polygon { id, .. } | Series::Limit { id, .. } => id == name,
        _ => false,
    });
    assert!(shows(&document, "served-vent-central") && !shows(&document, "method-1-comparison"));
    document.zones[0].vent_method = "method_2_limit_concentration".into();
    assert!(shows(&document, "method-1-comparison"));
    document.zones[0].outdoor_air_supplied_m3_h = 0.0;
    document.zones[0].occupants = 0;
    assert!(!shows(&document, "served-vent-central"));
    let capacity = diagrams(&document, &report_of(&document), None).into_iter().find(|diagram| diagram.id == "capacity:building").expect("capacity diagram");
    assert_eq!(capacity.table_twin.columns.iter().map(|column| column.header.en.as_str()).collect::<Vec<_>>(), ["System index", "Design airflow"], "no demand is no 0 m³/h");
}

/// 🏷️ A visitor reads names, never the ids or choice values of the file.
#[test]
fn no_drawing_names_an_internal_id_or_value() {
    for document in shipped() {
        let report = report_of(&document);
        let scene = live_scene_of(&document, &report);
        let mut texts: Vec<LocalizedCopy> = scene.entities.iter().flat_map(|entity| [entity.accessible_name.clone(), entity.accessible_detail.clone()]).collect();
        texts.extend(scene.annotations.iter().filter_map(|note| match note { scene::Annotation::Label { text, .. } => Some(text.clone()), _ => None }));
        texts.extend(handles(&document, &entities_of(&document)).into_iter().map(|handle| handle.accessible_name));
        for diagram in diagrams(&document, &report, None) {
            texts.extend([diagram.title, diagram.description]);
            texts.extend(diagram.markers.into_iter().map(|marker| marker.label));
        }
        assert!(texts.len() > 20);
        for text in texts {
            for internal in ["zone-", "vent-", "_mech", "fixed_hvac", "method_"] {
                assert!(!text.en.contains(internal) && !text.de.contains(internal), "{text:?}");
            }
        }
    }
}
//#endregion 🌍️WebPage
