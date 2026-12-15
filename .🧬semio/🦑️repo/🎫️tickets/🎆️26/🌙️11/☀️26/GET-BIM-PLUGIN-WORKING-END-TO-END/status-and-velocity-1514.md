# 📍 BIM end-to-end: status and velocity report (2026-12-14 15:14)

## Progress
| Area | State |
|---|---|
| Playground serves BIM (`dev playground bim react prototype`, port 64494) | ✅ |
| Component rebuilt with the OrderedMap drop-panic fix (wasm `a3430619…`, receipt verdict `current`) | ✅ |
| Shell bundle (`windowUiHeadsV1` / `publishWindowBodiesV1` half-landed refactor completed) | ✅ page loads, no new esbuild errors |
| Acceptance: House, Office, all formats (old component `ce0a7d16`) | ✅ |
| Acceptance: edited Demo on the new component | ❌ first run: the edit-world canvas never appeared (180 s timeout, no browser error, no panic) after 34 min waiting for memory; rerunning with the machine idle |
| Native Rust tests (`semio_plugin` view-cache retirement, `semio-s-artifact-bim-model`) | ❌ blocked: Rust cache image below disk watermark, reclaim never started (6624 s spent waiting); disk freed now, rerun pending |

## Expected finish
- Edited-Demo rerun: about 10–20 min if the canvas issue was load-induced.
- If it reproduces, there is a real edit-world mount bug to diagnose: 1–3 h.
- Native tests: 30–90 min, because they need a full recompile (see the problems section).

## Problems found and fixed (this session)
1. State image undersized ("Actual persistent parent envelope required"): policy `needBytes`, then image recreated.
2. Peer truncated or overwrote the `tempfail` admission module (repo would not start): restored, then three-way merged.
3. Stale component served without the panic fix: launcher switched to `SEMIO_DEV_STALE_COMPONENT_POLICY=refuse`.
4. **Systemic:** cargo reused stale units across source snapshots, because checksum dep-info recorded absolute snapshot paths. Fixed by the new `🔀️snapshot-rebase` module, which has a schema, fixtures and 6 tests against real cargo.
5. `Emit.ephemeral_writes` feature was half-landed (E0026): completed.
6. Several reverted or half-landed peer edits fixed:
   - E0432 lanes, E0599 `decode_pack_from_source`, E0061 `new_paged`;
   - the `sceneOverlayLaneWire` export.
7. Typecheck tool: it now reports stale generated inputs and has a producer stall watchdog.
8. Shell refactor `WindowUiHeadV1` completed against the peer's spec test.
9. Rust cache image at 4.3 GiB free with reclaim stuck "about to start":
   - removed superseded component runs and pruned build units, so it is now 6.1 GiB free;
   - the prune also removed live build-script and library units, so the next build recompiles them.

## Resource use (honest)
- Machine: 10 cores, 16 GiB RAM. The playground plus a 193 MB wasm component plus Chromium leaves about 1 GB of admission headroom.
- The capacity gate serialises heavy jobs: typecheck waited 1.5 h and acceptance 34 min.
- More parallel agents would not have helped. They would have queued on the same memory gate and contended for the shared cargo lane.
- Fleet offload was unavailable:
  - this machine is retired from the replica, so remote machines see stale sources;
  - `SEMIO_FLEET_FETCH=off` was set to avoid stale artifacts.
- Large idle stretches were capacity or disk waits, not agent idleness.

## Anticipated risks
- Peers on g1-server keep reverting files while this machine is retired. The erasable-syntax sweep must be re-run after the retirement is lifted, which is not mine to do.
- The edit-world canvas timeout may be a real bug, not load.
- fseventsd runaway on g1-m15 still needs `sudo` (user action).

## Clean long-term solutions for development speed
1. **Disk reclaim must actually run.** "waiting for the disk reclaim (about to start)" for 1800 s with no reclaim is a deadlock. The waiter should *trigger* a GC over the lane: content-addressed units by last-use, superseded component runs, and old snapshots. It should not wait on one that never starts.
2. **Lane-aware unit GC.** Units should be keyed by a last-access ledger, so eviction never needs guesswork (my manual prune could not tell a stale duplicate from a build-script pair).
3. **Memory admission with preemption and priority.** An interactive acceptance run sat behind a speculative compile. Admission should rank by goal-critical priority, so heavy background jobs can be paused or cancelled.
4. **Atomic multi-file landing in the replica.** Half-landed refactors (an API user arrives before the API provider) caused most build breaks. Replica changes should land as a transaction per agent edit batch, or a staging check should block publishing a file whose imports do not resolve.
5. **Retirement must not strand a machine.** While retired, local fixes are invisible and remote reverts keep arriving. Retirement needs a clear owner, an automatic expiry, and a reconcile step.
6. **Smaller wasm components.** At 193 MB the BIM component dominates build, serve and memory cost. Splitting the artifact per format family (lazy-loaded plugins) would cut rebuilds and RAM.
7. **Wire `snapshot-rebase` into every cargo entry point** (exact-test runner and admission broker), so stale-unit reuse cannot recur.
8. **Fleet offload of Rust tests and typecheck.** Once the replica is consistent, run them on idle peers (`fleet_run_test_file`, `fleet_run_typecheck`) instead of the one 16 GiB laptop.
9. **Acceptance runner self-diagnosis.** On timeout it should dump a screenshot, the surface tree and the component log, so failures need no rerun.
