use super::*;
use semio_s_artifact_norm_en1997_model::{compliant_demo, showcase_demo, ApproachChoice};

fn row(doc: &En1997Snapshot, prefix: &str) -> CheckResult {
    check_project(doc).checks.into_iter().find(|check| check.id.starts_with(prefix)).unwrap_or_else(|| panic!("no check {prefix}"))
}

/// 🎯️ The one value a failing check offers for `field`; `None` when it only advises.
fn offered(check: &CheckResult, field: &str) -> Option<f64> {
    assert!(check.utilization > 1.0, "{} fails: {}", check.id, check.utilization);
    let remedies: Vec<_> = check.remedies.iter().filter(|remedy| remedy.target.path.ends_with(field)).collect();
    assert_eq!(remedies.len(), 1, "{}: {:?}", check.id, check.remedies);
    remedies[0].applicable.then_some(remedies[0].required.value)
}

/// 📏️ The search returns a width it has tested, the least one in whole centimetres, or nothing.
#[test]
fn a_required_width_is_a_tested_one_or_none() {
    for (start, least, found) in [(1.0, 1.01, Some(1.01)), (1.0, 2.345, Some(2.35)), (0.0, 0.3, Some(0.3)), (2.5, WIDEST_FOOTING, Some(WIDEST_FOOTING)), (2.5, WIDEST_FOOTING + 0.01, None), (WIDEST_FOOTING, 1.0, None)] {
        assert_eq!(find_required_width(start, |width| width >= least), found, "from {start} to {least}");
    }
    assert_eq!(find_required_width(1.0, |_| false), None);
}

/// ↔️ The width offered for bearing makes the same check pass, drained and undrained; with a load no width carries the row advises and offers no number.
#[test]
fn a_footing_is_offered_a_width_that_carries_its_loads_or_none() {
    let mut drained = compliant_demo();
    drained.footings[0].load_cases.iter_mut().for_each(|case| case.vertical_permanent = 2.0e7);
    let mut soft = compliant_demo();
    soft.layers.iter_mut().for_each(|layer| layer.cohesion_undrained = 20_000.0);
    soft.footings[0].load_cases.iter_mut().for_each(|case| case.vertical_permanent = 3.0e6);
    for (doc, prefix) in [(drained, "en1997.6.5.bearing.footing-F1"), (soft, "en1997.6.5.bearing.undrained.footing-F1")] {
        let width = offered(&row(&doc, prefix), ".width").expect("a width that is enough");
        let mut wider = doc.clone();
        wider.footings[0].width = width;
        assert!(row(&wider, prefix).utilization <= 1.0, "{prefix}: {width} m");
        let mut hopeless = doc;
        hopeless.footings[0].load_cases.iter_mut().for_each(|case| case.vertical_permanent = 1.0e13);
        let check = row(&hopeless, prefix);
        assert_eq!(offered(&check, ".width"), None);
        assert!(check.remedies.iter().any(|remedy| remedy.action.en.starts_with("No footing width up to 80 m") && remedy.action.de.starts_with("Keine Fundamentbreite bis 80 m")), "{:?}", check.remedies);
    }
}

/// 💪️ The undrained strength offered for bearing makes the same check pass, also with ground beside the footing.
#[test]
fn an_offered_undrained_strength_is_enough() {
    let mut doc = compliant_demo();
    doc.layers.iter_mut().for_each(|layer| layer.cohesion_undrained = 20_000.0);
    doc.footings[0].load_cases.iter_mut().for_each(|case| case.vertical_permanent = 3.0e6);
    let prefix = "en1997.6.5.bearing.undrained.footing-F1";
    let strength = offered(&row(&doc, prefix), ".cohesionUndrained").expect("a strength that is enough");
    doc.layers.iter_mut().for_each(|layer| layer.cohesion_undrained = strength);
    assert!(row(&doc, prefix).utilization <= 1.0, "{strength} Pa");
}

