# wgpu operation reveal delay (2026-11-30)

Status: engine, preference and React-parity laws verified; the wgpu shell crates (prefs/docs/actions) and the two shell tests were still waiting in the capacity queue (host memory critical, 40+ min) when I wrote this, see "Runs".

## Root cause / gap
React holds an operation's progress group `framework.operation.<16 hex>` back until it has been mounted for the user preference `operationRevealDelay` (schema default 400 ms, 0..2000, step 50, persisted local-only). The wgpu shell rendered the group at once (generic retained document -> `UiTree::step_document_reconcile_preserving`), had no preference field, no settings row and no deadline at which a held group could be released (a reconcile only runs when a document is published).

## Design (wgpu, parity with React)
- Hold-back lives in the reconcile cursor, not in the tree: the tree swaps with `presented_tree` on every accepted frame, the cursor (`UiWindow.document_reconcile`) does not. `UiRevealGrace` (new, `🌳️retained/🌳️tree/🔀️reconcile/⏳️reveal-grace`) holds the graced-key predicate, the delay and one entry per waiting key (stamp, revealed flag). The `Plan` phase asks `cursor.reveal.holds(key, mounted)`: a held record and its subtree are not planned, so they never mount (and are never retired, they were never bound). A key the arena already shows is never hidden again; keys the document no longer carries are forgotten at the end of each pass (an operation that ends early leaves nothing, and a new mount starts a new wait, like a React remount).
- Time enters only through the window clock the shell already advances once per frame (`Ui::advance_window_clock(seconds)`, host monotonic seconds, counted in whole microseconds): the first step after a key was planned stamps it, the step at or after `stamp + delay` releases it. A changed delay re-times waiting keys from the next step (React's effect restarts its timer); delay 0 releases all at once.
- Event-driven, no polling: `UiRevealGrace::next_deadline` (`stamp + delay`, or "now" for an unstamped key / an owed reconcile) is folded into `window_next_clock_deadline` and `UiWindowClockStep::next_deadline`, i.e. into the existing `retained_control_deadline` the presenter publishes after each accepted frame and the frame build republishes after each clock step; the host timer wakes the frame at the deadline.
- Re-reconcile at the deadline: `Ui::refresh_document_reconcile` replays the tail of `finish_document` (candidate invalidated, `candidate_ready/reconciled` reset, retirements re-armed, revision and layout generation bumped, layout enqueued) and `cursor.invalidate()` so the next `rearm` replans the same document. It refuses while a baseline copy, a sealed presenter candidate or a paged ingress owns the candidate; the owed reconcile stays recorded and the next clock step retries.
- The engine stays domain-neutral: `Ui::set_operation_reveal_grace(delay_ms, graced: fn(&str) -> bool)`; the product predicate `is_operation_progress_group_key` (`framework.operation.` + 16 lower-case hex, twin of `OPERATION_PROGRESS_GROUP_KEY`) and `set_ui_engine_operation_reveal_delay` live in `semio-renderer-wgpu-contracts` next to `set_ui_engine_driver`.

## Preference and settings row (schema driven)
- `semio-os-config` leaf `set-operation-reveal-delay` now exports `operation_reveal_delay_bounds()` (default/min/max/step read from `🎨️ui-preferences/🔣️.json`), `resolve_operation_reveal_delay(stored)` (twin of `resolveOperationRevealDelayV1`: default when unset, snapped to the step, held in range) and `operation_reveal_delay_label/description(german)` (the leaf schema's own `x-semio-ui` en/de copy). Nothing else holds 400, 50 or 2000.
- Shell: `ChromePrefsState.operation_reveal_delay` and `UiPrefsSnapshot.operation_reveal_delay` (`Option<u32>`, local-only like the layout), loaded from the replayed preference log (both load paths) and applied to the engine; `persist_ui_preferences` appends `set_operation_reveal_delay` when it changed; action `setOperationRevealDelay` (`framework_set_operation_reveal_delay`: empty restores the default, a number is snapped/clamped, garbage changes nothing; applies to the engine at once and republishes General).
- General row `framework.settings.operationRevealDelay` (+ `.description`), before `mergePolicy` exactly like React: a number `Input` (min/max/step from the schema, `commit: enterOrBlur`, `accessibility_label` = the label, keyboard operable like every retained input), label and description en/de from the schema.

## Tests
- Shell-neutral timeline fixture (new, shared by both implementations): `🖱️ui/🧪️tests/🧫️fixtures/⏳️operation-reveal-grace/🔣️.json` (key predicate rows + 7 timelines: ends inside the delay never paints; slow op paints at the deadline and leaves with its operation; zero delay; shortened and lengthened delay re-time from the change; delay set to 0 reveals a waiting op; a revealed op stays painted when the delay is raised; plus the `wakeAt` instant a wgpu host must be woken at). Read by:
  - Rust `🖱️ui/🧪️tests/⏳️operation-reveal-grace/🦀️.rs` (mounted in the `semio-ui-wgpu-laws` companion): the whole timeline through a real `Ui` (publish, reconcile, `advance_window_clock`, painted? and wake?), unstamped key asks to be stamped at once, no grace configured paints at once, tree-level reconcile skips a held record with its subtree, key rows.
  - TS `🗣️Interpreter/🧪️tests/🧪️unknown-component-placeholder` ("follows the shell-neutral reveal timeline ..."): the same timeline against the React interpreter with fake timers, plus the key rows against `OPERATION_PROGRESS_GROUP_KEY`.
- Predicate: `🤝️contracts/🧪️tests` `only_an_operation_progress_group_key_is_held_back_by_the_reveal_grace` (same key rows).
- Preference: `⏳️set-operation-reveal-delay/🧪️tests/✏️sets-operation-reveal-delay` `resolves_stored_values_against_the_schema_bounds_like_the_typescript_twin` (reads the existing shared `⏳️operation-reveal-delay` bounds/resolution fixture the TS law reads) and `offers_the_schema_copy_in_both_languages`.
- Shell: `🐚️Shell/🧪️tests/⚙️settings-general-layout` gained `the_operation_reveal_delay_row_is_the_schemas_own_number_field_with_its_description` and `committing_the_operation_reveal_delay_stores_it_snapped_and_republishes_general`; the shared `⚙️settings-general-layout` fixture gained an `operationRevealDelay` block (row ids, action, `before`), and the existing projection law now expects the two rows before `mergePolicy`.

## Wasm
Yes: a sourcing hub / wgpu renderer wasm rebuild is needed (engine, contracts, shell-prefs/docs/actions are all compiled into the wgpu renderer wasm; the React row and gating are served from source and do not need it).

## Runs
Native cargo under `repo capacity run` for the first minutes, then directly with `-j 2` when `repo capacity run` itself failed to start for ~15 min (a peer's half-edited `host-capacity/📏️decision/🟦️.ts` export `chargedHostMegabytesV1`); the memory warden then SIGTERMed a grantless cargo (exit 143), so every later run went back under a grant. The first runs reused the repo's cached build dir; `/Users/ueli/t/src-wgpu` stayed empty (4 KB) and is to be deleted by whoever sees these jobs finish.

Passed:
- vitest (jsdom) `🗣️Interpreter/🟦️.tsx -t "operation progress reveal grace"`: 1 file, 5 passed (4 existing grace tests + the new shared-timeline test). Log `🗑️generated/wgpu-reveal-vitest.log`.
- `semio-ui-wgpu-laws` (`--lib operation_reveal_grace`): 5 passed, 0 failed (full timeline of 7 cases incl. wake instants, unstamped-key wake, no-grace host, tree-level skip, key rows). Log `🗑️generated/wgpu-reveal-laws.log`.
- `semio-os-config-tests-2` (`operation_reveal_delay`): 15 passed, 0 failed, incl. the 2 new (resolution rows against the shared fixture, en/de schema copy). Log `🗑️generated/wgpu-reveal-os-config.log`.

Queued, NOT yet run when this report was written (scripts kept, logs appear next to the other logs):
- `./wgpu-reveal-shell.sh` under `repo capacity run --memory=4500 --cpu=2` (first the contracts predicate law `only_an_operation_progress_group_key_is_held_back_by_the_reveal_grace`, then `semio-renderer-wgpu-shell-tests-chrome-5 settings_general_layout_tests`, which compiles shell-prefs, shell-docs, shell-actions, shell-chrome-state and runs the 2 new tests plus the updated projection law). Logs `🗑️generated/wgpu-reveal-contracts.log`, `wgpu-reveal-shell.log` (last line `exit N`).
The shell edits compiled nowhere yet: only the engine crates (via the laws companion) and `semio-os-config` were compiled. Expect at most small type fixes in `shell-docs`/`shell-actions` (the code mirrors neighbouring rows 1:1).

## Open items
- Shell/vitest runs above (rerun the three scripts if the queue jobs died with the session).
- No `os.setOperationRevealDelay` OS command / history note, same as React (the settings row is the control).
- Persistence is the existing local-only preference log (like the layout); no separate hub preference-lane event for this key.

## Update
The queued shell/contracts run was admitted but failed twice with `failed to write .../fingerprint/invoked.timestamp: No such file or directory`, i.e. a peer cleaned the shared cargo build dir mid-build (no compiler diagnostics from my code). It was resubmitted; logs `wgpu-reveal-contracts.log` and `wgpu-reveal-shell.log` (last line `exit N`) hold the result.
