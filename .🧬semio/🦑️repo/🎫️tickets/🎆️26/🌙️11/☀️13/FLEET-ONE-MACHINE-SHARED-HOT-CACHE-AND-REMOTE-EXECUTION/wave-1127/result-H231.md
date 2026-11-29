READY: SP/H225/stage (two farm tests fixed; typecheck passed on worker g1-m03)

# H231: the two red farm tests of the H225 gate (11/29 07:45)
Deutsch: H231: die zwei roten Farm-Tests des H225-Tors. Beide Tests prüften Zahlen eines ersetzten Modells (Konstante statt Rechnergröße); der Code stimmt, die Tests prüfen jetzt die Grenzen je Rechnergröße, mit unabhängigem Python-Modell.

## Cause per test (both red on live before H225; the stage code was right)
1. cooperative-farm "… bounded by the share of the host": asserted `planFarmWorkersV1(16 GB, resident 1300) === 4`. The width is `floor((host x treeShare - resident) / workerMegabytes)`; a farm worker is budgeted 1536 MB (`GRAPH_FARM_POLICY_V1.workerMegabytes`, grant-based budget, the pool schema), so 16384 x 0.4 - 1300 = 5253 MB gives 3, not 4. The 4 came from the older 1200 MB peak model (5253 / 1200). Property that must still hold: the process tree stays within the tree share, in whole worker budgets, never one worker fewer than fits. That holds (3 is exactly the maximum that fits); only the literal was stale. Not caused by H225 (the non-child branch is untouched), same 3 on live.
2. plan-stage "a farm child that runs alone": asserted `farmAloneCapV1(16384) === 16384`. H82 (landed, landings.md "Wave 1127 H82", result-H82.md) made `aloneCapMegabytes` the declared MAXIMUM 16384 and the host term decide: `min(declared, max(childCap, floor(host x 0.6) - parentFootprint))` = 8530 MB on 16 GB, 3615 on 8 GB, 16384 only from about 29 GB. H82 moved its own tests but left this one, which still stated the replaced constant model (16 GB host may reach the full declared cap, contradicting the lean ceiling the slice guard judges). Property under the current model: never above the lean plan ceiling less the parent, never below the child cap, declared maximum where the host has room.

## Change (inside SP/H225/stage; 11 files, stage.json bases refreshed = live 11 of 11)
- `🕸️graph/🧪️tests/🏊️cooperative-farm/🟦️.ts`: test now asserts, on hosts of 8, 16, 20 and 23.999 GB and several resident sizes, `workers === floor((share - resident)/worker)`, `resident + workers x worker <= share` and `resident + (workers+1) x worker > share` (bound AND maximality), 16 GB beside 1300 = 3, serving host and `off` unlimited, full process 0. Title says so.
- `🧠️memory/🪜️plan-stage/🧪️tests/🟦️.ts` (new in the stage, base = live hash): the alone test asserts declared on host 0 / 32 GB / 64 GB, `min(declared, floor(host x 0.6) - parent)` on 8/16/24/29 GB, literals 8530 / 3615 / 16100 and the child cap on 4 GB.
- `🧠️memory/🪜️plan-stage/🧪️tests/📐️farm-width/{🐍️.py,🔣️.json,🟦️.ts}`: the independent Python oracle now also computes `plain` (whole workers beside the plan, 9 fixture rows incl. 4/8/16/20/23999/24000/32768 MB) and `alone` (7 hosts) from the schemas (plan-stage, footprint, lean ceilingBasisPoints); the TS test compares `planFarmWorkersV1` and `farmAloneCapV1` with it. Output of the oracle is now an object `{cases,plain,alone}` (consumer updated). Model values: plain [0,1,3,2,0,4,3,null,null], alone [16384,1400,3615,8530,13100,16100,16384].
- No code, schema or budget changed; no number raised.

## Proof
- Land typecheck, stage-restricted (H155 tooling copy `T/🧰️scripts/H231/tc.sh`, slot + budget-table mutex held, table byte-identical afterwards, paths strictly ascending): PASSED, 1 test, worker g1-m03, 65 s, after the last stage edit.
- On workers (overlay of stage + unchanged importers, `T/🧰️scripts/H231/prove.sh`): plan-stage main 12 pass / 0 fail (g1-m07), farm-width 5/0 (g1-m15, incl. oracle plain+alone), cooperative-farm 3/0 (g1-m03), tree-plan 3/0, host-matrix, project-farm main 30/0, first-child 5/0, one-worker 2/0, hub, lean, memory lean 7, parent-budget 15/0, cut tests 6 (all green in this run or the previous one on the same stage, no failing file left).
- Baseline on LIVE (workers): plan-stage main 11 pass / 1 fail (the alone test, received 8530), cooperative-farm 1 pass / 2 fail (the share test and the stale source-grep expectation that H225 re-points). So the stage turns both red files green.
- Not run: `repo land check` (the train), the footprint main test, a real read. An earlier overlay run of plan-stage went red only because an old overlay copy (`SP/H225/extra`) of that test shadowed the stage file; the copy was removed from `extra` (scratch only), the re-run is the 12/0 above.

## Cleanup
`🗑️generated/H231`, proof folders and proof slots removed; kept `T/🧰️scripts/H231/{prove,tc,baseline}.sh, make-proof.py`. Live tree untouched.
