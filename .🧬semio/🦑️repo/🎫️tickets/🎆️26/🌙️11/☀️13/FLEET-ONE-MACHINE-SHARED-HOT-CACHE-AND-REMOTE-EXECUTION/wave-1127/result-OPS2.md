not ready: root cause found and measured, fix staged and queued (OPS2a at the front, OPS2b and the rebased OPS1a at the tail, precheck OK for all three), proofs still running (see Proof). No operational relief exists without freeing host disk or a cache-server restart: see Relief.

# OPS2: why the cache host refuses every write with 507 at "12.52 GiB free == reserve" (12/06)

## 1. Evidence: the reading is not stale, the formula clamps it

Nothing is cached. `measureCasPartitionV1` (cas/partition) calls statfs on every judgement (no memo, no file). The guard log shows the same numbers on every line because the inputs are constant, not because they are remembered.

Measured now (os.statvfs, 10:00 UTC):
- host data volume (holds `cas.dmg`): 926.35 GiB total, 46.98-48.06 GiB free
- CAS volume (the mounted image `/Users/ueli/.cache/semio/cas`): 104.31 GiB total, 102.79 GiB free
- image file `cas.dmg`: apparent 104.31 GiB, **allocated 103.13 GiB** (st_blocks) : the host already holds the whole image

The store root is mounted from its own volume image, so `casOwnedVolumePartitionV1` judges it as that volume with
`free = min(volume free, max(0, host free - outer reserve) + inner reserve)`.
- inner reserve (volume, role cache-host, 12 %): 104.31 x 0.12 = **12.517 GiB**
- outer reserve (host, 8 % of 926.35): **74.108 GiB**
- host free 46.98 < 74.108, so `max(0, ...)` = 0 and `free = inner reserve = 12.517 GiB` exactly.

That is the whole mystery:
- "12.52 GiB free" and "hard reserve 12.52 GiB" are the same number because `free` is *defined* as the reserve whenever the host is below its own reserve. It stays frozen while the host free moves between 47 and 48 GiB (any value below 74.1 gives the same 12.517), and it is frozen after you freed disk for the same reason: the freeing did not reach 74.1 GiB. Cargo prints the same figure because it calls the same function.
- cap in force = `min(proportional, store + free - reserve)` = `store` (floored to the 256 MiB step, at least `minimumCapBytes` 1 GiB). guard-collections.jsonl (last rows): `capBytes 1073741824, proportionalCapBytes 1342177280-1610612736, freeBytes 13439995084, reserveBytes 13439995084`. The proportional cap is also tiny, because `room = store + max(0, free - headroom)` = store.
- So the cache host with a 104 GiB image that is 99 percent free refuses every upload above 1 GiB total: 61 log windows since the first one at 08:08 UTC (host free fell below the outer reserve when the lands and builds filled the disk; OPS1 saw 93 GiB host free and a working 60 GiB cap).
- Wrong in the formula: it assumes a *sparse* image that grows the host on every written byte. This image is fully allocated (103.1 of 104.3 GiB, UDRW image never punches holes), so writing into the free bytes it already holds costs the host nothing, yet the formula forbids it.

No persisted free reading exists to refresh: `v1/census.json` and `v1/usage.json` hold store bytes only (0.98 GiB), checked.

The offload memo (`offload-store-full.json`, window `storeFullMemoMilliseconds` 30 s) is not stuck either: it lapses 30 s after the last refusal. It only looks permanent because ~11,000 refused writes a minute renew it. On the tip it also never clears early: a store that accepts writes again is not noticed until the window ends.

## 2. Relief now (no code): only two levers, no safe refresh trigger

- `repo cache cas status|adopt|gc` read the same statfs; none can change the formula. Nothing to refresh, so no command helps.
- Free host disk (no restart, effective on the next write, because it is re-read each time): the host must exceed its 74.1 GiB outer reserve. Every GiB freed above 74.1 GiB becomes one GiB of growth room for the store (host 100 GiB free gives about a 26 GiB cap above the store). Today it is 26 GiB short.
- Or a cache-server restart on the new code after OPS2a lands: **not done by me** (RC1d/RC1d2 queued; a restart starts with empty pins and a 503 storm). COORD decision: after OPS2a lands, restart the cache sidecar once, preferably after RC1d.

