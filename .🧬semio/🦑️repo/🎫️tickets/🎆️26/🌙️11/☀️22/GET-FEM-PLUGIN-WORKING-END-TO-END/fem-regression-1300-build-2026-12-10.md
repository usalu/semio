# FEM regression of the 13:00 wasm (browser-small, built 12:09-12:53): diagnosis (2026-12-10)

## Verdict
Two separate causes. The 2D boot hang was transient and is gone. The 3D/2D edit failure is in the wasm content (Rust), not in TypeScript.

## 1. 2D boot hang: transient TS 500 (no fix needed)
- `h1210f/2d/boot-hang-console.txt`: document 12:01Z, `Failed to load resource: 500`, then `pageerror Failed to fetch dynamically imported module .../renderer/engine/targets/react/packages/typescript/.tsx` (the shell's dynamic import of the React renderer). A peer was editing that TS at that moment; the page never retried, so body len=0.
- Now: the same URL returns 200; `fem-regr-probe.mjs http://127.0.0.1:6086` boots (no pageerror, no 4xx/5xx) and `run.mjs 2d --only hist.undo-key` boots in 35.6 s (calibration ok, 1492 lines). So (b) TS is ruled out for the hang.

## 2. addNode / removeSelection have no effect: Rust, the inline `BoundedOneShot` route
Reproduced headless on 3D (3 runs) and 2D (1 run) with the served wasm: `fem-regr-3d.mjs` (ticket `matrix-v3/`), output `🗑️generated/h1210g/probe/all.txt`.
- Worker console right after `typed-operation continuation units=1 ... gate=none`:
  `error [actor] original-turn.semantic module.vcs: native encoding refused: original work requires its original caller loan`
  then `warning input addNode refused: dispatch-failed ... original-turn.native-return-refused ...` and every later poll is `actor-poll.terminal` (the instance is terminal, hence nothing else works, e.g. `noteShellCommand` refused).
- The message is `OriginalWorkAction::prepare` with `recipient == None` (`framework/modules/value/control/contract/work-action/operation/rs:155`): a dispatch/authoring call ran in a turn that did not hold the original caller loan (the lender installed by `EntityIdentityAuthority::with_work_lender`, see `store-tests-05-caller-loan.md`).
- Which verbs fail matches the one-shot list exactly: `addNode`, `removeSelection` (and `patchNode`, `addBar`, ... all in `FEM3D_ONE_SHOT_TOOL_IDS`) fail; gumball translate/rotate/scale, selection, camera (not one-shot) pass in h1210f.
- The wasm contains the half-landed inline route: it has the strings `bounded one-shot command requires its original retained metadata`, `bounded one-shot frontier moved ...`, `... which only the stepped worker route lands`; it does not contain the `RLPLAIN` probe nor the retirement leaf assert (those landed or changed after the compile).
- Source of the route (all written 12:21-12:46, after the 12:09 start of the build):
  - `framework/products/os/modules/plugin/instance/dispatch/staging/typed-command/rs` (12:36) `run_bounded_one_shot` + `capture_window_config_authority`
  - `plugin/command/admission/rs` (12:34) `PendingBoundedEmission`
  - `plugin/instance/typed-operations/staging/publication/inline-interaction-and-latest-wins/rs` (12:36) consumes `pending.bounded` and mounts a direct emission with `identity: None`, published through `publish_original_emission_run(identity)` (stall-witness-and-unit-advance/rs:119) when `borrows_original_emission_authority()`
  - declarations: `fem/artifacts/3d/.../retained-commands/rs` (12:46, `FEM3D_ONE_SHOT_TOOL_IDS`) and `fem/artifacts/2d/.../retained-command-contracts-and-work/rs` (12:46)
  - plus `store/engine/bundle/rs` (12:30, batched digest/item-close) and `value/retirement/rs` (12:22, pair cores) in the same build.
- The native laws of those peers pass (`command_cost`, `original-batch-abort`), because `measure_command` drives `Fem3dApp` directly, not the real reactor turn with the shard's original caller; the module boundary (`native-return`, "module.vcs") only exists in the wasm host. This is why the failure shows only in the browser.

## What I could not decide (no wasm build allowed)
Whether the failing authoring is (i) the inline route's direct-emission publication running in a continuation unit whose `identity` carries no lender in the real host, or (ii) a mixed-state build (framework plugin compiled before 12:36 vs fem3d declaring one-shot after 12:46; the strings prove the 12:36 plugin is in, the fem3d declaration list at 12:46 may or may not be). The tree has had no edit of those files since 12:46, only peers' unrelated edits (retirement 14:09 incl. a debug `eprintln!("RLPLAIN ...")//RLPROBE` in `Deferred::cold`, `poll-kernel-turn` still being edited).

## Needed before the next wasm rebuild
1. The inline-execution peer must make `run_bounded_one_shot` + direct emission publication run under the original caller loan in the real reactor turn (law: a native test through the reactor/`plugin_continue_typed_operations` with a lender-less identity must refuse, with the lender must commit addNode), OR drop `BoundedOneShot` from `FEM3D_ONE_SHOT_TOOL_IDS` / the 2D list until then (worker route is known good: wasm 03:31 passed all rows).
2. Remove the `RLPLAIN`/`//RLPROBE` `eprintln!` in `value/retirement/rs` `Deferred::cold`.
3. Rebuild only once nobody edits `plugin/`, `store/engine/bundle`, `value/retirement` (the 12:09-12:53 build overlapped edits of these crates).
4. After rebuild, acceptance: `run.mjs 3d --only hist.undo-key,del.key-canvas` and `run.mjs 2d --only hist.undo-key` (both fail now, `h1210g`).

Probes (inputs, kept): `fem-regr-probe.mjs`, `matrix-v3/fem-regr-3d.mjs`. Outputs: `🗑️generated/h1210g/` (delete when done).

NEEDS WASM REBUILD
