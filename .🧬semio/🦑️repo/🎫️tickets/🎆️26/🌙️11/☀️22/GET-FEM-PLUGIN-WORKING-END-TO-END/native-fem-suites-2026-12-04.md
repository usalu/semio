# Native FEM Rust Suites, 2026-12-04

## Method

Native cargo, no repo tooling. Script: `native-fem-suite-2026-12-04.sh <name> <dir> <lane> <cargo test args>`.
It sets `CARGO_TARGET_DIR` and `CARGO_BUILD_BUILD_DIR` to the same short lane `C:/t/<lane>`, `RUST_MIN_STACK=134217728`, `CARGO_INCREMENTAL=0`, TMP in `C:/t/femtmp`, and runs
`cargo test --config 'build.rustc="rustc"' --config 'build.rustc-wrapper=""' --offline --locked -j 4 --no-fail-fast ...`.
The S: drive could not be used: cargo fails there with `failed to lock file ... (os error 50)`, so the lanes are `C:\t\fn2`, `fn3`, `fns`, `fnb`. `C:\t\wd` and `C:\t\wdb` were not touched.
Raw logs: `🗑️generated/native-2026-12-04/` (`aborted/` holds the runs that died on environment or peer mixed-revision causes).

## Results (current source)

| Package | Result |
| --- | --- |
| `semio-s-fem-sqlite` (workspace root) | 7 passed, 0 failed |
| `semio-s-artifact-fem-2d` (lib) | 8 passed, 0 failed (includes independent Bun SQLite and scikit-fem/SciPy oracle runs) |
| `semio-s-artifact-fem-2d-engine` | 25 passed, 0 failed |
| `semio-s-artifact-fem-2d-editor-session` | 34 passed, 0 failed (baseline 21) |
| `semio-s-artifact-fem-3d` (lib) | 10 passed, 0 failed |
| `semio-s-artifact-fem-3d-engine` | 25 passed, 0 failed |
| `semio-s-artifact-fem-3d-editor-session` | 33 passed, 0 failed (baseline 3) |

Doc-tests: 0 tests in every package.

## Not verified (blocked)

- 2D and 3D editor integration tests (`semio-s-artifact-fem-{2d,3d}-editor --tests`, includes the 2D inspection suite) and the mutation bridge build (`🏭️bridge --bins`).
- Blocker is outside FEM: a peer is mid-rewrite of `semio-plugin-reactor-extension-ingress`
  (`🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🔄️turn/🔌️extension-invocation-and-command-ingress`).
  Its `🦀️.rs` (last written 00:50, unchanged for 20+ minutes) references `semio_plugin_runtime_ops`, `semio_plugin_ownership`, a `store` crate alias and `reactor_close_fault` that its `Cargo.toml`/imports do not declare (29 errors).
  Completing it means guessing the peer's intended design, so it was left alone. Rerun the two editor suites and the bridge once it lands.

## Failures and causes

Environment or concurrent peer edits, not FEM source bugs:
- os error 50 on S: (no file locking), see Method.
- Corrupt dependency metadata (`E0786`) after the session restart killed rustc mid-write: lanes wiped and rebuilt.
- Mixed revisions from peers: `plugin-instance-app` close-maintenance import (resolved by the peer), `Cargo.lock` stale after manifest edits (refreshed with `cargo metadata --offline`, including once over an `os error 1224` mapped-lockfile race).

Real source breaks fixed (framework, blocked every FEM build):
1. `pack-json` split: `🧰️framework/🔨️modules/🎒️pack/🔤️json/🦀️.rs` re-exports `semio_framework_pack_json_core::*` but `📦️packages/🦀️rust/Cargo.toml` lacked the dependency. Added `semio-framework-pack-json-core`; the peer landed the same line meanwhile, one entry remains.
2. `RetainedCloneSourceAdmissionBirth` was not re-exported, so `semio-framework-value-snapshot-read` failed. Added it to the export lists of
   - `🧰️framework/🔨️modules/🌱️value/🧬️retained-clone/🔗️source/📦️packages/🦀️rust/🦀️.rs` (line 11), and
   - `🧰️framework/🔨️modules/🌱️value/🧬️retained-clone/🧬️contract/🦀️.rs` (line 4).

## Files changed

