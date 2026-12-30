use super::*;
use scene::projection_kit::test_support::{assert_diagram_laws, assert_golden, assert_handle_laws, assert_scene_laws, entity, revision};
use scene::{canonical_json, Diagram2d, Series, Validate};
use std::collections::BTreeSet;

/// 🧾️ The report as the product draws it: the units of the document, every check filed under its owner.
fn report_of(document: &Din4108Snapshot) -> CheckReport {
    norm::incremental_evaluation::evaluate_units::<inferences::Din4108Units>(document)
}

fn scene_of(document: &Din4108Snapshot) -> StructuralScene {
    let report = report_of(document);
    project(&SceneInput { document, report: &report, revision: revision() })
}

fn fixtures() -> Vec<(&'static str, Din4108Snapshot)> {
    let mut thin = Din4108Snapshot::default();
    thin.elements[0].layers[2].thickness_m = 0.01;
    vec![("compliant", Din4108Snapshot::default()), ("thin-insulation", thin), ("empty", Din4108Snapshot { zones: vec![], elements: vec![], thermal_bridges: vec![], ..Din4108Snapshot::default() })]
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
    let document = Din4108Snapshot::default();
    assert_eq!(canonical_json(&scene_of(&document)), canonical_json(&scene_of(&document)));
}

#[test]
fn the_golden_scene_matches_the_committed_bytes() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../🧪️tests/🧫️fixtures/🏛️scene/🔣️.json");
    assert_golden(path, &canonical_json(&scene_of(&Din4108Snapshot::default())));
}

#[test]
fn every_row_of_the_document_is_a_scene_entity() {
    let document = Din4108Snapshot::default();
    let scene = scene_of(&document);
    let ids: BTreeSet<_> = scene.entities.iter().map(|e| e.entity.id.as_str()).collect();
    for entity in entities_of(&document) {
        assert!(ids.contains(entity.id.as_str()), "{} is not drawn", entity.id);
    }
}

#[test]
fn an_element_draws_its_layers_with_their_real_thicknesses() {
    let document = Din4108Snapshot::default();
    let scene = scene_of(&document);
    let scene::Geometry::Solid(scene::SolidGeometry { shape: scene::SolidShape::WallAssembly { layers, .. } }) = &entity(&scene, "wall-north").geometry else { panic!("wall-north is no wall assembly") };
    let drawn: Vec<f64> = layers.iter().map(|l| l.thickness).collect();
    let stored: Vec<f64> = document.elements[0].layers.iter().map(|l| l.thickness_m).collect();
    assert_eq!(drawn, stored);
}

#[test]
fn the_failing_check_colours_its_element() {
    let mut document = Din4108Snapshot::default();
    document.elements[0].layers[2].thickness_m = 0.005;
    let report = report_of(&document);
    let scene = project(&SceneInput { document: &document, report: &report, revision: revision() });
    let wall = entity(&scene, "wall-north");
    let governing = wall.utilisation.as_ref().expect("wall check binding");
    let mass = report.checks.iter().find(|check| check.id == "din4108-2.mass.wall-north").expect("surface mass check");
    assert_eq!(mass.status, norm::CheckStatus::Info, "the areal mass selects a column and limits nothing");
    assert_eq!((mass.utilization, mass.remedies.len()), (0.0, 0));
    assert_eq!(governing.status, scene::CheckStatus::Fail);
    assert_eq!(wall.appearance.style, scene::StyleState::Error);
    assert_eq!(wall.appearance.hatch, Some(scene::Hatch::Diagonal));
}

#[test]
fn indexed_check_bindings_preserve_the_first_governing_row_and_clause() {
    let document = Din4108Snapshot::default();
    let mut report = report_of(&document);
    let template = report.checks.first().expect("seed check").clone();
    let row = |id: &str, subject: &str, status, utilization, section: &str| {
        let mut check = template.clone();
        check.id = id.to_owned();
        check.subject.entity_id = subject.to_owned();
        check.status = status;
        check.utilization = utilization;
        check.clause.section = section.to_owned();
        check
    };
    report.checks = vec![
        row("governing", "missing-row", norm::CheckStatus::Fail, 3.0, "first clause"),
        row("pass", "wall-north", norm::CheckStatus::Pass, 4.0, "pass"),
        row("info", "wall-north", norm::CheckStatus::Info, 9.0, "info"),
        row("governing", "wall-north:layer", norm::CheckStatus::Fail, 1.2, "later clause"),
        row("tie", "wall-north", norm::CheckStatus::Fail, 1.2, "tie"),
        row("nonfinite", "wall-north", norm::CheckStatus::Fail, f64::INFINITY, "nonfinite"),
    ];
    let indexed = kit::CheckBindings::new(&document, &report);
    assert_eq!(indexed.binding("wall-north"), binding(&document, &report, &["wall-north"]));
    assert_eq!(indexed.binding("wall-north").unwrap().check_id, "governing");
    assert_eq!(indexed.binding("missing-row"), None);
    assert_eq!(indexed.clause("governing"), projection_kit::clause_of(&report, "governing"));
    assert_eq!(indexed.clause("governing").unwrap().section, "first clause");
}

