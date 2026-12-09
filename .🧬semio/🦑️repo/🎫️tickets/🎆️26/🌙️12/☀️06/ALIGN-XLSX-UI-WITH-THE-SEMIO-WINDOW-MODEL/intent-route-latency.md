# Intent route latency: a pressed control settles in about the palette's turns (2026-12-08)

## Cause

`advance_intents` (`🧰️framework/.../⚛️reactor/🔄️turn/📥️receiving/🦀️.rs`) called `RetainedIntents::step` exactly once per host turn. Every step (argument conversion, surface view capture, close) returns `Ok(false)` after one retained state change, so one press cost one host turn per step: 873 to 900 turns. The palette route (`exchange_generic` in command ingress) repeats its step in a loop while the step paid progress, produced nothing host-bound and `quiet_slice_open` holds.

## Fix

- `⏱️quiet-slice-turn/🦀️.rs`: `intent_step_repeats(progressed, output_collected, yielding, executing_us)`, true only while the last step moved fuel or retained stock, no intent output is waiting for the host and the quiet slice (8 ms) is open.
- `📥️receiving/🦀️.rs` `advance_intents`: loops `owner.step` while it answers `Ok(false)` and `intent_step_repeats` holds. Outputs are routed as before after the loop. Cancellation (`should_yield`, `is_cancelled` inside the step), progress accounting (every step still pays its own grant) and the retained-grant discipline are unchanged; a step that moves nothing, a yield, a collected output or the end of the slice ends the turn exactly like before.

## Suspect 1 (returned snapshot root held by the intent's surface view capture)

Not the case. `OriginalSurfaceViewCapture` pins only the registry's `ViewModel` (`cached_source`/`view_state`), not a document snapshot root. It takes the view out of the registry, clones it and restores it in its own close phases 3 (`read.close_step`), before `take_into` hands out the owned view, and the response source keeps a `ViewLease` copy only. After the fix a press settles in the palette's turn range with the typed operation reaching its publication stage, so no returned snapshot read is left unreclaimed by the capture. No change made for it.

## Tests

- Framework law (language-agnostic fixture): `⏱️quiet-slice-turn/🔣️.json` rows `intentRepeat`, law `a_retained_intent_step_repeats_only_while_it_progresses_quietly_inside_the_slice` in `⏱️quiet-slice-turn/🧪️tests/🦀️.rs` (run through `semio-plugin-reactor-turn-tests`).
- Harness law `a_pressed_navigator_control_settles_in_about_the_turns_of_the_palette_command` in `🧱️base/✏️editor/🧪️tests/🔬️shell-commands/🦀️.rs`: runs both routes on their own threads and asserts, for add, rename, move and remove, `press <= 2 * palette + 3`. Red before the fix: with the repeat predicate forced false it fails with `add-worksheet: the press took 873 turns against 13 from the palette` (palette 12 to 16 turns, press 873, 900, 873, 892, 878). Green with the fix.
- `worksheet_lifecycle_commands_from_the_palette_settle_under_the_interactive_grant`: tried without `#[ignore]`; still fails at `create-array-formula` (operation in `Worker`, reserved-job admission pending `rej=true refused_pending=true`, 256 turns), and its panic leaves the UI arena fixture borrowed which makes parallel tests in the binary fail. The reserve covers one receiving step, not the worker session admission; that needs its own reserve sizing. Left `#[ignore]` with the reason pointing at `add-sheet-stall.md` and this file.

## Results (exact)

- `xlsx-cargo.sh test -p semio-s-artifact-stdio-xlsx-base --test editor_laws shell_commands -- --skip interactive_grant`: `test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 41 filtered out; finished in 6.03s`
- Base lib: `test result: ok. 24 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.98s`
- Base `editor_laws`: `test result: ok. 43 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 27.59s`
- Strict lib: `test result: ok. 29 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 22.90s`
- Transitional lib: `test result: ok. 43 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 39.58s`
- `root-cargo.sh test -p semio-plugin-instance-typed-ops --lib`: `test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s`
- `root-cargo.sh test -p semio-plugin-reactor-turn --lib`: `test result: ok. 17 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s`
- `root-cargo.sh test -p semio-plugin-reactor-turn-tests` (quiet slice laws incl. the new one): `test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s`

The post-fix press turn counts were not printed; the law bounds them at 2x palette + 3 (at most 35 turns).

## Housekeeping

Deleted my logs under `🗑️generated` (the `journey`, `pane`, `ts` folders and `measure.log` there are not mine and were left). The live wasm pane was not rebuilt.
