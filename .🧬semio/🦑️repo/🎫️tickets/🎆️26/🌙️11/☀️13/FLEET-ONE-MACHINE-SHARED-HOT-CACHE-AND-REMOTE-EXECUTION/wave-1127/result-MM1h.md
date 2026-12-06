ready to land: MM1h1 (10 files) + MM1h2 (6 files) queued, precheck OK; caveat: text wait-facts lines are not ported natively (JSON parity only)

## Stages
- MM1h1 /Users/ueli/semio-wave-sp/1204/MM1h/s1 (after N2d,A1d,A1Rb): Rust liveness twin (decideOwner, shrinkToObserved, treeFootprint, parseProcessTable) with Python-oracle vectors, job/UUIDv4 identity patterns in native agent-sessions validator, Notes arg fixes.
- MM1h2 /Users/ueli/semio-wave-sp/1204/MM1h/s2 (after MM1h1,MM1f2b,JH2b,A1Rb,HR2b4): native status reader uses liveness shrink for foreign grants, unitWaits keyed `<pid>-<brokerId>.json`, reconciled A1R+MM1f2b status files, new native-vs-TS status test.

## unitWaits cause
Three parts: the unit-wait files/fixture used `<pid>.json` while the TS scheme is `<pid>-<brokerId>.json`; the native pattern allowlist lacked the UUIDv4 brokerId and job patterns (so every grant with `job` was classed foreign "invalid"); stale fixture.

## Before / after (JSON field diff native vs TS)
- reachableMegabytes: 9982 vs 10110 -> identical
- foreign grant observedMegabytes: null vs 128 -> identical (liveness shrink)
- grants with job: wrongly foreign (invalid); agent/job/session/stats missing; headroom, unrealized, idleGrants, sessions differ -> identical
- queue (line, backfill, order refusal): identical (already in A1Rb twin)
- unitWaits: 0 vs 1 -> 1 vs 1
Native-vs-TS status test: 5 pass. Rust lib tests 17 pass plus identity-pattern test; TS liveness 13 pass.

## Caveats
- Text lines `wait-facts` (waitFactsV1/describeWaitFactsV1/hostWaitFactsLineV1) and "earliest start 600 s vs 599 s" differ natively; the new test is JSON only. Candidate follow-up MM1h3.
- Proven in an approximate chain overlay; chain has latent conflicts unrelated to this lane (HR2b2 law leaf drops exclusiveKey/occupied; admission, units, scheduler, land).
- Windows footprint is None by design.
