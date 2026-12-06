ready to land: CS1b and FS2d (HOLD-PV3 removed from both, precheck OK for CS1b, FS2d, SP1a, CB1b, CB2b); risk: N5f conflicts with in-flight FO1e in `offload/🟦️.ts` (not caused by these stages, see below)

# RS65 (12/05 20:40): release of the CS1 and FS2c holds

Stages live in `/Users/ueli/semio-wave-sp/1205/RS65/{CS1b,FS2d}` (scratch, keep until landed).

## CS1 -> CS1b (after FS1,FS2a)
- The red test ("host disk recovery reclaims quiet same-volume snapshots", freedBytes 0 instead of 1) is **not caused by CS1**. It is green on live + CS1 (31/31) and on live + SI1g + CS1. It turns red as soon as **FS1b** (`1203/FS1/stage`, still in flight in B094316 since 09:43, pid 12097) is in the chain, with or without CS1: FS1b moves the snapshot base to the overlay volume (`~/.lv/o/<hash>/s`), a different device than the test's temp root, so `snapshotPruneBackingV1` sees another volume and frees nothing.
- Fix in CS1b (test only, CS1's intent untouched): the pressure path of that test is now the snapshot base (`pressure:{path:input.exists?base:...}`), so it names the volume of the base on any layout. Proven green with FS1b present and with live alone.
- CS1's code is unchanged (volumes statfs report, orphan prune and its byte count in the `land-overlays` writers).
- Chain bases: collector rebased on FS1's tree (hand-resolved docstring conflict, FS1 and CS1 both reworded it), cas tests on FS2a's tree. Hence `after FS1,FS2a`.

## FS2c -> FS2d (after FS2a,FS1,GVF1b,CS1b,N5f)
- `cas/🧹️collector/🟦️.ts`: base = CS1b tree. `collectCasV1` is now the telemetry wrapper (FS2c) around `collectMeasuredV1` (CS1b volume gain) around `collectOnceV1` (the unchanged body). Hand-merged; docstrings follow the layers.
- `remote-execution/🚀️offload/🟦️.ts`: base = N5f tree (chain base). The token merge syntax error is gone: hand-resolved, the memo check now reads `fleetStoreRefusalMemoV1` and returns through N5f's `leave(...)` with the typed cause marker.
- `land/📖️texts/🟦️.ts`: rebased on TG2b (in flight) tree, hand-merged next to TG2b's `landUnverifiedKeyV1` edit. `texts/🔣️.json`, `gates`, land tests keep GVF1b as base. `remote-cache/🖥️server/🟦️.ts` base refreshed to live.
- `cas/🧬️schema/🔣️.json`: base = CS1b tree.
- Titles: CS1b 194, FS2d 193 characters.

## Proof
- Boot overlay with ST1, `stage chain FS2d --queue (private copy with the new ids) --flight --keep-going`: 24 stages, 562 files differ from live, 48 merged three-way, passed in 661 s. Forced (stage wins) pairs: LR2a selection, LT2b catalog/door, FX18g baseline, GVF1b gates/schema, N5f offload, FS2d offload. Only the offload pair belongs to these stages; it is the N5f x FO1e conflict (below).
- `stage typecheck` over the 20 `.ts` files of both stages (273 files, 253 importers): 24 errors, none in CS1b files. Errors in FS2d's files or their tests are artifacts: `land/gates` `liveRed` (TG4 is not in GVF1b's chain, FX18g forced), offload tests `probeCacheHealthRetryingV1` and refusal-reason (FO1e's tests against the forced offload file). The `baseline`, `flow`, `unverified` errors are FX18g's forced hunks; 10 more are outside.
- Tests (direct bun, `--timeout 120000`, pinned python, nice 15, proof-slot), 14 files:
  - green on the chain overlay: capacity-cause, store-refusal, content-retry, refusal-reason, snapshot orphans, store-full, full-cause, sweep-telemetry, cas tests (all).
  - disk-recovery tests (31) and land-snapshots: green on a coherent clone (live + TG2b, FS1, FS2a, CS1b, N5f, GVF1b files, FS2d); on the chain overlay they cannot import because SR2j (in flight) removes `requireCurrentRepositoryCacheStoreSchemaV1` from the budget reservation while an importer in the chain still needs it (SR2j or its chain, not these stages).
  - red, not from these stages: `cas/watermark` lock test (red on live too); offload `timeouts` "stalled offer" (N5f's pre-submission deadline reports `pre-submission-deadline` before `offer preparation`; N5f x timeouts test, green on live); land tests "type error in the overlay" timed out at 180 s under load and "runs every file once" failed under load, both green on re-run on the chain overlay.
- Precheck (limit 300, real queue): `FS2d OK`, `CS1b OK`, `SP1a OK`, `CB1b OK`, `CB2b OK`, `N5f OK`.

## Queue write (one atomic write, 20:4x)
- `FS2c ... HOLD-PV3` -> `FS2d /Users/ueli/semio-wave-sp/1205/RS65/FS2d FS2a,FS1,GVF1b,CS1b,N5f`; `CS1 ... HOLD-PV3` -> `CS1b /Users/ueli/semio-wave-sp/1205/RS65/CS1b FS1,FS2a`; `after` rewritten in SP1a (FS2d) and CB1b (FS2d). Neither FS2c nor CS1 was in flight.

## Needs the coordinator
1. **N5f x FO1e (in flight in B194547)** conflict in `offload/🟦️.ts` (health probe lines: FO1e adds `probeCacheHealthRetryingV1`, N5f adds `leave`/`recordEndpointFailureV1`). Line merge refuses it, so once FO1e lands N5f is stale; so is FS2d (it stacks on N5f's tree). Restage N5f on FO1e's tree, then FS2d on that. My hand merge of FO1e + N5f + FS2c is in `/Users/ueli/semio-wave-sp/1205/RS65/m3/final2.ts`.
2. CB1b still waits for GVF1b, which waits for FX18g (RS67) and FX18; add TG4 to FX18g's `after` (PV3 hand-off).
3. FS1b (B094316) has been in flight for 11 h; while it is counted as running every chain includes its volume change.
4. Tests that call `snapshotBaseV1(root,...)` with the real home now write `~/.lv/o/<hash>` folders (FS1b); the orphan prune removes them.

## Cleanup
- Overlays `boot-RS65`, `st-FS2-379e36`, `~/.l/RS65` deleted. No live file edited. Live links inside overlays were only removed as links. Scratch: `/Users/ueli/semio-wave-sp/1205/RS65`.