#[test]
fn diagrams_obey_the_laws_and_follow_the_closed_forms() {
    for (_, document) in fixtures() {
        let report = report_of(&document);
        let all = diagrams(&document, &report, None);
        assert_diagram_laws(&all);
    }
    let document = Din4108Snapshot::default();
    let report = report_of(&document);
    let all = diagrams(&document, &report, Some("wall-north"));
    let temperature = all.iter().find(|d| d.id == "temperature:wall-north").expect("temperature profile");
    let Series::Polyline { points, .. } = &temperature.series[0] else { panic!("polyline") };
    assert_eq!(points.len(), document.elements[0].layers.len() + 1);
    assert!(points.windows(2).all(|w| w[0].y >= w[1].y), "the temperature falls from the interior to the exterior");
    let glaser = all.iter().find(|d| d.id == "glaser:wall-north").expect("glaser profile");
    assert_eq!(glaser.table_twin.columns.len(), 3);
}

#[test]
fn every_marker_of_a_check_wears_the_tone_of_its_verdict() {
    let mut document = Din4108Snapshot::default();
    let outer = document.elements[0].layers.last_mut().expect("outer layer");
    outer.mu = 100_000.0;
    let evaluated = report_of(&document);
    for (status, expected) in [
        (norm::CheckStatus::Fail, scene::Tone::Error),
        (norm::CheckStatus::Warning, scene::Tone::Warning),
        (norm::CheckStatus::UnverifiedBasis, scene::Tone::Warning),
        (norm::CheckStatus::Pass, scene::Tone::Info),
        (norm::CheckStatus::Info, scene::Tone::Info),
    ] {
        let mut report = evaluated.clone();
        for check in &mut report.checks {
            check.status = status;
        }
        let markers: Vec<_> = diagrams(&document, &report, Some("wall-north")).into_iter().flat_map(|diagram| diagram.markers).filter(|marker| marker.bound_check.is_some()).collect();
        assert!(markers.iter().any(|marker| marker.id.starts_with("condensation:wall-north:")), "the vapour-tight render condenses");
        for marker in markers {
            assert_eq!(marker.tone, expected, "{} under {status:?}", marker.id);
        }
    }
}

#[test]
fn an_unknown_focus_has_no_diagrams() {
    let document = Din4108Snapshot::default();
    assert!(diagrams(&document, &report_of(&document), Some("nope")).is_empty());
}

#[test]
fn handles_are_lawful_and_write_document_leaves() {
    let document = Din4108Snapshot::default();
    let selection: Vec<_> = entities_of(&document);
    let all = handles(&document, &selection);
    assert!(!all.is_empty());
    assert_handle_laws(&all);
    let thickness = all.iter().find(|h| h.id == "wall-north:thickness:masonry").expect("masonry grip");
    assert_eq!(thickness.writes[0].path, "elements[id=wall-north].layers[id=masonry].thicknessM");
}

#[test]
fn every_check_leads_to_its_row_its_design_case_or_the_badge() {
    for (name, document) in fixtures() {
        let report = report_of(&document);
        for check in &report.checks {
            let route = route_of(&document, check);
            assert!(route.is_some(), "{name}: {} has no route", check.id);
            assert_eq!(route == Some(CheckRoute::Case("pressure-building".into())), check.id.starts_with("gmodg.26."), "{name}: {}", check.id);
        }
    }
}

fn polyline_json(diagram: &Diagram2d, id: &str) -> String {
    let Some(Series::Polyline { points, .. }) = diagram.series.iter().find(|s| s.id() == id) else { panic!("{} has no series {id}", diagram.id) };
    format!("[{}]", points.iter().map(|p| format!("[{},{}]", p.x, p.y)).collect::<Vec<_>>().join(","))
}

fn oracle_element(element: &model::EnvelopeElement, all: &[Diagram2d]) -> String {
    let (r_si, r_se) = checks::surface_resistances_inclined(&element.kind, &element.adjacent, element.inclination_deg);
    let winter = checks::part_3::GLASER_WINTER;
    let layers: Vec<String> = element.layers.iter().map(|l| format!("{{\"d\":{},\"lambda\":{},\"mu\":{}}}", l.thickness_m, l.lambda, l.mu)).collect();
    let temperature = all.iter().find(|d| d.id == format!("temperature:{}", element.id)).expect("temperature diagram");
    let glaser = all.iter().find(|d| d.id == format!("glaser:{}", element.id));
    let moisture_series = |id| glaser.map_or_else(|| "null".into(), |diagram| polyline_json(diagram, id));
    format!(
        "{{\"id\":\"{}\",\"r_si\":{r_si},\"r_se\":{r_se},\"t_int\":{},\"t_ext\":{},\"rh_int\":{},\"rh_ext\":{},\"layers\":[{}],\"temperature\":{},\"vapour\":{},\"saturation\":{}}}",
        element.id,
        winter.t_int_c,
        winter.t_ext_c,
        winter.rh_int,
        winter.rh_ext,
        layers.join(","),
        polyline_json(temperature, "temperature"),
        moisture_series("vapour"),
        moisture_series("saturation"),
    )
}

