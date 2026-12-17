# Tick fix 2026-12-12 (profile fixes 3 and 4)

## Root-cause status
- Static trace: the only things that dispatch `flowEvalTick` after a settle are (1) a run Start under `owed || restart_owed` with no new debt (an unlatched window counts as owed), and (2) the job dispatching a window whose latch stays `unfinished` because ticks keep reporting `more` without moving anything. Not reproduced natively; confirm in the browser.
- The 16 ticks are about 2 windows (edit + generate, 64 B / 53 B args) x 8 waves, so a single window is already about 1 tick per wave.

## Changes (crate semio-s-artifact-procedural-3d-preview-eval, 3d `🧵️preview-eval`)
- New `⏱️hop-pacing/🦀️.rs`: `PreviewEvalPacer` (revision-keyed observation cache, stall gate), thread-local serialization ledger `preview_eval_serializations()`, census digest memo.
- `⏯️tool-run/🦀️.rs`: link gets `revision` (bumped by every `wake()`), `debt_epoch` (bumped by outside debt via `owe_debt`), `settled_epoch`, `invocation_waves`. Start is refused while the run settled under the current debt epoch. Job step reuses the observation when the revision is unchanged (no parse of status/eval) and settles a chain that repeats identical dispatches (windows + 2 slack), abandoning the latches.
- `⏱️tick-and-resolve/🦀️.rs`: `node_census_digest` memoized by status fingerprint, counts parses.
- `🪟️window-addressing/🦀️.rs`: `owe_attached_previews` records debt via `owe_debt`.
- Laws: `🧪️tests/🔬️unit/🦀️.rs` (+ fixture `🧪️tests/🧫️fixtures/⏱️hop-pacing.json`): settled run owes no restart, ticks per hop <= 2, stalled chain settles, unchanged revision serializes nothing.

## Fix 4 (added)
- `preview_tessellate_invocations` reads the evaluation through `memoized_evaluation` (parse once per distinct `eval_json`).
- `PreviewEvalRunLink::note_tick_done` / `admits_repeat_tick`: the editor window work (`✏️editor/🛠️preview-and-flow-eval-window-command-work/🦀️.rs`) finishes a tick at an unchanged session revision (no gumball or provisional overlay) without building a host or parsing; cancellation forgets ticks. `chain_ui_scope` made `pub` in `🎮️commands/⏱️flow-eval-tick`.
- Counters `preview_eval_host_rebuilds()` and `preview_eval_serializations()`.

## Verification
- Crate lib tests: 11 passed, 0 failed (`test7.log`), including the 5 new laws. Editor crate `cargo check`: exit 0.
- The laws were never run red before the change.

## Not done
- A tick at a CHANGED revision still rebuilds the host (`host_with_session` clones the snapshot); no warm host.
- The repeat-tick law covers the link and memo, not the editor step itself (compiled, not exercised).
- Fix 3 root cause not reproduced; restart guard and stall gate are defensive.
- No per-tick time measured; wasm rebuild not run; viewer surface (`👁️viewer/🌐️flow-eval-chain...`) untouched.
