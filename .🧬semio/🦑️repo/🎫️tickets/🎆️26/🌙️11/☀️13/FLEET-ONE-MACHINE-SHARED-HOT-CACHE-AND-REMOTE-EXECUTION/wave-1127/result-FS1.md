ready to land: FS1 (3 files, no `after`; queued, precheck prints `FS1 OK`). Fixes the root cause of the sweep that never frees; the one-off relief command is at the end.

# FS1 (12/05): why "the fleet store is full" and why it stays full

## 1. Which store
- The message is `remote.store-full` (`🚉️land/📖️texts`), raised in `🚉️land/🔬️gates` when the offload session declines with `fleet-store-full`. That comes from a 507 on a content write, or from the 30 s memo of one (`🈵️store-refusal`, `storeFullMemoMilliseconds`).
- The store is the CAS under the cache sidecar on this host (g1-server, `192.168.178.70:6094`): `~/.cache/semio/cas`, an 83 GiB volume (`cas.dmg`).
- Live numbers (read-only, 06:10-06:25):
  - `v1/o` holds 134k objects, 61 GiB; cap in force 60 GiB (so it is over its cap).
  - Volume: 73 GiB used, free 9.9-10.6 GiB against a hard reserve of 9.91 GiB (`repo cache cas status` said "0.03 GiB BELOW"). It sits on the reserve line, so any upload of a few hundred KB flips between admit and 507.
  - `~/.cache/semio/cas/l` (10.5 GiB of land overlays) shares the volume, and so does the reserve.
  - The status figures lie: `usage.json` holds 29.7 GB from 03:03, the measured value is 66 GB; the census is 3.8 h old.

## 2. Why it is full (all four asked questions)
- Relief and collection DO run, and none of them frees anything:
  - `v1/guard-collections.jsonl` has 4959 rows since 12/04 13:16: 4926 `locked` (another collection holds `gc.lock`), 33 completed. The completed ones are about one per hour and free 0-9 GB while the store refills. The lock holder right now is the sidecar's own `guard-background` collection (pid 80300, 6.4 GiB RSS, 150 % CPU, 15 min and running).
  - The lockless unreferenced sweep is the declared relief for exactly this. I measured it with a read-only dry run of the real collector on the live root (nice 15, cold process): 134,381 objects scanned, 99,334 objects / 49.8 GB would be freed. But the scan pass takes about 75 s and the evict pass only starts after the whole plan, so nothing is freed before 170 s. In the sidecar (event loop shared with request handling) every caller's deadline stops it first: the 10 min tick deadline, a cancelled request signal (the single-flight sweep runs under the signal of its first caller), the 15 s admission budget. A sweep stopped during its scan frees exactly 0. Next tick starts the scan again. That is a livelock, and it matches the flat 65.6 GB.
- Claims and pins do not hold it: the only live pin file (`remote-cache-live-80300`) pins 28,000 digests = 13.1 GiB; linked 0.29 GiB, young 0.55 GiB. 47 GiB of unpinned, unlinked, unleased, old objects are plain candidates. (FX5c/FX6a are separate and still wanted; they do not change this.)
- Mis-sized bound: partly. cap 60 GiB + overlays 10.5 GiB + reserve 9.9 GiB is 80.4 of 83 GiB, so there is no hysteresis. Not changed here (a sizing call for the owner of `casEffectiveCapBytesV1`); the sweep fix makes the store fall back to its real pinned size (about 15 GiB) instead of hugging the reserve.
- Retention (GR2) is not involved: GR2 protects `graph-closures`, which this store does not count.
- Also found, not fixed (follow-ups): `v1/x` holds 763 MiB / 6.7 M expired lease lines of dead writers (a cold read is 9 s and 1.2 GB RSS), compacted only at the end of a completed collection; stale `p/.remote-cache-live-*` temp files (8 MB) from 11/30.

## 3. Is "full means skip remote verification" right?
- As a last resort after the store was given a chance to collect: yes, a gate must not hang on a store that cannot take 1 MB. As the steady state: no. The fallback cost us the train's time because the store could not collect, not because it was really full.
- The fix removes the cause. A typed cause and a forecast in the land notice is NOT done here: an existing land test deliberately forbids store text in the notice ("whatever the store said"), and a forecast needs sweep telemetry the guard does not publish yet. Proposed lane FS2: guard publishes `{cause: cap|reserve|locked|sweeping, sweepStartedAt, freedPerSecond}` in `usage.json`; the 507 detail and the notice carry the cause and "room in ~N s".

## 4. Fix (FS1, schema-neutral, `🗄️cas/🧹️collector`)
- `collectCasV1`: a sweep without a step bound (`unreferencedOnly`, step Infinity, no areas, not a dry run) evicts shard by shard while it scans. Its plan takes every candidate anyway, so the result is the same set; each batch re-reads pins and leases and re-checks access before the unlink (same checks as the old second pass). The second pass is skipped; the census forgets the removed objects; a cancelled sweep returns `partial` with what it freed. Stepped sweeps, full collections and dry runs keep the two-pass plan.
- New test `🧪️tests/🌊️sweep-progress` with an independent Python census (`🐍️.py`: os.walk, ledger, pin files, lease lines, nlink): 96 objects, 22 protected (8 pinned, 6 leased, 4 hard-linked, 4 young). A sweep cancelled at entry 48 must free more than 0 and less than all, remove only census-removable objects, leave all 22 protected ones, and the next sweep must complete to exactly the census set and bytes. A second case keeps the stepped plan (cancelled stepped sweep frees 0, bounded step frees exactly 10, dry run frees nothing).

## 5. Proof
- One overlay `~/.l/3f08/boot-FS1` (`cp -cR` of the framework, realpath checked, deleted, no APFS mount), nice 15, `BUN_RUNTIME_TRANSPILER_CACHE_PATH=0`, direct bun `--timeout 120000`, pinned python 3.14.4.
- Red before: the new test, first case: `cut.evicted` 0 (expected above 0). Green after: 2 pass (77 expects).
- Regression in the overlay: `cas/🧪️tests/🟦️.ts` all pass; guard 8 pass; volume-relief 5; full-disk 17; watermark 10 pass 1 fail (the stale-lock test fails identically on live bytes: baseline). `collection-diagnostics.test.ts` cannot start in the overlay (no `ajv`), env gap.
- Stage-restricted tsc over the collector and the new test: 0 errors, both files in the program.
- Read-only live probes: `repo cache cas status`, `repo cache status`, the dry run of the real collector (script in scratch, output deleted), file reads of `v1/*`. No live file edited; I first wrote the new test into the live tree by mistake and moved it into the stage in the same minute (nothing else touched).

## 6. After landing: the one-off relief (do not run by hand before)
Once FS1 is landed and the sidecar runs the new collector (next natural restart or deploy), run:

    repo cache cas gc --unreferenced --dry-run     # plan: expect about 99k objects, 49.8 GB
    repo cache cas gc --unreferenced               # lockless, safe beside the running collection; frees about 49 GB in about 3 min and returns the volume to about 55 GiB free

It never touches a pinned, leased, linked, held or young object. Then `repo cache cas status` should report no "BELOW" line, and the next land should show `ran on g...` for typecheck and suite-law.

## 7. Stage
- FS1 (3 files, no after): `🗄️cas/🧹️collector/🟦️.ts`, `🗄️cas/🧪️tests/🌊️sweep-progress/🟦️.ts`, `🗄️cas/🧪️tests/🌊️sweep-progress/🐍️.py`. Stage at `/Users/ueli/semio-wave-sp/1205/FS1/a`, title 186 chars.