#[test]
fn the_independent_oracle_agrees() {
    let document = Din4108Snapshot::default();
    let report = report_of(&document);
    let all = diagrams(&document, &report, None);
    assert_diagram_laws(&all);
    let rows: Vec<String> = document.elements.iter().filter(|e| !e.layers.is_empty()).map(|e| oracle_element(e, &all)).collect();
    let input = format!("{{\"elements\":[{}]}}", rows.join(","));
    let script = concat!(env!("CARGO_MANIFEST_DIR"), "/../../🔮️oracles/🐍️.py");
    let output = norm::python_oracle::run_ok(script, &[], Some(input.as_bytes()));
    let verdict = String::from_utf8_lossy(&output.stdout);
    assert!(verdict.contains("\"ok\": true"), "oracle verdict: {verdict}");
}

fn thousand_elements() -> Din4108Snapshot {
    let mut document = Din4108Snapshot::default();
    let template = document.elements[0].clone();
    document.elements = (0..1000).map(|i| model::EnvelopeElement { id: format!("e{i}"), ..template.clone() }).collect();
    document
}

#[test]
fn a_thousand_elements_project_to_a_lawful_scene() {
    let scene = scene_of(&thousand_elements());
    assert!(scene.entities.len() >= 1000);
    assert_scene_laws(&scene);
}

#[test]
#[cfg_attr(debug_assertions, ignore = "latency gate: the 5.0 s budget of projecting a thousand elements holds for a release build; run it there by name")]
fn projecting_a_thousand_elements_stays_interactive() {
    let document = thousand_elements();
    let report = report_of(&document);
    let started = std::time::Instant::now();
    let scene = project(&SceneInput { document: &document, report: &report, revision: revision() });
    let elapsed = started.elapsed();
    assert!(scene.entities.len() >= 1000);
    eprintln!("[latency] din4108/scene-cold-1000 p50_ms={0:.3} p95_ms={0:.3} budget_ms={1:.1}", elapsed.as_secs_f64() * 1e3, 5000.0);
    assert!(elapsed < std::time::Duration::from_secs(5), "projection took {elapsed:?}");
}

/// 🏁️ No entered number decides how long an evaluation or a drawing takes: every number of the document at the ends of its range ends within the budget.
#[test]
fn every_number_at_the_ends_of_its_range_is_evaluated_and_drawn_in_time() {
    type Entry = fn(&mut Din4108Snapshot, f64);
    let entries: [(&str, Entry); 19] = [
        ("tIntC", |document, value| document.t_int_c = value),
        ("rhInt", |document, value| document.rh_int = value),
        ("airtightnessN50", |document, value| document.airtightness_n50 = value),
        ("floorAreaM2", |document, value| document.zones[0].floor_area_m2 = value),
        ("windows.areaM2", |document, value| document.zones[0].windows[0].area_m2 = value),
        ("windows.gValue", |document, value| document.zones[0].windows[0].g_value = value),
        ("windows.shadingFc", |document, value| document.zones[0].windows[0].shading_fc = value),
        ("windows.inclinationDeg", |document, value| document.zones[0].windows[0].inclination_deg = value),
        ("elements.areaM2", |document, value| document.elements[0].area_m2 = value),
        ("elements.orientationDeg", |document, value| document.elements[0].orientation_deg = value),
        ("elements.inclinationDeg", |document, value| document.elements[0].inclination_deg = value),
        ("elements.deltaUG", |document, value| document.elements[0].delta_u_g = value),
        ("layers.thicknessM", |document, value| document.elements[0].layers[2].thickness_m = value),
        ("layers.lambda", |document, value| document.elements[0].layers[2].lambda = value),
        ("layers.lambda without thickness", |document, value| {
            document.elements[0].layers[2].thickness_m = 0.0;
            document.elements[0].layers[2].lambda = value;
        }),
        ("layers.mu", |document, value| document.elements[0].layers[2].mu = value),
        ("layers.density", |document, value| document.elements[0].layers[2].density = value),
        ("thermalBridges.psi", |document, value| document.thermal_bridges[0].psi = value),
        ("thermalBridges.lengthM", |document, value| document.thermal_bridges[0].length_m = value),
    ];
    for (name, enter) in entries {
        for value in [0.0, 1.0, 1e9, f64::MAX, f64::MIN_POSITIVE, 1e-310] {
            let mut document = Din4108Snapshot::default();
            enter(&mut document, value);
            let started = std::time::Instant::now();
            let report = report_of(&document);
            let scene = project(&SceneInput { document: &document, report: &report, revision: revision() });
            let drawn = diagrams(&document, &report, None);
            assert!(report.checks.iter().all(|check| check.status != norm::CheckStatus::Pass || (0.0..=1.0 + 1e-6).contains(&check.utilization)), "{name} = {value}: a met row has a utilisation from 0 to 1");
            assert!(!scene.entities.is_empty() && !drawn.is_empty(), "{name} = {value}");
            assert!(started.elapsed() < std::time::Duration::from_secs(10), "{name} = {value} took {:?}", started.elapsed());
        }
    }
}

fn vector_layer(row: &serde_json::Value) -> model::LayerDocument {
    let number = |key: &str| row[key].as_f64().expect(key);
    model::LayerDocument { id: "l".into(), material_id: String::new(), thickness_m: number("thicknessM"), lambda: number("lambda"), mu: row["mu"].as_f64().unwrap_or(1.0), density: 0.0, application_type: String::new(), compressive_class: String::new(), water_class: String::new(), tensile_class: String::new(), acoustic_class: String::new(), segments: vec![] }
}

