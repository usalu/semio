ready to land: /Users/ueli/semio-wave-sp/1204/PN1/stage

# PN1 (12/04 13:50): why a land gate is "pinned to one machine" and runs here

## Finding
- No gate is pinned by design. `landRemoteFleetV1` sets no `target.worker`. In `offloadCheckoutTestV1` (`🚀️offload/🔬️checkout-test/🔌️client/🟦️.ts`) the unpinned try runs first. When it ends with `worker-policy`, `queue-timeout` or `no-compatible-worker` (the machine the scheduler chose refused: "not ready for gate"), the fallback pins `peers` one at a time.
- `peers` come from `replica.peers()`: every Ready machine of the platform, shuffled randomly, with no idea who has room. `maximumCandidates` is 4, so the fallback asks 4 random machines. With 14 compatible and 1-2 with room (the Rust line of B115344: 17 workers, 14 compatible, 1 with headroom), the chance that the 4 picks contain the one machine with room is about 4/14; with 2 with room it is about 50%.
- The scheduler's decline of a pinned attempt counts only the pinned worker as compatible. The final decline therefore reads `1 compatible (pinned to g1-m06), 5 with headroom` or `0 compatible (pinned to g1-m15), 6 with headroom`: it describes the last random pin, not the fleet. That text is what looked like a single-machine pin.
- Not the cause: snapshot or seal affinity, generation, CAS inputs. The overlay delta travels as input files through the CAS; the replica cut is checked by the worker, not by placement. Platform keys only exclude g1-m04 (linux) and g1-m05 (windows).
- Measured today (`repo fleet status --section offload`): 3661 fell back, 1039 refused, `worker-policy` 235, `no-idle-machine` 230, `queue-timeout` 270. 14 of 18 workers are Ready, and most sit at warden guard/danger with 2.7-7 GB free (FC1 explains why few have room). So few machines have room, and the fallback must find exactly those.

## Fix (staged)
The scheduler is the only place that knows who has room, so the client now asks it.
- `⚖️placement`: `placementRankedOriginsV1` lists the workers that are compatible and have headroom for the gate need, least loaded first (`placementScoreV1`, ties by origin). It is the `candidates` list of `placementIdleCountV1`.
- `🗓️scheduler`: `rankedFor(requester, class, declaredMegabytes)` builds the probe platform the checkout gate sends (offload, checkout-test format, need class) and reserves nothing. `undefined` for an unknown class.
- `🖥️server`: route `GET /v1/fleet/ranked?origin=&class=&peak=` answers `{origins}`; 400 without origin or with an unknown class. Signed like `/v1/fleet/idle`.
- `🚦️admission`: `fleetRankedOriginsV1` is the signed client call; `undefined` when no scheduler answers.
- `📐️policy`: `checkoutTestPinOrderV1(peers, ranked)` keeps the Ready machines the scheduler ranks, in its order, and only those. Without a ranking the ready order stays as before.
- `🔌️client`: the pinned fallback uses it (port `rank`, default is the scheduler call with the checkout as workspace). A failing or absent ranking keeps the old order. An explicit `target.worker` or `target.platform` is unchanged.

No schema or text file is touched, so it does not collide with H445A0.

## Proof (one overlay at nice 15, `BUN_RUNTIME_TRANSPILER_CACHE_PATH=0`, deleted afterwards)
- Fails before the fix: the new test `pinned tries go to the machines the scheduler ranks as having room...` fails with the old client (pins m01..m04, none has room, outcome `local`) and passes with the new one (pins `[undefined, "g1-m08"]`).
- Independent oracles: `🥇️pin-order/🐍️.py` (Python) for the pin order on 200 random rankings; the existing Python placement oracle (`🐍️oracle/🐍️.py`) now also computes the ranked list and compares it on 400 random scenarios.
- Touched tests: checkout-test tests, scheduler, need-and-wait, finals, placement, scheduler tests, three new ranked tests (placement/scheduler, admission, server route): 89 pass; the `finals` file timed out once in an afterAll hook under load and passes alone (5 pass).
- Stage-restricted typecheck with 54 importers (65 files): 0 errors in touched or importing-by-me files. The 16 remaining errors are in untouched files (`fleet-ranking.test.ts`, `ready/🟦️.ts`, `invocation/*`, `preflight/*`, `headroom`, `acquisition`, `launcher`) and are not caused by this stage.

## Queue
`PN1 /Users/ueli/semio-wave-sp/1204/PN1/stage LP1b` right after UC1. No queued stage holds these 8 live files; base hashes are the live bytes at 13:45.

## Not done / open
- The unpinned try still takes the scheduler's choice even when that worker refuses at once (`worker-policy` 235). A cool-down already drops refusing workers from the ranking, so the pinned retry skips them.
- The gate result still waits `remote.waitSeconds` only when the scheduler predicts room; see FC1 for the memory saturation behind most local runs.
