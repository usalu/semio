use super::{PaneState, WorksheetPaneAttributes};
use super::frozen_grid::{FrozenGrid, frozen_grid};

#[test]
fn authored_frozen_panes_give_row_and_column_counts() {
    for line in include_str!("frozen-grid-fixture.tsv").lines() {
        let fields: Vec<_> = line.split('\t').collect();
        let [name, state, x, y, rows, columns, _xml] = fields.as_slice() else { panic!("pane fixture") };
        let state = match *state { "frozen" => PaneState::Frozen, "frozenSplit" => PaneState::FrozenSplit, "split" => PaneState::Split, _ => panic!("pane state") };
        let attr = |v| if v == "-" { None } else { Some(v) };
        let attributes = WorksheetPaneAttributes { x_split: attr(*x), y_split: attr(*y), top_left_cell: None, active_pane: None };
        let expected = if *rows == "-" { None } else { Some(FrozenGrid { rows: rows.parse().unwrap(), columns: columns.parse().unwrap() }) };
        assert_eq!(frozen_grid(state, attributes).unwrap(), expected, "{name}");
    }
    for invalid in ["1.5", "-1", "NaN", "INF", "1048577", "1e999", ""] {
        let attributes = WorksheetPaneAttributes { x_split: None, y_split: Some(invalid), top_left_cell: None, active_pane: None };
        assert!(frozen_grid(PaneState::Frozen, attributes).is_err(), "{invalid}");
    }
}