#[test]
fn the_glaser_drying_vectors_agree_with_the_independent_oracle() {
    let vectors: serde_json::Value = serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/🧮️glaser-drying/🔣️.json")).expect("vectors");
    let tolerance = vectors["toleranceRelative"].as_f64().expect("tolerance");
    let near = |got: f64, want: f64| (got - want).abs() <= tolerance * want.abs().max(1e-6);
    for case in vectors["cases"].as_array().expect("cases") {
        let name = case["id"].as_str().expect("id");
        let layers: Vec<model::LayerDocument> = case["layers"].as_array().expect("layers").iter().map(vector_layer).collect();
        let number = |key: &str| case[key].as_f64().expect(key);
        let period = |key: &str| {
            let field = |name: &str| case[key][name].as_f64().expect(name);
            checks::part_3::GlaserPeriod { t_int_c: field("tIntC"), rh_int: field("rhInt"), t_ext_c: field("tExtC"), rh_ext: field("rhExt"), hours: field("hours") }
        };
        let (winter, summer) = (period("winter"), period("summer"));
        let condensed = checks::part_3::glaser_condensed_mass_kg_m2(&layers, number("rSi"), number("rSe"), winter);
        let evaporated = checks::part_3::glaser_evaporated_mass_kg_m2(&layers, number("rSi"), number("rSe"), winter, summer);
        assert!(near(condensed, number("condensedKgM2")), "{name}: condensed {condensed} against {}", number("condensedKgM2"));
        assert!(near(evaporated, number("evaporatedKgM2")), "{name}: evaporated {evaporated} against {}", number("evaporatedKgM2"));
        assert_eq!(evaporated >= condensed, case["dries"].as_bool().expect("dries"), "{name}");
    }
}

#[test]
fn the_u_value_vectors_agree_with_the_independent_iso_6946_oracle() {
    let vectors: serde_json::Value = serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/🧮️u-values/🔣️.json")).expect("vectors");
    let tolerance = vectors["toleranceRelative"].as_f64().expect("tolerance");
    for case in vectors["cases"].as_array().expect("cases") {
        let name = case["id"].as_str().expect("id");
        let layers: Vec<model::LayerDocument> = case["layers"]
            .as_array()
            .expect("layers")
            .iter()
            .map(|row| {
                let segments = row["segments"].as_array().expect("segments").iter().map(|s| model::LayerSegment { id: "s".into(), material_id: String::new(), fraction: s["fraction"].as_f64().expect("fraction"), lambda: s["lambda"].as_f64().expect("lambda"), mu: 1.0, density: 0.0 }).collect();
                model::LayerDocument { segments, ..vector_layer(row) }
            })
            .collect();
        let r = checks::total_resistance(&layers, case["rSi"].as_f64().expect("rSi"), case["rSe"].as_f64().expect("rSe"));
        let (want_r, want_u) = (case["rTotal"].as_f64().expect("rTotal"), case["u"].as_f64().expect("u"));
        assert!((r - want_r).abs() <= tolerance * want_r.abs().max(1.0), "{name}: R_T {r} against {want_r}");
        assert!((checks::u_value(r) - want_u).abs() <= tolerance * want_u.abs().max(1.0), "{name}: U against {want_u}");
    }
}

#[test]
fn the_cross_check_minimum_temperature_factor_follows_the_room_climate() {
    for case in cross_checks()["fRsiMinimum"].as_array().expect("fRsiMinimum") {
        let name = case["id"].as_str().expect("id");
        let minimum = checks::f_rsi_minimum(case["tIntC"].as_f64().expect("tIntC"), case["rhInt"].as_f64().expect("rhInt"));
        assert!((minimum - case["fRsiMinimum"].as_f64().expect("fRsiMinimum")).abs() <= 1e-12, "{name}: f_Rsi,min {minimum}");
    }
}

fn cross_checks() -> serde_json::Value {
    serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/🔮️cross-checks/🔣️.json")).expect("cross-check vectors")
}

fn stack_of(case: &serde_json::Value) -> Vec<model::LayerDocument> {
    case["layers"]
        .as_array()
        .expect("layers")
        .iter()
        .map(|row| {
            let segments = row["segments"].as_array().map(|list| list.iter().map(|s| model::LayerSegment { id: "s".into(), material_id: String::new(), fraction: s["fraction"].as_f64().expect("fraction"), lambda: s["lambda"].as_f64().expect("lambda"), mu: 1.0, density: 0.0 }).collect()).unwrap_or_default();
            model::LayerDocument { segments, ..vector_layer(row) }
        })
        .collect()
}

