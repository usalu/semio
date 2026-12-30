//! 🧪️ Unit tests of the EN 1996 handcrafted drawing; the oracles are the figures worked by hand in the comments.

use super::*;

fn column_of<'a>(diagram: &'a Diagram2d, en: &str) -> &'a [f64] {
    &diagram.table_twin.columns.iter().find(|column| column.header.en == en).unwrap_or_else(|| panic!("column {en}")).values
}

fn wall() -> (En1996Snapshot, usize) {
    let document = En1996Snapshot::opening_wall_example();
    (document, 0)
}

#[test]
fn the_elevation_lists_every_opening_with_its_sill_and_position() {
    let (mut document, at) = wall();
    let wall = &mut document.walls[at];
    wall.openings.truncate(1);
    wall.openings[0].width_m = 0.9;
    wall.openings[0].height_m = 2.1;
    wall.openings[0].sill_height_m = 0.0;
    wall.openings[0].position_m = 0.5;
    let diagram = wall_elevation(&document, &document.walls[at]);
    assert_eq!(column_of(&diagram, "Width"), [0.9]);
    assert_eq!(column_of(&diagram, "Height"), [2.1]);
    assert_eq!(column_of(&diagram, "Sill height"), [0.0]);
    assert_eq!(column_of(&diagram, "Position from the left edge"), [0.5]);
    assert!(diagram.series.iter().any(|series| series.id() == format!("opening-{}", document.walls[at].openings[0].id)));
    assert_eq!(diagram.id, elevation_id(&document.walls[at].id));
    assert!(diagram.description.en.contains("with 1 opening and") && diagram.description.de.contains("mit 1 Öffnung und"), "{:?}", diagram.description);
}

#[test]
fn the_held_edges_follow_the_number_of_supported_sides() {
    let (mut document, at) = wall();
    for (sides, expected) in [(2, (false, false)), (3, (true, false)), (4, (true, true))] {
        document.walls[at].support_sides = sides;
        assert_eq!(held_edges(&document.walls[at]), expected);
        let diagram = wall_elevation(&document, &document.walls[at]);
        assert_eq!(diagram.series.iter().any(|series| series.id() == "support-left"), expected.0);
        assert_eq!(diagram.series.iter().any(|series| series.id() == "support-right"), expected.1);
        assert!(diagram.series.iter().any(|series| series.id() == "support-base") && diagram.series.iter().any(|series| series.id() == "support-head"));
    }
}

#[test]
fn the_description_names_the_slenderness_h_over_t() {
    let (mut document, at) = wall();
    document.walls[at].height_m = 3.0;
    document.walls[at].thickness_m = 0.15;
    let diagram = wall_elevation(&document, &document.walls[at]);
    assert!(diagram.description.en.contains("h/t = 20.0"), "{}", diagram.description.en);
    assert!(diagram.description.de.contains("h/t = 20,0"), "{}", diagram.description.de);
    let note = diagram.annotations.iter().find(|note| note.id == "slenderness").expect("the slenderness is noted");
    assert_eq!((note.text.en.as_str(), note.text.de.as_str()), ("h/t = 20.0", "h/t = 20,0"));
}
