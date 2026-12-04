ready to land: /Users/ueli/semio-wave-sp/1204/FO1/stage

# FO1 (12/04): why the land gates fall back to the local host

Queued as `FO1` at the head of `queue.txt`, no afters. Precheck: `FO1 OK`.

## Findings (read-only probes, 21:00-21:10)

1. "cache endpoint unreachable" is the `/healthz` probe of the cache endpoint taken from the fleet facts, `http://192.168.178.70:6094` (a bun sidecar, pid 5449, started 20:35). It is alive and answers 200. Single requests take 5-90 ms, and p90 is 0.85 s. Eight to sixty-four concurrent probes all take 1.6-3.3 s, so the event loop stalls for seconds under maintenance (78 % CPU, 1.7 GB). It listens on the LAN address only: `127.0.0.1:6094` is refused.
   - The probe in `openOffloadSessionV1` made one attempt, and any error was `false`. A miss wrote a `declined` memo, and the gate gave up without a retry or a cause. It could not be diagnosed afterwards.
   - The 1 GiB cap did not stay stale. The cap in force is recomputed on every call (`casEffectiveCapBytesV1`). With the CAS volume at 33 GiB free and a hard reserve of 9.91 GiB, the cap is now about 19 GiB with 0.45 GiB used. The 1 GiB was `minimumCapBytes`, the floor reached when the volume's free space equalled its reserve (9.91 GiB free = 9.91 GiB reserve).
   - The server's own `lastBound` and the "used" figure in its 507 text are only refreshed by a collection pass (and `used` at most once a minute). Both are stale until the next pass.
2. "upload of the request took too long": the upload is small (a changeset overlay of 17-44 files, 0.16-1.8 MB), so size is not the cause. Per gate attempt the client does `missing`, then writes in rounds of 8 under a fixed 60 s wall deadline. CAS dedupe does exist (`missing` before `write`), but the request carries a per-attempt nonce and parallel attempts race on the same blobs.
   - When the store was clamped, `awaitRelief` held every write for up to 8 s (`CAPACITY_RELIEF_WAIT_MILLISECONDS_V1`). A stage of 44 files needs about 6 rounds, which is more than 60 s. The timeout then reported a bare "took too long" and hid the store's state.
   - All 19 occurrences fall before the disk was freed. The current batch has none.
3. 413 "CAS bound 0 bytes": `RemoteCacheStoreV1.store()` refused every CAS blob larger than `lastBound`, including transient offload inputs that no entry or pin holds. `lastBound` is the pin ceiling, and `remoteCacheBoundV1` collapses it to 0 under pressure (`relieved` = max(0, min(bound, own - pressure))). It stays at 0 until the next collection. This is a clamp bug: a pressure-collapsed 0 is not a size limit.
4. Not fixed here: "Worker left; gave up after 2 attempts" (4x), the single 503, and the single 507 (a real, now cleared, cap clamp).

## Fixes in the stage (11 files)

- `remote-cache/⚖️pin-budget`: new pure `remoteCacheBlobExceedsBoundV1`. It refuses only a non-transient blob against a bound greater than 0. The store (`💾️store/🟦️.ts`) calls it.
  - Tests: the 12/04 incident, a Python oracle on 320 seeded cases (`🐍️.py` gains `refusals`), and a store-level test. The store test is red on the old line (it returned "too-large") and green with the fix.
- `remote-execution/🚀️offload/🟦️.ts`: new `probeCacheEndpointV1` (3 attempts within the 15 s budget, doubling pause, any 200 is alive) and `cacheProbeDetailV1` (cause, attempts and ms, in en and de). It is wired into `openOffloadSessionV1`. The memo detail stays "cache endpoint unreachable".
  - Schema: `probeAttempts` and `probePauseMilliseconds`, with texts in en and de.
  - Tests: a flaky server (hang, 503, 200), always-hang, always-503 and refused, cancel, session wiring, and a cross-check against Python urllib.
- `checkout-test/🔌️client/🟦️.ts`: `checkoutTestUploadMillisecondsV1` (base 60 s + 10 s per 8 blobs, schema `uploadRoundMilliseconds`) and `trackCheckoutUploadV1`. The upload timeout now says "the store took N blob(s), M call(s) still wait (oldest S s), last status X" in en and de. Both are wired into `offloadCheckoutTestV1`, used by every land gate (typecheck, tests, suite-law).
  - Tests: an SQL oracle on 0-120 blobs, the incident, and the tracker.

## Proof

- Overlay `boot-FO1` at nice 15, with `BUN_RUNTIME_TRANSPILER_CACHE_PATH=0`. Direct bun on the touched files.
  - pin-budget 13 pass.
  - checkout-test 38 pass.
  - offload `-t` filter 6 pass. Without the filter the file has 3 failures, 2 of them not mine: the rustc closure test and the workspace-root test, both failing in the overlay environment. The third was my Python oracle, a test bug (`spawnSync` blocked the in-process server; fixed with async spawn).
  - pressure-relief: my test passes. The 2 pre-existing failures there fail identically on live ("projected write", "concurrent refusals").
- Stage-restricted typecheck: 0 errors in the stage files. 3 errors remain in files outside the stage (`checkout-test/🧪️tests/🌐️scheduler` lines 78/79, `🔬️test-file/🧪️tests/🌐️remote` line 241), unchanged and not counted.
- One base (`checkout-test/🧪️tests/🟦️.ts`) moved on live while I worked. I merged it by hand: live plus my appended tests.
- The overlay was deleted.

## What the next natural restart picks up

- Client changes (probe, upload deadline and cause) apply to every new land or gate process once FO1 lands. No restart is needed.
- The cache sidecar (pid 5449) is NOT restarted. It keeps the old `store()` line, so the stale-zero 413 can still occur until its next natural restart (a hand-over or a deploy). Until then the server only recovers when its next collection refreshes `lastBound`.
- The cap and `used` in its 507 text refresh by themselves (the cap is read live; `used` once a minute).