#[test]
fn the_cross_check_resistances_and_the_validity_warning_agree_with_the_exact_fraction_oracle() {
    let vectors = cross_checks();
    let tolerance = vectors["toleranceRelative"].as_f64().expect("tolerance");
    for case in vectors["uValues"].as_array().expect("uValues") {
        let name = case["id"].as_str().expect("id");
        let layers = stack_of(case);
        let (r_si, r_se) = (case["rSi"].as_f64().expect("rSi"), case["rSe"].as_f64().expect("rSe"));
        let want = case["rTotal"].as_f64().expect("rTotal");
        let got = checks::total_resistance(&layers, r_si, r_se);
        assert!((got - want).abs() <= tolerance * want, "{name}: R_T {got} against {want}");
        let ratio = checks::combined_method_ratio(&layers, r_si, r_se);
        let applicable = case["combinedMethodApplicable"].as_bool().expect("applicable");
        assert_eq!(ratio.is_none_or(|r| r <= checks::COMBINED_METHOD_MAX_RATIO), applicable, "{name}: ratio {ratio:?}");
    }
}

#[test]
fn an_inapplicable_combined_method_raises_a_localized_warning() {
    let vectors = cross_checks();
    let case = vectors["uValues"].as_array().expect("uValues").iter().find(|c| c["id"] == "upper-lower-ratio-above-1-5").expect("case");
    let element = model::EnvelopeElement { id: "wall".into(), kind: "wall".into(), zone_id: String::new(), orientation_deg: 0.0, inclination_deg: 90.0, adjacent: "exterior".into(), area_m2: 10.0, delta_u_g: 0.0, delta_u_f: 0.0, delta_u_r: 0.0, layers: stack_of(case) };
    let result = checks::part_6::check_u_value(&element, "residential", 20.0);
    assert!(result.explanation.en.contains("Validity warning"), "{}", result.explanation.en);
    assert!(result.explanation.de.contains("Gültigkeitswarnung"), "{}", result.explanation.de);
    assert_ne!(result.status, norm::CheckStatus::Pass);
}

#[test]
fn the_cross_check_temperature_factor_uses_the_standard_surface_resistance() {
    let vectors = cross_checks();
    for case in vectors["fRsi"].as_array().expect("fRsi") {
        let name = case["id"].as_str().expect("id");
        let element = model::EnvelopeElement { id: name.into(), kind: "wall".into(), zone_id: String::new(), orientation_deg: 0.0, inclination_deg: 90.0, adjacent: "exterior".into(), area_m2: 10.0, delta_u_g: 0.0, delta_u_f: 0.0, delta_u_r: 0.0, layers: vec![vector_layer(&serde_json::json!({ "thicknessM": 1.0, "lambda": 1.0 / case["rLayers"].as_f64().expect("rLayers") }))] };
        let result = checks::part_2::check_f_rsi(&element, checks::MOULD_T_INT_C, checks::MOULD_RH_INT);
        assert!((result.computed.value - case["fRsi"].as_f64().expect("fRsi")).abs() <= 1e-12, "{name}: f_Rsi {}", result.computed.value);
        assert_eq!(result.status, if case["passes"].as_bool().expect("passes") { norm::CheckStatus::UnverifiedBasis } else { norm::CheckStatus::Fail }, "{name}");
    }
}

#[test]
fn the_cross_check_glaser_masses_agree_with_the_annex_a_oracle() {
    let vectors = cross_checks();
    for case in vectors["glaser"].as_array().expect("glaser") {
        let name = case["id"].as_str().expect("id");
        let layers = stack_of(case);
        let period = |key: &str| {
            let field = |n: &str| case[key][n].as_f64().expect(n);
            checks::part_3::GlaserPeriod { t_int_c: field("tIntC"), rh_int: field("rhInt"), t_ext_c: field("tExtC"), rh_ext: field("rhExt"), hours: field("hours") }
        };
        let (winter, summer) = (period("winter"), period("summer"));
        let (r_si, r_se) = (case["rSi"].as_f64().expect("rSi"), case["rSe"].as_f64().expect("rSe"));
        let condensed = checks::part_3::glaser_condensed_mass_kg_m2(&layers, r_si, r_se, winter);
        let evaporated = checks::part_3::glaser_evaporated_mass_kg_m2(&layers, r_si, r_se, winter, summer);
        let (want_c, want_e) = (case["reference"]["condensedKgM2"].as_f64().expect("c"), case["reference"]["evaporatedKgM2"].as_f64().expect("e"));
        assert!((condensed - want_c).abs() <= 1e-9 * want_c.max(1.0), "{name}: condensed {condensed} against {want_c}");
        assert!((evaporated - want_e).abs() <= 1e-9 * want_e.max(1.0), "{name}: evaporated {evaporated} against {want_e}");
    }
}

#[test]
fn every_catalogue_material_is_named_in_both_languages() {
    for id in checks::part_4::DESIGN_LAMBDA_MATERIALS {
        let name = material_name(id);
        assert!(name.en != *id && name.de != *id && name.en != name.de, "{id}: {name:?}");
    }
    assert_eq!(material_name("eps_grey"), LocalizedCopy::new("eps_grey", "eps_grey"));
}

#[test]
fn the_scene_and_the_section_name_the_material_of_a_layer() {
    let document = Din4108Snapshot::default();
    let report = report_of(&document);
    let scene = format!("{:?}", scene_of(&document));
    for element in document.elements.iter().filter(|element| !element.layers.is_empty()) {
        let section = format!("{:?}", layer_stack(&report, element).expect("section"));
        for layer in &element.layers {
            let name = material_name(&layer.material_id);
            for text in [&name.en, &name.de] {
                assert!(section.contains(text.as_str()) && scene.contains(text.as_str()), "{}: {text}", layer.material_id);
            }
        }
    }
}

