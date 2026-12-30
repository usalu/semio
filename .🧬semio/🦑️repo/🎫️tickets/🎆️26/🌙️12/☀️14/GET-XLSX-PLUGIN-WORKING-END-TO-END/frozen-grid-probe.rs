#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PaneState { Split, Frozen, FrozenSplit }
#[derive(Clone, Copy)]
struct WorksheetPaneAttributes<'a> { x_split: Option<&'a str>, y_split: Option<&'a str>, top_left_cell: Option<&'a str>, active_pane: Option<&'a str> }
#[path = "/Users/ueli/Documents/semio/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/💡️inferences/🧭️cell-address/🪟️sheet-pane/frozen-grid.rs"]
mod frozen_grid;
#[path = "/Users/ueli/Documents/semio/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/💡️inferences/🧭️cell-address/🪟️sheet-pane/frozen-grid-test.rs"]
mod tests;
