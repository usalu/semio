use super::frozen_column_origin::fixed_child_shift;
#[test]
fn fixed_child_origins_follow_the_viewport_not_the_scroll() {
    for line in include_str!("frozen-column-origin.tsv").lines() {
        let fields: Vec<_> = line.split('\t').collect();
        let [id, frame, width, row, child, origin, index, track, rtl, expected] = fields.as_slice() else { panic!("origin fixture") };
        let n = |value: &str| value.parse::<f32>().unwrap();
        let actual = fixed_child_shift(n(frame), n(width), n(row), n(child), n(origin), index.parse().unwrap(), n(track), *rtl == "true");
        assert!((actual - n(expected)).abs() < 0.001, "{id}: {actual}");
    }
}
