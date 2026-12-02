# Slice Worker Hang: Root Cause and Fix

## Verdict

The worker does not wait on a promise. Its main thread is blocked inside the kernel, in a synchronous `openat`, on the shared fleet store `/Volumes/semio-store` (NFS, mounted by macOS). The pool, the capacity gate and the lease table are not involved.

## Evidence

1. `sample 75999` shows 801 of 801 samples of the main thread in `__openat_nocancel`. Two pool threads (Bun Pool 1 and 2) sit in `openat` too. All other threads are idle. This is why the state is `Ss` at 0% CPU, why SIGTERM is ignored (no JS handler can run) and why no heartbeat or progress line is ever sent again.
2. The footprint trace `semio-footprint/75999.log` ends at 20:44 (4 minutes after the worker started at 20:40). The pool then reports "reported nothing for N s".
3. The three unnamed leases are plain open sqlite handles of the worker. They are held, not waited for.
4. The store root answers `stat` but never answers a directory listing. A python probe confirms it: `listdir('/Volumes/semio-store')`, `/v1` and `/v1/origins` hang, while `stat` and reading `/v1/origins/g1-m14/pool.json` work. The existing `probeStoreAccessV1` (replica `🔌️store-access`) returns `waiting-for-consent` for the root: macOS holds every open of a network volume for a service until a consent prompt is answered. The service runs with `SEMIO_SERVICE_ROUTE=launchd`, so it is such a process.
5. The server is reachable (ping 2 ms, port 2049 open), so this is not a network outage.
6. The worker environment has `SEMIO_FLEET_STORE_ROOT=/Volumes/semio-store`. The graph read touches the store synchronously from the worker main thread:
   - `ownerPoolReadFleetV1` (`readdirSync` of `<store>/v1/origins`), called from the heavy-owner wait of `📦️project-nodes/🟨️.mjs` at the first heavy owner (after 16 owners in round 1, deterministic, hence the same stop for pid 77527 and 75999).
   - `readOwnerPoolStatusV1`, and the status writer `createOwnerPoolStatusV1` (`mkdirSync`, `writeFileSync`, `renameSync`, plus the async origin-file sweep that parks pool threads).
   - `fleetOriginsV1` (`readdirSync` of the origins).
   - `mirrorFailureV1` of the service (`readdirSync`).

The suspicions of the brief were checked and ruled out: single slot handover (the pool has no wait that needs a second slot here), a lost capacity message (grant RUNNING, host calm), the new membership, registry round and publish bound code (none of it is on the stack). The hang is pre-existing and environmental, but the code made it fatal.

## Fix

New module `🌐️owner-pool/🔌️store-gate/` (schema first, `🧬️schema/🔣️.json` holds the numbers and the English/German texts):

- `createStoreGateV1` / `storeGateV1`: `open(store)` is the only synchronous question and is `true` only while a probe that ended `ok` is fresh (30 s, renewed in the background after half of it). `settle(store)` is the awaited question: it reuses `probeStoreAccessV1` (probe thread, 5 s deadline) and always ends with a typed access: `ok`, `missing`, `denied`, `waiting-for-consent`, `stalled`. A throwing probe ends as `stalled`. `text(store)` gives the reason in both languages.
- Wired in front of every synchronous store touch of the graph read: `ownerPoolReadFleetV1`, `readOwnerPoolStatusV1`, `createOwnerPoolStatusV1.write`, `fleetOriginsV1` (now also answers `listed`; `remoteGenerationExchangeV1` re-reads the origins lazily until they were listed), `mirrorFailureV1`.
- Awaited settle where the code is async: heavy-owner wait (`waitHeavy` and its `renew`), `ownPoolStatus`, and once at worker start (`👷️worker.ts`).
- The worker now says why it waits: the heavy-wait progress line appends the gate text (for example "the system holds every open of the shared fleet store until a consent prompt for network volumes is answered; the fleet is skipped and nothing here waits for it").

Verified against the real hung volume: with the gate, `ownerPoolReadFleetV1('/Volumes/semio-store')` returns `[]` and `settle` ends after 5001 ms with `waiting-for-consent`; before the fix the same call never returned.

## Tests

- New: `🔌️store-gate/🧪️tests/🟦️.ts` (8 tests) with the language-agnostic cases in `🔌️store-gate/🧪️tests/🧫️fixtures/🔣️.json` (volume that lists, holds opens after the stat, does not answer the stat, no mount; plus a fake-clock timeline). It drives the real `probeStoreAccessV1` with blocking probe workers and proves: typed access within the limit, fleet view and status read/write skipped, texts in both languages.
- Adapted to the gate (settle before reading a local temp store): fleet, pool-status-read, owner-pool, failure (resident) tests.
- Run with `bun test` directly (see below why not `repo test-file`): store-gate 8/8, owner-pool 34/34, fleet 6/6, pool-status-read 3/3, resident failure 20/20, remote-exchange main 14/14, whole-gate machines 6/6, tail-report 11/11, early-wave 8/8, fleet-status 40/40.
- Failing for reasons outside this change (other agents' work in flight): `🧱️preload/🧪️tests` (worker.ts no longer calls `preloadSliceWorkerModulesV1`; `🌡️host-capacity/🧹️disk-watermark/🔌️real/🟦️.ts` not in the preload list) and `remote-exchange/🧪️tests/📡️wave-delta` ("a head uploaded later ...", `remote-better` instead of `uploaded`; it injects `origins`, so it does not touch the gate).

## Snapshot base lock and `repo test-file`

`repo test-file` and `repo run` stay at "Capturing a consistent source snapshot" because the lane lease `main.lock` is held by pid 3300, a `repo test-file ...cache-gc/tests` of another session (34+ min). Its main thread is in `openat` too (sample: 791 of 791 samples), the same blocked-store signature, so it is a second instance of the same cause in the CLI door, not the slice worker. I did not kill it (not in scope). `repo show projects` and `repo graph` currently fail earlier with "Current Graph record format required; run repo-cache-reset:cache-reset-graph (reference ae861790)", another agent's in-flight change.

## Worker kill and progress

Worker 75999 was killed with SIGKILL after the fix; the pool logged "killed by SIGKILL from outside ... started again". No new worker has started since because no client could get a read through the snapshot lock (above). So the progress of the read past round 1 is NOT yet confirmed end to end.

## Not done / follow-ups

1. The consent itself: macOS must be told once to allow the service to use the network volume (the prompt for network volumes). Until then the fleet is skipped and reads run locally. The gate no longer waits on it.
2. Other synchronous store users outside the graph read remain (sidecar, `🏷️claims` in the CLI door, fleet-status readers, `📜️change-journal`, `🚧️limits`): each should go through `storeGateV1` or a probe thread. Pid 3300 is probably one of them.
3. Pool-side backstop: a worker silent for longer than a schema bound should be killed with a typed `slice-silent` cause and a restart cap instead of "reported nothing for N s" for ever (`👷️slice-pool/🟨️.mjs`, the heartbeat `say`). Not implemented because the file is under concurrent edit; the root cause above is closed without it.
