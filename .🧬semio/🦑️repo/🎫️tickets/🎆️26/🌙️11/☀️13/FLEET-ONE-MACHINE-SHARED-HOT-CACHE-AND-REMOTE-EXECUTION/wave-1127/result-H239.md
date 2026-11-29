READY (typecheck by the train's gate): /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H239/stage (4 files, bases = live at 09:30; independent of every other staged change that touches the pool; touched test run on a worker, see section 5)

# H239: where the time of the whole-graph read goes (11/29, read 41605, started 08:30:58)
Deutsch: H239: Wohin die Zeit des Lesens des ganzen Graphen geht. Kurzfassung: die Farm läuft in der Praxis mit EINEM Kind gleichzeitig. `farmHeldV1` misst den ganzen Prozessbaum (Elternprozess + Kinder) gegen 85 % der Rebuild-Zusage von 3072 MB (2611 MB), der Elternprozess allein hält aber 2,6 bis 6,2 GB: die Farm ist von der ersten Welle an dauernd "gehalten" und verteilt nie eine Arbeit neben eine laufende. Gemessen: in 478 von 478 Pool-Momentaufnahmen der Protokollzeilen läuft genau ein Kind (0 mal zwei oder mehr), bei 122 davon sind Kinder untätig und Aufträge in der Warteschlange. Der Eingriff: die Kinder werden an dem gemessen, was das Rechner-Tor für sie gebucht hat, nicht der Elternprozess an seiner eigenen Zusage.

## 1. Measurements (scripts: T/🧰️scripts/H239/{waves.py,parks.py,series.py}; read-only on the logs)
### 1a. Per wave, seconds by phase (parent view; `phases` of the [graph-wave] rows; compute.* = inside compute)
Current read (41605, farm of 8-9 workers announced):
| wave | units done/total | size | s | parent MB | farm w/p/a | compute | plan | prime | setup | projects | tail | yield | fragments |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 5411/10456 | 5411 | 1388 | 2623 | 9/363/4 | 820 | 343 (facts 282) | 41 | 87 | 515 | 177 | 0 | 58 |
| 1 | 5474/10471 | 63 | 470 | 6122 | 8/48/1 | 463 | 0 | 0 | 100 | 290 | 61 | 0 | 1 |
| 2 | 5537/10486 | 63 | 229 | 6175 | 8/48/0 | 175 | 1 | 0 | 52 | 85 | 31 | 46 | 1 |
| 3 (192 owners) | still running at 09:22: 930 s after its start, not published | | | | | | | | | | | | |
Totals of the first 3 waves (2087 s): compute 1458 (70 %), of it projects 890 (43 %), tail 269 (13 %), setup 239 (11 %); plan 344 (16 %, all in wave 0: plan.facts 282); start 66, fragments 61, yield 47, release 46, membership 41, prime 41.

05:40 read (no farm, file read.1795937174090.log, 14 waves, 7097 s, 7305 units = 3706 units/h): compute 6274 s (88 %), of it projects 4676 (66 %), setup 722 (10 %), tail 646 (9 %), plan 269 (4 %, wave 0), fragments 251 (3.5 %), release 120. Wave sizes 5411, 384, 63, 528, 208, 207, then 63 x 8. Seconds per 63-unit wave 78 to 1134; the long ones are single projects (wave 10: projects 1008 s of 1134 s). Parent MB climbed 2783 to 8093 (grant 3072).
Older reads for comparison: read.1795922466783.log 19 waves, 13227 s, 5141 units/h; read.1795927241740.log 5 waves, 4385 s.

### 1b. Which projects park and for how long (parks.py: the largest `has run N s` per project and reason)
- 05:40 read (parent alone): 28 projects, 8311 s summed "inferring in this process (one thread: closure walks and hashing hold it)", 2765 s "resolving closure references in the parent"; largest repo-test-domain 1324 s (closure refs) + 1001 s (inferring), repo-lib 1077, repo-graphql-rs 871, repo-move-rs 732, repo-providers-rs 731, repo-move-go 592, repo-languages-rs 495, repo-test-dotnet 419.
- 04:22 read: framework-os-dev 1916 s + 570 s, puzzle-2d-rs 609, framework-plugin 315.
- current read: 12 projects, 2.5 min each at most so far: look/verify/infer waits of 122 to 314 s (block-plugin 314, block-2d-rs 311, block-3d-rs 249, norm-eurocode-plugin 249).
So with the farm the long single-thread derivations of the parent are gone (no "resolving closure references in the parent" row in the current log), but the waits moved: `waiting for a farm child ...` 2310 s summed vs `inferring in this process` 743 s.

### 1c. Is the parent thread the bottleneck now? No (measured 09:08-09:25)
- Parent 41639: CPU time 13:18 min in 37:50 min of life = 35 % of one core (`ps time`), `top` samples 0 / 23 / 36 %. `sample` of its main thread (8 s): 5384 of ~8000 samples busy in JIT code, the rest idle: it works when it is scheduled, and the host (load 28-34 on 10 cores) gives it a third of a core. It is a symptom of the load, not the limit.
- Children (`bun --eval`, ppid 41639): only 3 of the 8 slots hold CPU time (4:02, 2:27, 0:20 min at 09:08; 1:54 and 1:44 later); the other five have 3 s CPU in 13 to 19 minutes: they were started and never worked.
- Pool snapshots (the `children busy B, idle I, ... queued jobs Q` list inside every `is parked` line, 528 snapshots by 09:22): busy = 1 in 478, busy = 0 in 50, busy >= 2 in 0. 122 of them have an idle child and queued jobs. This is the cause (section 2).

### 1d. Owners counter versus waves
`finish N/5093` (owners) counts owners finished inside the CURRENT inference wave of the whole read, `done/total` of the wave row counts units (owners incl. the cheap non-project units). The first wave takes 5411 units (the non-project owners, plus 363 projects); every later wave takes `nextOwnerWaveV1` owners: 48 base; times 4 after a wave that inferred none; back to 48 after a wave where more than a quarter was inferred (`inferred*4 > size`). In this read 60 % of the owners of wave 3 are real inferences (workspace files were added/removed at start: 25972 stale facts, 5093 projects stale), so waves fall back to 48-63 units and each pays its fixed cost: setup 52-100 + tail 31-61 + yield 0-46 + release 2-7 = 85-210 s per wave regardless of size (wave 2: 134 s of 229 s fixed). That is the second lever (section 4).

### 1e. Cap overruns and the alone queue (log lines `above its cap`, `a job runs alone`)
11 workers stopped above the 1400 MB footprint cap in 50 minutes (block-plugin 1436, eurocode structural/materials 1419/1432, cargo-workspaces 1408, flow-plugin 1425, framework-os-compute-ownership 1443, framework-os-mcp-rs 1448, framework-os-kernel 1411, ...). Every one of them is dropped after its work and re-run ALONE (`dispatchBlocked`: no job beside it; `requiresFreshSlot`: every warm idle child is retired): cargo-workspaces alone took 355 s of the 470 s of wave 1. The cap 1400 MB is "930 MB peak of the first cold Rust owner + half again" (plan-stage schema); framework-os-* and block-* owners peak at 1.41-1.45 GB. Not changed here (section 4).

## 2. The cause, with file:function
`🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/📦️project-nodes/🏊️project-farm/🟨️.mjs: farmHeldV1` (the `hold` of every pool, line ~157 `hold: () => farmHeldV1(...)`), consumed in `🏊️pool/🟨️.mjs: pump/dispatchBlocked` (`busy > 0 && held` stops every dispatch beside a running job).
- `farmHeldV1` answers true when `tree footprint (parent + all children) - freed + one child (1200 MB) > grant x hardPercent` with grant = the rebuild grant of the read (3072 MB), i.e. 2611 MB. The parent of this read alone is 2623 MB (wave 0), 6122 and 6175 MB (waves 1, 2) per the wave rows. So the farm is "held" from the first project to the last: the pool dispatches only when no child is busy, one job at a time, whatever the width: the 9 workers of wave 0 and the 8 of waves 1-3 behave as one lane (busy = 1 in 478 snapshots).
- This is the third place with the same defect that H225 removed from the width plan and the lease: the parent's grant counted as the funds of the children. The children are booked by the host gate one by one (`requestBuildFarmCapacityV1`, "admitted exec with 2 of 9 jobs"), so the grant of the parent says nothing about them; the pool's own hold judged the sum against it. H225's own table row "32 GB / grant 3072 / parent 3500 -> 0 / 9" stops at the plan; the hold was outside its stage.
- Why the previous reading ("the parent's single thread holds it") fit the log: the parked lines for `inferring in this process` and the `parentMegabytes` column are real, but the farm was never doing work in parallel, so the wall time of every wave was the serial sum of the child jobs plus the fixed per-wave cost.

## 3. The fix (stage SP/H239/stage, 4 files, bases = live)
`🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/📦️project-nodes/🏊️project-farm/`
- `🟨️.mjs`: `farmHeldV1(gate, allowance, meter, release, funded?)`: with `funded = {megabytes, parent}` the farm is held when `max(0, tree - parent) + one child > funded.megabytes x hardPercent` (the children alone against what the host booked for them: sum of workers x booked megabytes of the pools); without `funded` the old rule stays (a farm inside the grant of this process, one worker). New `fundedChildrenV1(pools)` (undefined when no pool came from the host) and a second meter for the parent alone; the pool of `start({source, workers, megabytes})` passes `fundedChildrenV1(pools)`.
- `🟨️.d.mts`: the fifth parameter.
- `🧪️tests/🛑️hold/🟦️.ts`, `🔣️.json`, new `🐍️.py`: eight fixture rows (the read's own numbers: parent 2623 / 6122 / 6175 MB, 0 to 9 children, 2 or 9 booked) evaluated by an independent Python model of both rules (the model re-derives tree rule and funded rule from the hard share and the child allowance; the test checks that the fixture states the declared hardPercent 85 and allowance 1200): the funded rule frees 4 rows the tree rule held and keeps holding 3 rows whose children used up their booking; plus a real-pool test (4 workers, 8 jobs of 120 ms, parent 6122 MB, grant 3072 MB): tree rule overlap 1, funded rule overlap >= 2.
Output of the graph is not touched (scheduling only): the farm results are the same rows whichever child computed them; no schema record, no new number, no text.

## 4. Expected speed-up, what is NOT fixed, what the next real read must show
- Before/after in the pool test (real farm processes, fixture jobs): tree rule: 1 job at a time (overlap 1); funded rule: jobs side by side (overlap >= 2 of 4 workers; the test file ran 1.4 s for both runs of 8 jobs). Real read: the farm-bound part of a wave (`compute.projects`, 66 % of the 05:40 read, 43 % so far now) can drop by up to the number of children the host admits (2-4 now: "admitted exec with 4 of 8 jobs: the host cannot carry more right now"; 9 when memory frees) but not below the parent's own serial share (adopt/store, fragments 1-60 s per wave) and the cap-overrun serialisation (11 events so far). Honest estimate: 2-3 x on `compute.projects` at a load of 30; not measured on a real read.
- Not fixed, in order of value (each a separate decision):
  1. The footprint cap of a child (1400 MB, `capMegabytes`) kills a job that reaches it by 8-50 MB and re-runs it alone, draining the farm and retiring every warm child (`requiresFreshSlot`): 11 events, cargo-workspaces 355 s. A soft cap that holds until the host is short or an escalated cap (about 2100 MB) is reached, with an independent model row set, removes most of them; it also needs the `alone-fresh` contract kept for the real alone run.
  2. The per-wave fixed cost 85-210 s against a base wave of 48: waves return to 48 whenever more than a quarter was inferred (`nextOwnerWaveV1`). With a working farm the wave need not stay at 48 for the memory of the parent (the inference lives in the children); with 5000 owners left, 104 waves x 134 s = 3.9 h of fixed cost against 6 waves of 960 = 13 min.
  3. Parent memory: 6.1-6.2 GB against a grant of 3072 MB after waves 1 and 2, the sidecar stops a read at 2 x grant (6144 MB) with host pressure and no wave for 300 s: waves of 229-470 s are inside the window only barely. Bigger waves make this worse until the parent releases what the carry keeps (`generation:carry.upserts` 102 MB, `wave.frontier` 43 MB are small; the footprint is mostly freed pages, 1.4 GB managed).
  4. Cold child start: every fresh child loads the closure graph (about 10 s CPU, H60 finding 2) and the alone run retires all warm ones.
- Log numbers to compare in the next real read (read.log, `[graph-wave]` and the parked lines):
  - `children busy B` in the parked lines: busy >= 2 must appear (today 0 of 528); `queued jobs` with `idle` must stop co-occurring.
  - `phases.compute.projects` per unit: today 0.8-4.8 s per unit at 48-192 owners (wave 1: 290 s / 48; wave 2: 85 s / 48; wave 3: still open after 930 s / 192, which is the alone-queue case).
  - `farm.workers` stays 8-9; children with CPU time: all slots, not 3 of 8 (`ps -axo pid,ppid,time` for ppid = the read parent).
  - Wave seconds of the 48-unit waves: 229-470 s today.

## 5. Proof (what ran where)
- Stage-restricted typecheck: NOT run (the 08:32 addendum forbids live-table windows; no overlay typecheck made in the time): hand over as `READY (typecheck by the train's gate)`. The new test code uses `as never` for the partial gate/meter objects like the existing hold test and typed JSON rows.
- Worker run (overlay of the stage, builder T/🧰️scripts/H239/make-proof.py, driver prove.sh; proof slot held and freed; the test locates its python model and fixture by the proof path because the overlay executes the proof copy at the live path: overlay artefact only): **PASSED on worker g1-m11: hold test file 8 pass / 0 fail (the two new tests included; an earlier run on g1-m07 failed only on the overlay artefact above and was re-run with the proof paths).**
- Not run: the other test files that import `farmHeldV1` (`🥇️first-child`): the signature gained one optional trailing parameter, nothing else of it changed; the whole gate (the train); a real read.

## 6. Cleanup
Proof folder and `wave-1127/🗑️generated/H239` removed at the end; kept inputs: T/🧰️scripts/H239/{waves.py,parks.py,series.py,g.py,make-proof.py,prove.sh}. Live tree untouched; the running read (41603/41605) untouched: the only contact was a read-only 8 s `sample` of the parent thread and `top`/`ps`.
