ready to land: /Users/ueli/semio-wave-sp/1204/SC1/a (SC1s1), /Users/ueli/semio-wave-sp/1204/SC1/b (SC1s2), /Users/ueli/semio-wave-sp/1204/SC1/c (SC1s3); queued independent of each other, no afters, precheck prints OK for all three

(This overwrites the 1203 SC1 result, an unrelated pause-receipt lane; its stage `SC1b` is still queued under that id, so wave-13 ids are SC1s1..3.)

# SC1 (wave 13, rank 1): snapshot means snapshot, end to end

## 1. Where live is read during a long run (map from the real call sites)

All paths are below `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/` ("B").

| # | Site | What it reads live | Effect | Status |
|---|---|---|---|---|
| L1 | `📸️snapshot/🚪️door/🟦️.ts` `snapshotDoorV1` (+ `⌨️command/🏃️invocation/🟦️.ts`) edit-health wait | the fleet edit-health records of the whole live tree; the proof `snapshotEditHealthScopeV1` (`🧊️frozen/📋️used`) was written and tested but **no caller passed `scope`**, so every broken TypeScript lane anywhere held a `test-file`/`cargo` run up to 120 s | "Preflight waits 120 s on unrelated TypeScript" | **fixed in SC1s1** |
| L2 | `📸️snapshot/🧊️frozen/🟦️.ts` `snapshotWholeVerdictV1`, `judgeWholeV1`, `snapshotWatchV1` | after the run, every file of the closure (190 k for `cargo`) compared by identity (size, mtime, inode) with live; a rewrite of the same bytes counted as changed; the result named only a count and the first path | `void` on touches; no digests; "lock reconciliation reported as edited when the digest matches" | **fixed in SC1s2** (content digest decides; typed rows) |
| L3 | `📸️snapshot/🟦️.ts` `snapshotRunV1` publication step: `snapshotPublishOutputsV1` (`🎯️source`) | wrote declared outputs into live **without comparing** live with the cut; a peer edit of the selected closure or of the outputs was overwritten or published against | half-landed state published | **fixed in SC1s2** (compare-and-swap, refusal before any byte) |
| L4 | `📸️snapshot/📌️read/🟦️.ts` `snapshotPlanRootsV1` | returns `root: live` for **graph authority** (owner registry, membership, source authority, lock state) and only `snapshot.root` for project source; `snapshotRefreshV1` re-cuts mid-run when facts go stale | authority from the churning tree, source from the cut: "captures contain half an API transition", hub runs dying after 4,268 s | **not fixed; stage plan 4 below** |
| L5 | `📥️source/🔏️closure/🍞️bun/🟦️.ts` loader digest check | `snapshot-changed: {}` (stdin short read, file mode) and a truncated `actual`/`expected` (12 hex) elsewhere; no path | Play's empty `snapshot-changed: {}` | **fixed in SC1s3** |
| L6 | `🧊️frozen/🟦️.ts` `snapshotAdoptOwnV1` (lock write-back) | already a compare-and-swap (`frozenDecisionV1`) but reports `conflicts: string[]` without digests | untyped lock conflict | plan 3 |
| L7 | `🦀️rust-change/🚦️gate` (LC1, landed) | the live door captured live for an overlay run | fixed by LC1 (`SEMIO_SOURCE_SNAPSHOT_MODE=off`) | done |
| L8 | digest mode (`run`, `run-many`, `snapshotWatchV1`) | runs the tasks on the **live** workspace and only binds the graph to the cut; no used record exists in this mode, so the verdict is whole-closure | Play's route planned against the captured graph, tasks ran in digest mode on live | plan 5 |
| L9 | `🕸️graph/🔐️authority`, `🧾️registry-reads` | N1 (landed) pins implementation and registry text per invocation; not the lock graph / manifests | lock-graph drift is invisible until publish | plan 4 |

Not measured (stated plainly): the 4,268 s hub run and the Play route were not reproduced here (load 45-60, hour-long runs). L4 is identified from the code (`snapshotPlanRootsV1` doc and body), not from a failing run.

## 2. What landed in this lane (stages of 20 files or fewer)

### SC1s1 (5 files): preflight waits scoped to the selected inputs
- `edit-health/⏳️wait`: `scope` may now be an async resolver (awaited once, only when something is broken; a rejected resolver means "no proof": waits as before).
- `📸️snapshot/🚪️door`: the door passes `scope:()=>snapshotEditHealthScopeV1({root,cwd,operation})`.
- `⌨️command/🏃️invocation`: the same, resolved lazily by dynamic import (the invocation is a hot path).
- Tests: door test with a real scratch tree: a named test whose import closure is `m/a.test.ts`, `m/h.ts`; a break in `other/z.ts` goes on at once (1 read, 0 ms); a break in `m/h.ts` waits (2 reads, >0 ms). Red against the live door (verified: the base door fails it), green with the stage. Edit-health: async resolver test.
- Fixture oracle for scope resolution already existed (`🧫️fixtures`, Python-independent import closure); unchanged.

