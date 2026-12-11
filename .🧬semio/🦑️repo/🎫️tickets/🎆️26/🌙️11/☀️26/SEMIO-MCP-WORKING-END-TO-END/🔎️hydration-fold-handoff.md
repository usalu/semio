# 🔎️ Hydration fold handoff stall (note export, 118/120 HydrateParent) - 2026-12-10

Status: root cause NOT proven (no live run allowed); the silent exits are closed and made self-describing, one probable cause is changed, native tests pass. Needs the coordinator's rebuild + `flow-note-export-stall` re-probe.

## What the live state really says

- `fold_job completed=1` is the fold's pulse counter, not "job finished". Hydration `progress total=2` means the history is EMPTY (edits+transitions+conflicts = 0), so the fold has only a handful of awaits; `output_ready=false rejection_ready=false` = the fold output is not yet produced (or was already handed to `fold_output` and `fold_completed` is not yet set).
- `gate=none` is read by the host; `note_silent_gate` is a thread-local of the guest, so the host can never see a receiving gate. `last_wait` was only ever written by `fold_step_quote -> Ok(None)`. Every other silent exit left `last_wait=[]`: the fold output handoff quote `Wait`, the fold birth quote `Wait`, the phase-flip guard, the receiving scope `Ok(false)` (not admitted), and a native step whose `receive_construction_step_typed` / `with_effect` returned `None` (quote not admitted; `capture_original_fold` ignored `result: None`).
- Job level is sound: a new native test drives the real `HistoryFoldJob` with the exact hydration quote (1 item, `next_step_grant`, no slack) and it finishes for empty, 1-edit and 3-edit logs at every page size (ready after 0.08 s). So the stall is in the receiving/quote layer around it, not in the coroutine, the control queue or the cleanup.
- Side finding: with one retained item per receiving step a fold costs about 500 turns per edit (12 edits: 6698 turns). Not the stall, but a real load of a few hundred edits needs 10^5 turns; consider raising the per-step item grant later.

## Fix (files)

- `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧾️document/📜️history/💧️hydration/📥️fold/🦀️.rs`
  - Both fold receiving calls (birth and step/handoff) now use `with_native_receiving_exact` instead of `with_native_receiving_quoted`: the exact variant is the documented law for "caller's whole indivisible need": a held scope credit that cannot cover every axis tops up from fresh stock or waits, never serves a shrunken grant (whose native step then returns `None` silently). It also refuses typed when a quote exceeds the turn ceiling. Peers in `🔌️plugin/👷️job/🛬️receiving` and `child-operation-unit` already use it.
  - Every silent exit now fills `last_wait` (reported by the ladder via `hydration[... last_wait=[...]]`): handoff quote wait (need + context), birth quote wait, phase-flip guard, and `silent_turn_trace` for a scope not admitted / native step not run (names `silent_gate_text()` read inside the guest, the quote, the remaining grant, fuel, yield flag and the layer holding each axis). A successful turn clears it. So the next probe either completes or names the exact exit.
  - `context_trace` / `wait_trace` / `silent_turn_trace` helpers.

## Tests (native, all PASS)

- `semio-os-spr` integration test `tests/original_quote_fold.rs` + language-agnostic fixture `tests/fixtures/original-quote-fold.json` (logs x page sizes, idle-run limit): `an_exactly_quoted_fold_finishes_and_hands_over_its_output` PASS. Run: `$T/cargo-env.sh .../📡️spr/📦️packages/🦀️rust test --locked --test original_quote_fold`.
- `semio-framework-job-context` `receiving-floor.rs`: `an_exact_receiving_scope_over_a_held_scope_is_served_every_axis_it_quotes` PASS (quote items 1 / copy 4096 / capacity 8240 / release 4312 / depth 4, work 4097 over a held scope). The non-exact `quoted` variant also served the full quote in that rich-stock fixture, so the "shrunken grant" theory is plausible but NOT confirmed natively.
- `cargo check` of `semio-os-store-document` (lib): PASS (111 warnings, none new).
- NOT done: a native test of the full hydration Fold phase (needs a StepContext with an original decoder + Source loan; `💧️hydration/🧪️tests/🔬️unit/🦀️.rs` is still wired by no `[[test]]` and needs dev-deps `semio_os_store_testing_fixtures`); no third-party oracle (nothing equivalent exists for coroutine folds).

## Next

1. Rebuild note/gis/stdio-text/stdio components, re-run `SEMIO_LOAD_TRACE=1 python3 🐍️probe-flow.py 🧪️flow-note-export-stall.jsonl 900`.
2. If it still stalls, the INTERNAL fault now carries `last_wait=[native fold turn made no step: scope_admitted=.. ran=.. quote=.. gate=.. remaining=.. <axes>]` or `fold output handoff quote waits need=..`; the named axis/gate is the answer (likely a Source stock axis held by the decoder's scope, or the turn quantum).
