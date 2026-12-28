use super::frozen_axis::FrozenAxis;

#[test]
fn frozen_axis_projects_nonoverlapping_logical_ranges() {
    for line in include_str!("frozen-axis-fixtures.tsv").lines() {
        let fields: Vec<_> = line.split('\t').collect();
        let [name, total, frozen, offset, len, fixed_start, fixed_end, scroll_start, scroll_end] = fields.as_slice() else { panic!("axis fixture") };
        let number = |s: &str| s.parse::<usize>().unwrap();
        let projection = FrozenAxis::new(number(total), number(frozen), number(offset), number(len));
        assert_eq!(projection.fixed, number(fixed_start)..number(fixed_end), "{name}");
        assert_eq!(projection.scroll, number(scroll_start)..number(scroll_end), "{name}");
        let indices: Vec<_> = projection.indices().collect();
        assert!(indices.windows(2).all(|pair| pair[0] < pair[1]), "{name}");
        assert_eq!(projection.len(), indices.len(), "{name}");
    }
    let frozen_inputs = FrozenAxis::new(100, 1, 30, 2);
    assert_eq!(frozen_inputs.indices().collect::<Vec<_>>(), [0, 30, 31]);
    let clipped = FrozenAxis::new(10, 2, usize::MAX - 1, usize::MAX);
    assert_eq!(clipped.fixed, 0..2);
    assert_eq!(clipped.scroll, 10..10);
}