/// 🌋️ The base offered against seismic sliding makes the same check pass; without friction under the base the row advises and offers no number.
#[test]
fn a_wall_is_offered_a_base_that_resists_the_earthquake_or_none() {
    let prefix = "en1998.5.7.3.seismic-sliding.wall-W1";
    let mut doc = showcase_demo();
    (doc.retaining_walls[0].seismic_kh, doc.retaining_walls[0].base_width) = (0.3, 1.0);
    let width = offered(&row(&doc, prefix), ".baseWidth").expect("a base that is enough");
    let mut slippery = doc.clone();
    doc.retaining_walls[0].base_width = width;
    assert!(row(&doc, prefix).utilization <= 1.0, "{width} m");
    slippery.retaining_walls[0].base_friction_deg = Some(0.1);
    let check = row(&slippery, prefix);
    assert_eq!(offered(&check, ".baseWidth"), None);
    assert!(check.remedies.iter().any(|remedy| remedy.action.en.starts_with("No base up to 20 m wider") && remedy.action.de.starts_with("Keine bis zu 20 m breitere Sohle")), "{:?}", check.remedies);
}

/// 🪵️ The stiffness offered to a pile makes the same check pass, for the head deflection and for buckling; a head load beyond the rigid pile gets advice and no number.
#[test]
fn a_pile_is_offered_a_stiffness_that_is_enough_or_none() {
    let mut pushed = compliant_demo();
    pushed.piles[0].lateral_head_load *= 4.0;
    let mut slender = compliant_demo();
    slender.piles[0].bending_stiffness_ei = 1_000.0;
    for (mut doc, prefix) in [(pushed, "en1997.pile-04.deflection.pile-P1"), (slender, "en1997.pile-07.buckling.pile-P1")] {
        let stiffness = offered(&row(&doc, prefix), ".bendingStiffnessEi").expect("a stiffness that is enough");
        doc.piles[0].bending_stiffness_ei = stiffness;
        assert!(row(&doc, prefix).utilization <= 1.0, "{prefix}: {stiffness}");
    }
    let mut hopeless = compliant_demo();
    hopeless.piles[0].lateral_head_load *= 100.0;
    let check = row(&hopeless, "en1997.pile-04.deflection.pile-P1");
    assert_eq!(offered(&check, ".bendingStiffnessEi"), None);
    assert!(check.remedies.iter().any(|remedy| remedy.action.en.starts_with("No bending stiffness") && remedy.action.de.starts_with("Keine Biegesteifigkeit")), "{:?}", check.remedies);
}

/// 📐️ The searches bound a huge or senseless start and test both ends of their range.
#[test]
fn the_searches_end_for_every_start() {
    for start in [f64::MAX, f64::INFINITY, f64::NAN, 1.0e9] {
        assert_eq!(least_length(start, start + 20.0, |_| false), None);
        assert_eq!(greatest_length(start, 0.5, |_| false), None);
    }
    for (start, most, found) in [(4.0, 3.99, Some(3.99)), (4.0, 2.345, Some(2.34)), (4.0, 0.5, Some(0.5)), (4.0, 0.49, None), (0.5, 0.5, None)] {
        assert_eq!(greatest_length(start, 0.5, |height| height <= most), found, "from {start} to {most}");
    }
}

