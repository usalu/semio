//! 📖️ Every EN 1997 unit declares the other collections it takes a value from, so an edit of such a row re-runs it. The demo documents enter no anchor spacing, and without it the anchor row never asks for the support force of its wall. See [`super`].

use super::*;
use semio_s_artifact_norm_en1997_model::compliant_demo;
use semio_s_plugin_norm_compliance::incremental_evaluation::{audit_unit_reads, evaluate_units, CancelToken, ChangedSet, SharedEvaluation, UnitSource};

/// ⚓️ The anchored wall of the demo and its soil alone, with an entered anchor spacing and the unit weight γ′ of the soil at the wall.
fn anchored(spacing: f64, gamma_prime: f64) -> En1997Snapshot {
    let mut doc = En1997Snapshot { footings: Vec::new(), piles: Vec::new(), retaining_walls: Vec::new(), slopes: Vec::new(), uplift_cases: Vec::new(), pile_groups: Vec::new(), lab_tests: Vec::new(), layer_waters: Vec::new(), cases: Vec::new(), placements: Vec::new(), ..compliant_demo() };
    doc.anchors[0].spacing = Some(spacing);
    doc.layers[0].gamma_prime = gamma_prime;
    doc
}

fn support_force(report: &CheckReport) -> &CheckResult {
    report.checks.iter().find(|check| check.id == "en1997.anc-03.support_force.anchor-A1").expect("the support force of the wall on the anchor")
}

/// ⚓️ A denser soil below the groundwater lowers the support force of the wall: the edit of the layer alone takes the anchor across its limit and back, and the retained session follows. The spacing puts the limit midway between the two soils.
#[test]
fn a_soil_edit_takes_the_anchor_across_its_limit_in_the_retained_session() {
    let (light, dense) = (8_500.0, 11_000.0);
    let per_metre = |gamma_prime: f64| support_force(&evaluate_units::<En1997Units>(&anchored(1.0, gamma_prime))).utilization;
    let spacing = 2.0 / (per_metre(light) + per_metre(dense));
    let session = SharedEvaluation::<En1997Units>::new(anchored(spacing, light));
    for (gamma_prime, fails) in [(light, true), (dense, false), (light, true)] {
        let doc = anchored(spacing, gamma_prime);
        let retained = session.commit(doc.clone(), &ChangedSet::all(), &[], &CancelToken::never());
        let anchor = support_force(&retained);
        assert_eq!((anchor.utilization > 1.0, anchor.status == CheckStatus::Fail), (fails, fails), "γ′ = {gamma_prime} N/m³: {} {:?}", anchor.utilization, anchor.status);
        assert_eq!(*retained, evaluate_units::<En1997Units>(&doc), "γ′ = {gamma_prime} N/m³");
    }
}

/// 📖️ With the spacing entered no unit reads a collection it does not declare.
#[test]
fn every_unit_of_an_anchored_wall_declares_all_it_reads() {
    let doc = anchored(5.0, 10_000.0);
    let units = En1997Units::units(&doc);
    let undeclared: Vec<_> = units.iter().zip(audit_unit_reads(&units, &doc)).filter(|(_, paths)| !paths.is_empty()).map(|(unit, paths)| (unit.id.clone(), paths)).collect();
    assert!(undeclared.is_empty(), "{undeclared:?}");
}

/// 💧️ The kept water table of a slope belongs to its governing layer: once a layer carries the id the slope names, the answer for the unknown layer is not used again.
#[test]
fn the_governing_water_table_follows_a_renamed_layer() {
    let mut doc = compliant_demo();
    doc.slopes[0].height = 6.0;
    let known = doc.layers[0].id.clone();
    doc.layers[0].id = "renamed".into();
    assert_eq!(governing_water(&doc, &doc.slopes[0]), part_1::SLOPE_WATER_TABLES[0]);
    doc.layers[0].id = known;
    assert_ne!(governing_water(&doc, &doc.slopes[0]), part_1::SLOPE_WATER_TABLES[0]);
}
