# 🗃️ Unit-Cache Process Memory (Workers g1-m06, g1-m13, g1-m16)

## Which process and mode

The long-lived `bun …/sealed/<hash>/…/🗃️unit-cache/📜️script.ts --semio-un…` rows are detached (`parent: 1`) operator commands of the rustc wrapper. Two modes live long:

| Mode | Spawned by | Lifetime |
|---|---|---|
| `--semio-unit-cache fleet-upload --root …` | `startUploaderV1` (🛰️fleet/📤️uploader), from a compile through the sealed wrapper | as long as any spool job waits; jobs live up to `maximumJobAgeMilliseconds` = 24 h, idle end after 15 min |
| `--semio-unit-cache gc --single-flight --watch` | 🚪️launch | at most `watchMaximumMilliseconds` = 2 h |

The 187–1304 min ages exclude the 2 h watcher. The g1-m13 row (PID 28414, 1,017–1,964 MB, 21.8 h, 1,400 CPU s, parent 1) is the uploader: the 00:17 note `GET-PROCESS-WORKING-END-TO-END/fleet-uploader-idle-memory-2026-12-04.md` shows its exact invocation, and its spool held 52 jobs, 46 of them in retry back-off. So the long-running mode is **`fleet-upload`**.

No unit-cache process runs on the coordinator (`ps` finds none), so nothing could be measured live with `footprint` here. All numbers below come from the reproduction harness.

## Inventory of retained structures (uploader process)

| Structure | Verdict |
|---|---|
| `dueAt`, `pinned`, `inFlight`, `queued`, `running`, `queue` (drain pass) | Bounded by the spool. `refill` drops names that left the spool. |
| `bytesWaiters`, `bytesInFlight` (module) | Bounded. `splice(0)` on every release. |
| CAS `touched` map, identity `signers`, remote-cache `copies` / `sealedFetchers` / sealed `shapes` | Capped (4096 / per key file / `>64` clear) or keyed by a few roots. |
| Renewal `setInterval` per upload | Cleared in `finally`. |
| `Promise.race([...running, pause(200)])` reactions | Live at most one job (≤ 120 s): bounded. |
| `AbortSignal.any([AbortSignal.timeout(…), signal])` per HTTP call in the client, per job in the drainer, per upload for claim renewal | **Root cause 4, below.** |
| Counters, events, key samples | Files on disk. No in-memory growth. |
| **Unit bytes per upload** | **Root cause 1, below.** |
| **Allocator high-water after a busy period** | **Root cause 2, below.** |
| `gc --watch` sleep abort listeners (and `sleepV1` in lane/pool waits) | **Root cause 3, below.** |

## Root causes (with evidence)

1. **Every binary output was read whole into the JS heap, in several copies.** `sendEntryV1` read each CAS object with `readFileSync` (copy 1). It copied binary outputs again with `new Uint8Array(bytes)` (copy 2). It kept every blob of the unit in `contents` for the whole upload. The in-flight budget `withUploadBytesV1` admitted up to `maximumUploadBytesInFlight` = **1 GiB** of declared bytes across 8 concurrent jobs. A sealed transport adds another 2–3 copies (frame + cipher + concat). So one busy period peaks at several times 1 GiB.
2. **That peak is never handed back.** The buffers are garbage that waits for a full GC, and after a GC mimalloc keeps the pages. The 00:17 change (`Bun.gc(true)` + `Bun.shrink()` when the scanner parks) does not lower RSS in practice. In the harness, RSS after a forced full GC stays at 0.8–1.07 GB and keeps rising round after round. That matches the field: 1.0–1.75 GB at 187–1304 min, flat between busy periods and higher after each one.
3. **A pause on a long-lived signal leaked one abort listener every time.** In the `gc --watch` loop, `sleep` (once per second for up to 2 h on one `AbortController`) and `🔒️lock` `sleepV1` (lane, pool and image waits) added an `{once:true}` abort listener that a timer end never removed. That is up to 7,200 closures plus timers per watcher lifetime. A regression test shows 1,000 sleeps leaving 1,000 listeners.
4. **A composite abort signal per request on the worker's long-lived signal.** The client's `call()` built `AbortSignal.any([AbortSignal.timeout(t), signal])` for every HEAD, PUT, POST and renew. Each composite stays alive with its pending timer (20 s plus size-based for blob PUTs), and its native memory is not given back after it fires. The drainer did the same per job (`jobMilliseconds` = 120 s) and `sendV1` per upload. Measured with bun 1.4.2 and a fake fetch, 40,000 client calls on one signal: live `AbortSignal` objects 2,003 → 3,829, +1,807 JS objects, +36.9 MB RSS. With the fix: 3 → 3, +3 objects, +10.4 MB RSS. A bare loop of 20,000 composites with 50 ms timeouts: +20,023 objects while pending, and RSS still +29.9 MB after they fired and were collected. This composite was already in the working tree before my session (it is not in HEAD); the concurrent writer that added the `signal` parameters introduced it, not my diff. I fixed it as the review asked.