## 3. Fix (stages in /Users/ueli/semio-wave-sp/1206/OPS2/)

### OPS2a (queued first, 4 files, no dependency): count the bytes the host already holds for the image
- `casOwnedVolumePartitionV1(..., allocatedBytes)`: slack = max(0, allocated - (volume total - volume free)); `free = min(volume free, slack + max(0, host free - outer) + inner)`. The incident: slack 101.6 GiB, free = the volume's own 102.79 GiB, cap in force 64.25 GiB. Without an allocated image (sparse, or a port that cannot say) the old bound stands, so the host reserve still protects a real sparse growth.
- `measureCasPartitionV1` reads the image allocation with `stat` on every measurement through the new optional port `allocated` (real: `statSync(image).blocks*512`); free space is still re-read fresh at each decision.
- The reserve stays what it was (a function of the volume size only); it never tracks free bytes. What changes is that free no longer collapses onto it for a preallocated image.
- Tests (new dir `cas/🧪️tests/🏝️allocated`, so the existing owned-volume fixture is untouched): JSON fixture (`🔣️.json`, 7 rows + 5 cap rows) with the incident row "free 12.52 == reserve 12.52 -> cap 1 GiB" and the allocated counterpart "free 102.79, cap 64.25 GiB", an independent Python oracle (`🐍️.py`, run with `python3 -I`, computes free, reserve and the cap in force without using the TypeScript rule), a TS test comparing both with the frozen values, a test that every measurement re-reads statfs and the allocation (host 47 -> 300 -> 47 GiB moves free at once, 6 reads), and one that a missing allocation keeps the old bound.

### OPS2b (queued at the tail after OPS1a, 8 files): say it and stop remembering it
- 507 detail: when the volume's free bytes are bounded by the host (host free below the host reserve) the text adds `capRefusedHost` (en/de in the cas schema): "The host partition that holds the volume image has 46.98 GiB free, below its own reserve of 74.11 GiB, ...; free space on the host partition." So the next incident names the host instead of showing two equal numbers.
- Offload memo: `onWriteAccepted` on the content client (200 on a write) calls `clearFleetStoreRefusalV1`, which deletes the `store-full` memo only when it belongs to that endpoint and instance; the next file goes remote at once instead of waiting for the window. Tests (`store-recovery.test.ts`): clearing is per store; a real server that answers 507 then 200 lets the next session open; a second clear does not throw.

### OPS1a restaged (queued at the tail, precheck OK)
- Cause of the refusal: typecheck of `capacity-reason/🟦️.ts` (TS7053: `texts[reason]` indexed with `string`, because a JSON `enum` imports as `string[]`). Fixed with an explicit reason union and typed constants.
- It was also based on an older live `store` file; rebased with a three-way merge against the tip. Two changes of OPS1a became obsolete because a peer fixed the same thing in a different way (the `relieve()` queueing of a larger refused upload; the test helper `partitionBound`), so those hunks were dropped; the `guardedBytes` pin ceiling and the 507 cause counts stay. Moved to the tail, because at the front it conflicted with RC1a, FS2e, FX5c (store/server).

