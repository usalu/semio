use super::frozen_column_origin::fixed_child_shift;

#[test]
fn editable_cells_keep_their_insets_when_scrolled() {
    for row in include_str!("frozen-column-origin.tsv").lines() {
        let fields: Vec<_> = row.split('\t').collect();
        let number = |i: usize| fields[i].parse::<f32>().unwrap();
        let shift = fixed_child_shift(number(1), number(2), number(3), number(5), fields[8] == "true");
        assert_eq!(shift, number(9), "{}", fields[0]);
    }
    assert_eq!(fixed_child_shift(10., 600., 960., -140., false), 150.);
    assert_eq!(fixed_child_shift(10., 600., 960., -140., true), -210.);
    assert_eq!(fixed_child_shift(10., 600., 960., 10., false), 0.);
}
