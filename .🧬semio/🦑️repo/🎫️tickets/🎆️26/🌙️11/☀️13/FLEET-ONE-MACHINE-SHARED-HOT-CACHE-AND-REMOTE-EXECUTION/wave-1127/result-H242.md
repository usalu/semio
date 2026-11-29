READY: /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H242/stage-B (repaired by H247 11:58, the cap test only; stage-B code unchanged). CAUSE: the last test of 🧯️cap/🟦️.ts asserted parentFootprint + the DECLARED aloneCapMegabytes (16384) <= the hard share of a 16 GB tree (5570): H82 (landed, result-H82.md) made aloneCapMegabytes the declared MAXIMUM and the alone cap per host `farmAloneCapV1(host)=min(declared,max(cap,floor(host*ceilingBasisPoints/10000)-parent))` (8530 on 16 GB; the pool takes it by default); H82 moved its own tests, H225/H231 fixed two sibling tests but this one stayed on the replaced constant model: red on live since H82. CHANGE: per host size (4, 8, 16, 24, 29, 32, 64 GB) the test now asserts cap <= farmAloneCapV1(host) <= declared maximum, parent + alone <= max(plan ceiling of the slice guard (lean ceilingBasisPoints), parent + cap), alone == min(declared, max(cap, room)) (all the room the ceiling leaves, i.e. maximal) and 64 GB gets the declared maximum; the sibling bound (parent + typical + cap in the 16 GB tree share) is kept; the independent oracle of the numbers is the farm-width Python oracle (alone, 7 hosts) which is in step with the same function. PROOF: strict tsc (library tsconfig) over the test with imports followed on an overlay: 0 errors; cap test file on a coordinator overlay (live files + stage B): 5 pass 0 fail (live: the one known red). Fleet gates for stage-B queued behind busy workers (typecheck passed earlier on g1-m12 for the unchanged code).
READY: SP/H242/stage-A (repaired by H246 10:30; cause: generations/🟨️.mjs 66,531 bytes over the 64 KiB bound. Repair: nextOwnerWaveV1, scaledOwnerWaveV1, absorbedWaveChangesV1 moved to new module 🕰️generations/📈️owner-wave/🟨️.mjs(+.d.mts) and carryCollectionsV1 to 🧮️carry-rows/🟨️.mjs(+.d.mts); generations file now 62,319 bytes (3.2 KB headroom, live was 65,526); adaptive-waves test and 🏡️resident reservation test (now in the stage, base from live) import the new module; behaviour unchanged. Proof: typecheck passed on g1-m12 through the land fleet port (stage as overlay); tests passed on g1-m07,g1-m12,g1-m11: adaptive-waves, reservation, wave-retention, build/🗂️suites/🧪️tests. Bases re-verified against live.)
READY (typecheck by the train's gate): two independent stages, land in any order, both independent of SP/H239/stage (different files):
- SP/H242/stage-A = /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H242/stage-A (7 files, bases = live at 09:40): adaptive wave size + later waves keep the discovered tests/policies + honest carry report
- SP/H242/stage-B = /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H242/stage-B (7 files, bases = live at 09:55): footprint classes of the farm pool
Touched tests ran (section 5). Cost 3 (parent memory) is only partly fixed, see section 3.

# H242: three more costs of the whole-graph read (11/29)
Deutsch: H242: drei weitere Kosten des Lesens des ganzen Graphen. Kurzfassung: (1) jede Welle zahlt 85-210 s feste Zeit und fiel nach jeder Welle mit mehr als einem Viertel Ableitungen auf 48 Projekte zurück (107 Wellen); die Größe folgt jetzt der gemessenen Zeit pro Projekt, die feste Zeit wird einmal pro Welle bezahlt, und spätere Wellen entdecken Tests und Richtlinien nicht mehr für den ganzen Graphen neu. (2) Ein Kind, das die Obergrenze um 8-50 MB überschritt, lief allein und entließ alle warmen Kinder; es wird jetzt in der nächsten deklarierten Klasse (1400 / 1820 / 2380 MB) neben den anderen wiederholt, eine gespeicherte Spitze nennt die Klasse von Anfang an. (3) Der Elternprozess hält 6,1 GB, der Bericht zählte 103 MB Zeilenlisten doppelt; die Ursache des Wachstums ist noch nicht gefunden (Abschnitt 3).

## 1. Per-wave fixed cost and the collapse to 48
### Evidence (read.1795940445964.log, [graph-wave] rows and [owners] lines; scripts T/🧰️scripts/H239/waves.py)
- Wave rows 1 and 2 (48 owners, 63 units): 470 s and 229 s; compute.projects only 290 s and 85 s; setup 100/52 s, tail 61/31 s, yield 0/46 s, release 7/2 s: the fixed part is 134-210 s per wave whatever its size.
- setup contains the shared-closure prime in a child: `[owners] shared closures primed in 44 s / 65 s / 14 s / 18 s` for the four waves of that read (50 recipes; 33 and 21 stale, then 0 stale). Floor with nothing stale: 14-18 s (child start + load), 44-65 s when 21-33 entries are stale because the fleet keeps editing the hot tool directories.
- tail (`compute.tail`, `discoverBuildGraphPartV1` after `discoverBuildProjectsV1`) re-runs per wave: environment, test discovery, policy discovery, test dependency edges, dangling check, metadata over ALL stubs.
- Wave size: every row after wave 0 has done 63 units; `nextOwnerWaveV1` returned the base 48 after any wave with `inferred*4 > size` (60 % re-inferred here). 5093 stale owners / 48 = 107 waves x 180 s = 5.35 h of fixed cost.
### Cause (file:function)
1. `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/🕰️generations/🟨️.mjs: nextOwnerWaveV1` collapse to the base, and its time fit used the whole elapsed time, so the fixed part counted as per-owner cost and shrank waves further.
2. same file, `buildOnce`: `spec.changed` is the membership change list of the whole read (`hint.live` is reused by every later wave). `🏷️retention/🟦️.ts: taggedOwnersRetainedV1` answers false as soon as that list holds one `.feature` or `📜️script.ts`, so EVERY wave re-discovers the tests and policies of the whole graph (`discoverTestOwnersV1` with all groups, `discoverTestBuildDependenciesV1`, `withholdDanglingTestProjectsV1`, the policy `createNodesV2` of all scripts) although wave 0 already re-discovered and stored them as tagged owners. Not measured on a real read (no whole read allowed); derived from the code and from the tail of 31-61 s in rows that infer 48 projects.
### Change (stage-A)
- `nextOwnerWaveV1({size,elapsedMilliseconds,inferred,basisPoints,variableMilliseconds})`: fixed = elapsed - variable (`compute.projects`, passed from `computePhases.projects`), next = size x (budget - fixed) / variable, bounded by size x growth (4 after a wave that re-inferred a quarter at most, new policy `ownerWaveGrowthInferring` 2 after one that re-inferred more), the maximum 960 and never below the base 48 (>= 9 workers of a farm round); no information about inference still returns the base. Shrinks in proportion, never collapses.
- `absorbedWaveChangesV1(paths, waves)`: from the second wave of a build the `.feature` and `📜️script.ts` paths are dropped from `spec.changed` (wave 0 absorbed them), so `taggedOwnersRetainedV1` keeps the tagged owners and those four discoveries are skipped. Published graph unchanged: the tagged owners of wave 0 are the same rows that every later wave would have produced again (the carry holds them; `replaceTags` becomes empty only for those waves).
- Parent report: `carryCollectionsV1` counted the shared `implementation.all` tail of every lazy row list once per owner (692 x 144 KB = the 103 MB "generation:carry.upserts" line); now once per distinct tail.
- Schema-first: policy numbers + bilingual descriptions in `🕰️generations/🧬️schema/🔣️.json`; fixture rows 18 + 4 in `🧪️tests/📈️adaptive-waves/🔣️.json` (schema extended), independent Python model `🐍️.py` (exact integer arithmetic), test compares model, fixture and function and checks the policy numbers equal the fixture's.
### Before / after
Model of the read of 11/29 (T/🧰️scripts/H242/simulate.py; 5093 owners, fixed 180 s, 4.6 s per re-inferred owner, 60 % re-inferred; "width" divides the per-owner time):
| farm width | old waves / hours (fixed part) | new waves / hours (fixed part) |
|---|---|---|
| 1 | 107 / 9.32 (5.35) | 23 / 5.22 (1.15) |
| 2 | 107 / 7.42 (5.35) | 14 / 2.82 (0.70) |
| 4 | 107 / 6.48 (5.35) | 10 / 1.64 (0.50) |
| 8 | 107 / 6.00 (5.35) | 9 / 1.11 (0.45) |
Real rows as fixture cases: wave 1 (63 owners, 48 inferred, 470 s of which 290 s projects) -> 126 (was 48); wave 2 (126, 760 s, 580 s projects) -> 156 (was 48). This is a model, not a measured read; the tail saving is additional and unmodelled.
### Not changed
The prime (14-18 s floor, 44-65 s when stale) is paid per wave; it needs a change detector to be skipped soundly (owners derive stale entries lazily in a child, N times). With about 10-25 waves it costs 3-25 min.

## 2. Cap overruns
### Evidence
log lines `above its cap of 1400 MB; it was stopped and X runs alone now`: block-plugin 1436, eurocode materials 1432 / structural 1419, cargo-workspaces 1408, flow-plugin 1425, framework-os-compute-ownership 1443, framework-os-mcp-rs 1448, framework-os 1402, kernel 1411: 8-50 MB over. Each re-run was ALONE.
### Cause
`🏊️project-farm/🏊️pool/🟨️.mjs: overrun` set `job.alone = true` for every overrun; `dispatchBlocked` (no job beside it), `requiresFreshSlot` (retires every warm idle child) and `solo` (no new child) then drain the farm. One constant `capMegabytes` for every project.
### Change (stage-B)
- Policy `capClassPercents [100,130,170]` and `capHeadroomPercent 20` (schema-first): classes of one child = 1400 / 1820 / 2380 MB below the alone cap (`farmCapClassesV1`); `farmCapClassOfV1(megabytes)` = first class that holds the peak plus 20 %.
- `overrun`: the measured peak names the next class; the job goes to the queue front with that cap and runs beside the others (`stats.escalated`); only a peak above the last class runs alone as before (alone-fresh contract kept), and a peak above the alone cap is the typed refusal as before. All 8-50 MB overruns above name 1820.
- Per-project class from history: a job whose payload carries `knownMegabytes` (the recorded peak, `enforcement.known`) starts in the class that peak plus headroom names (the constant 1400 only for projects without a record); `knownOf` counts a larger class in the farm's crowding check, so the booking the pool judges against `limitMegabytes` is the class, not the constant.
- Event `capped` text now says `retried with a cap of {next} MB` (en/de), fields `next`, `exclusive`.
### Proof, before / after
- Table in `🧯️cap/🔣️.json` (9 rows, caps 300/600, classes 300/390/510) evaluated by the independent model `🐍️.py`: per job reply / retried-reply / alone-reply / overrun, number of stopped runs, alone or not; the test also asserts `started <= 3 + stopped` for rows without an alone job (no warm child retired), classes equal `farmCapClassesV1`, `next` is a class, exclusivity of alone runs, and the class names of the real overruns above (1436, 1448, 1408, 1200 -> 1820, 1550 -> 2380, 1000 -> 1400).
- Micro-benchmark T/🧰️scripts/H242/bench-cap.ts (4 workers, 12 jobs of 300 MB scripted, one job of 1436 MB, cap 1400, three runs each): before: 5 children started, the heavy job ran alone, 0 jobs beside it; after: 4 children started, heavy job retried in the next class, not alone, 0-2 jobs ran beside it, `escalated` 1. The fixture jobs last 250 ms, so wall time is 1.1 s vs 1.2 s: the real saving is the warm children that stay (a cold child costs ~10 s CPU, cargo-workspaces alone cost 355 s of a 470 s wave); not measurable without a real read.
### Not changed
The host gate still books 1536 MB per child (`megabytes` of the pool, set in `🏊️project-farm/🟨️.mjs`, which SP/H239/stage also edits); a class-2 child therefore exceeds its booking by up to 300 MB until the gate learns classes: do it after H239 lands (`requestBuildFarmCapacityV1` per class).

## 3. Parent memory
### Evidence (wave rows and `after the wave` lines of read.1795940445964.log and read.1795937174090.log)
| wave | parent MB (footprint) | managed MB | note |
|---|---|---|---|
| 0 (5411 units) | 2623 | 1052 | |
| 1 (48) | 6122 | 1519 | footprint +3.5 GB, managed +0.47 GB |
| 2 (48) | 6175 | 1529 | |
| 05:40 read, waves 1..14 | 2783 -> 8093 | 1483 -> 4641 | managed +~230 MB per wave without a farm |
`graph: farm of 48 projects ... parent counted 1300 MB = the larger of declared 1300 MB and live 71 MB`: the admission counts the parent at 71 live MB because the sample is taken right after `release`, while the footprint is 6.1 GB.
### What the parent holds (census after waves 0..2)
generation:carry.upserts 103 MB (a phantom: see below), generation:wave.frontier 43 MB, carry.owners.reads 9 MB, carry.owners 4 MB, observation:scopes 7 MB, rowLogs.offsets 1 -> 3 MB (one sealed row log per wave, ~90k offsets each); heap census: strings 3.65 M -> 3.84 M, Array 1.31 M -> 1.41 M objects. The carried structures are < 200 MB of the 1.4-1.5 GB managed, the rest is outside the carry and not found by the logs alone.
### Found and fixed
`carryCollectionsV1` summed `tail.length x 160` for the shared `implementation.all` array once per owner: 692 entries x 144 KB = the "103 MB" that every `after the wave` line showed; the real lists are ids into row logs. The report now counts a shared tail once (stage-A).
### Not found, not changed (honest)
The growth of ~100-250 MB managed per wave and the 3.5 GB of footprint that is not managed heap (freed pages the allocator keeps) could not be attributed from logs; no streaming change was made without a heap profile. Next step with a real read: `SEMIO` heap snapshot after wave 1 and 3, compare the string table (`graphStringInternerV1`) and `rowTableV1`. The honest admission is not changed: the farm plan should count the parent at the managed bytes measured at the END of the last wave (1.5 GB here), not 71 MB after release, and the sidecar rule that stops a read at 2 x grant is H241's. With bigger waves (stage-A) the carry grows with the wave size only through row-log offsets (3 MB per wave) and the `later` name lists, both small.

## 4. What the next real read should show
- `[graph-wave]` rows: `done` increases by 126, 156, ... (not 63) after the first waves; at most about 10-25 waves for 5000 stale owners; `compute.tail` of waves 1+ clearly below wave 0 and below the 31-61 s of today when changes include features/scripts (a wave that infers few owners: tail of a few seconds).
- `[owners]` lines `farm of N projects`: N grows; `children busy B` >= 2 (H239) together with:
- `worker W held M MB while inferring P, above its cap of C MB; it was stopped and P is retried with a cap of 1820 MB`: no `runs alone` line for overruns below 2380 MB; no wave where cargo-workspaces takes minutes alone.
- `after the wave` lines: `generation:carry.upserts` now a few MB, not 103 MB.

## 5. Proof (what ran where)
- No worker was idle for 10 attempts of `run-proof.sh` (7 min); the 08:32 addendum allows one process at a time on the coordinator below load 45: ran on the coordinator, load 18-37, through `repo test-file` on a proof overlay (builder T/🧰️scripts/H242/make-proof.py, driver local.sh):
  - stage-A: adaptive-waves 36 pass / 0 fail; related files that import the staged generation module: wave-retention 3 pass, waves 8 pass, wave-progress 1 pass, plan-once 8 pass.
  - stage-B: cap file 4 pass / 1 fail: the failing one is `the declared caps agree with the declared peak ...` (Expected <= 5570.05, Received 17684) and it fails the same way on the LIVE file today (3 pass / 1 fail), a plan-stage policy value that moved, not this change; alone-fresh 1 pass (with `capClassPercents:[100]` in its pool policy so that the alone contract is still the one tested).
- Python models ran through the tests (`python3 -I`).
- Typecheck: NOT run (no typecheck window, 08:32 addendum): `READY (typecheck by the train's gate)`.
- Not run: the whole gate, a real read, tests of `project-nodes` (untouched), a host-gate booking per class.

## 6. Cleanup
Proof folders and W/🗑️generated/H242 removed, proof slot not taken by the local runs; kept: T/🧰️scripts/H242/{make-proof.py,prove.sh,local.sh,simulate.py,bench-cap.ts}. Live tree untouched, no process of anyone else touched.
