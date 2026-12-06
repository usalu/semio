# XLSX Array Cache Reconstruction Audit

The live cold array cache path calls `set_cell_plan_inner(..., true, true)` for each already-present member. The array anchor reconstruction preserves the existing formula attributes in `cell_value_nodes`, and the planner's attribute-removal branch is guarded by `!preserve_array`. This is source inspection of the original reported repair, not an execution of the full planner or editor.

The ticket-local [source-bound harness](audit-xlsx-array-cache-reconstruction.py) extracts the live reconstruction helpers and the actual planner condition, checks preservation of the array formula and range for four scalar cache types and two qualified-name forms, and asks OpenPyXL to read each generated cache and formula group. Its Python syntax and OpenPyXL 3.1.5 availability were verified. The initial managed execution was cancelled while waiting for memory admission. A later durable retry passed as described below. The harness stubs namespace lookup and does not execute workbook mutation, undo, package export, or the browser journey.

## Focused retry

A 256 MiB repository capacity grant admitted the harness, but its Rust main initially returned `()` while the extracted production condition uses `?`. The harness now returns `Result<(), String>`. The corrected run was submitted as session 95302, but its terminal verdict was not retained. The initial result and retry state are recorded in the ticket generated log.

## Durable retry

The previous session 95302 could not be polled and had no matching capacity reservation or harness process. Its terminal outcome was not retained. A fresh 256 MiB focused request ran as session 20069 with stdout and stderr captured in `🗑️generated/xlsx-array-cache-reconstruction-retry.log`. The durable retry was admitted. It compiled the extracted production helpers and condition, then passed all eight combinations of four cache types and two qualified-name forms against OpenPyXL. The success marker occurs after all eight workbook checks. The injected namespace lookup and current-source extraction scope described above still apply.

## Source and integrated evidence review

On 2026-12-05, the retained retry log ended with its eight-case success marker. The live cell-nodes, inventory and canonical-edit source files and harness had modification times earlier than that log, but the original run did not record source digests, so timestamps alone do not authenticate the bytes executed. No new compiler was started.

The separate [current acceptance record](xlsx-current-acceptance.md) reports two native array mutation integration tests passed on sealed snapshot `39cffea91d7d`; a post-run comparison matched 733 common XLSX source files with the live tree at that earlier observation. It also reports all 21 selected Chromium journeys passed across original and targeted runs against one Office core, with both profile clipboard saves independently checked. Those historical observations do not establish that the current live source and fresh Office publication match that core. The fresh browser and mounted Store gates remain separate.
