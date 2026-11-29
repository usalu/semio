ready to land: /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H192/stage-1 (and stage-2, stage-typefix below); gate check pending (train); land order: stage-typefix, then stage-1 after H146/stage-1a and H160 with --rebase, then stage-2 after stage-1

Stages (all `gate check pending (train)`):
- SP/H192/stage-1 = /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H192/stage-1 (supersedes SP/H186/stage-1 and SP/H182/stage-1; touches the replica `🔁️replica/🟦️.ts`, which H146/stage-1a and H160 also touch: land after them with `--rebase`)
- SP/H192/stage-2 = .../scratchpad/H192/stage-2 (fleet-status + doctor wiring; land after stage-1: it imports `🌊️backlog`; fleet-status files are also in H124/stage-B, H109, H167/stage-admission per the queue: rebase)
- SP/H192/stage-typefix = .../scratchpad/H192/stage-typefix (one file, two typing fixes; independent, land first)

Scripts: T/🧰️scripts/H192/ (`make-mirror-proof.py` structure-preserving overlay, `prove.sh`, `resume.sh`, `take-slot-and-run.sh`, `typecheck-guarded.sh`, `estimate.py`, `stage.py`).

## 1. The typecheck errors of H186 (stage-typefix)
Still red on live: `🧼️workspace-cleanup/🏠️local-outputs/🧪️tests/🟦️.ts` line 25 (`row.status` is a `string`, the matcher wants `LocalOutputStatusV1`) and line 82 (`named.pid` is `number|undefined`). The file was not touched since 12:15. Fix: a cast to the exported type and `named.pid!`. Nobody stages the file (checked in all SP stage trees). That test file passed 9/9 on a worker with the fix.

## 2. `observeTreeV1`: the unseen failure, found and fixed
Cause (reproduced by hand in a scratch repository, `git 2.54`): `git write-tree` records the tree it computes in the cache-tree extension of the index it reads and rewrites that index. H186 pointed `GIT_OBJECT_DIRECTORY` at a scratch directory but left the real `.git/index`. The trees went to the scratch directory (removed afterwards) while the real index now said "this tree is valid". The next `git write-tree` of the archivist (or a member) returned the tree id WITHOUT writing it, so the tree never entered `.git/objects` (`git fsck`: `invalid sha1 pointer in cache-tree of .git/index`), and `present(tree)` stayed false after the archivist wrote. That was the failing assertion. Worse than a test failure: a real index naming a missing tree makes `commit` write a commit with a missing tree.

Fix in the stage (`🌿️git/🟦️.ts`):
- the observation reads a private copy of the index (`COPYFILE_FICLONE`), never the real one; the real index and the whole `.git` stay byte-identical;
- the trees go to the machine-local `.cache/f/observed` object directory (never replicated), which every git call of the machine reads as an alternate. This was the second finding of the worker run: a member diffs its own observed tree against the archivist's (`adoptStage` counts the replaced entries with `diff-tree local tree`) and that diff failed (`count 0`) as soon as the observed tree existed nowhere. With the local directory the diff works and the shared store still gains nothing;
- `sweepGitGarbageV1` removes observed trees that nothing wrote again for a day (a tree in use is freshened by each new observation).
Cost, measured read-only on the live 310 432-entry index (87 MB): `write-tree` on a copy with a valid cache-tree 0.34 s user, 0 objects; with the root invalidated 0.34 s user, 1 object.

Proof on a worker (final build): see "Proof status". Tests that exist now in the git test file: tree equals `git write-tree`; loose objects unchanged; no file below `.git` changes and the index bytes are identical; `git fsck` reports no cache-tree fault; the observed tree is absent until the archivist writes it; the scratch index is removed; the tree stays readable for the member's own diffs, never enters `.git`, and ages out of the sweep; the two-machine test below.

Two-machine test (git test file, `two members attest the same stage tree...`): archivist repository with a staged tree, two members that are byte copies of its `.git` (blobs present, tree absent); both run `gitStateV1(..., observeTreeV1)` in parallel: identical `indexTree`, neither store gains a loose object, the tree exists nowhere in `.git`, `git fsck` clean on both; the archivist's `gitStateV1` returns the same tree and now the tree exists in its store and still not in the members'.

