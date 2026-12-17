# Pump at rest and the two worker-continuation refusals (1213)

## A) Page pump

Root cause: the served bundle is stale, not the code. `.cache/b/p/m/browser/prototype/flow/🖥️host/🟨️.js` is dated Dec 11 and has no backoff. It is a build output of the `wasm` target of `semio-framework-os-flow-browser-package`, which lists `🌊️flow/🕸️wasm/🖥️host/🏃️runtime/🟨️.js` as an input. Neither the support rebuild nor the component rebuild restaged it.

Evidence from `g3d-pump-probe.ts` (headless Chromium, `page.route` swaps the host module, counts `flow_bridge_poll`):
- served copy: about 30,000 polls/s.
- source copy: about 30 polls/s at rest (150 per 5 s), with 21 to 29 requests held (attachSurface, synchronizeSnapshotJson, selection and status requests, queued behind a guest that withholds answers).
- Polls at rest deliver no messages (`msgs` 0) and report no step progress (`prog` 0), so nothing re-arms the pump. The backoff is correct.

Fix, an additional hardening in `🖥️host/🏃️runtime/🟨️.js`: a poll that returns no message but reports non-zero retained step progress (`flow_bridge_step_progress`) now counts as work, so cheap guest steps are never backed off. Idle is still "no message, no progress, cheap".
Test: `🧪️tests/🖥️host/🟨️.js` gained a bridge whose step progress is always 1: it must keep polling with zero delayed rounds. `repo test-file` on the file passed (exit 0).

Rebuild needed: yes. The flow-browser-package `wasm` target must be re-run (it restages `flow/🖥️host/🟨️.js` and `flow/🌐️browser/🟨️.js` under `.cache/b/p/m/browser/prototype/flow`); no Rust component rebuild is needed, but the staging runs with that target. Then restart or reload the served app.

## B) Refusals

Sources:
- `original page allocation attempt is occupied`: `🔨️modules/🌱️value/📋️list/🦀️.rs` (`reserve_page_using_for_limit`) when `RetainedAllocationEffect::actual()` is already set.
- `original geometry membership must finish before another baseline capture`: `🌊️flow/🖥️host/⏱️eval-session/🌡️baseline-tick-sync-and-eval-json/🦀️.rs` (`capture_baseline_from`, `baseline_geometry_pending`).
- The `undeclared refusal ...worker-continuation` wrapper is `worker_continuation_fault` (retained-command full-operation) printed by ShellHelpers; both are real failures, not refusals to declare.

Cause (A-error): one worker step = one effect = one allocation attempt. `MountedPreviewTick::step` ran `finish_preview_tick` (baseline capture; with a displaced previous baseline it admits into the session retirement and occupies the attempt) and then `finish_tick` on the same effect, whose `preview_tessellate_invocations` ran a loop of several geometry-retention steps on that effect too. The second allocation hit the occupied attempt. This happens only on converged ticks after the first (displaced baseline), i.e. after settle.
Cause (B-error): consequence of the first. The capture had set `baseline_geometry_pending`; the failed retention never cleared it, so the next capture was refused. The coordinator's cold-path fix (clear when no geometry port) does not cover the live path, where the brep geometry port is attached; there the flag is correctly cleared only by a finished retention. With the first error gone, retention completes and the flag clears.

Fix (I could not compile/run this, see below):
- `✏️s/.../🧵️preview-eval/🧊️preview-geometry/🦀️.rs`: `preview_tessellate_invocations` is now a loop over new `preview_tessellate_invocations_turn` with `PreviewRetentionTurn` (begun, pending handles read before pruning, last step progress). A turn does at most one retention step; `None` means "owes another step on a fresh effect". Removed the unused `retain_preview_meshes` loop.
- `.../⏱️tick-and-resolve/🦀️.rs`: `MountedPreviewTick` keeps a `FinishingTick` (more, issue, tessellated, invocations, retention). The capture turn now stores it and returns; the following worker steps run `finish_tick_turn` one retention step each and return the retention progress; `demands()` quotes the retention demand meanwhile; `close_step` drops it. Unmounted `finish_tick` keeps its loop (`begin_finish` + `finish_tick_turn`), behaviour unchanged there.
- Test: `a_mounted_tick_over_a_displaced_baseline_retains_geometry_on_its_own_turn` in `.../🧵️preview-eval/🧪️tests/🔬️unit/🦀️.rs` runs three consecutive mounted ticks on one session via `OriginalJobFixtureCaller` (the second and third displace a baseline) and asserts every turn succeeds and baseline/retention end terminal-empty.

## Verification status
- TS host test: passed. Rust: NOT verified. `repo capacity run --memory=2000 -- repo cargo ... test -p semio-s-artifact-procedural-3d-preview-eval --lib` failed four times with "No space left on device" (and finally exit 75, 5.2 GiB free of 8 GiB needed) even after `repo cache gc --area=rust --reclaim=8/20/30GiB`; other agents refill the disk faster than gc frees it. The red run (test before fix) was not obtained for the same reason. The change was reviewed by hand (field borrows, `PreviewEvaluationSource: Copy`) but is uncompiled. Rerun the command above once the disk has headroom; the whole crate chain must compile first.
- Whether the Rust fix needs a component rebuild: yes. It is in the generation3d preview-eval crate, so the procedural/generation3d component (and the chain: session, prepare, activate) must be rebuilt for the page errors to disappear.

## Files changed
- 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🕸️wasm/🖥️host/🏃️runtime/🟨️.js
- 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🕸️wasm/🧪️tests/🖥️host/🟨️.js
- ✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧵️preview-eval/🧊️preview-geometry/🦀️.rs
- ✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧵️preview-eval/⏱️tick-and-resolve/🦀️.rs
- ✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧵️preview-eval/🧪️tests/🔬️unit/🦀️.rs
- ticket: g3d-pump-probe.ts (new probe), this report
