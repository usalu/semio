ready to land: DG4a (custody, 12 files) and DG4b (image yield, 7 files, after DG2f) queued; tsc 0 errors in stage files, 12 new tests pass, no regression against the 34 environmental baseline failures

# DG4: the collector keeps what is about to be reused (12/06)

## Dedupe (first section, as briefed)
- `W/result-DG1.md`, `W/result-DG2.md`, `W/result-OPS1.md`, DG3 stage dir `1205/DG3/{c,d,e,f}` and `queue.txt` read. DG1a (open ticket output trim) and DG2b (soft watermark) landed or queued and are untouched. DG2f (queued, 5 files) makes `collectUnitsV1` yield after the first unit to a waiting non-background build; it covers unit collection only. DG3 c/d/e/f (finished, NOT in `queue.txt`, OPS1d asks the coordinator to queue them) cover DG1c (image <= 32 GiB), DG1d (per-lease snapshot retirement, st_blocks), DG1e (bounded read-only disk diagnostic, no admission) and DG1f (machine state). I did not duplicate them: item 3 and the diagnostic of item 3 are DG3 d/e. DG4 owns items 1, 2 and the exclusive-image-lease half of 4.
- Existing and reused: `holdLaneV1` (30 min restart hold written only after a host-killed unit or a failure edit), `laneRetainedV1`/`planGcV1` (retained lanes go last), `cargoTestDeadlineV1` (one Cargo process already carries the preparation and execution deadline across `build-finished`, so the in-process path needs no change).

## Root cause
1. Prepared outputs: a separate `cargo test --no-run` run released its lane; between it and the run that executes the test the lane had no protection beyond "used a moment ago", and a lane in its own shard image is retired by `retireClampedLaneImagesV1` as an ordinary lane. Nothing said "these executables are about to be run".
2. V21: a measured warm lane (no flavour, not a product lane) used a few minutes ago had no protection at all: `laneRetainedV1` knew only the product prefix and the restart hold (30 min, written only after a kill or a failure edit); `retireClamped...` and the pool trim treat it as an ordinary lane. Every retirement was silent: no ledger, so reason and owner were unknowable.
3. Hub behind the exclusive image lease: `reclaimImageIfQuiescentV1` (detach, attach, settle poll up to the protocol bound), `relayoutRepositoryPartitionIfQuiescentV1` and `dismantleRepositoryPartitionShardsIfQuiescentV1` take `native-fixed-image:<dir>` exclusively and never asked who queued behind it.

## DG4a (stage /Users/ueli/semio-wave-sp/1206/DG4/a, 12 files, no after: precheck OK)
- Schema-first: `unit-cache/🧬️schema` policy `custody` (continuation window 30 min, continuation maximum 16 GiB, prepared hold 15 min, ledger file/bounds, reason/scope/custody enums) and `🧵️lane/🛡️custody/🧬️schema` (closed ledger row).
- Pure rules (`🛡️custody/🟦️.ts`): `laneCustodyKindV1` (prepared > restart-hold > continued > none), `continuationAllowedV1` (storage forecast: lane <= 16 GiB and free bytes >= the collector emergency floor), `cargoPreparesOutputsV1` (`test|bench` with `--no-run` before `--`), `retirementReasonsV1` (idle-age | pressure | demand | share).
- Prepared outputs held from `--no-run` through execution: `holdLanePreparedV1` writes `preparedUntilMs` (15 min); `listLanesV1`, `laneRestartHeldV1`, `claimLaneCollectionV1`/`removeLaneV1` and `readPoolV1` treat it as a hold, `retireClampedLaneImagesV1` leaves a prepared lane to the emergency floor; the next entry into the lane clears it. Wired in the Cargo ingress: `withRepositoryCargoLaneV1` gets `prepares` from `cargoPreparesOutputsV1(request.cargo)` and `withAgentLaneV1` sets the hold after the body succeeded.
- Bounded continuation: `planGcV1` treats a lane flagged `continued` (used within 30 min, `listLanesV1`) as retained while the forecast allows: it goes after every plain idle lane, never when the image is under the emergency floor or the lane is over 16 GiB. A clamped (write-refusing) image is deliberately not kept for continuation (existing contract: the clamped plain lane is recreated).
- Every retirement records reason + custody + bytes + owner: bounded JSONL ledger `<unit cache root>/retirements.jsonl` (1 MiB, rotates to 512 KiB), written by `removeLaneV1` (gc apply with `planReasonsV1`, pool trim `pool-bound`, fresh lane end `fresh-lane-end`, anything else `unattributed`, visible as such) and by the two lane-image retirements (`host-clamp`, `lane-gone`); owner = role, pid, command, `SEMIO_AGENT`; `readRetirementsV1` and en/de `retirementTextV1`.

## DG4b (stage /Users/ueli/semio-wave-sp/1206/DG4/b, 7 files, after DG2f: precheck OK)
- `🧰️maintenance/🙇️yield`: `buildsWaitForImageV1` (any non-background waiter in the arrival queue of `native-fixed-image:<dir>`, `leaseWaitingV1` of DG2f) and `createImageYieldProbeV1` (asks at most every `ImageYield.checkMilliseconds` = 1000, keeps a yes).
- `reclaimImageIfQuiescentV1` declines before taking the exclusive lease and stops at the next safe point (the existing `check` between detach, attach and every settle poll; cleanup still re-detaches) with the new typed skip reason `build-waiting`; relayout and a waitless dismantle decline with their existing `busy`; `compactOnIdleV1` maps `build-waiting` to `busy` (not stamped, tried again).
- DG2f covers `collectUnitsV1` only; this is the image-lease half (DG1f2 of result-DG2).

## Not changed (numbered follow-ups)
1. DG4c: queue DG3 c/d/e/f (OPS1d) and then yield `cargoIncrementalReclaim`'s shared-read hold and the exclusive `growElasticImage*` sections the same way (probe in their `check`); `⌨️command` is held by DG3 c/e/f, so no `after` was possible.
2. DG4d: `repo cache retirements [--language]` command printing `readRetirementsV1` (the reader and texts exist, the command file is DG3's `⌨️command`).
3. DG4e: the DG3c oversize-image retirement (`retireOversizeImagesV1`) must call the continuation/prepared check of the lane images it dismantles and record its retirement with `recordRetirementV1` (DG3c is unqueued).
4. Continuation also for `retireClampedLaneImagesV1` needs a shrink-in-place instead of retirement (a clamped image refuses the retry's writes anyway); not changed.

## Proof
- New tests: custody 8 pass, yield 4 pass (JSON vectors, independent Python oracle, en/de report text).
- tsc over the 12 staged TS files: 0 errors (no casts that silence the checker; the test widens received values to string/unknown).
- Baseline overlay without DG4: 495 pass / 34 fail. Stage overlay full run showed 13 extra failures; 12 were cwd-removed and shared-overlay races (ENOENT process.cwd, tests that pass alone), re-run in isolation: 89 pass, 1 fail (clamped retention, needs `repo tools exec`, fails in baseline too). The collection-count failure came from a run started before the final test fix.
- Precheck against the H403 queue: DG4a OK, DG4b OK. Queued atomically.
