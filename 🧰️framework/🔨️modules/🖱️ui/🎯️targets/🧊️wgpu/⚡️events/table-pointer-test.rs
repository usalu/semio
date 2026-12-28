use super::table_pointer::{column_at, pick_rectangle};

#[test]
fn sticky_columns_do_not_move_with_the_scrolling_content() {
    assert_eq!(column_at(1., 600., f32::NAN, 1, 192., false), None);
    assert_eq!(column_at(1., 600., 0., 1, f32::NAN, true), None);
    assert_eq!(column_at(12., 600., 384., 1, 192., false), Some(0));
    assert_eq!(column_at(192., 600., 384., 1, 192., false), Some(3));
    assert_eq!(column_at(599., 600., 384., 1, 192., true), Some(0));
    assert_eq!(column_at(0., 600., 384., 1, 192., true), Some(5));
    assert_eq!(column_at(600., 600., 0., 1, 192., false), None);
}

#[test]
fn dragging_backward_preserves_row_order_and_excludes_other_cells() {
    let cells = [((0, 0), "outside"), ((1, 1), "B2"), ((1, 2), "C2"), ((2, 1), "B3"), ((2, 2), "C3")];
    assert_eq!(pick_rectangle((2, 2), (1, 1), cells), ["B2", "C2", "B3", "C3"]);
}
