//! 🧪️ Unit tests of the EN 1995 handcrafted drawings; the oracles are the figures worked by hand in the comments.

use super::*;
use crate::model::En1995Snapshot;

fn showcase() -> En1995Snapshot {
    En1995Snapshot::full_showcase()
}

fn column_of<'a>(diagram: &'a Diagram2d, en: &str) -> &'a [f64] {
    &diagram.table_twin.columns.iter().find(|column| column.header.en == en).unwrap_or_else(|| panic!("column {en}")).values
}

#[test]
fn the_notch_elevation_reports_the_residual_depth_and_alpha() {
    let mut document = showcase();
    document.cutouts.clear();
    let member = &mut document.members[0];
    (member.h_m, member.notch_depth_m, member.bearing_length_m, member.notch_distance_m) = (0.4, 0.1, 0.1, 0.05);
    let diagram = notch_elevation(&document, &document.members[0]);
    assert_eq!(column_of(&diagram, "Residual depth h_ef"), [300.0]);
    assert_eq!(column_of(&diagram, "Notch reach from the support end"), [100.0]);
    assert_eq!(column_of(&diagram, "Ratio α = h_ef/h"), [0.75]);
    assert!(diagram.series.iter().any(|series| series.id() == "end-notch"));
    assert_eq!(diagram.id, notch_id(&document.members[0].id));
}

#[test]
fn a_member_without_a_notch_is_a_plain_rectangle() {
    let mut document = showcase();
    document.cutouts.clear();
    document.members[0].notch_depth_m = 0.0;
    let diagram = notch_elevation(&document, &document.members[0]);
    assert!(diagram.series.iter().all(|series| series.id() != "end-notch"));
    assert_eq!(column_of(&diagram, "Ratio α = h_ef/h"), [1.0]);
}

#[test]
fn the_regular_fastener_grid_follows_number_rows_and_distances() {
    let mut document = showcase();
    document.fasteners.clear();
    let connection = &mut document.connections[0];
    (connection.number, connection.rows, connection.spacing_m, connection.end_distance_m, connection.edge_distance_m) = (6, 2, 0.06, 0.07, 0.03);
    let diagram = fastener_plan(&document, &document.connections[0]);
    let near = |left: &[f64], right: &[f64]| left.len() == right.len() && left.iter().zip(right).all(|(a, b)| (a - b).abs() < 1e-9);
    assert!(near(column_of(&diagram, "Position along the grain x"), &[70.0, 130.0, 190.0, 70.0, 130.0, 190.0]));
    assert!(near(column_of(&diagram, "Position across the grain y"), &[30.0, 30.0, 30.0, 90.0, 90.0, 90.0]));
}

#[test]
fn explicit_positions_replace_the_regular_grid() {
    let document = showcase();
    let mut with_positions = document.clone();
    with_positions.fasteners[0].positions = vec![crate::model::FastenerPosition { id: "p1".into(), x_m: 0.1, y_m: 0.05 }];
    let diagram = fastener_plan(&with_positions, &with_positions.connections[0]);
    assert_eq!(column_of(&diagram, "Position along the grain x"), [100.0]);
    assert_eq!(column_of(&diagram, "Position across the grain y"), [50.0]);
}

#[test]
fn the_charred_section_shrinks_with_the_fire_duration_and_is_whole_at_zero() {
    let mut document = showcase();
    document.members[0].fire_duration_s = 0.0;
    let whole = char_section(&document, &document.members[0]).expect("catalogue row");
    assert_eq!(column_of(&whole, "Residual depth h_fi"), [document.members[0].h_m * 1000.0]);
    assert_eq!(column_of(&whole, "Char depth d_char"), [0.0]);
    document.members[0].fire_duration_s = 1800.0;
    let burnt = char_section(&document, &document.members[0]).expect("catalogue row");
    let d_char = column_of(&burnt, "Char depth d_char")[0];
    assert!((15.0..30.0).contains(&d_char), "30 min of softwood glulam chars 0.5 to 1 mm/min: {d_char}");
    assert!(column_of(&burnt, "Residual depth h_fi")[0] < 400.0 && column_of(&burnt, "Residual width b_fi")[0] < 200.0);
}