### SC1s2 (10 files): typed drift, content-digest verdict, publication by compare-and-swap
- Schema first: `🧬️schema` gains `Drift` (`path`, `kind` edited|added|removed|lock-graph, `cut`, `live`, both digest-or-null), the ledger row carries `drift` (replaces `first`), the policy gains `lockGraph.names` (lock files and manifests of the dependency graph).
- `🧊️frozen/🟦️.ts`: `frozenDriftV1`, `frozenDriftRowsV1`, `frozenDriftNoticesV1`, `frozenCutDigestV1`, `frozenLiveDigestV1`. `FrozenVerdictV1` has `drift`. The whole-closure verdict first lists candidates by identity, then compares **content digests**; equal bytes are no drift, so touches and same-byte lock rewrites never void. A cut that recorded no content digest compares `print:<identity>` text (conservative, same as before).
- `🎯️source/🟦️.ts`: `snapshotPublishOutputsV1` now takes the cut and the selected closure and refuses with `SnapshotPublishRefusedV1` (every differing path, cut digest, live digest) before writing a byte. It guards the selected closure (files the command used, read again after the child ends because the child records its own) and every file below an output, in the cut or live. Unrelated edits never count.
- `📸️snapshot/🟦️.ts`: the run passes the cut and the used paths; a refusal gives `publish.refused` plus one `drift.*` line per row, exit code 1; the void verdict also prints the typed rows; the ledger stores `drift` rows.
- Texts (en + de, no default): `drift.edited|added|removed|lock-graph`, `publish.refused`. Digests are printed in full; an absent side prints `-`.
- Tests (all green, 37 + 7 in the two touched files):
  - table fixture `drifts` (10 rows) with a Python oracle (`🐍️.py`, independent classification and lock-name list compared with the policy);
  - unrelated peer edit during a real `snapshotRunV1` run: result valid, outputs published, no refusal line;
  - edit inside the selected closure at publish: exit 1, live output untouched, ledger row equals `{path, kind:"edited", cut:sha(old), live:sha(new)}` with digests from the independent Python `sha` helper, en + de lines asserted verbatim;
  - peer edit of an output file refuses; peer edit of `package.json` in the closure is named as the dependency graph (en "dependency graph", de "Abhängigkeitsgraph");
  - whole verdict: a touch with equal bytes is valid, an edit and a lock edit carry both digests;
  - compare-and-swap: a refusal writes nothing (both output files keep live content) and names the one differing path.
- Existing tests adapted: watch notice fixture is now a list of notices per row (void then `drift.edited`), recorded verdict test asserts `drift` paths equal the oracle's `changed`, source publication tests pass a cut built from the live files.

### SC1s3 (3 files): `snapshot-changed` is typed everywhere
- Loader: one `changedFile(why, path, live, facts)` refusal with fields `why`, `path`, `cut` (the expected digest), `live` (full digest, or `bytes:N` for a short read); the 12-hex truncation and the empty `{}` are gone (stdin short read, file mode, descriptor, env snapshot).
- Catalog (en + de): `snapshot-changed` names `{why}`, `{path}`, `{cut}`, `{live}` once the catalog is authenticated; before that the token line carries the same typed fields.
- Test: the aux loader file-mode refusal now asserts `"why":"digest"`, `"path":"fd:3"`, `"cut":"0…0"`, `"live":"<independent digest>"` and not `snapshot-changed: {}`.