Harness `unit-cache/measure-drain.ts` (local cache `unit-cache/serve-cache.ts`; 8 units × 64 MiB incompressible output per round, 6 rounds, drain with `drainUploadsV1`, bun 1.4.2 = the fleet's bun). "Before" is the HEAD uploader loaded from a scratch copy against the same tree:

| Round | Before: peak RSS | Before: RSS after full GC | After: peak RSS | After: RSS after full GC |
|---|---|---|---|---|
| 0 | 1,023 MB | 835 MB | 132 MB | 120 MB |
| 3 | 1,133 MB | 897 MB | 133 MB | 128 MB |
| 4 | 1,102 MB | 992 MB | 135 MB | 131 MB |
| 5 | 1,126 MB | 1,067 MB | 129 MB | 126 MB |

Before the fix, 512 MiB of array buffers were still alive when each drain returned, and rounds 1–2 deferred all jobs (the breaker went `down` under the load). After the fix, array buffers stayed at 0 MiB and every round uploaded all 8 units. With 4 × 256 MiB units after the fix, peak RSS was 315–337 MB and RSS after GC 42–146 MB, with 0 MiB of array buffers.

## Changes

- `🛰️fleet/📤️uploader/🟦️.ts`: binary outputs are streamed from disk as file-backed `Blob`s (`openObjectBlobV1`). Their digest is the CAS digest, and the cache server re-hashes what it receives. Only the template (dep-info) and the compiler streams are read into memory. The in-flight budget now counts these resident bytes, not declared bytes. Build-script runs (which must scan every file for machine paths) now also go through the in-flight budget; before, they had none.
- `💾️store/🟦️.ts`: new `openObjectBlobV1(root, sha, cas)`. It opens the host-store object, or the spill object, as a `node:fs` `openAsBlob` and touches it like a read.
- `🛰️fleet/📦️wire/🟦️.ts`: `UploadBlobV1 = Uint8Array | Blob` and `uploadBlobSizeV1`. `packUnitV1` / `UnitUploadV1` are generic over the blob type (default `Uint8Array`, so the bench runner and tests are unchanged), and digest sizes come from `uploadBlobSizeV1`.
- `🛰️fleet/📡️client/🟦️.ts`: `storeBlob` / `putBlob` accept `UploadBlobV1`, send a `Blob` as is, and time the upload by its size.
  - `call()` now runs every request and its body read under the shared `withDeadline` (one per-call `AbortController`, one deadline timer, one listener on the outer signal, both removed in `finally`). It answers `{status, body}`: the body is always read whole inside the same deadline, so no unread body holds a connection. Consumers parse `body` (`getResult`, `getBlob`, `slotKeys`, `claim`, `await`). The ride-through back-off uses `sleepUnlessAborted` instead of `node:timers/promises` with a signal.
- `🧰️framework/🔨️modules/⏳️async/🔔️event-wait/🟦️.ts`: new shared `withDeadline(milliseconds, signal, work)`, next to `sleepUnlessAborted`, exported from `⏳️async/📦️packages/🟦️typescript/🔔️event-wait/🟦️.ts`. Its deadline reason is a `TimeoutError` `DOMException`, as `AbortSignal.timeout` gives; an outer abort forwards the outer reason.
- `🛰️fleet/📤️uploader/🟦️.ts`: each job runs under `withDeadline(jobMilliseconds, options.signal, …)`. `sendV1`'s renewal controller follows the job signal through one listener that is removed in `finally`, instead of `AbortSignal.any`.
- `🔒️lock/🟦️.ts`: `sleepV1` now sleeps with the shared `sleepUnlessAborted` (`🧰️framework/🔨️modules/⏳️async/🔔️event-wait/🟦️.ts`, imported through its package entry `⏳️async/📦️packages/🟦️typescript/🔔️event-wait/🟦️.ts`), which removes its timer and abort listener on every path. The two differ in one way: `sleepUnlessAborted` *resolves* on abort, while `sleepV1` must *reject* with the signal's reason so the lane, pool and image waiting loops unwind. So `sleepV1` calls `signal?.throwIfAborted()` after the shared sleep. My interim `abortableSleepV1` was removed, so there is no duplicate.
- `🧹️gc/🟦️.ts`: the watcher's default sleep is `sleepUnlessAborted(...)` followed by `signal?.throwIfAborted()`. It keeps its old rejecting contract (the watcher's `catch` turns an abort into `cancelled`) and, unlike `sleepV1`, declares no watchdog wait, as before.

