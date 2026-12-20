# Dashboard Fleet Origin Lookup

The Fleet pane resolves each visible worker’s origin on every paint, including when its text is cached. Each resolution previously scanned the snapshot row vector. The terminal now uses binary lookup over the snapshot’s existing order when it is sorted by origin. An unordered snapshot gets a sorted vector of row positions when received. The snapshot itself keeps its row order, and duplicate names still resolve to their first row. Replacing or clearing the snapshot replaces or drops the corresponding lookup order.

The neutral fixture covers sorted and unordered duplicates, missing names, empty snapshots, replacement, and clearing. SQLite independently matched 17 lookups across six snapshot updates in run `20261220T031433788Z-99005-55bf16`. Fixture-path and paint-route checks passed in `20261220T031433785Z-99004-och2as`, and scoped whitespace checks passed in `20261220T031433785Z-99006-7pgepn`.

The mounted native test is `semio-framework-repo-dashboard-terminal::fleet::observation_tests::fleet_row_lookup_keeps_the_first_exact_origin_across_snapshot_updates`. It remains unrun. No additional compiler, installer, or Dashboard was started. Live redraw time and RSS were not measured.
