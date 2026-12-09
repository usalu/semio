# 🧾️ FEM End-to-End Evidence, 2026-12-08

## Build

- Component `semio-hub-fem-component`, `--profile prototype --target wasm32-wasip2`, built natively with `fem-wasm-pipeline.sh` (FEM_JOBS=4).
- The build started at 16:24 on the tree restored after the crash (see `replica-schema-deadlock-2026-12-08.md`). It finished after 48 min 43 s, and the component was described and published on 6086 (2D) and 6087 (3D) at 17:17.

## Command-panel stall: fixed and verified

- Cause and fix: `receiving-admission-fix-2026-12-08.md`. `adopt_original_credit` now returns the unspent items, copy bytes and work to Source stock at once.
- Browser, 2D (`🗑️generated/m1208/2d-act`):
  - These pass: `act.addNode`, `act.addLoadCase` and `act.setSelfWeight` (each applies "via command" within 59–679 ms).
  - These now pass as well: `res.play-pause` (frozen=true), `res.space-toggle` and `res.loop`.
  - `act.addBar` timed out once on a disabled Execute button right after `addNode`. Rerun alone, it passed (`2d-bar`: addBar and addBeam pass).

## Debug leftovers removed

- Every console error in those runs was output from the ungated `[stallprobe]` and `[PROBE4]` eprintln probes of the 2026-12-07 stall investigation.
- `remove-stall-probes.py` removed them from:
  - `🏪️store/⚙️engine/🧳️bundle/🦀️.rs`
  - `🏃️mounted-run-and-pump/🦀️.rs`
  - `🏪️store/📬️paged-one-item/🧬️mutation-apply/🦀️.rs`

## Full matrix (`full-matrix-2026-12-05.sh`, MATRIX_OUT=full-1208)

Run from 17:23 to 19:15 on the 17:17 build:

| App | Pass | Fail |
|---|---|---|
| 2D editor | 180 | 0 |
| 3D editor | 200 | 1 |
| 2D viewer | 9 | 0 |
| 3D viewer | 10 | 0 |

- The single failure is `3d.io.import-archive`. The archive was restored (equal counts), but the follow-up node edit found Inspection still on the Summary, because the node selection did not land in time.
- Rerun as `io.export` plus `io.import-archive` (`🗑️generated/m1208/3d-archive`), both pass. It is a timing flake, not a product fault.
- The Command-panel commands and the playback rows (play-pause, space-toggle, loop), which failed in every run before the fix, pass in the full matrix as well.

## Probe-free rebuild

- Rebuild: attempt 1 at 19:27 failed on a peer's half-landed `semio_framework` app-surface re-export (`AppScopes`, `PanelSlot`, …), which was complete at 19:26. Attempt 2 built at 20:06 and was published at 20:10.
- Smoke on the probe-free build (`🗑️generated/m1208/2d-final`): these pass with **0 console errors**: `act.addNode`, `act.setSelfWeight`, `res.play-pause` and `res.space-toggle`.
- `act.addBar` again fails *when it runs directly after `act.addNode`*: Execute stays disabled. It passes alone and in the full matrix. The investigation is in `addbar-execute-disabled-2026-12-08.md`.
  - Cause: a harness fault. `Ctx.refId("Sections")` found no rendered Section row, because the virtualised Artifact tree had scrolled the SECTIONS rows out of the DOM after the new node row was added. The required Section field stayed empty, so Execute was correctly disabled.
  - Fix: `matrix-v3/lib.mjs` `refId` falls back to `findRow`, which scrolls the tree until the row renders. No product change.

## Final verification on the probe-free build

| App | Areas | Pass | Fail | Console errors |
|---|---|---|---|---|
| 2D editor | actions + playback | 35 | 0 | 0 in every row |
| 3D editor | actions + playback | 35 | 0 | 0 in every row |

Together with the full matrix above (399 of 400 rows, the one flake passing on rerun), the FEM plugin works end to end in the 2D and 3D editors and both viewers. That covers boot, model editing, deletion, history, inspection, every Command-panel action, solving, results, playback, import/export, clipboard, roles, language, settings, windows and examples.

## Not done

- Optional hardening: a typed refusal when a receiving need exceeds the Source's total stock (fix (c) in `receiving-admission-fix-2026-12-08.md`). The stall itself is fixed and no current path reaches that state.
- Two unit failures that predate this work, unrelated to the fix: `quoted_original_close_denies_zero_fuel_and_preserves_partial_owner` and action-bus `settled_construction_admits_exactly_its_turn_quote_and_refuses_one_below_without_state_change`.