**Concurrency note:** while this work ran, another writer replaced `📦️wire/🟦️.ts` and `📡️client/🟦️.ts` (03:10–03:12). The replacement reverted the generic `packUnitV1`, which wrote `NaN` sizes into action results. The server then refused them ("digest is not consistent with the empty blob"), and 4 uploader tests plus the leaks tests failed. It also added a local `UploadBlobV1` to the client and a client test "uploads byte arrays and blobs". I re-applied `packUnitV1` on top of that version and kept the peer's additions. The streamed test now also decodes the action result and checks every output size, so this regression is caught.

## Tests

New:
- `🛰️fleet/📤️uploader/🧪️tests/🌊️streamed/🟦️.ts` + `🔣️.json` (fixture, language-agnostic) + `🐍️.py` (independent Python oracle of the residency rule). For 48 MiB / 24+16 MiB / 1 MiB units it proves:
  - binary outputs arrive as streamed `Blob`s and only the dep-info is held, which equals the oracle;
  - array buffers grow < 8 MiB while uploading;
  - every streamed blob hashes to its address;
  - the action result names every output with its real size.

  Against the HEAD uploader, the same test fails with +50,331,744 / +41,943,232 bytes held.
- `🔒️lock/🧪️tests/🟦️.ts`: after 1,000 timer-ended pauses on one signal, both the shared `sleepUnlessAborted` and `sleepV1` leave 0 listeners. On abort, a pending pause ends at once and leaves no listener: `sleepUnlessAborted` resolves and `sleepV1` rejects with the reason. An already aborted signal ends at once in the same way. The old pattern leaves 1,000. The helper's own language-agnostic tests live with it (`⏳️async/🔔️event-wait/🧪️tests`).
- `⏳️async/🔔️event-wait/🧪️tests/⏰️deadline/🟦️.ts` + `🔣️.json` (language-agnostic fixture) + `🐍️.py` (asyncio oracle). These check:
  - each call ends by its work, its deadline or the outer abort;
  - an already aborted signal ends the call at once;
  - 1,000 calls ended by work and 1,000 ended by deadline leave 0 listeners;
  - every row equals the Python oracle, and the runtime's own `AbortSignal.any` + `AbortSignal.timeout` ends every single-call row by the same cause;
  - 20,000 calls on one signal leave 0 listeners, < 2 MB heap growth and < 2,000 objects (`AbortSignal.any` leaves +19,346 objects in the same loop).
- `🛰️fleet/📡️client/🧪️tests/⏰️deadline/🟦️.ts`: 1,000 HEAD + PUT + renew rounds on one long-lived signal leave 0 listeners, and 10,000 more rounds (30,000 calls) leave < 50 live `AbortSignal`s and < 500 objects. A request that never answers ends by its 1 s deadline, and an abort of the worker's signal ends a pending request at once; neither leaves a listener. Against the previous `AbortSignal.any` client, the same test fails with 1,926 live abort signals.

