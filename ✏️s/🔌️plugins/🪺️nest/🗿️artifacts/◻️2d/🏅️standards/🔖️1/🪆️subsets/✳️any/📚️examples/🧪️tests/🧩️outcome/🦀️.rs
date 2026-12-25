//! 🧪️ The bundled examples as a roster, judged against the language-neutral expectations in `🧫️fixtures`.

use crate::inferences::solve::Nest2dSolve;
use crate::schema::snapshot::{Nest2dPart, Nest2dSnapshot};
use std::sync::Arc;

const EXPECTED: &str = include_str!("../🧫️fixtures/🔣️.json");

fn placed(document: Nest2dSnapshot) -> u32 {
    let mut run = Nest2dSolve::new(Arc::new(document)).expect("the engine accepts the problem");
    let total = run.progress().1;
    while run.progress().0 < total && !run.step(&mut || true) {}
    run.progress().0
}

#[test]
fn every_part_of_every_example_has_an_allowed_pose_on_a_usable_sheet() {
    for document in crate::examples::documents() {
        for part in &document.parts {
            let mut alone = document.clone();
            alone.parts = vec![Nest2dPart { quantity: 1, group: None, ..part.clone() }];
            assert_eq!(placed(alone), 1, "{} fits no sheet", part.id);
        }
    }
}

#[test]
fn every_group_of_every_example_shares_one_material() {
    for document in crate::examples::documents() {
        for part in document.parts.iter().filter(|part| part.group.is_some()) {
            for other in document.parts.iter().filter(|other| other.group == part.group) {
                assert_eq!((&other.material, other.thickness), (&part.material, part.thickness), "{} and {} share a group", part.id, other.id);
            }
        }
    }
}

#[test]
fn every_copy_of_the_cabinet_panels_fits() {
    let document = crate::examples::cabinet_panels::document();
    let copies: u32 = document.parts.iter().map(|part| part.quantity).sum();
    assert_eq!(placed(document), copies);
}

#[test]
fn the_roster_matches_the_shared_expectations() {
    let sources = crate::examples::sources();
    let documents = crate::examples::documents();
    assert_eq!(crate::examples::example_source_slice().len(), sources.len());
    assert_eq!(documents.len(), sources.len());
    for (source, document) in sources.iter().zip(&documents) {
        assert!(EXPECTED.contains(&format!("\"id\": \"{}\"", source.id())), "unexpected example {}", source.id());
        for ids in [document.parts.iter().map(|row| row.id.clone()).collect::<Vec<_>>(), document.stock.iter().map(|row| row.id.clone()).collect::<Vec<_>>()] {
            assert!(ids.windows(2).all(|pair| pair[0] < pair[1]), "ids must be unique and ascending: {ids:?}");
        }
        for stock in &document.stock {
            assert!(stock.zones.windows(2).all(|pair| pair[0].id < pair[1].id), "zone ids of {} must be unique and ascending", stock.id);
        }
        assert!(document.placements.is_empty(), "bundled problems ship without a layout");
    }
}