## Proof (what ran, what did not)
- Private overlay (live + stage files, bun 1.4.2, SEMIO_TEST_PYTHON_BINARY, `python3 -I` oracle): OPS2a tests `cas/🧪️tests/🏝️allocated` (4 tests: oracle equals TS and frozen values, incident, fresh reads, no-allocation) plus the existing `owned-volume` suite: 10 pass, 0 fail. The first run caught three errors in my own test (budget shape, `collected:true` admits after a collection, image larger than the volume's free bytes); fixed.
- OPS2b tests (`store-recovery.test.ts`, `host-reserve-text.test.ts`) with the existing `cache-health.test.ts`: 8 pass, 0 fail, but in an overlay of LIVE plus the same small edits (the stage files themselves are based on the queue tip and cannot overlay onto live). The land gates run the chain proof.
- Typecheck with the repo tsconfig (tsc, strict, direct): `capacity-reason/🟦️.ts` and its test (OPS1a) rc 0 after the fix (the test needed the reason union as well: a second TS2769 the gate would have hit); OPS2a partition + allocated test + owned-volume test, OPS2b store-refusal, content, offload, store-recovery and host-reserve-text: no error in any of them (only two pre-existing live errors in `death-note` and `warden`, not mine).
- NOT run: `proof-slot.sh OPS2 repo stage test|typecheck` for OPS2a, OPS2b and OPS1a. No proof slot freed in 20 minutes (6 owners, load 75-130); the queued runs were cancelled. OPS1a's rebased `store` and `server` files (tip-based) and OPS2b's tip-based server file are therefore only precheck-OK (three-way merge clean), not type-checked. The land gate will check them; if OPS1a is refused again its train line names the files.
- Precheck from `H403`: OPS2a OK, OPS1a OK, OPS2b OK (landing order, OPS2a first, OPS1a and OPS2b at the tail).

## Follow-up 15:20: coordinator asked to restore the host term
No live edit made. cas.dmg allocation 104.26 GiB of 104.31 (+1.1 GiB since 10:00) shows the host disk fall is not the cache; host-only bound = the 12.52 == reserve collapse again. See coordination.md OPS2 15:20.

## Follow-up: gc stall and 507/503 rates (OPS2c)

### Why `repo cache gc --area=source-snapshots --reclaim=20GiB` freed nothing after 2.7 h
- It did not hang. The log (6,232 s at the last `still working` line, then `Removed 0 entries, 0 B freed, 2 kept`) shows about 23,700 `cache:source-snapshots` progress ticks: the generic collector (`observe` in cache-gc/runner) measures every unit `~/.l/<hash>` by walking its whole tree (up to 5,000,000 entries each, 100,000 for a held one) before it decides anything. A unit is a whole snapshot base with ~190 lanes of ~180,000 inodes each, so the walk costs hours.
- Both units were then kept (`in use (pid:12455)`, `in use (pid:72902)`), because the unit is the hash folder, not the lane. The per-lane retirement (`snapshotPruneV1`, lease per lane, oldest first) ran only for `--resource=inodes` (command line ~139). A bytes reclaim never reached it, so it could free nothing while any lane of a unit was held.
- `source.served` is only the mark that the gc child process started (sealed/execution), so the message "last phase started: source.served" says nothing about where the child waits. The progress stage carried no n/total and no bytes freed.

### Fix (stage OPS2c, /Users/ueli/semio-wave-sp/1206/OPS2/c, queued last)
- `snapshotPruneReclaimV1` (snapshot/): retires idle lanes oldest first, never a held, mounted, recent or main lane, until `reclaimBytes` more bytes are available; reports `retire:<n>/<total>:<lane>:<MiB>-MiB-freed` before each lane; cancellable per lane (AbortSignal); no tree walk.
- `repo cache gc --reclaim=<bytes>` (resource bytes, not dry-run, area unset or source-snapshots) now runs it before the collector walk and prints the retired lanes.
- Test (reuses `pressure.vectors.json`, same expected lanes as pressure pruning, checks the n/total/MiB format, cancellation and unknown free space): `snapshot/tests/lane-in-use/` "a byte reclaim ..." passes. Not done: the collector walk itself is still serial and unreported per unit n/total; the byte-reclaim path no longer depends on it for source-snapshots only.
- Precheck: `OPS2c ['chain-conflict:command@DG1f']`; DG1f itself reports `chain-conflict:command@DG1e`, so the conflict is inherited from DG1e/DG1f, not from OPS2c (base = precheck tip, three-way merged, snapshot files OK). It needs DG1f fixed or dropped first. No `repo stage` proof ran (no proof slot).
- Unrelated failures seen in cache-gc tests on the live tree: "a cancelled walk stops at once" (stage text is now `walk-0-entries-0-MiB`) and "a delegated reclaim refusal" (No space for the owner claim); also lane-in-use "pruning skips a lane a live command holds" (flaky/env).

### 507/503 rate of the sidecar :6094 (build-cache.log, UTC, per minute, averaged per half hour)
| half hour | 507 /min | 503 /min |
|---|---|---|
| 08:00 | 9,398 | - |
| 08:30 | 5,996 | 822 |
| 09:00 | 7,258 | 117 |
| 09:30 | 6,256 | 82 |
| 10:00 | 1,199 | 834 |
| 10:30 | 2,354 | 2,378 |
| 11:00 | 252 | 6,591 |
| 11:30 | 244 | 28,732 |
| 12:00 | 95 | 50,256 |
| 12:30 (to 12:42) | 196 | 41,251 |
| 13:00 (after OPS2a) | 0 | 2,818 |
| 13:30 | 0 | 7,848 |
| 14:00 | 2,545 | 17,257 |
| 14:30 | 2,891 | 3,573 |
| 15:00 | 360 | 8,045 |
| 15:30 | - | 8,873 |
- 507 before 12:42: 5,000-9,400/min until 10:00 (the formula collapse), then 100-2,400. After 12:42: zero for the first hour; the 14:43-14:49 and 15:19-15:24 bursts are a real cap (59.04 of 61 GiB, 40 GiB free, pin 14.23 GiB), not the collapse.
- 503 is a different cause (busy/overloaded sidecar, up to 50k/min before, 3k-17k/min after); OPS2a does not address 503.

## Follow-up 2: DG1e/DG1f chain, OPS2d
- DG1e/DG1f: DG1f's tree already held DG1e's `disk` hunk, so its base was wrong, not its content. Rebased in place (originals kept as DG1e/DG1f.stage.json.bak in the lane scratchpad): DG1e = three-way(DG1e, DG1c tree, live), DG1f = three-way(DG1f, DG1c tree, DG1e'); both cache-gc command bases now chain correctly. DG1e's queue dependency on DG1c was dropped (no shared content; DG1c's own conflict is gone). Precheck: DG1c OK, DG1e OK, DG1f OK, OPS2c OK, OPS2d OK. Still failing, not mine: OPS2b/OPS1a (server@RC1m), OPS1e (cache@RC1i), DG1d (snapshot@SC5s2e), SH1a (door@FF1c).
- OPS2d (/Users/ueli/semio-wave-sp/1206/OPS2/d, after OPS2c):
  - real bug: a delegated owner refusal (e.g. cargo "No space for the owner claim") aborted the whole gc; now it is a structured `failed` row, other owners' answers kept, exit 1 (existing sqlite-oracle test passes).
  - stale test: "pruning skips a lane a live command holds" - the dead holder's lock had no `started-at`; the schema'd rule (processRecordAliveV1: a record without a start time is conservatively live) keeps it. Test now writes a start time; a new test pins both cases. Not a flake.
  - cancelled-walk stage text: the test passes on live now (stage `walk-0-entries-0-MiB`), nothing to change.
  - collector scan: four units at once (`unitConcurrency` in the ledger schema), stage `scan:<id>/<unit>-<n>/<total>-units-<MiB>-MiB`, unit order unchanged; test checks the format and the order against an SQL ordering. cache-gc test file: 32 pass with the stage applied to live (then reverted).
- Not run: `repo stage` proofs via proof-slot (no slot; tests were run directly with bun).

## Follow-up 3: RC1 chain, B152428 refusal
- B152428 (land-B152428.json): RC1a+RC1b+RC1j (and +TG4) passed all gates; the batch landed nothing because an apply failed ("remote-cache/sealed/🟦️.ts no longer has the landed content": a live write to that file between check and apply, 0 changesets landed, rolled back). They were dropped from queue.txt; I re-added RC1a, RC1b, RC1j, TG4 (1205/TG4) at the head.
- Suite-law "platforms of every suite follow its evidence": red on live too. The gate itself says so ("red on the live tree too, not caused by this stage", also for the caching, build-library and process suite-law tests), so the baseline did classify it; it is not what refused the batch. RC1k's "typecheck" failure was an infrastructure fault (sealed loader: "Actual single evaluated immutable loader required", exit 75 on g1-m01), not a code error.
- RC1h fixed in its tree: listener-watch test policy literal gets `stallMilliseconds:120000` (TS2741); beyond-keepers test casts the Python oracle result to `(number|boolean)[][]` (TS2769). Not proven (no proof slot, no `repo stage` run). RC1k unchanged. Both are back at the queue head; held-RC1kh.txt emptied.
- Chain rebase (tip merges, bases reconstructed from stage trees or the nearest git version when none matched): precheck OK now for RC1a b c d2 e f g j k h l m, TG4, FF1a, FF1c, OPS1e, OPS2c, OPS2d, DG1c/e/f.
- Still not OK, each needs a hand merge: RC1i (store@RC1d2 no-base); OPS1a (store, server conflicts); OPS2b (offload conflict, chained to OPS1a); RX2e (server, chained to OPS2b); DG1d (snapshot/script, SC5s2e; base only approximated); SH1a (door/script.ts and launcher README conflicts). Conflict texts for the earlier ones are in the lane scratchpad.

## Follow-up 4: hand merges (RC1i, OPS1a, OPS2b, RX2e, DG1d, SH1a) and full precheck
- OPS1a: store conflicts resolved to OPS1a's side (it already has both the reversed fresh list and the Math.max bound), server taken from the tip plus OPS1a's single `withCapacityReasonsV1(opened, ...)` change. OPS2b: offload file rebuilt as a fresh diff against the tip (import `clearFleetStoreRefusalV1` + `onWriteAccepted`). RX2e: only inherited conflicts. DG1d: snapshot file = tip (the physical-measure hunk is already in the chain); the physical module itself is carried by DG1d (only stage creating `snapshot/physical/`; SC1a/OPS2c use it and are later in the queue). SH1a: live has Declare/ExecProbe but not the receipt-keyed `machineStateStartV1`/`machineStateVerifyV1`, so SH1a is kept and its door-script start now calls `machineStateStartV1(root, process.env)` (README taken from tip); no new test for the wiring, the module's own tests cover StartV1.
- Full precheck (queue.txt, 350 lines): 280 OK. Mine: DG1d OK, OPS2b OK, RX2e OK, SH1a OK, RC1c/d2/e/f/g/l/m OK, RC1a/b/j/k/h OK, TG4 OK, OPS1e OK, OPS2c/d OK. Not OK among mine: RC1i (sidecar cache file conflicts with the tip again after RC1h moved to the head; store no-base@RC1d2), OPS1a (store no-base@FX6a, another stage now ahead of it), SH1b/SH1e (launcher@SH1a, SH1a's launcher files changed under them).
- Not OK and foreign (about 65): RX3b, TG11, GI1k, LB1e, BS1d, GT1d, N5f, H445A0q/A1f/Be, H448a12, FX18h, CB2b, CL2c, PN1d, TY2h, US1c, N4b3, J1d, FR1e, J2e, A1Rg, PS1d, MM1a7, SC1s2g, SC1s3b, SC2s4, MM1e10, SC3s2f, SC3s3d, HR2b4f, PY1b, FX5a2, FX12b, FX16a, HL1, CL4a3/b2/c2, RE1, RE2a, CM1b2, CM1e2, DG2b, WD2d, SN1a, SK1e, FQ3g, CM4d/e/i/m/l, CM2e, AW1b/c/d/e, GS1b/c/e, DG4a, SC1a, SC1b, EH1a. Several (AW1b, SK1e, CM4i, HR2b4f) are live-gone: their base files no longer exist.
- Proofs for OPS2c/OPS2d still not run: no proof slot.

## Follow-up 5
SH1b/SH1e/RC1i/OPS1a and the four live-gone stages are precheck-OK. The only open items are the live red (dangling Rust test mounts) and the OPS2c/OPS2d proofs.

## Follow-up 6
OPS2e staged (see coordination 12-07); OPS2c+OPS2d proven merged on live (stage OPS2/proof). Open: compile proof of OPS2e (stage cargo infra faults), receiver-law port debt.

## Follow-up 7
OPS2c+OPS2d re-proved (merged proof stage, 88.8 s). OPS2e ports the two receiver tests to `record_receiving` (receiver-driver.rs); compile check pending GP1a/GP1b.
