//! 🏟️ Dirty surfaces while the arena has no room.

use super::*;

fn starved() -> ArenaStarvedSurfaces {
    ArenaStarvedSurfaces { slots: [const { None }; DIRTY_RENDER_CAPACITY] }
}

fn occupied(table: &ArenaStarvedSurfaces) -> usize {
    table.slots.iter().flatten().count()
}

/// ⚖️ LAW: a surface that a retry leaves as short as before is forgotten, not re-dirtied for ever.
#[test]
fn a_starved_surface_whose_retry_gains_nothing_is_not_redirtied_again() {
    let mut table = starved();
    let mut dirty = DirtyPollOwners::new();
    table.note(1, "framework.panel.artifact", 5);
    assert_eq!(table.redirty(4, &mut dirty).unwrap(), 0, "the arena cannot price the missing rows yet");
    assert_eq!(table.redirty(10, &mut dirty).unwrap(), 1);
    assert_eq!(table.redirty(10, &mut dirty).unwrap(), 0, "a surface waiting for its retry is not re-dirtied");
    table.note(1, "framework.panel.artifact", 5);
    assert_eq!(occupied(&table), 0, "the retry gained no rows, so the surface is forgotten");
    assert_eq!(table.redirty(10, &mut dirty).unwrap(), 0);
    assert_eq!(dirty.surfaces.len(), 1);
}

/// ⚖️ A hidden surface cannot be re-dirtied when arena credit returns; another mounted surface remains eligible.
#[test]
fn hiding_a_starved_surface_forgets_only_its_retry() {
    let mut table = starved();
    let mut dirty = DirtyPollOwners::new();
    table.note(1, "1:left", 3);
    table.note(1, "1:right", 3);
    table.note(1, "1:left", 0);
    assert_eq!(table.redirty(3, &mut dirty).unwrap(), 1);
    assert_eq!(dirty.surfaces.iter().next().unwrap().1.as_ref(), "1:right");
}

/// ⚖️ LAW: a retry that gains rows is followed by another retry for the rest, and a complete render forgets the surface.
#[test]
fn a_starved_surface_whose_retry_gains_rows_is_retried_until_complete() {
    let mut table = starved();
    let mut dirty = DirtyPollOwners::new();
    table.note(1, "fem3d-model", 8);
    assert_eq!(table.redirty(8, &mut dirty).unwrap(), 1);
    table.note(1, "fem3d-model", 3);
    assert_eq!(occupied(&table), 1);
    assert_eq!(table.redirty(3, &mut dirty).unwrap(), 1);
    table.note(1, "fem3d-model", 0);
    assert_eq!(occupied(&table), 0);
    assert_eq!(dirty.surfaces.len(), 1, "one surface, queued once");
}