#[test]
fn no_shipped_document_is_drawn_with_a_refusal_note() {
    for (name, document) in fixtures().into_iter().chain([("failing-thin-insulation", Din4108Snapshot::failing_thin_insulation())]) {
        let live = live_scene_of(&document, &report_of(&document));
        assert!(live.annotations.iter().all(|note| note.id() != scene::projection::refusal::REFUSAL_NOTE_ID), "{name}: {}", live.description.en);
        assert_eq!(live.entities.len(), scene_of(&document).entities.len(), "{name}");
    }
}

fn entered(edit: &serde_json::Value) -> Din4108Snapshot {
    let mut document = Din4108Snapshot::default();
    let (id, before, after) = (edit["id"].as_str().expect("id"), edit["before"].as_f64().expect("before"), edit["after"].as_f64().expect("after"));
    let (path, field) = match id {
        "thin-insulation" => ("elements[id=wall-north].layers[id=eps].thicknessM", &mut document.elements[0].layers[2].thickness_m),
        "large-south-window" => ("zones[id=zone-living].windows[id=win-south].areaM2", &mut document.zones[0].windows[0].area_m2),
        "no-vapour-barrier" => ("elements[id=roof].layers[id=vapour-control].mu", &mut document.elements[1].layers[1].mu),
        "poor-eaves" => ("thermalBridges[id=tb-eaves].psi", &mut document.thermal_bridges[1].psi),
        other => panic!("no edit {other}"),
    };
    assert_eq!((edit["path"].as_str(), *field), (Some(path), before), "{id}");
    *field = after;
    document
}

/// 🌍️ The edits of the web page change exactly the listed rows, to the listed numbers and verdicts, and only the listed parts of the 3D view.
#[test]
fn the_edits_of_the_web_page_change_exactly_the_listed_rows_and_parts() {
    let vectors: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🌍️web-edits/🔣️.json")).expect("vectors");
    let demo = Din4108Snapshot::default();
    let (before, drawn) = (report_of(&demo), scene_of(&demo));
    let failing = |scene: &StructuralScene| scene.entities.iter().filter(|part| part.appearance.style == scene::StyleState::Error).map(|part| part.entity.id.clone()).collect::<Vec<_>>();
    assert_eq!(failing(&drawn), Vec::<String>::new());
    for edit in vectors["edits"].as_array().expect("edits") {
        let document = entered(edit);
        let (after, scene) = (report_of(&document), live_scene_of(&document, &report_of(&document)));
        let mut changed: Vec<String> = after.checks.iter().filter(|check| before.checks.iter().find(|old| old.id == check.id).is_none_or(|old| (old.computed, old.limit, old.status) != (check.computed, check.limit, check.status))).map(|check| check.id.clone()).collect();
        let mut listed: Vec<String> = edit["rows"].as_array().expect("rows").iter().map(|row| row["id"].as_str().expect("id").to_owned()).collect();
        changed.sort();
        listed.sort();
        assert_eq!(changed, listed, "{}", edit["id"]);
        assert_eq!(after.checks.len(), before.checks.len(), "{}", edit["id"]);
        for row in edit["rows"].as_array().expect("rows") {
            for (state, report) in [("before", &before), ("after", &after)] {
                let check = report.checks.iter().find(|check| check.id == row["id"].as_str().expect("id")).expect("row");
                let near = |value: f64, key: &str| (value - row[state][key].as_f64().expect(key)).abs() <= 0.5e-3 + 1e-9;
                assert!(near(check.computed.value, "computed") && near(check.limit.value, "limit"), "{} {state}: {:?} against {:?}", check.id, check.computed, check.limit);
                assert_eq!(format!("{:?}", check.status), row[state]["status"].as_str().expect("status"), "{} {state}", check.id);
            }
        }
        let expected = &edit["scene"];
        let ids = |key: &str| expected[key].as_array().expect(key).iter().map(|id| id.as_str().expect("id").to_owned()).collect::<Vec<_>>();
        let reshaped: Vec<String> = scene.entities.iter().filter(|part| entity(&drawn, &part.entity.id).geometry != part.geometry).map(|part| part.entity.id.clone()).collect();
        assert_eq!((reshaped, failing(&scene)), (ids("reshaped"), ids("failing")), "{}", edit["id"]);
        let planes = diagrams(&document, &after, None).iter().flat_map(|diagram| &diagram.markers).filter(|marker| marker.id.starts_with("condensation:")).count();
        assert_eq!(planes as u64, expected["condensationPlanes"].as_u64().expect("planes"), "{}", edit["id"]);
        let said = &entity(&scene, expected["says"]["id"].as_str().expect("id")).accessible_detail;
        assert!(said.en.contains(expected["says"]["en"].as_str().expect("en")) && said.de.contains(expected["says"]["de"].as_str().expect("de")), "{said:?}");
    }
}

#[test]
fn the_independent_oracle_agrees_with_the_edits_of_the_web_page() {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../");
    let demo = std::ffi::OsString::from(format!("{root}../🖼️assets/🎬️demo/🔣️.json"));
    let output = norm::python_oracle::run_ok(format!("{root}🔮️oracles/🌍️web-edits/🐍️.py"), &[demo.as_os_str()], Some(include_bytes!("../🧫️fixtures/🌍️web-edits/🔣️.json")));
    let verdict = String::from_utf8_lossy(&output.stdout);
    assert!(verdict.contains("\"ok\": true"), "oracle verdict: {verdict}");
}

