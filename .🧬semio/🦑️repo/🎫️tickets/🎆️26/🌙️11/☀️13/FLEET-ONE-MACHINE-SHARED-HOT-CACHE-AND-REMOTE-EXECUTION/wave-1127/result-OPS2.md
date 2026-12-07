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
