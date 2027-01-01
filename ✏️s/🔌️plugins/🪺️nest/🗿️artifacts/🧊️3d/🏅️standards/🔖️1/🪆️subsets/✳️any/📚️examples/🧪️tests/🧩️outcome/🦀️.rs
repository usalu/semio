//! 🎯️ Every bundled example against its committed outcome, computed by the artifact's own packing report.

use crate::io::export::{placed_items, report};
use semio_s_artifact_nest_3d_run::nest::session::Nest3dNestSession;
use crate::schema::snapshot::Nest3dSnapshot;

/// 🔢️ Far more work units than any example needs to place its last copy.
const UNIT_BOUND: u32 = 200_000;

const OUTCOMES: [(&str, fn() -> Nest3dSnapshot, &str); 3] = [
    (super::mixed_carton_pallet::ID, super::mixed_carton_pallet::snapshot, include_str!("../../📦️mixed-carton-pallet/🧪️tests/🧫️fixtures/🧩️example/🔣️.json")),
    (super::loaded_container::ID, super::loaded_container::snapshot, include_str!("../../🚛️loaded-container/🧪️tests/🧫️fixtures/🧩️example/🔣️.json")),
    (super::additive_build_volume::ID, super::additive_build_volume::snapshot, include_str!("../../🖨️additive-build-volume/🧪️tests/🧫️fixtures/🧩️example/🔣️.json")),
];

#[test]
fn every_example_matches_its_committed_outcome() {
    for (id, snapshot, json) in OUTCOMES {
        let expected: serde_json::Value = serde_json::from_str(json).expect("committed outcome is json");
        let document = snapshot();
        let summary = report(&document).expect("the example reports");
        let items = placed_items(&document).expect("the example lists");
        let close = |key: &str, actual: f64, tolerance: f64| assert!((expected[key].as_f64().expect(key) - actual).abs() <= tolerance, "{id}: {key} is {actual}");
        assert_eq!(expected["example"], id);
        assert_eq!(expected["seed"], document.rules.seed);
        assert_eq!(expected["parts"], serde_json::json!(document.parts.iter().map(|part| &part.id).collect::<Vec<_>>()));
        assert_eq!(expected["containers"], serde_json::json!(document.containers.iter().map(|row| &row.id).collect::<Vec<_>>()));
        assert_eq!(expected["copies"], summary.placed + summary.unplaced.len());
        assert_eq!(expected["placed"], summary.placed);
        assert_eq!(expected["pinned"], items.iter().filter(|item| item.pinned).count());
        close("placedMass", summary.total_mass, 1e-6);
        close("placedVolume", items.iter().map(|item| item.volume).sum(), 1e-5);
        close("fillRatio", summary.containers[0].fill_ratio, 1e-6);
        close("usedHeight", summary.containers[0].used_height, 1e-6);
        assert!(summary.containers.iter().all(|row| !row.overweight), "{id}");
    }
}

#[test]
fn the_bundled_roster_is_exactly_the_committed_set() {
    let ids: Vec<String> = super::sources().iter().map(|source| source.id().to_string()).collect();
    let mut expected: Vec<_> = OUTCOMES.map(|(id, _, _)| id.to_string()).into();
    expected.push(super::linked_mesh::ID.to_string());
    assert_eq!(ids, expected);
}

#[test]
fn the_solver_places_every_copy_of_every_example() {
    for (id, snapshot, _) in OUTCOMES {
        let document = snapshot();
        let copies: usize = document.parts.iter().map(|part| part.quantity as usize).sum();
        let mut session = Nest3dNestSession::new(std::sync::Arc::new(document), &[]);
        let mut units = 0;
        while units < UNIT_BOUND && !session.is_exhausted() && (units % 64 != 0 || session.best_rows().len() < copies) {
            session.step(&mut || true);
            units += 1;
        }
        assert_eq!(session.best_rows().len(), copies, "{id} after {units} work units, unplaced {:?}", session.unplaced());
    }
}