fn vertices_of(scene: &StructuralScene) -> usize {
    use scene::tessellation::{Tessellate, Tolerance};
    scene.entities.iter().map(|part| part.geometry.mesh(Tolerance::default(), Lod::Lod2).positions.len()).sum()
}

fn many_layers(count: usize) -> Din4108Snapshot {
    let mut document = Din4108Snapshot::default();
    let layer = document.elements[0].layers[0].clone();
    document.elements[0].layers = (0..count).map(|index| model::LayerDocument { id: format!("layer-{index}"), ..layer.clone() }).collect();
    document
}

/// 🧊️ What a browser tab holds: no entered size adds a vertex, a layer adds one block up to the bound of [`DRAWN_LAYERS`], and the block of the further layers keeps the total thickness.
#[test]
fn the_vertices_of_the_scene_are_bounded_by_the_number_of_parts() {
    let demo = vertices_of(&scene_of(&Din4108Snapshot::default()));
    assert_eq!((demo, vertices_of(&scene_of(&Din4108Snapshot::failing_thin_insulation()))), (384, 312));
    for size in [0.0, 1e9, f64::MAX] {
        let mut document = Din4108Snapshot::default();
        document.elements[0].area_m2 = size;
        document.zones[0].floor_area_m2 = size;
        document.thermal_bridges[0].length_m = size;
        assert_eq!(vertices_of(&scene_of(&document)), demo, "{size}");
    }
    let full = vertices_of(&scene_of(&many_layers(DRAWN_LAYERS)));
    for count in [DRAWN_LAYERS + 1, 2000] {
        let document = many_layers(count);
        let scene = scene_of(&document);
        assert_eq!(vertices_of(&scene), full, "{count} layers");
        assert_eq!(handles(&document, &[entity(&scene, "wall-north").entity.clone()]).len(), DRAWN_LAYERS - 1);
        let scene::Geometry::Solid(scene::SolidGeometry { shape: scene::SolidShape::WallAssembly { layers, .. } }) = &entity(&scene, "wall-north").geometry else { panic!("wall-north is no wall assembly") };
        let further = count - (DRAWN_LAYERS - 1);
        assert_eq!((layers.len(), layers[DRAWN_LAYERS - 1].label.clone()), (DRAWN_LAYERS, LocalizedCopy::new(format!("{further} further layers"), format!("{further} weitere Schichten"))));
        assert!((layers.iter().map(|layer| layer.thickness).sum::<f64>() - 0.015 * count as f64).abs() < 1e-9);
    }
}

/// ✂️ Long lists shorten the diagrams and say so: no profile beyond [`DRAWN_LAYERS`] layers, and at most [`diagrams::U_VALUE_BARS`] bars, the followed element and the highest U-values.
#[test]
fn the_diagrams_are_bounded_and_say_so() {
    let document = many_layers(DRAWN_LAYERS + 1);
    let all = diagrams(&document, &report_of(&document), None);
    assert!(all.iter().all(|diagram| !diagram.id.ends_with(":wall-north")));
    let bars = all.iter().find(|diagram| diagram.id == "u-values:building").expect("bars");
    assert!(bars.description.en.contains("more than 16 layers: 1.") && bars.description.de.contains("mehr als 16 Schichten") && !bars.title.en.contains("shown"));
    assert!(layer_stack(&report_of(&document), &document.elements[0]).is_none());

    let mut document = Din4108Snapshot::default();
    let wall = document.elements[0].clone();
    document.elements.extend((0..300).map(|index| {
        let mut element = model::EnvelopeElement { id: format!("wall-{index}"), ..wall.clone() };
        element.layers[2].thickness_m = 0.14 - f64::from(index) * 4e-4;
        element
    }));
    let of = |focus: &str| diagrams(&document, &report_of(&document), Some(focus)).into_iter().find(|diagram| diagram.id == "u-values:building").expect("bars");
    let bars = of("roof");
    assert_diagram_laws(std::slice::from_ref(&bars));
    assert_eq!((bars.series.len(), bars.markers.len(), bars.table_twin.columns[0].values.len()), (64, 64, 64));
    let holds = |id: &str| bars.series.iter().any(|series| series.id() == format!("bar:{id}"));
    assert!(holds("roof") && holds("wall-299") && !holds("wall-0"));
    assert!(bars.title.en.ends_with("(64 of 303 shown, the highest)") && bars.title.de.ends_with("(64 von 303 gezeigt, die höchsten)"), "{:?}", bars.title);
}

