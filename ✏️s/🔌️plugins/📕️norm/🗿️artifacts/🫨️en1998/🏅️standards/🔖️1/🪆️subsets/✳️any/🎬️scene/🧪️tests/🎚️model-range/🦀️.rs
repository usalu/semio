//! 🎚️ The scene and the diagrams of documents with values beyond any building: nothing stalls, nothing crashes and a deep soil profile is drawn to its end.

use super::scene::*;
use super::*;
use model::En1998Snapshot;
use schema::inputs::model_range::numbers;
use std::collections::BTreeSet;

fn document(name: &str) -> En1998Snapshot {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("../../../🧪️tests/🧫️fixtures/🚦️check-outcome/{name}/🔣️.json"));
    serde_json::from_slice(&std::fs::read(path).expect("committed document")).expect("snapshot")
}

fn draw(document: &En1998Snapshot) -> Vec<Diagram2d> {
    let report = super::unit::report_of(document);
    report.checks.iter().for_each(|check| assert!(check.utilization.is_finite() && check.utilization >= 0.0 && check.stations.iter().all(|station| station.utilization >= 0.0), "{}: {} of {}", check.id, check.computed.value, check.limit.value));
    let scene = project(&SceneInput { document, report: &report, placements: &[], revision: SceneRevision { document_seq: 1, report_seq: 1 } });
    let selection: Vec<EntityRef> = scene.entities.iter().map(|e| e.entity.clone()).collect();
    handles(document, &[], &selection);
    diagrams(document, &report, None)
}

/// 🔢️ Draws the document with every importance class of its bridges at zero, negative, between two classes and very large.
fn draw_every_importance_class(name: &str) {
    for class in [0.0, -1.0, 2.4, 1.0e9, f64::MAX] {
        let mut changed = document(name);
        changed.bridges.iter_mut().for_each(|b| b.importance_class = class);
        draw(&changed);
    }
}

/// 🍰️ Draws the document with all numbers of one kind of row at zero, negative one, one and very large, for each kind in one of the `PARTS` shares; every kind belongs to exactly one share.
fn draw_every_number(name: &str, share: usize) {
    let document = document(name);
    let mut definitions = BTreeSet::new();
    numbers(&mut document.clone(), &mut |n| _ = definitions.insert(n.definition));
    assert!(definitions.len() > PARTS, "{name}");
    for definition in definitions.into_iter().skip(share).step_by(PARTS) {
        for value in [0.0, -1.0, 1.0, 1.0e9, f64::MAX] {
            let mut changed = document.clone();
            numbers(&mut changed, &mut |n| if n.definition == definition { *n.value = value });
            draw(&changed);
        }
    }
}

const PARTS: usize = 4;

macro_rules! every_number_at_zero_negative_one_and_very_large_is_evaluated_and_drawn {
    ($($document:ident = $name:literal),*) => {$(
        mod $document {
            #[test]
            fn every_importance_class_is_evaluated_and_drawn() {
                super::draw_every_importance_class($name);
            }

            #[test]
            fn every_number_of_the_first_share_is_evaluated_and_drawn() {
                super::draw_every_number($name, 0);
            }

            #[test]
            fn every_number_of_the_second_share_is_evaluated_and_drawn() {
                super::draw_every_number($name, 1);
            }

            #[test]
            fn every_number_of_the_third_share_is_evaluated_and_drawn() {
                super::draw_every_number($name, 2);
            }

            #[test]
            fn every_number_of_the_last_share_is_evaluated_and_drawn() {
                super::draw_every_number($name, super::PARTS - 1);
            }
        }
    )*};
}

every_number_at_zero_negative_one_and_very_large_is_evaluated_and_drawn!(isolation_fail = "isolation-fail", seismic_forgotten_entries = "seismic-forgotten-entries");

#[test]
fn a_deep_soil_profile_is_sampled_to_its_end_with_a_bounded_number_of_points() {
    let sampled = semio_s_artifact_norm_en1998_scene_analysis::geotechnical::sampled_depths;
    assert_eq!(sampled(2.2), [0.5, 1.0, 1.5, 2.0, 2.2]);
    for bottom in [0.0, 1.0, 199.9, 200.0, 1.0e9, 1.0e308] {
        let depths = sampled(bottom);
        assert!(depths.len() <= 400 && depths.windows(2).all(|w| w[0] < w[1]), "{bottom}");
        assert_eq!(depths.last().copied().unwrap_or(0.0), bottom);
    }
    assert!(sampled(f64::INFINITY).is_empty() && sampled(f64::NAN).is_empty());
}
