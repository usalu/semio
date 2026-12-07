# TG11: Fleet Workers Serve The Snapshot Seed Job

Stage: `/Users/ueli/semio-wave-sp/1206/TG11` (queued `TG11 ... TG10`, precheck OK, 10 files, all modifications of TG10 files plus the checkout-test worker).

## Worker side
- **Capability by toolchain and memory (schema first):** the remote-operation schema gets `requirements` (`graph`: 15000 MB; `seed`: 8000 MB and the compiler toolchain). `remoteOperationCapabilitiesV1(host, declared, requirements)` decides; the checkout-test worker that executes fleet gate jobs now calls it with physical memory and whether the checkout's compiler script exists (it no longer hard-codes the graph rule). A worker without toolchain or memory does not advertise `seed`.
- **Execution:** `land seed` runs as a catalogue operation through the worker's own `createRemoteOperationsV1` (capability check, replica readiness, `available` memory headroom, watch handle, process-tree stop on cancel). The command `repo land seed` runs the same seed run as the local one: lock, host capacity grant, memory watch and abort at grant + margin, lowest priority. Catalogue memory is 4608 MB (a test pins grant <= declared memory <= the capability's memory requirement).
- **Progress:** the seed run reports `<done> of <total>` roots per chunk (`setup.progress`); the command prints it in en/de, the worker's progress follower turns it into watch beats and registry progress.
- **Pack:** unchanged from TG10 (lifted into the answer, bounded).

## Requester side
- The 512 limit is no longer a constant: `landSeedFleetLimitV1` reads the `max` of the `paths` argument of the catalogue operation (within the remote-operation policy limit). Roots above it go as consecutive jobs (`landSeedFleetChunksV1`), each verified and merged; the first refusal stops the offer and the local run follows; cancellation ends it. Nothing is truncated; `maximumJobRoots` is gone from the seed-fleet policy.

## Proof
- Python oracle and vectors: roots, chunks (including limit 0), capabilities by host (4 hosts), plus the TG10 vectors.
- 10 tests green: a real in-process worker (real `createRemoteOperationsV1`, real catalogue resolution, real `landSeedFleetCliV1`, real pack/unpack; only the compiler run is a fake that writes a snapshot) serves a requester over 5 roots with limit 2 as 3 jobs, progress beats seen; a worker without the capability refuses; a source changed on the requester after the answer is not taken over; cancellation stops the worker process (stop port called) and ends the offer.
- Final test run after the annotation-only fix: 10 pass. Type check gate on the changed files: roots/seed-fleet/policy pass; remaining reports are from the stale proof overlay (checkout-test imports, upload stages of a peer's uncommitted edits).
- Not proven: a real fleet worker (`fleet-down` present). The checkout-test worker's wiring of the capability is covered by the pure function test and the type check only; its boot path was not run.