/// 📏️ A thermal bridge is drawn as long as it is up to the bound, each in its own row, and has a grip only where the grip stands at its entered value.
#[test]
fn a_bridge_is_drawn_to_scale_and_a_grip_never_stands_at_another_value() {
    let mut document = Din4108Snapshot::default();
    let layout = Layout::of(&document);
    let drawn = |layout: &Layout, id: &str| layout.pose(id).map(|pose| (pose.length, pose.frame.origin.y)).expect("pose");
    assert_eq!((drawn(&layout, "tb-window-reveal"), drawn(&layout, "tb-eaves")), ((24.0, -4.0), (20.0, -6.0)));
    let grips = |document: &Din4108Snapshot| handles(document, &entities_of(document)).into_iter().map(|handle| handle.id).collect::<Vec<_>>();
    let shown = grips(&document);
    assert!(shown.iter().any(|id| id == "tb-eaves:length") && shown.iter().any(|id| id == "tb-eaves:psi"));
    assert!(shown.iter().any(|id| id == "roof:thickness:mineral-wool") && !shown.iter().any(|id| id == "roof:thickness:vapour-control"), "a foil is drawn thicker than it is: {shown:?}");
    (document.thermal_bridges[1].length_m, document.thermal_bridges[1].psi) = (50.0, 0.5);
    assert!(grips(&document).iter().all(|id| !id.starts_with("tb-eaves")));
    let said = &entity(&scene_of(&document), "tb-eaves").accessible_detail.clone();
    assert!(said.en.ends_with("length 50.0 m (drawn 30 m long)") && said.de.ends_with("Länge 50,0 m (mit 30 m gezeichnet)"), "{said:?}");
}

/// 🧭️ The drawings and the insulation line follow the check that applies: Table 3 for a homogeneous stack, the U-value once a correction is entered, which it then contains, and a failed resistance is never hidden behind the open U-value.
#[test]
fn the_insulation_is_judged_by_the_check_that_applies() {
    let mut document = Din4108Snapshot::default();
    let (fail, open) = ((norm::CheckStatus::Fail, scene::Tone::Error), (norm::CheckStatus::UnverifiedBasis, scene::Tone::Warning));
    for (thickness, correction, expected, (status, tone)) in [(0.14, 0.0, "din4108-2.table3.wall-north", open), (0.14, 0.05, "din4108-6.u.wall-north", open), (0.02, 0.0, "din4108-2.table3.wall-north", fail), (0.02, 0.05, "din4108-2.table3.wall-north", fail)] {
        (document.elements[0].layers[2].thickness_m, document.elements[0].delta_u_g) = (thickness, correction);
        let report = report_of(&document);
        let check = insulation_check(&report, "wall-north").expect("check");
        assert_eq!((check.id.as_str(), check.status), (expected, status));
        let bars = diagrams(&document, &report, Some("roof")).into_iter().find(|diagram| diagram.id == "u-values:building").expect("bars");
        let marker = bars.markers.iter().find(|marker| marker.id == "pick:wall-north").expect("marker");
        assert_eq!((marker.tone, marker.bound_check.as_deref(), marker.utilisation), (tone, Some(expected), check.rated_utilisation()));
        if check.id.starts_with("din4108-6.") {
            assert!((u_value_of(&document.elements[0]).expect("U") - check.computed.value).abs() < 1e-12);
        }
    }
}

/// 🏷️ The compound names of the fields and lists below `value`, such as `thermalBridges`.
fn compound_names(value: &serde_json::Value, names: &mut std::collections::BTreeSet<String>) {
    match value {
        serde_json::Value::Object(entries) => entries.iter().for_each(|(name, inner)| {
            if name.contains(char::is_uppercase) {
                names.insert(name.clone());
            }
            compound_names(inner, names);
        }),
        serde_json::Value::Array(rows) => rows.iter().for_each(|row| compound_names(row, names)),
        _ => {}
    }
}

fn texts_of(value: &serde_json::Value, texts: &mut Vec<String>) {
    match value {
        serde_json::Value::Object(entries) => {
            texts.extend(["en", "de"].into_iter().filter_map(|language| entries.get(language)?.as_str()).map(str::to_owned));
            entries.values().for_each(|inner| texts_of(inner, texts));
        }
        serde_json::Value::Array(items) => items.iter().for_each(|item| texts_of(item, texts)),
        _ => {}
    }
}

/// 🙈️ No caption, label or description of a drawing shows a path or the internal name of a field.
#[test]
fn no_text_of_a_drawing_names_an_internal_field() {
    let mut names = BTreeSet::new();
    compound_names(&serde_json::from_str(include_str!("../../../🖼️assets/🎬️demo/🔣️.json")).expect("the demo document"), &mut names);
    assert!(names.contains("thermalBridges") && names.contains("thicknessM"), "{names:?}");
    let mut texts = Vec::new();
    for (_, document) in fixtures().into_iter().chain([("timber", Din4108Snapshot::default().with_timber_frame_wall()), ("failing", Din4108Snapshot::failing_thin_insulation())]) {
        let drawings = diagrams(&document, &report_of(&document), None);
        for json in std::iter::once(canonical_json(&scene_of(&document))).chain(drawings.iter().map(canonical_json)) {
            texts_of(&serde_json::from_str(&json).expect("the drawing is JSON"), &mut texts);
        }
    }
    assert!(texts.len() > 100, "{} texts", texts.len());
    let internal = |text: &str| text.contains("[id=") || text.split(|sign: char| !sign.is_alphanumeric()).any(|word| names.contains(word));
    let wrong: BTreeSet<&String> = texts.iter().filter(|text| internal(text)).collect();
    assert!(wrong.is_empty(), "{wrong:?}");
}