- `🧰️framework/🔨️modules/🌱️value/🧬️retained-clone/🔗️source/📦️packages/🦀️rust/🦀️.rs`
- `🧰️framework/🔨️modules/🌱️value/🧬️retained-clone/🧬️contract/🦀️.rs`
- `🧰️framework/🔨️modules/🎒️pack/🔤️json/📦️packages/🦀️rust/Cargo.toml` (superseded by the peer's identical edit)
- Lock refreshes via `cargo metadata --offline`: `✏️s/🔌️plugins/🏗️fem/Cargo.lock`, `🗿️artifacts/◻️2d/Cargo.lock`, `🗿️artifacts/🧊️3d/Cargo.lock`, `🏭️bridge/Cargo.lock` (added `pack-json-member-index`, `plugin-decl-child-row`, `pack-json-core` edges).
- Ticket: `native-fem-suite-2026-12-04.sh`, this report.

## Run 2026-12-05: editor test targets and the bridge build

Scripts: `native-fem-suite-2026-12-05.sh` (same lanes and flags as 2026-12-04, `CMD=build` for the bridge), `native-fem-direct-2026-12-05.sh` and `native-fem-each-2026-12-05.sh` (run the built test executables directly: all tests of an executable on 4 threads, or every test alone in its own process with a 60 s cap, 4 workers).
Raw logs: `🗑️generated/native-2026-12-05/` (`first/`, `second/` cargo runs before the fixes, `direct*/`, `each/{2d,3d}.txt` = per-test verdict of the final build).
Lanes `C:\t\fn2`, `fn3`, `fnb`; `Cargo.lock` of 2d, 3d and bridge refreshed with `cargo metadata --offline` (the ingress crate edge).

### Bridge

`semio-fem-mutation-bridge` (`✏️s/🔌️plugins/🏗️fem/🏭️bridge`, `cargo build --bins`): builds, exit 0 (lane fnb).

### Editor targets, final per-test verdicts (each test alone, 60 s cap)

| Target | Pass | Fail | Hang (cap) |
| --- | --- | --- | --- |
| `semio-s-artifact-fem-2d-editor` lib | 26 | 0 | 0 |
| 2d `editor_boot` | 7 | 0 | 0 |
| 2d `editor_live_cleanup` | 2 | 1 | 0 |
| 2d `editor_app` + `editor_app_2` (incl. inspection suite) | 183 | 13 | 20 |
| `semio-s-artifact-fem-3d-editor` lib | 11 | 0 | 0 |
| 3d `statik_pane_smoke` | 3 | 0 | 0 |
| 3d `editor_live_cleanup` | 4 | 1 | 0 |
| 3d `editor_app` + `editor_app_2` | 185 | 13 | 15 |

(`context::quick::*` is compiled into both app executables, so it is counted twice per dimension.) Before the fixes below, 2D and 3D `editor_app` had 37 failing tests and the 2D boot test failed; the first cargo run had every set-active-example test failing and the rest of the suite stalling behind them.
The 2D inspection suite (`inspection_panel::*`, baseline 16) passes in both dimensions when run alone; it only stalls in-suite when hung tests occupy all test threads.

### Fixes (all test-side; each was a stale test against current framework behavior)

1. `Effect::LoadDocument` is now rewritten to `Effect::LoadOperationDocument` by the typed-operation publication (`🧰️framework/.../🧵️instance/🧾️typed-operations/.../📬️typed-operation-unit/🦀️.rs:531`); the framework fixtures already accept both, the FEM test hosts matched only the old variant, so no example was ever loaded (set-active-example, "empty/demo example must load", exact-window ownership law). Fixed in:
   - 2D `🧪️tests/🧰️context/🦀️.rs`, `🧪️tests/🌱️boot/🦀️.rs`, `🧪️tests/🪟️window-config-ownership/🦀️.rs`
   - 3D `🧪️tests/🔬️app/🦀️.rs`, `🧪️tests/🔬️app-2/🦀️.rs`, `🧪️tests/🪟️window-config-ownership/🦀️.rs`
   (all under `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/{◻️2d,🧊️3d}/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/`).
2. 2D tests dispatched typed commands as string actions (`dispatch_editor_action("addBar", ...)`); app commands are not registry actions any more (`interactive-job.unknown-key`). Converted to typed `Fem2dCommand` dispatch in `🎮️commands/⚪️add-node/🧪️tests/🔬️unit/🦀️.rs`, `🎮️commands/📍️add-nodal-load/🧪️tests/🔬️unit/🦀️.rs` and the inspector edit in `🧪️tests/🌱️boot/🦀️.rs` (mirrors the 3D tests).
3. `🧪️tests/🔬️unit/🦀️.rs` (2D) `every_command()` named ids the demo lacks (`rod`, `ipe300`, `e1`); the handlers now refuse unknown references. Now `chs76` and `e3`.
4. 2D and 3D `set_active_example_options_equal_the_combobox_options`: `setActiveExample` lives in `definition.commands`, not `.actions` (2D). 2D `the_declared_example_option_is_the_bundled_example_id_2d` now expects the two select options (empty example, demo).
5. Artifact tree panel no longer holds the analysis settings row (the existing English assertion says so): the German law now asserts absence of "Anzahl Eigenformen" (2D and 3D `📌️panels/🗿️artifact/🧪️tests/🔬️unit/🦀️.rs`) and the 3D icon law needs 9 registered icons instead of 10.
6. 3D `add_support_without_a_node_does_not_journal_a_phantom_edit` now asserts the coded refusal `fem3d.reference.node-unknown` through `dispatch_refused` (the command refuses instead of emitting a no-op).

### Remaining failures (not fixed): one shared cause, snapshot read retention, where a peer is mid-work

Evidence that a peer is editing exactly this: uncommitted `🧰️framework/🔨️modules/🌱️value/📸️snapshot/👁️read/🪜️staging/🦀️.rs` (+254 lines, 02:36) and `.../🧪️tests/handback.rs` (+297 lines, 02:51). Per the 15 minute rule I did not touch it.
- `sealed source requires original granted handback` (debug assertion in `♻️retirement/🔗️arc-custody/🔒️sealed/🦀️.rs:175`, a `SealedShared<PersistentList<FemNode>>` dropped as last owner while the history view closes): 2D `add_section_action_emits_op`, `set_self_weight_*` (2), `add_load_case_and_combination_emit_ops`, `undo_and_redo_of_a_cascading_delete...`, `remove_selection_*` (3); 3D `add_section_action_emits_op_3d`, `add_nodal_load::*` (4), `set_analysis_settings_partially_updates...`, `remove_selection_with_unknown_ids...`.
- `original snapshot issuer tickets must close before ...` / `original projection frame and answer must return before its inputs`: `context::quick::conflict_history_edits_end_to_end` (2d, 3d, in both exes), both `editor_live_cleanup::*_replacement_while_the_edit_operation_is_unsettled_reaches_ready`, 3D `remove_selection_mounted_publication_is_atomic...`.
- `declared_verbs::every_declared_fem{2,3}d_verb_acts_or_refuses_by_name` (terminal-empty witness never reached, owner `RetainedFields/history_view`) and `mounted_camera_and_interaction_presence_reach_peers_without_document_edits` (roster never observable): same retained history view.
- Hangs at the 60 s cap (busy spin, 4.6 s CPU per 5 s, so they are bounded loops that never settle, not blocked): 2D `context::quick::history_edits_end_to_end`, 15 `results_settle::*`, 3 `gumball::{a_browser_gumball_session_translate_undo..., a_streamed_translate_or_axis_scale_refreshes_the_tree...,the_model_window_paints_a_streamed_gumball_preview...}`; 3D `context::quick::history_edits_end_to_end`, 14 `results_window::*` solve-settle laws, 1 gumball preview. A panicking test in the same process leaves the next ones stuck, so a plain `cargo test` of `editor_app` does not finish; run with the skip list or per test (`native-fem-each-2026-12-05.sh`).
- Real candidate bug outside that cause: `patch_section::a_section_patch_the_diff_guard_rejects_commits_nothing_{2d,3d}`: a `patchSection area=0` is committed (history row applied, document changed) although `section_plausibility` (`🧬️schema/🛡️guards/🦀️.rs`) rejects it in `change-section`'s diff; the mounted commit path does not run the cold diff guard for this mutation. Not analysed further.

### Files changed in this run

- Tests listed above under `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/{◻️2d,🧊️3d}/...`.
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/{◻️2d,🧊️3d}/Cargo.lock`, `✏️s/🔌️plugins/🏗️fem/🏭️bridge/Cargo.lock` (refreshed).
- Ticket: `native-fem-suite-2026-12-05.sh`, `native-fem-direct-2026-12-05.sh`, `native-fem-each-2026-12-05.sh`, this section.
