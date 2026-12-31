# Shared window opening proportions

The native focus action opens a pane with the size assigned by the app's declared horizontal layout. Other panes keep their relative sizes. An unlisted pane takes an even share. React and WGPU now both give a reopened empty dock one full pane, with no empty neighbouring stack. The shared Flow fixture verifies a 70% main pane and 30% Preview when Preview opens beside the main pane.

The empty-dock case failed on the previous React implementation. All 32 tests in the canonical React focus-window suite passed after the repair. Extracted Rust and an independent SQLite calculation agreed on all six shared proportions. The native shell currently uses the operation for the primary dock. Supporting new panes inside a hosted native app remains open.

A saved layout with all-zero pane sizes now opens with finite equal shares. That case reproduced the previous NaN split. The canonical React suite then passed 33 cases, and the extracted native operation matched SQLite across all seven shared cases. Both authored Flow profiles were checked against the real Rust layout functions, and Chromium measured their panes. See [Flow authored layouts](flow-authored-layout-current.md).
