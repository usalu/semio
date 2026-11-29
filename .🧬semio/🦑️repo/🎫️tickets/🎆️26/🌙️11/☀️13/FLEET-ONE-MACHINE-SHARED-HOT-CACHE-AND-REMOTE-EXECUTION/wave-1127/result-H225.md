READY: SP/H225/stage (two farm tests fixed by H231; typecheck g1-m03 07:5x-08:07, 65 s, 1 test passed; stage.json bases = live, 11 of 11)

# H225: why the whole-graph read runs with farm workers 0 (memory)
Deutsch: H225: warum das Lesen des ganzen Graphen mit Farm-Arbeitern 0 (Speicher) läuft. Kurzfassung: der Speicherplan zählte die Zusage des Elternprozesses (3072 MB) als Geldgeber der Kinder, obwohl das Rechner-Tor jedes Kind als eigene Zeile bucht, und der Pfad der Zuteilung (reserveFarmV1) kannte die Stichprobe der Obergrenze gar nicht; beides ist behoben, jede Charge nennt ihre Eingaben in einer zweisprachigen Zeile.

## 1. Cause, with numbers (read from code and read.log, nothing started)
Two defects, the second one H211 did not see:
1. **The cap and the lease plan from different inputs.** project-nodes samples the free memory once and passes `planFarmWorkersV1({availableMegabytes})` as `maximumWorkers`. Then `openProjectFarmV1` (project-farm line 119) calls `reserveFarmV1` WITHOUT the sample and without anything else; its `roomOf` plans against the bare grant: host = 3072 / 0.4 = 7680 MB, free = 7680 x 0.4 x 0.85 - 1300 = 1311 MB < 1400 (child cap) = 0 workers, `lease.workers < 1` prints `graph: inferring N projects in this process (memory)`. So even at the 4203 MB spare of 05:54, where the cap alone said 4, the lease said 0: serial on EVERY batch of a 32 GB host that holds a grant of 3072 MB, whatever the sample. The 89 MB shortfall at spare 0 is the same arithmetic, but the sample was never the decisive input.
2. **The model counted the parent's grant as the funds of the children.** A grant of 3072 MB x 0.85 = 2611 MB can never fund the parent (1300 declared) plus one child at its cap (1400): 2700 > 2611, "too small by construction" for a model in which the children live in the grant. They do not: `requestBuildFarmCapacityV1` books every child as its own elastic batch row of the same ledger (holder = the parent's grant, 'nested'), and the gate admits them one by one against the real free memory. The tree-share arithmetic is the plan limit of the SLICE GUARD of a host below 24000 MB (it judges the tree); on a serving host (>= 24000 MB, the coordinator) there is no limit, and narrowing the farm by the parent's grant re-introduced one. The parent's real state (parentMegabytes 3526 to 5457 in read.log, live bytes managedMegabytes 1951 to 3329) is 1.3 to 1.8 x the grant; subtracting it from the sample would count it twice, because the sample already contains it.
- (a) Decision: the grant is not too small by construction and must not be grown by k children (that would book the children twice: the grant and their own rows, the third book H185 warned about). The farm asks the gate for the CAPACITY of the host and the gate admits the children when they fit; the parent's own booking stays what history says (learning, not touched).
- (b) The constant 1300 is `parentFootprintMegabytes`, measured on a slice worker (1251 to 1333 MB) and valid there. It is now a floor: the parent counts as max(1300, live bytes of the parent (`liveBytesV1`, H151's notion)). The live bytes, not the physical footprint, because the footprint keeps freed pages (a collection freed 7.7 GB and the footprint stayed at 12.1 GB).
- (c) A batch lasts 800+ s and the decision was taken once. Now the width asked of the gate is the capacity (sample taken as if every other holder had left), so the gate decides when each child fits and workers join late inside the batch (the pool path 'waiting' -> `start` -> `listener(loops())` already existed). `fundedNow` false makes the first request ordinary (waits for free memory) instead of essential (may start despite a shortage). The decision and its inputs are one bilingual line per batch (Messages.farm).
- (d) See the table.

## 2. Before / after (numbers from the independent model, oracle and fixture rows; coordinator: 10 cores so the cpu bound is 9, work bound 192/6 = 32)
| host | grant | free above floor | parent live | before: cap / lease -> farm | after: now / asked of the gate | |
|---|---|---|---|---|---|---|
| 32 GB | 3072 | 0 | 3500 | 0 / 0 -> serial (memory) | 0 / 9 (first request ordinary: waits) | the failing batch |
| 32 GB | 3072 | 4203 | declared 1300 | 4 / **0** -> serial (memory) | 4 / 9 | lease defect |
| 32 GB | 3072 | 4203 | 4000 | 4 / **0** -> serial | 3 / 9 | |
| 32 GB | 3072 | 4203 | 5400 | 4 / **0** -> serial | 3 / 9 (a parent above its grant is no second cut of the sample) | |
| 32 GB | none | any | any | no limit / no limit | no limit / no limit (unchanged) | serving host |
| 16 GB | none | - | 1300 | 4 / 4 | 4 / 4 (unchanged) | slice worker |
| 16 GB | none | - | 3900 | 4 / 4 (tree then stopped by the guard) | 1 / 1 (never above the share of the whole host less the parent) | safer |
| 16 GB | 3072 | 0 | 1300 | 0 / 0 -> serial | 0 / 4 (waits for the gate; the guard still bounds the tree at 4) | |
| 16 GB | 3072 | 4203 | 3900 | 4 / 4 | 1 / 1 | |
| 8 GB | none | - | 1300 | 1 / 1 | 1 / 1 | |
On 16 GB serial stays the answer when memory is short: the gate admits nothing while memory is short, the first request is not essential when nothing is funded now, and the guard's tree share is applied on top of the funds on every host below 24000 MB.

## 3. What changed (stage: 10 files, SP/H225/stage, bases = live 10 of 10)
All in `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/`:
- `🧠️memory/🪜️plan-stage/🧬️schema/🔣️.json`: policy description (funds counted once, capacity vs funded now, late joiners), new bilingual `Messages.farm`. No new number.
- `🧠️memory/🪜️plan-stage/🟨️.mjs` + `🟨️.d.mts`: `farmWidthV1` counts the funds once (`grantedHostMegabytes`, `parentMegabytes`; the own part never below zero); `planFarmWorkersV1` takes `liveMegabytes`, applies the guard of a host below the serving size on top; new `farmPlanV1` (capacity, funded now, the fields of the log line); `reserveFarmV1` takes `availableMegabytes`/`liveMegabytes` and plans the width of the cap it was given.
- `🕸️graph/📥️inference/📦️project-nodes/🟨️.mjs`: one sample + live bytes per batch via `planProjectFarmV1`, logged, passed to the farm.
- `🕸️graph/📥️inference/📦️project-nodes/🏊️project-farm/🟨️.mjs` + `🟨️.d.mts`: options `availableMegabytes`, `liveMegabytes`, `fundedNow` (default as before) passed to the lease and to the first request.
- Tests: `plan-stage/🧪️tests/📐️farm-width/{🟦️.ts,🐍️.py,🔣️.json}` (30 rows, independent Python oracle computing now and capacity from the schemas; rows incl. the exact failing case 32 GB / grant 3072 / spare 0 and spare 4203 with live 0, 3500, 4000, 5400; 16/8 GB rows; lease test: a lease planned with the plan's sample gets 8, one without it 0; log line test en+de, no number lost); `🕸️graph/🧪️tests/🏊️cooperative-farm/🟦️.ts` (one stale source-grep expectation re-pointed to the new wiring).

## 4. Proof (what ran where)
- Land typecheck, stage-restricted (H155 make-typecheck-proof, budget-table mutex held, proof slot held): **PASSED**, 1 test, worker g1-m03, 60 s. Table restored byte-identical (cmp), paths strictly ascending, mutex removed.
- Touched tests on idle workers (overlay of the stage + unchanged importers rewritten to it; overlay builder `T/🧰️scripts/H225/make-proof.py`, driver `prove.sh`): farm-width 10/0 (g1-m03), tree-plan 7/0 (g1-m15), host-matrix 7/0, project-farm main 30/0, project-farm hub 3/0, first-child 5/0, one-worker 2/0, project-farm lean 2/0, memory lean 6/0, parent-budget 15/0, cooperative-farm 2 pass 1 fail, plan-stage main 11 pass 1 fail.
- The 2 failures are red on live too (baseline on workers, unchanged live files): cooperative-farm 'a 16 GB Mac gets 4 workers' (non-child branch, 3 on live as well) and plan-stage 'a farm child that runs alone may reach the declared cap' (8530 vs 16384 on live as well). Not caused by this stage, not touched. The cooperative-farm source-grep expectation that was already stale on live ('maximumWorkers:planFarmWorkersV1({workerMegabytes:...})') now matches the wiring and passes.
- First overlay run had tree-plan red (5): artefact, the unchanged walk-farm module imported the live plan-stage (a second module instance with its own reservation map); fixed by adding it to the overlay, then 7/0.
- NOT run: whole-gate / `repo land check` (the train); footprint main test (54 tests; it opens farms but passes no new option; ran for H201 before); no real read.
- What the fixture proves: the planner is the model on 30 rows, the lease plans the cap's width, the line is typed and bilingual. What only the next real read shows: that the gate really admits children on the coordinator (grant held, load 35 to 45), and what the parent does without `budgetBytes` once a farm exists (project-nodes passes a parent budget only when there is no farm: with a farm that has no ready worker yet the parent runs unbudgeted until children join; watch `parentMegabytes`).

## 5. Log line to look for in the next real read (one per batch, stderr and read.log, before 'graph: waiting' / 'farm' lines)
- en: `graph: farm of 192 projects: 0 workers fundable now, up to 9 as memory frees (host 32768 MB, rebuild grant 3072 MB, free above the 4096 MB floor 0 MB, parent counted 3526 MB = the larger of declared 1300 MB and live 3526 MB, one child up to 1400 MB, load cut ∞); the host gate admits the children one by one`
- de: `Graph: Farm für 192 Projekte: 0 Arbeiter jetzt finanzierbar, bis zu 9, sobald Speicher frei wird (…)`
- Success = this line followed by `graph: farm waiting` / worker start lines, and `"farm":{"workers":N>0` in the next [graph-wave] rows; `inferring N projects in this process (memory)` should no longer appear on a 32 GB host.

## 6. Cleanup
Proof folders and `wave-1127/🗑️generated/H225` removed; kept inputs: `T/🧰️scripts/H225/{make-proof.py,prove.sh,baseline.sh,tc.sh}`. Slots and the budget-table mutex freed. Live tree untouched; running read (pids 54377/54384) not touched.
