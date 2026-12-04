# XLSX Array Cache Reconstruction Audit

The live cold array cache path calls `set_cell_plan_inner(..., true, true)` for each already-present member. The array anchor reconstruction preserves the existing formula attributes in `cell_value_nodes`, and the planner's attribute-removal branch is guarded by `!preserve_array`. This is source inspection of the original reported repair, not an execution of the full planner or editor.

The ticket-local [source-bound harness](audit-xlsx-array-cache-reconstruction.py) extracts the live reconstruction helpers and the actual planner condition, checks preservation of the array formula and range for four scalar cache types and two qualified-name forms, and asks OpenPyXL to read each generated cache and formula group. Its Python syntax and OpenPyXL 3.1.5 availability were verified. The managed execution was cancelled while waiting for memory admission; its Rust compilation and assertions have not run. Run it through `repo tools exec python -- <ticket>/audit-xlsx-array-cache-reconstruction.py` after capacity is available. The harness stubs namespace lookup and does not execute workbook mutation, undo, package export, or the browser journey.

## Focused retry

A 256 MiB repository capacity grant admitted the harness, but its Rust main initially returned `()` while the extracted production condition uses `?`. The harness now returns `Result<(), String>`. The corrected run is live as session 95302 and is waiting for capacity under swap pressure; there is no product verdict yet. The initial result and retry state are recorded in the ticket generated log.

## Durable retry

The previous session 95302 could not be polled and had no matching capacity reservation or harness process. Its terminal outcome was not retained. A fresh 256 MiB focused request is live as session 20069 with stdout and stderr captured in `🗑️generated/xlsx-array-cache-reconstruction-retry.log`. The durable retry was admitted. It compiled the extracted production helpers and condition, then passed all eight combinations of four cache types and two qualified-name forms against OpenPyXL. The success marker occurs after all eight workbook checks. The injected namespace lookup and current-source extraction scope described above still apply.