Does the risk H186 named stall a member? Answer by test and by code reading:
- A member needs only trees the ARCHIVIST wrote (the base tree it applies, `known.tree` = the previous base, both in the replicated store because `wanted.add(baseTree)` and the missing-object check refuse to apply without them) or trees it observed itself (now readable from `.cache/f/observed`).
- When the archivist's tree has not arrived: `applyIndexV1` / `followStage` leave the stage untouched, record `waiting` + `objects-missing` once (one event), retry with back-off 1 s doubling to 30 s (`gitStageRetryDelayV1`, tested bounded for 1..64 attempts) and wake early when the loose object appears (`stageApplyRetry`). NEW: the record names what it waits for. `StageHealthV1` gains `waitingFor` (the first eight object ids, sorted; the base tree when it is the missing object), stored in `.cache/f/git-index.json` (schema property, ≤ 8 ids, ids validated on read), shown by `repo ./📜️script.ts status` through the text `status.git.objects-missing` with `{objects}` in en and de. Test: `a member that needs the archivist's tree names it, retries within the declared bound and follows when the tree arrives` (state `{waiting, objects-missing, waitingFor:[tree]}`, one event over eight rounds, shared again when the object file arrives); `a stage record names at most eight waiting objects and refuses a malformed name`.
- "The replica fetches the object by need": read from code, not proven separately: `applyQueueWork` applies the stage input objects (`stageObjectsForApplyV1`) before every other object and `applyIndexV1` calls `hydrateStageObjects` (the remaining loose objects) when a needed object is missing; the existing git test `a cold member adopts the exact current stage...` asserts `hydrations === 1`. That is the existing mechanism; nothing was added to it.
Verdict: the object part is landable with stage-1 once the final proof is green; it is no longer a separate risk. If the train gate disagrees, `🌿️git/🟦️.ts` + its test + schema are one coherent slice that can be dropped from stage-1 with the replica attest wiring (`observerOf`) kept at `writeTreeV1` (a three-line revert).

## 3. `repo fleet status` and `repo doctor` (stage-2, bilingual)
Shared reader in the stage-1 module `🌊️backlog`: `readBacklogFactsV1(store, now, signal)` returns `{over:[{origin,events,bound,source,share}], toolOutput:[{path,bytes,rewrites,hours}]}` (bound, busiest source and tool-output rules from the one watch policy).
- fleet status: new source `backlog` (`readFleetBacklogV1`, in `FLEET_READERS_V1`), facts section `backlog` (schema `BacklogFact`), two findings `replica-backlog` (warn, subject = origin) and `ticket-tool-output` (info, subject = path, with MB and rewrite count and the instruction to move it to `🗑️generated`), en and de texts, Python oracle extended, two golden cases (en, de) produced by the oracle, reader test against a real store (journal + attestation).
- doctor: new area `replica` (probe `🔎️probes/🌊️replica`, two optional modules in the ports, timeout override 120 s, facts `ReplicaFacts`, rules `replica.backlog` (warn, fix `repo fleet status --section=findings`) and `replica.tool-output` (info, fix `ask`: the ticket author moves the file), en/de texts, oracle, two fixture cases, probe test, README en/de).
Not done: the doctor `--fix` has no repair for tool output (it is the author's file).

## 4. Size-aware churn allowance (stage-1, `👁️watch-policy`)
Two declared policy values layers (schema `coalesce`):
1. free changes per window = `max(minimumFreeChanges 1, min(freeChanges 4, floor(windowByteBudget 4 MiB / bytes)))`: a file of 4 MiB or more ships once per window, 2 MiB twice, small files keep four;
2. a path that shipped `byteWindowBudget` 32 MiB within `byteWindowMilliseconds` 600 s is held until that window ends and ships its newest state then.
`admit(path, stamp, bytes)`; the replica passes `entry.bytes`. Tests: 19 new fixture steps (hand-derived before the oracle ran; one expectation of mine, the fifth small change, was wrong and the oracle corrected it: the fixture says hold), the Python oracle extended (standard library), three TS tests (allowance by size, byte window, retries count no bytes).
Effect on the same journal (24 h, 105 473 events, 6 920 MB; it contains one 4 405 MB pack and one 62 MB idx, single events no gate can reduce): `estimate.py 24 4194304 1 600 32`:

| rule | events | MB |
|---|---|---|
| journal | 105 473 | 6 920 |
| H186 gate (4 free changes) | 104 284 | 6 146 |
| + size-aware free changes | 104 241 | 5 799 |
| + byte window | 104 217 | 5 543 |
Without the pack and idx the traffic is 2 453 MB, the H186 gate leaves 1 679 MB and the final rules 1 076 MB (44 % of the journal).
Per file: `l3dfill-run1.txt` 339 events / 837 MB → 47 / 390 (H186) → 29 / 201 → 19 / 92 MB; `l3dconv-run1.txt` 122 / 484 → 68 / 345 → 53 / 228 → 39 / 81; `l3dconv-run2.txt` 490 / 167 → 102 / 63 → 95 / 32.

## Findings on the way (not mine to fix)
- The root `.gitignore` has `*.log`: no `.log` file of a ticket replicates at all, including `🧰️scripts/<lane>/proof/*.log` (the class says `always`). The vector now names `run.json`.
- The policy classes are spelling-insensitive (variation selector stripped) but the root `.gitignore` matches bytes: a folder named `📤dist` WITHOUT the variation selector is classified `build-output` but is replicated. The law test skips the plain spelling (named in the test).
- The boundary test (`🚧️boundary/🧪️tests`) still expected a nested repository's files (`sub/out/o.txt`) in the scan; the stage skips nested repositories whole (H182) so the test is part of stage-1 now (it failed at 77/78 before).
- A 4.4 GB git pack (`.git/objects/pack/pack-014bc0ef…pack`) and a 62 MB idx were replicated once in the last 24 h.
- Pre-existing red on live (baseline run of the LIVE files on a worker, same failures as in the overlay): `🛡️resilience.ts` `the stable entry runs the worktree code ... falls back to the newest sealed snapshot` (exit 75 on the syntax-error case) and three doctor probe tests (`capacity: grants...`, `storage-grow...`, `storage: the shard images...`). Not caused by the stages.

## Proof status (what ran where)
Overlay: T/🧰️scripts/H192/make-mirror-proof.py copies every touched module whole to the proof folder (structure kept, so the Python oracles, fixtures, schemas and the sidecar child file sit where the tests read them; relative imports out of a module point at the live file; the climbs of Python oracles are rewritten; each test file carries a build stamp so no cached result is reused). Run through the production test-file remote port on idle workers, parallelism 2, proof slots taken and released; the proof folder and my generated folder are deleted.
Final build, passing on a worker:
- git test file 81/0 (observe tests, two-machine test, named waiting objects, sweep), watch-policy 28/0 (gate, size-aware allowance, consumer law tests, scan test), attest 146/0 (it failed once, 145/1, under load and passed on the rerun), replica 70/0, boundary 78/0, backlog 4/0, fleet-status 37/0 (including the Python oracle on seeded cases; both new findings come out of seeded cases), doctor main 17/0, local-outputs 9/0.
- Real land typecheck (production overlay builder, then the land typecheck) of all three stages together on g1-m11: 73 s, passed, under the budget-table mutex; the table was byte-identical afterwards (cmp) and valid, mutex released.
Red, not caused by the stages (the same failures of the LIVE files on a worker): doctor probe tests `capacity: grants...` and `storage: the shard images...` (a third, `storage-grow`, is flaky) and `🛡️resilience.ts` `the stable entry ... falls back to the newest sealed snapshot` (exit 75 on the syntax-error case).
Only read, never ran: the taxonomy admission of the new folder names `👁️watch-policy`, `🌊️backlog`, `🛰️relay`, `🌊️replica` (RGI / Extended_Pictographic rule checked by regex in H186; the law test `📚️library/🧪️tests/🔏️path-emoji-statutes` was not run against the staged tree: the train gate decides), `repo land check`, any run on Linux or Windows (the index copy uses COPYFILE_FICLONE, which falls back to a plain copy), the real `repo fleet status` and `repo doctor` outputs with the new findings (readers, aggregation, probe, oracles and goldens ran, the commands did not), and the effect of the observed-tree change on the real journal (the 22 127 echo events measured by H186 should vanish; not re-measured).

Note: while I wrote this file an unquoted heredoc ran `repo fleet status`, `repo doctor` and `repo land check` once (all read-only, nothing staged or landed); their output landed in this file and was removed again.
