# UI arena borrow at fixture close (editable XLSX grid)

## Root cause (production leak)
`tree_window_indexed_rows` (`semio-plugin-window-kits-rich`, `🔌️plugin/🪟️window-kits/🌳️tree/🦀️.rs`) dropped a built row without retirement when the window budget refused it (`cost > items`, or `try_child` refused). Editable rows carry one argument `UiValue::Map` per cell, so a dropped row leaked arena pages and collections for good (a browser memory leak too). Read-only rows hold no arena values, so viewer tests passed.

Measured with a temporary `[DEBUG]` dump at the registry close: `pages 1672/1792, collections 616/640, retirement queue empty, no pending handbacks`. That is 24 collections (3 rows of 8 cells) and 120 pages (5 entries each).

## Fix
Refused rows now go through `retire_unplaced(node)`, which runs the exact `BuiltTreeRetirement` loop. Another agent added the same function to the same file concurrently; I removed my duplicate and kept theirs. My temporary debug lines are removed.

PRODUCTION (guest) code changed: the wasm needs a rebuild.

## Results (repo cargo MCP, prototype, shared, parallelism 3, en)
- `test -p semio-s-artifact-stdio-xlsx-base --lib -- --nocapture --test-threads=1 neutral_sparse`: exit 0, 1 passed; the debug dump showed `pages 1792/1792, coll 640/640`.
- `test -p semio-s-artifact-stdio-xlsx-base -p semio-s-artifact-stdio-xlsx-strict --lib --no-fail-fast -- -q` (after removing the debug): exit 101.
  - base: 48 passed, 0 failed (includes `natural_file_route...`, `german_grid...`, `neutral_sparse...`).
  - strict: 23 passed, 1 failed, and `strict_grid_binds_blank_cell_creation_to_the_strict_controller` is among the passes.
  - The failure is `paged_natural_route_refuses_a_transitional_workbook_with_the_strict_gate_of_the_whole_buffer_decoder`: `controlled retirement abandoned before terminal-empty` (`framework-value-retirement/🎮️controlled`). It comes from the paged decoder's refusal path, not from the arena, and was already failing before this fix. The `[DEBUG] advance done`, `record_retained` and `close done` lines in its output are another agent's debugging.

## Not run
The transitional lib suite was not run.