type Edit = fn(&mut En1997Snapshot);
type Field = (&'static str, fn(&mut En1997Snapshot, f64));

const WALL_BASE: Field = (".baseWidth", |doc, value| doc.retaining_walls[0].base_width = value);

/// ✅️ Walls, piles, footings and slopes with a load that some value of each field carries: every offered value, entered alone, clears the same check, for design approach 2 and for both combinations of approach 1.
#[test]
fn every_offered_value_clears_its_check_in_all_combinations() {
    let cases: [(&str, Edit, &[Field]); 6] = [
        ("en1997.9.sliding.wall-W1", |doc| (doc.retaining_walls[0].surcharge, doc.retaining_walls[0].stem_thickness) = (150_000.0, 1.0), &[WALL_BASE, (".embedment", |doc, value| doc.retaining_walls[0].embedment = value), (".height", |doc, value| doc.retaining_walls[0].height = value)]),
        ("en1997.9.overturning.wall-W1", |doc| doc.retaining_walls[0].surcharge = 400_000.0, &[WALL_BASE]),
        ("en1997.7.6.2.compression.pile-P1", |doc| { doc.piles[0].test_profiles.clear(); doc.piles[0].compression_permanent = 3.0e6; }, &[(".length", |doc, value| doc.piles[0].length = value), (".count", |doc, value| doc.piles[0].count = value as u32)]),
        ("en1997.7.6.3.tension.pile-P1", |doc| { doc.piles[0].compression_permanent = 0.0; doc.piles[0].tension_permanent = 3.0e6; }, &[(".count", |doc, value| doc.piles[0].count = value as u32)]),
        ("en1997.6.5.bearing.footing-F1", |doc| doc.footings[0].load_cases.iter_mut().for_each(|case| case.vertical_permanent = 2.0e7), &[(".width", |doc, value| doc.footings[0].width = value)]),
        ("en1997.11.bishop.slope-S1", |doc| { doc.layers.iter_mut().for_each(|layer| (layer.phi_prime_deg, layer.cohesion_effective) = (20.0, 0.0)); doc.slopes[0].angle_deg = 35.0; }, &[(".angleDeg", |doc, value| doc.slopes[0].angle_deg = value)]),
    ];
    for approach in [ApproachChoice::Da2, ApproachChoice::Da1Str, ApproachChoice::Da1Geo] {
        for (prefix, edit, fields) in &cases {
            let mut doc = compliant_demo();
            doc.design_approach = approach;
            edit(&mut doc);
            let failing = row(&doc, prefix);
            for (field, enter) in fields.iter() {
                let value = offered(&failing, field).unwrap_or_else(|| panic!("{prefix}{field} with {approach}: {:?}", failing.remedies));
                let mut changed = doc.clone();
                enter(&mut changed, value);
                assert!(row(&changed, prefix).utilization <= 1.0 + 1e-9, "{prefix}{field} = {value} with {approach}: {}", row(&changed, prefix).utilization);
            }
        }
    }
}

/// 🕳️ Loads and ground nothing carries: every field gives advice in both languages and no number.
#[test]
fn a_check_no_value_clears_offers_no_number() {
    let cases: [(&str, Edit, &[&str]); 5] = [
        ("en1997.9.sliding.wall-W1", |doc| doc.retaining_walls[0].horizontal_permanent = 1.0e9, &[".baseWidth", ".embedment", ".height"]),
        ("en1997.9.overturning.wall-W1", |doc| doc.retaining_walls[0].horizontal_permanent = 1.0e9, &[".baseWidth"]),
        ("en1997.7.6.2.compression.pile-P1", |doc| { doc.piles[0].test_profiles.clear(); doc.piles[0].compression_permanent = 1.0e12; }, &[".length", ".count"]),
        ("en1997.7.6.3.tension.pile-P1", |doc| { doc.piles[0].compression_permanent = 0.0; doc.piles[0].tension_permanent = 1.0e12; }, &[".count"]),
        ("en1997.11.bishop.slope-S1", |doc| { doc.layers.iter_mut().for_each(|layer| (layer.phi_prime_deg, layer.cohesion_effective) = (1.0, 0.0)); doc.slopes[0].angle_deg = 35.0; }, &[".angleDeg"]),
    ];
    for (prefix, edit, fields) in &cases {
        let mut doc = compliant_demo();
        edit(&mut doc);
        let failing = row(&doc, prefix);
        for field in fields.iter() {
            assert_eq!(offered(&failing, field), None, "{prefix}{field}");
            let advice = failing.remedies.iter().find(|remedy| remedy.target.path.ends_with(field)).expect("advice");
            assert!(advice.action.en.starts_with("No ") && advice.action.de.starts_with("Kein"), "{prefix}{field}: {:?}", advice.action);
        }
    }
}

/// 🧭️ The check runs in every design approach and names it with the label of the properties window, never with its key.
#[test]
fn every_design_approach_is_checked_and_named_by_its_label() {
    for approach in [ApproachChoice::Da1Str, ApproachChoice::Da1Geo, ApproachChoice::Da2, ApproachChoice::Da2Star, ApproachChoice::Da3, ApproachChoice::Geo3] {
        let labels = approach.labels();
        assert!(labels.value.eq_ignore_ascii_case(approach.as_str()));
        let report = check_project(&En1997Snapshot { design_approach: approach, ..compliant_demo() });
        assert!(report.checks.iter().any(|check| check.explanation.en.contains(labels.label_en) && check.explanation.de.contains(labels.label_de)), "{approach}");
    }
}
