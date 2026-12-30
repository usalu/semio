//! 🔪️ Sections through segmented layers: no entered layer value may hide a less favourable segment.

use semio_s_artifact_norm_din4108_checks::{part_2, part_3};
use semio_s_artifact_norm_din4108_model::{LayerDocument, LayerSegment};
use serde_json::Value;

fn number(row: &Value, key: &str) -> f64 {
    row[key].as_f64().unwrap_or_else(|| panic!("{key} is missing in {row}"))
}

fn layer(index: usize, row: &Value) -> LayerDocument {
    LayerDocument {
        id: format!("layer-{index}"),
        material_id: String::new(),
        thickness_m: number(row, "d"),
        lambda: number(row, "lam"),
        mu: number(row, "mu"),
        density: row["density"].as_f64().unwrap_or(0.0),
        application_type: String::new(),
        compressive_class: String::new(),
        water_class: String::new(),
        tensile_class: String::new(),
        acoustic_class: String::new(),
        segments: row["segments"]
            .as_array()
            .into_iter()
            .flatten()
            .enumerate()
            .map(|(index, part)| LayerSegment { id: format!("segment-{index}"), material_id: String::new(), fraction: number(part, "fraction"), lambda: number(part, "lam"), mu: number(part, "mu"), density: number(part, "density") })
            .collect(),
    }
}

fn stack(rows: &Value) -> Vec<LayerDocument> {
    rows.as_array().expect("layers").iter().enumerate().map(|(index, row)| layer(index, row)).collect()
}

fn close(found: f64, expected: f64, tolerance: f64) -> bool {
    (found - expected).abs() <= tolerance * expected.abs().max(1e-3)
}

/// 🌧️ The worst section governs condensation, drying and the areal mass, as the independent oracle computes them.
#[test]
fn the_worst_section_governs_every_section_vector() {
    let fixture: Value = serde_json::from_str(include_str!("../../../../🧪️tests/🧫️fixtures/🔪️layer-sections/🔣️.json")).expect("section vectors");
    for case in fixture["cases"].as_array().expect("cases") {
        let layers = stack(&case["layers"]);
        let sections = part_3::annex_a_sections(&layers).expect("sections");
        let governing = part_3::annex_a_governing_balances(&sections, part_3::AnnexADryingExposure::WallOrAtticCeiling).expect("balances");
        assert_eq!(sections.len() as u64, case["sections"].as_u64().expect("sections"), "{}", case["id"]);
        for (key, found) in [
            ("condensed", governing.condensation.condensed_kg_m2),
            ("dryingCondensed", governing.drying.condensed_kg_m2),
            ("dryingCapacity", governing.drying.evaporation_capacity_kg_m2),
            ("massKgM2", part_2::surface_mass_kg_m2(&layers)),
        ] {
            assert!(close(found, number(case, key), 1e-6), "{}: {key} {found} against {}", case["id"], case[key]);
        }
        assert_eq!(part_3::annex_a_wettest_section(&layers).as_ref(), Some(&governing.wettest_stack), "{}", case["id"]);
        assert!(governing.wettest_stack.iter().zip(&sections[governing.wettest_section]).all(|(tried, entered)| (&tried.id, tried.thickness_m, tried.lambda) == (&entered.id, entered.thickness_m, entered.lambda)), "{}", case["id"]);
    }
}

/// 🔢 A stack with more sections than the limit is not balanced at all instead of in part.
#[test]
fn too_many_sections_are_refused() {
    let segmented = serde_json::json!({ "d": 0.02, "lam": 0.04, "mu": 1, "segments": [{ "fraction": 0.5, "lam": 0.04, "mu": 1, "density": 30 }, { "fraction": 0.5, "lam": 0.13, "mu": 50, "density": 500 }] });
    let layers = |count| stack(&Value::Array(vec![segmented.clone(); count]));
    assert_eq!(part_3::annex_a_sections(&layers(5)).map(|sections| sections.len()), Some(part_3::ANNEX_A_SECTION_LIMIT));
    assert_eq!(part_3::annex_a_sections(&layers(6)), None);
}

/// 🧮️ A stack with more section combinations than the model sums leaves its resistance checks open with the reason, at once and without a number.
#[test]
fn too_many_section_combinations_leave_the_resistance_checks_open() {
    use semio_s_artifact_norm_din4108_checks::{SECTION_COMBINATION_LIMIT, section_combinations, total_resistance};
    let segmented = serde_json::json!({ "d": 0.02, "lam": 0.04, "mu": 1, "density": 30, "segments": [{ "fraction": 0.5, "lam": 0.04, "mu": 1, "density": 30 }, { "fraction": 0.5, "lam": 0.13, "mu": 50, "density": 500 }] });
    let layers = |count| stack(&Value::Array(vec![segmented.clone(); count]));
    assert_eq!(section_combinations(&layers(12)), Some(SECTION_COMBINATION_LIMIT));
    assert!(total_resistance(&layers(12), 0.13, 0.04).is_finite());
    assert_eq!(section_combinations(&layers(13)), None);
    assert!(total_resistance(&layers(200), 0.13, 0.04).is_nan());
    let mut document = semio_s_artifact_norm_din4108_model::Din4108Snapshot::compliant_etics_dwelling();
    document.elements.iter_mut().find(|element| element.id == "wall-north").unwrap().layers = layers(200);
    let report = crate::evaluate(&document);
    for id in ["din4108-2.table3.wall-north", "din4108-2.frsi.wall-north", "din4108-2.zone-ht.zone-living", "din4108-6.u.wall-north", "din4108-6.u-prime.wall-north"] {
        let check = report.checks.iter().find(|check| check.id == id).unwrap_or_else(|| panic!("{id} is missing"));
        assert_eq!(check.status, semio_s_plugin_norm_compliance::CheckStatus::UnverifiedBasis, "{id}");
        assert!(check.explanation.en.contains("outside the range of our model") && check.explanation.de.contains("außerhalb des Bereichs unseres Modells"), "{id}: {}", check.explanation.en);
        assert_eq!(check.remedies[0].target.path, "elements[id=wall-north].layers", "{id}");
    }
}

/// 📖️ The worked example of Annex B gives its published condensate, evaporation capacity, interfaces and elevation limits.
#[test]
fn the_worked_example_of_annex_b_is_reproduced() {
    let example: Value = serde_json::from_str(include_str!("../../../../🧪️tests/🧫️fixtures/💧annex-a-2024/🔣️.json")).expect("worked example");
    let balance = part_3::annex_a_period_balance(&stack(&example["layers"]), part_3::AnnexADryingExposure::WallOrAtticCeiling).expect("balance");
    assert!(close(balance.condensed_kg_m2, number(&example, "total_condensed"), 5e-3), "{balance:?}");
    assert!(close(balance.evaporation_capacity_kg_m2, number(&example, "total_evaporable"), 5e-3), "{balance:?}");
    let interfaces: Vec<u64> = balance.planes.iter().filter(|plane| plane.condensed_kg_m2 > 0.0).map(|plane| plane.interface_index as u64).collect();
    assert_eq!(interfaces, example["interfaces"].as_array().expect("interfaces").iter().map(|index| index.as_u64().expect("index")).collect::<Vec<_>>());
    for row in example["elevations"].as_array().expect("elevations") {
        assert_eq!(part_3::annex_a_elevation_in_scope(row[0].as_f64().expect("elevation")), row[1].as_bool(), "{row}");
    }
}
