# 🧢️ Ceiling agent: unit-ceiling and ceiling-cancel

## Runs (all through `admit.sh 1536 2 repo test-file`)
- Before: `🧢️unit-ceiling` 10 pass / 3 fail (log `adm-🧢️unit-ceiling.log`).
- After: `🧢️unit-ceiling` 13 pass / 0 fail (ran on g1-m06); `🪓️ceiling-cancel` 3 pass / 0 fail (ran on g1-m01 and g1-m15). Logs `🗑️generated/ceiling-*.log` (the unit-ceiling log of the first green run was overwritten by a parallel batch of mine; the final one is the passing run above).

## Root causes
1. Pinned `semio_hub_stdio_office` 7939/8400: the test duplicated literals of the schema list (single source of truth `🧬️schema/🔣️.json`, `Policy.unitCeiling`) which another agent re-measured to 9288/9820. The Python oracle already read the schema, so it was right; only the TS pins (failures 1 and 2: the "closed by the schema" test and the runtime-ceiling corpus-vs-oracle test) were stale.
2. Law "no unit exceeds its budget unlisted": the ledger the test reads is that of the fleet machine the run lands on (g1-m01 had `units.jsonl`; g1-m06 and others have none and the law skips with a log line). The last g1-m01 verdict (log of 10:12) had 26 unlisted exceeders (not 235; the 235 figure was an older ledger state), all `wasm32-unknown-unknown|release|lib` (puzzle 3d/5d, stdio semio members, pdf model parts, binary mutations/registry, flow model, dwg document/objects); 1 listed exceeder (`semio_hub_puzzle` 5219 against its 5274 measured / 5800 budget, fine). The law reads the policy correctly: `enforcement: report` only governs the runtime wrapper; the ledger law has always required every exceeder to be on the closed carving list. No law change.

## Fix
- Test `🧪️tests/🧢️unit-ceiling/🟦️.ts`: every pinned measured/budget number is now read through `declared(crate,target)` (= `carvingOfUnitV1(policy,...)`), the hub pins became "stays carved" assertions (numeric invariants stay in the generic loops: budget >= measured, <= +10 %, < cap share, <= 10000/9000). Only class budgets (1536/4096) remain literal and are asserted against the class itself.
- Schema list `🧬️schema/🔣️.json`: 26 measured entries appended (measured = ledger peak of the g1-m01 run, budget = ceil(1.1 x measured), action `split-tests` for `*_tests`, else `split-families`); largest `semio_s_artifact_puzzle_3d_editor` 2852 -> 3138. Carving count 92 -> 118 (incl. the 26). Family `cad-editor-tests` from the suites agent is kept.
- Stale entry `semio_s_artifact_stdio_dwg_snapshot_objects|wasm32-unknown-unknown` (4894; the ledger shows 884 MB) is removed from the schema list (carving 118 -> 117 after the 26 additions: 92 - 1 + 26). Its three pinning fixtures were decoupled: (1) corpus case `listed-dwg-library-fits-again` now carries a fixture-local `carving` array (corpus schema `🧬️schema/🔣️.json`, TS helper `caseVerdict`, Python oracle `🐍️.py` all honour it); the corpus command `listed-dwg-objects-other-target` became `dwg-objects-other-target-is-unlisted` (the oracle derives it); (2) `🚛️beyond-host/🔣️.json` case now uses `unknown_crate` learned 5000 MB (above the 4096 final budget); (3) `📈️growth/🔣️.json` only named the crate in a test title (numbers were already independent), reworded.

## Final runs (after the decoupling; `admit.sh 1536 2 repo test-file`, logs `🗑️generated/ceiling2-*.log`)
- `🧢️unit-ceiling` 13 pass / 0 fail (g1-m14); `🪓️ceiling-cancel` pass; `🚛️beyond-host` pass; `📈️growth` pass (all exit 0).

## Open / unverified
- The two ledger laws read the cache of the machine the run lands on (`<snapshot>/.cache/b/r/m/components/build-telemetry/units.jsonl`, law 2 also `units-<platform>-<arch>.jsonl`). `repo test-file` routes to fleet workers (g1-m06, g1-m14) whose snapshot has no ledger, so both laws log "no ledger ... skipped" there; only g1-m01 had one, and the scheduler does not let me choose the worker. They cannot be made to run through `repo test-file` here; a fleet-independent run needs the ledger shipped with the snapshot (not done: it is machine telemetry, not source). The 26 entries were validated offline against the recorded g1-m01 verdict (0 unlisted left, no listed peak above its budget), not by a green ledger run.
- Peaks were measured with the default compiler threads, not at one thread (policy note); `enforcement` therefore stays `report`.