## 3. Proof (one overlay `~/.l/3f08/boot-SC1`, nice 15, `BUN_RUNTIME_TRANSPILER_CACHE_PATH=0`, direct bun, deleted at the end)
- Before the final merge (peers landed 5 snapshot files at 23:45): edit-health 34 pass; snapshot door 2 pass; frozen 37 pass; source 7 pass; stream aux-loader test pass.
- After 3-way merging the stages onto the peers' live files (live files refreshed into the overlay first): snapshot root tests + frozen + source + advance + edit-health: **156 pass, 0 fail, 1058 expects**, 5 files.
- Red checks: the door test fails against the live door (reads=2 expected 1); frozen publication tests fail without the guard by construction (no refusal).
- Stage-restricted `tsc` over the 10 stage `.ts` files: 0 errors in stage code; 2 pre-existing errors (a `string|null` cast in the source test line 35, which a peer's landed stage has since fixed, and the 6-up `edit-health` import in `📋️used`, also fixed live meanwhile). 
- Stream test baseline: 14 of 24 tests in `closure/🧪️tests/📥️stream` fail identically on the live files under direct bun (they need the Script process envelope); the 10 that run, including the changed one, pass. Sites test 7/7.
- Precheck: `SC1s1 OK`, `SC1s2 OK`, `SC1s3 OK`. The run prints other stages with conflicts (PN1c, N5d, N6, F2kb, F2b1b, F2b4, F2b5b, F2b8b, H448a7); none of them touch my files.
- Not run: a real hour-long `repo cargo`/`repo run`; `repo land check`; the full bootstrap sealed-image tests (the catalog JSON edit of SC1s3 sits in the bootstrap tree, only the sites tests ran).
- Measurements: the preflight wait for an unrelated broken TS lane under a named `test-file` goes from "polls to the 120 s ceiling" (previous test `waits for an unrelated broken lane when no reach is proven` and the base door) to 0 ms and 1 read in the test clock. No wall-clock before/after on a live fleet run was possible.

## 4. Follow-up plan (each stage 20 files or fewer; ids to be chosen at staging)

1. **Cargo and run selected closures (SC1-4, about 12 files).** Give `cargo`, `run`, `run-many` a recorded used set so the verdict is no longer whole-closure: `snapshotUsedOfOperationV1` for cargo from `manifestClosureV1` (already used by `editHealthCargoScopeV1`), `recordDepInfoUsedV1` after each cargo unit (exists for typecheck), Python oracle of the closure against `cargo metadata`. This also makes the publish guard cover the selected closure for cargo (today it covers outputs only when nothing was recorded). Files: `📋️used`, `🟦️.ts`, tests, fixtures.
2. **Typed lock write-back (SC1-5, about 6 files).** `snapshotAdoptOwnV1` returns typed conflicts (path, frozen, after, live digests) and `own.conflict` names them; `Cargo.lock` reconciliation that ends with equal digests reports `same`, never "manifest edited". Texts en/de, schema `Adoption`.
3. **Authority from the cut (SC1-6 and SC1-7, about 18 and 15 files).** `snapshotPlanRootsV1` returns `root: live` for graph authority. Split the roots in `SnapshotReadV1`: stores/caches/native image stay on `root`, owner registry, membership (`🧭️discovery`), source authority (`🔐️authority`), lock graph and manifests read through `snapshot.root`. Build on N1 (`registry-reads` already answers from the first read). Then remove the mid-run `snapshotRefreshV1` re-cut: a long run keeps one cut; the next command gets the next cut. Typed `generation` row in the receipt (digest, files, cut time) so the read names its cut. Tests: peer edit of the registry during a read must not restart or change it (fixture + oracle over registry text, same pattern as N1's `🔒️loaded-implementation`).
4. **Digest mode on the cut (SC1-8, about 15 files).** `run`/`run-many` (`mode: digest`) execute the tasks against live and only bind the graph. Plan: run task closures from the held cut (task closure loader reads `snapshot.root`), record used files per task, publish outputs by the SC1s2 compare-and-swap. This is the Play `snapshot-changed: {}` path; SC1s3 only makes it name its path and digests.
5. **Compiler passes (SC1-9).** Generated inputs (`🤖️generated`), lock files and manifests are part of the cut already (`snapshot/🔣️.json` roots); the compiler passes (typecheck, TXT/PDF wasm prerequisites) must read them from the cut root, not `process.cwd()` of the live door: audit `🔬️typecheck`, `🧩️units` and the wasm prerequisite runners for `liveRoot` use; add the "generated input edited after the cut" row to the drift table.
6. **Door for non-snapshot commands (small).** The invocation wait scope covers `test-file` and named `cargo -p`; add a `typecheck` scope (named files plus closure) and workspace-wide `cargo` via `cargo metadata`. The rust gate (LC1) intentionally skips the live wait.

Landing notes
- SC1s1 touches `📸️snapshot/🧪️tests/🟦️.ts`, `🚪️door`, `⌨️command/🏃️invocation`, edit-health wait/tests; SC1s2 touches `📸️snapshot/🟦️.ts` (the run), `🧊️frozen`, `🎯️source`, texts, schema, policy. The three stages are independent (disjoint files); a peer stage landed `takeLane` changes in `🟦️.ts` at 23:45 and the stage is already merged on top (clean 3-way).
- `ledger.first` is gone (replaced by `drift`); nothing reads it outside the stage.
