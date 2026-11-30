ready to land: /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H288/stage-1, then /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H288/stage-observed (gate check pending (train); stage-1 typecheck + 8/9 tests on workers, stage-observed typecheck on worker but its 30 tests never ran; independent of each other; stage-1 conflicts with H278/stage-verb: land stage-verb first and use stage-1b, or stage-1 first and rebase stage-verb)

# Result H288 (11/29 ~18:50)

SP=/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad ; scripts T/🧰️scripts/H288/ (fgate.sh + fleet-gate.ts = worker gate, edit1.py = runner scan edit, H288chk.py = base-staleness check, runor.py = runs the Python oracle without tomllib).

## Stage 1: /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H288/stage-1 (38 files, bases all equal live at 17:45 and 18:12)
H272 stage-1 (H92 affected tests + per-ticket build lease, H191 s2 `repo test <path>`, H228 s1 declared runner) three-way rebased on live (H236 rebase.py): catalog, help fixture and the three land files merged without conflict.
Runner root fix (test-driven): `testFileScanV1` (runner/🟦️.ts) scans a source once and returns code, comments and the real static import statements. `testFileImportedRunnerV1` matches the runner patterns only against those statements; `testFileSourceKindV1` reads comments + statements + code (never string text). A string, template or comment spelling `from "vitest"`, a re-export and a dynamic import are no imports. New cases in the shared fixture (11 imports, 5 sources), independent Python oracle with a regex tokenizer (own implementation, agrees on all 28 cases here), TS assertions on top.
Proof on workers: typecheck passed g1-m12; touched tests (9 files) ran on g1-m15,m11,m14,m12,m07,m10: all green except mcp build-surface "matches every exposed or excluded command to the current CLI catalogue", which is red on LIVE too (catalog has `limits` and `fleet broken` with no surface row; checked by script against live files). H278/stage-verb (after H273 claims) covers both rows, so landing it first turns it green.
Conflict with H278/stage-verb: both change catalog.json, mcp build-surface.json asset, golden fixture build-surface.json and the help fixture. Alternative /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H288/stage-1b = stage-1 rebased onto stage-verb (after h278-verb, golden vectors union-merged, 82 unique ids). stage-1b NEVER ran (needs the claims chain as overlay); use it only if stage-verb lands first, else stage-1.

## Stage 2: /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H288/stage-observed (260 files, bases fresh)
H272 stage-observed (H116 observed-something law + H119 fixes). Fix found by the typecheck: staged renderCrateManifest requires carriesTests, mutation-tree/🟦️.ts (live, not in the stage before) did not pass it: now `carriesTests: true` (every scaffolded mutation has a 🧪️tests leaf); that file is the +1.
Typecheck PASSED on g1-m15 (181 files, 36 touched). Touched tests: 30 files in batches of 10 (tb-aa/ab/ac): see the final lines below.

## Not done / unverified
stage-1b never ran; stage-observed tests: see status line.

## Handover (retired 19:16)
To finish: run the 30 test files of T/🧰️scripts/H288/observed-tests.txt (split in batches of 10) against SP/H288/stage-observed: `zsh T/🧰️scripts/H288/fgate.sh <out.json> <stage> tests <list>`. Attempts ended `unavailable` (infrastructure: CAS 507 store over cap at 18:05, worker left, no headroom, requeue). stage-1: READY (typecheck by g1-m12, tests as above). stage-observed: READY (typecheck by the train's gate is also fine; worker typecheck passed) but its tests never ran: the train's gate will run them. Land order: stage-1 independent of stage-observed; if H278/stage-verb lands first, use stage-1b.
