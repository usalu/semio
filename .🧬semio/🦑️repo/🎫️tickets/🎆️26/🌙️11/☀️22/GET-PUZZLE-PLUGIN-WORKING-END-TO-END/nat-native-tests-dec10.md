# Puzzle Native Tests, 2026-12-10/11

## Setup
- Puzzle is four separate Cargo workspaces (2D, 3D, 5D, plugin root). `nat-run-all.sh` runs `nat-native-tests.sh` per workspace with `--manifest-path <ws>/Cargo.toml --workspace --no-fail-fast`. A peer later changed it to `NAT_JOBS=1` and a 6500 MB grant.
- Logs: `🗑️generated/nat-{2d,3d,5d,plugin}.log`, `nat-2d-r1.log` (2D run of 18:3x to 19:01).

## Results (last completed run per workspace)
| Workspace | Pass | Fail | Notes |
| --- | --- | --- | --- |
| 2D | not completed | n/a | The 19:01 run stopped at a compile error in `connect-handles-preparation` (lib test): `semio_framework_value_clone_source_testing` unresolved. A peer added the dev-dependency at 19:12 (that Cargo.toml). Unverified. A new 2D run started 01:00 and was compiling at last check. |
| 3D | 1183 | 2 | Failing tests listed below. |
| 5D | 905 | 1 | Failing test listed below. |
| Plugin root | not run | n/a | `--locked` refused because `Cargo.lock` needed an update. Now fixed. |

### 3D failures (`semio-s-artifact-puzzle-3d-editor`)
- `editor-budgets a_large_import_streams_in_funded_turns_and_equals_the_cold_decode`: worst turn 37 ms against an 8 ms ceiling over 4219 turns, on a host at load ~10 and swapping. Likely load-related, unverified (see `fix3d-import-dec10.md`).
- `editor-defects import_snapshot_of_a_distinct_two_object_json_...`: the test asserted a stale registration string. Fixed by a peer in the `relocate-clipboard-and-snapshot-defect-laws` test, not re-run.

### 5D failure (`semio-s-artifact-puzzle-5d-v1-unit-tests --lib`, 112 pass, 1 fail)
- `import_export_and_menus::the_largest_importable_example_imports_inside_the_step_budget_and_equals_the_cold_decode`.
- Measured: `bytes=205700 best=16.85s turns=11389 worst_turn=64.9ms`. Budgets: total 10 s, 4096 turns, 8 ms per turn.
- The turn count is deterministic, so it is a real budget miss and not only host load. Cause: `Puzzle5dImportSnapshotWork` (`✏️editor/🧵️retained/📥️import-snapshot-work/🦀️.rs`) uses `PUZZLE5D_IMPORT_PARSE_UNITS=128` and `PUZZLE5D_IMPORT_ROW_CHUNK=4`.
- Not fixed. The fix is to raise those chunk sizes until turns <= 4096, then measure the worst turn per stage (the 65 ms outlier is probably the Pack or Load stage, not parse).

## Fixes
- 3D editor `🦀️.rs` and 5D editor `🦀️.rs`: removed the stale `import_snapshot` imports (it is now a module).
- `🧩️puzzle/Cargo.lock`: refreshed by `cargo metadata --offline` under `repo capacity run`. `--locked` now passes.
- Not done: coordinator audit items 2 to 5 (no compiler errors showed up for them in the 3D or 5D runs, so 2 and 3 look fine). `//#region` markers appear in dozens of 3D files and were not removed.
