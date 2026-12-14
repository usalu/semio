# World3D grid selection export

The removed `world3d_selection_json_with_hovered_ids` has no live definition and no callers in the scanned product roots other than the umbrella reexport. The actual existing `world3d_grid_selection_json` emits selection and multi-hover with `keyboardSelection: grid`; the Sourcing curation grid imports it from `semio_plugin`, but the umbrella did not expose it. Replace the stale reexport with this exact existing grid export. Ordinary selection and granularity APIs remain separate and do not add grid keyboard semantics.

Added a World3D owner test for multi-hover, absent hover group and ordinary/grid distinction. It was not compiled or run; the coordinator owns the scoped build. No production World3D implementation was changed.
