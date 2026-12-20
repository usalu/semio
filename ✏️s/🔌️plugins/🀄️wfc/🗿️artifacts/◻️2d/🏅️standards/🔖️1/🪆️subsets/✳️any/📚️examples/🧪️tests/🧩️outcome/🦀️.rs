//! 🧪️ The bundled examples as a roster — ids, ordering and the solve each one is meant to have.

#[test]
fn the_roster_is_the_four_bundled_problems() {
    let sources = crate::examples::sources();
    let ids: Vec<&str> = sources.iter().map(|source| source.id()).collect();
    assert_eq!(ids, vec!["two-room-corridor", "wall-roof-facade-strip", "hex-ring", "terrain-ring"]);
    assert_eq!(crate::examples::example_source_slice().len(), 4);
}

#[test]
fn every_example_keeps_its_collections_in_canonical_order() {
    for document in crate::examples::documents() {
        for ids in [
            document.slots.iter().map(|row| row.id.clone()).collect::<Vec<_>>(),
            document.edges.iter().map(|row| row.id.clone()).collect::<Vec<_>>(),
            document.tiles.iter().map(|row| row.id.clone()).collect::<Vec<_>>(),
            document.rules.iter().map(|row| row.id.clone()).collect::<Vec<_>>(),
        ] {
            let mut sorted = ids.clone();
            sorted.sort();
            assert_eq!(ids, sorted, "collections must stay in ascending id order");
        }
    }
}

#[test]
fn every_example_solves_without_contradiction() {
    for document in crate::examples::documents() {
        let commit = crate::host::inferences::solve_with_clock(&document, semio_framework_job::logical_now_us).expect("example solves");
        assert!(!commit.contradiction, "a bundled example must be satisfiable");
        assert_eq!(commit.assignments.len(), document.slots.len());
        for slot in &document.slots {
            let tile = commit.assignments.get(&slot.id).unwrap_or_else(|| panic!("slot {} is unassigned", slot.id));
            assert!(document.tiles.iter().any(|declared| &declared.id == tile), "slot {} has unknown tile {tile}", slot.id);
            if let Some(pin) = &slot.pinned_tile_id {
                assert_eq!(tile, pin, "slot {} lost its pin", slot.id);
            }
        }
        for edge in &document.edges {
            let left = &commit.assignments[&edge.from_slot_id];
            let right = &commit.assignments[&edge.to_slot_id];
            let applicable = document.rules.iter().filter(|rule| {
                let matches_pair = (&rule.tile_a_id == left && &rule.tile_b_id == right)
                    || (&rule.tile_a_id == right && &rule.tile_b_id == left);
                matches_pair && rule.relation.as_deref().is_none_or(|relation| relation == edge.relation.as_str())
            });
            let (allowed, denied) = applicable.fold((false, false), |(allowed, denied), rule| {
                (allowed || rule.allowed, denied || !rule.allowed)
            });
            assert!(allowed && !denied, "edge {} rejects {left}/{right} for {}", edge.id, edge.relation);
        }
    }
}
