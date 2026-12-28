use super::{FrozenAxis, indexed_cells::indexed_cells};
#[test]
fn indexed_cells_bind_every_value_to_one_logical_column() {
    for line in include_str!("indexed-cells.tsv").lines() {
        let fields: Vec<_> = line.split('\t').collect();
        let [id, fixed, offset, length, values, ids, expected] = fields.as_slice() else { panic!("indexed fixture") };
        let n = |value: &str| value.parse::<usize>().unwrap();
        let axis = FrozenAxis::new(100, n(fixed), n(offset), n(length));
        let cells = (0..n(values)).collect::<Vec<_>>();
        let result = indexed_cells(&axis, cells, Some(n(ids)), 32);
        if *expected == "-" { assert!(result.is_err(), "{id}"); }
        else {
            let expected: Vec<_> = expected.split(',').map(n).collect();
            let pairs = result.unwrap();
            assert_eq!(pairs.iter().map(|(column, _)| *column).collect::<Vec<_>>(), expected, "{id}");
            assert_eq!(pairs.iter().map(|(_, value)| *value).collect::<Vec<_>>(), (0..n(values)).collect::<Vec<_>>(), "{id}");
        }
    }
    let overlap = FrozenAxis { fixed: 0..2, scroll: 1..3 };
    assert!(indexed_cells(&overlap, [1, 2, 3, 4], None, 32).is_err());
    let axis = FrozenAxis::new(100, 1, 30, 2);
    assert!(indexed_cells(&axis, [1, 2, 3], None, 2).is_err());
    assert!(indexed_cells(&axis, [1, 2, 3], None, 3).is_ok());
}
