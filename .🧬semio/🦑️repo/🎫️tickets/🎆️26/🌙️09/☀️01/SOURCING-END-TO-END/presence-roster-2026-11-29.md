# Presence roster (2026-11-29): interim

## What the [DEBUG] runs showed
- Baseline (HEAD step with a local `NativeDecodeControl::new_retained`): the first roster fails with "native construction requires its original recipient". The decoder must come from the context's receiving scope.
- After routing `PeerRosterPublication::step` through `cx.with_native_receiving_work`: `original_receiving_outcome_exact` returned false at `OriginalReturnScopePlan::quote_with(..) == None` (label #5, never the earlier admission/table returns). Printed values: fresh grant items 1, existing credit 0, `loaned false`, quantum items 1.
- Cause: each maintenance unit is a one-item loan (`original_lifecycle_grant` min(1)), and a first scope claim needs about 10 items of headroom (`original_receiving_scope_headroom` = (10 items, 1770 B, 10 work)). The lent fixture context never runs the resident birth service (`admit_original_receiving_scope`), so no scope is held.
- With the scope held and stage 7 given the whole loan (unwrapped like stages 0/14/24), the scope funds. A presence-pack JSON decode then needs 317 items (266 KB copied) in ONE receiving frame, but the mounted policy `INTERACTIVE_COMPONENT` grants 64 items per turn. This is the real production blocker.

## Changes so far
- `peer/🦀️.rs`: `step` runs under `with_native_receiving_quoted_work`, posts the cx delta, releases the receiving frame after a pack decode, converts decode faults into `fail`.
- `🧵️instance/📥️staging/🪜️maintenance-ladder/🦀️.rs`: stage 7 joins stages 0/14/24 (receives the whole loan).
- test fixture `app_maintenance_turn` serves the resident receiving scope like a host turn.
- Current result: 71/73 (unchanged); the two peer tests still fail (item budget 64 < 317; close of the saturation test stalls at FinalBackings).

## Final state (not completed: 71/73)
- Re-run against the current tree (after the depth>=1 construction fix): identical; that fix was not the cause.
- With a temporary 4096-item test grant (reverted): both rosters publish; one pack decode costs 317 items. Then `peer_presence_capture...` stops at "old peer root reaches terminal-empty" (line 158, stage 5 drain, not analysed).
- `peer_roster_saturation...` passes its outcome assertions, then the fixture close stalls on rung FinalBackings (quote release 64, depth 1); `release_mounted_final_backing` is never reached for the stalled app (silent gate before it). Same stall before my changes, so likely independent; not root-caused.
- Files changed: `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/👥️peer/🦀️.rs`, `.../🧵️instance/📥️staging/🪜️maintenance-ladder/🦀️.rs`, `.../🧪️tests/🔬️plugin-runtime-plugin-builder-contract-foundation/👶️child-grant-and-maintenance-fixtures/🦀️.rs`. No [DEBUG] left from me (a peer's `l5d7` eprintln in `🏛️ownership/⚠️failure/🦀️.rs` remains).
- Ran (shared target, `repo capacity run`, scripts `presence3-run.sh`, `presence3-cap.sh`): `-p semio-plugin-tests-09-2` 71 pass / 2 fail. No new test added (nothing to assert until the roster publishes in the production budget). Sourcing presence tests not run: the windows presence folder is empty; the editor tests live in `🗿️artifacts/🗂️curation/.../✏️editor/👥️presence/🧪️tests` and package `semio-s-artifact-sourcing-curation-editor-tests` is not a workspace member name (find the real name).
- Wasm rebuild: yes, once fixed (framework change).

## Next steps
1. Decide the budget: raise `MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.maximum_items` (64) to >= ~512 (and the test `🔬️..-part-6-x` assertion), or make presence-pack decode resumable across turns.
2. Root-cause the FinalBackings close stall (test 2) and the stage-5 drain (test 1).
3. Add the two-peer terminal-outcome test (root length 2) beside `peer_presence_capture...`.
4. Live check via os-hub: sign in `user1@semio.dev` / `user2@semio.dev` through the shell hub form in two browser contexts, open the same space/artifact, confirm peer roster in both; needs the wasm rebuild and journey sign-in steps.