Commands (fleet bun `.cache/b/t/m/bun/90987a…/bun`, from the `🗃️unit-cache` directory, `SEMIO_TEST_ARTIFACT_DIR` under this ticket's `🗑️generated/unit-cache`):

| Command | Result |
|---|---|
| `bun test ./🛰️fleet/📤️uploader/🧪️tests/🌊️streamed/🟦️.ts` | 3 pass, 38 expects |
| `bun test ./🔒️lock/🧪️tests/🟦️.ts` | 2 pass (12 expects) |
| `bun test ./🧪️tests/⏰️deadline/🟦️.ts` (from `⏳️async/🔔️event-wait`) | 8 pass |
| `bun test ./🧪️tests/🟦️.ts` (from `⏳️async/🔔️event-wait`, the helper's existing tests) | 7 pass |
| `bun test ./🛰️fleet/📡️client/🧪️tests/⏰️deadline/🟦️.ts` | 2 pass |
| `bun test ./🛰️fleet/📡️client/🧪️tests/🟦️.ts`, `./🛰️fleet/📡️client/🧪️tests/🧯️outage/🟦️.ts` | 2 pass, 2 pass |
| `bun test ./🧹️gc/🗓️schedule/🧪️tests/🟦️.ts`, `./🧹️gc/🧪️tests/🎯️budget/🟦️.ts` | 9 pass, 2 pass |
| `bun test ./🧵️lane/🏊️pool/🧪️tests/{🏊️pool-model,🚦️admission,🔐️pool-claims}/🟦️.ts` (`sleepV1` callers) | 6, 13 and 12 pass. One flaky `pool-claims` failure ("layout-derived target") in the first run; two reruns passed 12 of 12. |
| `bun test ./🛰️fleet/📤️uploader/🧪️tests/🟦️.ts` | 15 pass |
| `bun test ./🛰️fleet/🧪️tests/⚡️pipeline/🟦️.ts` | 7 pass |
| `bun test ./🏗️buildscript/🧪️tests/🌐️fleet-run/🟦️.ts` | 2 pass |
| `bun test ./🔒️lock/⚖️wait/🧪️tests/🟦️.ts` | 7 pass |
| `bun test ./🧪️tests/🕵️leaks/🟦️.ts` | 8 pass |
| `bun test ./🛰️fleet/🧪️tests/🟦️.ts --timeout 200000` | 20 pass |
| `bun test ./🧹️gc/🧪️tests/🟦️.ts` | 17 pass, 2 fail, both unrelated: `gcCapacityBytesV1` returns this host's 1.99 TB volume instead of the 1000 GiB the test expects, and the real background collector run is environment-bound. Neither touches the sleep. |

Type check: `tsc -p unit-cache/tsconfig.check.json` (the changed files plus the uploader tests and the bench runner). It reports no errors in the changed files. Its only errors are in peers' files (`🌐️remote-cache/🗂️index`, `💾️storage/…/🚦️headroom`), which shows the check really ran.

The earlier failures of the uploader, fleet and leaks suites (4, 4 and 2 tests) came from the window in which a peer's copy of `📦️wire` was live (see the concurrency note). After the re-apply, all of them pass.

## Left open

- The live uploaders on g1-m06/m13/m16 still run their old sealed code. They pick up the fix only when they end (idle 15 min, or a spool takeover) and a compile spawns a new sealed copy. They were not restarted, as instructed.
- A sealed transport (`🌐️remote-cache/🔐️sealed`, another agent's area) still reads a `Blob` body whole (`bodyOf` → `arrayBuffer`) and seals it in memory. The g1 group uses `trusted-lan` (signed plain HTTP), which streams. If `sealed` is enabled, it needs a streaming seal for request bodies (the reply side already has `sealStream`).
- Build-script runs are still read whole (every file must be scanned for machine paths). They are now bounded by the in-flight budget (1 GiB). Lowering `maximumUploadBytesInFlight` in the fleet schema would tighten that.
- `releaseHeapV1` (idle `Bun.gc` + `Bun.shrink`) stays. With streaming there is little left for it to return.


## Ownership of the hunks (vs HEAD)

- **`📡️client/🟦️.ts`, mine:**
  - the `UploadBlobV1` widening of `putBlob`/`storeBlob` and `sendable`, and the blob size in `storeBlob`. The concurrent writer then replaced my import from `📦️wire` with a local `UploadBlobV1` and an inline `byteLength`/`size`.
  - `call()` on `withDeadline` returning `{status, body}`, the body-reading consumers, and `sleepUnlessAborted` in the back-off.
- **`📡️client/🟦️.ts`, the concurrent writer's (already in the working tree before my session):**
  - the optional `signal` parameters of `hasBlob`/`storeBlob`/`storeResult`/`renew` and their passing into `call()`;
  - the `signal?.aborted` early returns;
  - `AbortSignal.any([deadline, signal])`;
  - `node:timers/promises` `pause` with a signal;
  - the client test "uploads byte arrays and blobs" in `📡️client/🧪️tests/🟦️.ts`.
- **`💾️store/🟦️.ts`, mine:** the `openAsBlob` import and `openObjectBlobV1`.
- **`💾️store/🟦️.ts`, the concurrent writer's:**
  - the `spooledLocalKeysV1` import and `keepKeys` in `pruneSpillObjectsV1`;
  - the ctime digest stamp: `${size}:${mtimeNs}:${ctimeNs}:${ino}` in the memo mark and in `stampFile`, plus its docstring.
