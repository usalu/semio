# Offload eligibility, round 7

## Answer in short

- "eligible" is computed on the **coordinator** (g1-server, the remote-execution scheduler at `http://192.168.178.70:8981`), not on a worker. `RemoteExecutionSchedulerV1.prepare` (`🗓️scheduler/🟦️.ts`) calls `placementIdleCountV1` (`🗓️scheduler/⚖️placement/🟦️.ts`): eligible = compatible (`placementCompatibleV1`: not tried, not the requester, platform key incl. the pin `semio-pin`) AND headroom (`placementHasHeadroomV1`).
- "pinned to g1-m11" is the `semio-pin` property of the action: the requester submits one pinned action per worker it asks (`--on g1-m11`, or each candidate of `--on any` in turn). So `compatible` (printed with the pin left out) and `with headroom` (printed for the whole fleet) are fleet-wide numbers, while `eligible` is the intersection **with the pin**: 0 simply means "the one pinned worker has no room". The old text never said which predicate.
- Live evidence (load table `GET /v1/fleet/load`, read 09:12 with the repo reader): `test-file` declares **3072 MB** (`⚙️operations/🔣️catalog.json`, `capability test`). The scheduler places a remote operation against `min(freeMegabytes of the worker's capacity ledger, physical available - 1024 MB reserve) - committed`. Ledger free memory (the spare above the machine floor after the worker's own local builds):

  | worker | headroom (own admission) | ledger free MB | physical available MB | verdict for 3072 MB |
  | --- | --- | --- | --- | --- |
  | g1-m07 | false | 0 | 6657 | no headroom |
  | g1-m11 | false | 455 | 6582 | no headroom |
  | g1-m14, g1-m16, g1-m20 | false | 0 | 7324 / 3865 / 3433 | no headroom |
  | g1-m15 | true | 2531 | 7315 | memory (ledger) |
  | g1-m03 / g1-m10 | true | 2428 / 2816 | 8033 / 8311 | memory (ledger) |
  | g1-m02, g1-m06, g1-m13, g1-m08 | true | 3721 / 4311 / 3829 / 4510 | 8-9 GB | room (the 3 "with headroom" of the `any` run) |

  Not the suspects from the brief: not the live-cut/behind rule (that is a worker-side refusal after placement), not a generation or contract-version match (all 16 registrations carry the same toolchain `312cc5b2932fbb31` and `semio-checkout-test`), not activity.json, not an idle predicate. Every worker reports `availableMegabytes`, so the physical bound is not the cause today either. The refusing predicate is the **capacity ledger versus the declared 3072 MB** (plus the workers' own `headroom=false` while they run local work).
- Why `--on any` still asked g1-m15 and g1-m07: the client picks candidates from the fleet store (readiness) and only *prefers* idle workers from the scheduler table; it never excluded a worker the scheduler was going to decline. Each futile attempt costs an upload and a round trip (70 s for four attempts).
- The g1-m03 and g1-m10 declines without text are worker-side refusals after placement (`behind`: no live cut yet on workers that run older code) of the installed older client, which dropped the typed fault.

## The roster contradiction

`no worker is named g1-m07; Known workers: g1-m13, g1-m16, g1-server` was read at 08:08:36, seven seconds after the scheduler restarted (`startedAt 08:08:29`): the name lookup used the **scheduler's registered workers** (`fleetWorkersV1`, `/status`), which only holds the workers that re-registered so far. The `any` path uses the **fleet store readiness roster** (`replica.peers`). Two sources.

## Fixes (source; needs the coordinator's re-install)

1. Refusal names the predicate. `placementStandingPinClauseV1` (`⚖️placement/🗣️standing/🟦️.ts`) adds a closed clause to the decline: `... 0 eligible; g1-m15 excluded by memory: 2531 of 3072 MB`. States are a closed set (`requester|tried|platform|draining|slots|cooling|need|silent|pressure|headroom|memory|generation|physical|absent`), carry no remote text, and the CLI pattern `SafeSchedulerRefusal` (`🧬️schema/🔣️.json`) shows exactly that shape (and refuses a clause naming another worker).
2. Mixed generations degrade with a typed reason, not "0 eligible": `generation` (an older worker reports no free physical memory, which a remote operation is judged by), `physical` (physical memory above the reserve below the peak), `memory` (ledger), `absent` (pinned origin not registered, e.g. just after a scheduler restart). The `behind` detail prints `?` for every origin when the worker publishes no live cut at all (older daemon), `-` stays for a single missing cursor; texts en+de updated.
3. One consistent count: the standing (counts and per-worker rows) now judges headroom with the action's platform like `placementIdleCountV1` does (it ignored the physical bound before, so "N with headroom" could disagree with "0 eligible").
4. `--on any` no longer asks workers the scheduler row proves short: `remoteRoomMegabytesV1` + `rankRemoteWorkersByLoadV1` (`🔌️client/🟦️.ts`) set the candidate room from the fresh load row (own headroom false = 0, else min of ledger free and physical above the reserve; stale or unknown rows never exclude). When every candidate is short, the fault is `unavailable` with the new text `why.no-room` (en+de) listing each worker's room against the need.
5. One roster for names: `replica.roster()` (all origins of the fleet store, `🧭️replica/🟦️.ts`) is unioned with the scheduler roster for `--on <name>`; a store-known worker that has not registered yet now ends in the typed `worker-registration-missing` (text now explains restart/older code) instead of "no worker is named".

## Tests

- New `🗓️scheduler/🧪️tests/🗣️standing/pin-clause.test.ts` (4): memory, generation, physical, absent/open/unpinned; asserts standing headroom equals the idle count.
- `refusal-details.test.ts` + fixture `excluded` (clause shape accepted, foreign name and non-state token refused).
- `fleet-ranking.test.ts` (+2): room figures, no worker asked when all are short with the typed fault, named worker resolved through the store roster; expectation of the headroom-false row updated (now excluded when the need is above 0).
- `🧭️replica/🧪️tests` roster assertion; `zero-wait*.json`, `live-cut.test.ts` for `?`.
- Pre-existing failures I did not touch: `fleet-ranking.test.ts` "effective memory budget" and "incomplete named observations" (fake replicas without `namedSetup`), `H159` in checkout-test, scheduler "restarted worker replaces ..." (draining old registration).

## What the coordinator should expect after the install

`repo fleet run --on g1-m15 test-file ...` ends with `g1-m15: declined (refused; execution: no-idle-machine, No compatible worker ... 0 eligible; g1-m15 excluded by memory: 2531 of 3072 MB)`; `--on any` skips workers short of 3072 MB and runs on g1-m02/m06/m13 when they are placeable. Remaining structural point (not changed): a Mac mini with 16 GB keeps 0-4.8 GB of ledger spare while it builds locally, so a 3072 MB `test-file` budget places on few machines; per-file measured budgets (file budget table) would widen that.