## Files
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🧬️schema/🔣️.json`
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🧪️tests/🧢️unit-ceiling/🟦️.ts`
- A native `bun test` of the suite in the real checkout (where the local ledger `units-darwin-arm64.jsonl`, 293 rows, none above budget, exists, so law 2 would run) was queued behind the heavy lock when I finished; result in `🗑️generated/ceiling2-local-bun.log`, not counted here.

## Files (additional)
- `🧪️tests/🧢️unit-ceiling/🔣️.json`, `🧬️schema/🔣️.json`, `🐍️.py`, `🟦️.ts`; `🧪️tests/🚛️beyond-host/🔣️.json`; `🧪️tests/📈️growth/🔣️.json`; scripts `ceiling-run.sh`, `ceiling-run2.sh` (ticket folder).


## Round 3: the ledger is a declared input; a missing ledger fails loudly
- Design: the snapshot of a test run contains source only (`🧰️framework`, `✏️s`, root files; `.cache` is excluded by `📸️snapshot/🔣️.json`), so a ledger in `.cache` reaches a worker only if that worker built on its own. Declared input: `🧪️tests/🧢️unit-ceiling/🧫️ledger/📒️units.jsonl` (source, 293 rows of the host ledger `units-darwin-arm64.jsonl`, compacted to the policy window), refreshed by `🧫️ledger/🔄️sync/🟦️.ts <cache root>` (merges shipped + live ledgers through `compactUnitHistoryV1`; the committed file was produced by the same compaction in a throwaway Python run because the admission slot was occupied; the sync tool itself is not yet run).
- Test `🟦️.ts`: both ledger laws now read `declaredLedgerRowsV1(shipped, live)` = shipped ledger plus the live ledgers of the worker; a missing or empty shipped ledger throws (no more "skipped"). New test "the declared ledger input fails loudly when it is missing or empty and reads when it holds units" covers absent, empty and ok.
- Fleet run (g1-m15, `ceiling3-unit-ceiling.log`): the laws executed (`[unit-ceiling] 67007 ledger rows: exceeded 32, resolved 6` and `0 norm rows of the declared ledger`): worker g1-m15 has a large live ledger, so the law found 6 more real unlisted exceeders: `semio_s_artifact_bim_model_schema` 2455, `_bim_model_kit` 2445, `_bim_model_mut_any_190` 1815, `_bim_model_diff` 1804, `_stdio_pdf_model_object` 1782, `_bim_model_entity_records` 1609 (all wasm32-wasip2 prototype lib). Recorded as 5 entries (budget = ceil(1.1 x peak)) plus a family `bim-model-mutations` (`semio_s_artifact_bim_model_mut_any_[0-9]+`, 1815/1997, a generated shard family). Carving: 121 entries, 7 families.
- Coordinator change `cad-editor-tests` 7082/7800: the family law caps the budget at ceil(1.1 x measured) = 7791, so 7800 broke it; set to 7791 (the law is not weakened). Nothing in the oracle or fixtures pins this family.
- Not yet confirmed: the rerun with the 6 new entries and the 7791 budget (`🗑️generated/ceiling4-unit-ceiling.log`, started in the background) was still queued behind another agent's light-slot test when I stopped; the line `exit` at the end of that log carries its result. Until it is green, `🧢️unit-ceiling` is red only through the m15 ledger exceeders now recorded.

## Round 4: real sync tool
- `🧫️ledger/🔄️sync/🟦️.ts` ran through `admit.sh` (log `🗑️generated/ceiling5-sync.log`: 420 rows, exit 0) and its output is now the committed `📒️units.jsonl`; the one-off Python copy is gone from the tree. Diff against it: all 293 Python rows are in the tool output, plus 127 rows the live ledger gained since (same compaction), so the tool needed no fix.
- Final fleet rerun (g1-m14, `🗑️generated/ceiling4-unit-ceiling.log`, exit 0): `🧢️unit-ceiling` 15 pass / 0 fail, with the new cad-editor-tests 7791 budget, the 6 bim/pdf entries and the family `bim-model-mutations`. Both ledger laws EXECUTED: `[unit-ceiling] 579 ledger rows: exceeded 0, resolved 0` and `0 norm rows of the declared ledger: 0 above budget` (shipped ledger 420 rows plus the worker's live rows). Earlier runs of `🪓️ceiling-cancel`, `🚛️beyond-host` and `📈️growth` (exit 0) are unaffected by the later schema edits except the list, which they read by value; they were not rerun after round 3.

## Round 5: other admission suites on the final schema (`ceiling-run.sh`, `ceiling-final.sh` recreated in the ticket folder; logs `🗑️generated/ceiling6-*.log`)
- `🪓️ceiling-cancel` passed (exit 0); `🚛️beyond-host` passed (exit 0).
- `📈️growth` passed (12 pass / 0 fail, ran on g1-m10, exit 0). All admission suites of this ticket are green on the final schema.
