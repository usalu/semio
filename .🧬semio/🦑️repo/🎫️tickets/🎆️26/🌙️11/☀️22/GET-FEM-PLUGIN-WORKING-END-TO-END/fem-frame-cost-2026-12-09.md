# FEM playback frame cost, round 3 (2026-12-09)

Status: NOT DONE. The red law is written; no product change was made; nothing was measured. The cold native build of `semio-s-artifact-fem-2d-editor --test editor_app_2` never reached the test.

## Before numbers (carried over, not re-measured)
- About 220 KB of stock per frame (round 1 estimate), against the fixture's one lifetime stock (`🎟️caller.json`: capacity 268 MB, release 537 MB, copy 528 MB). The stock runs out near frame 1,200 (268 MB / 220 KB).
- Canonical publish rejected: `canonical original child receipt exceeds caller grant`, quote 5,112 B against 6,087 B spent (975 over), in `store/canonical-edit/source` `advance()`.
- After numbers: none.

## What ran
- `fc-run.sh` (this folder) is the private build script: `C:\t\fc`, `C:\t\fcb`, `C:\t\fctmp`, `-j 3`, wrapper overridden, new-layout off.
- The cold build compiled 367 crates in about 9 hours under a machine at 100% CPU with 13 other rustc processes. Pace fell to about 4 crates per 90 minutes inside the kernel and UI crates. I killed it by hand. `C:\t\fc` and `C:\t\fcb` still hold the finished crates, so a rerun resumes from them (delete them when done).

## Root-cause leads (static reading, unverified)
1. Quote overrun. In `advance_original` the branch order is traversal first, phase second. The previous round's "phase 4" print therefore most likely hit the Hash traversal branch (`phase` stays 4 for the whole hash pass), not the phase-4 seal-source admission. In that admission the receipt equals the quote by construction (both come from `ArtifactCanonicalEditSealCursor::source_constructor_demand`). Suspect the chained window: `advance_within(window(g, wide), ...)` spends up to a 16-page window of copy bytes, while the quote `d` comes from `o.next_demand()` for one narrow 256 B turn. Next step is to print `d`, `p` and the active traversal in `advance_original`, then make the quote come from `next_work_demand_for`/the window, so the quote covers what the publish needs. Do not pad it.
2. Stock per frame. The frame path is: tick command, `window_transient` mutation, one-item ephemeral publication (`WindowTransientOwnerRegistry::begin/advance`), retirement of the previous root. Capacity and release are charged on every frame and only `settle_original_birth` refunds released bytes. A retained frame buffer would have to overwrite the transient root in place or settle each birth against its release. The cost has to be measured per axis before choosing.
3. `OriginalFixtureScope::cx()` draws on one lifetime stock. The host issues a fresh event stock per event (`event_stock()`, `host_turn`). A per-frame refresh would hide product churn, so it is not an acceptable fix.

## Change made
Only a new law, so that the fix has a red test to turn green:
`✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🎮️commands/⏱️result-animation-tick/🧪️tests/🔬️unit/🦀️.rs`, in `mod long`:
- `tick_turns` settles one tick through `settle_registered_typed_operation_within` and answers (re-arms, turns).
- `playback_runs_forever_on_flat_stock_and_bounded_turns`: 10,000 frames; after the 1,000-frame warm mark, the remaining copy, capacity, release and item stock may drop by at most 64 KiB per axis by the last frame; no frame takes more turns than the worst warm frame; it prints `[stock] warm ... end ... turns cap ... worst ...` for measurement.
- It has not been compiled. The APIs it uses were checked by reading (`settle_registered_typed_operation_within`, `fixture_mounted_policy`, `OriginalFixtureCaller`, `StepContext::retained_grant`).

## Not done
- Quote fix, frame-buffer reuse, the 3D counterpart law (the 3D file has only `result_animation_frames_never_touch_the_window_config_ledger`, so a 3D long-run mirror is still to be written), test results.
- I did not touch framework code without a measurement: the tree is replicated live to 50+ machines, and an uncompiled edit to the store or plugin crates would break everyone's builds.

## Resume
1. `EXTRA="playback_runs_forever --nocapture" bash fc-run.sh 2d <name> test -p semio-s-artifact-fem-2d-editor --test editor_app_2` (reuses `C:\t\fc`). Run it when the machine is quiet.
2. Put `[DEBUG]` prints on `d` and `p` in `advance_original`, fix the quote, read the `[stock]` line, then reduce the per-frame capacity and release charge. Remove the prints.
3. Mirror the law in 3D.
