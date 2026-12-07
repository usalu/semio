ready to land: SC1b (/Users/ueli/semio-wave-sp/1206/SC1/b, queued after SC1a, precheck OK) = rotating spot check instead of a 30-minute full listing, plus a load-aware crash-recovery test budget. The requested binary manifest + Merkle digest was NOT built: measurement shows it is worth about 1.5 s. Warm capture measured on an overlay: 52.8 s; 13.5 s once SN1a's lane sample replaces the 40.6 s lane check (projection from SN1a's own 1.3 s measurement, not an end-to-end run).

# SC1b (12/06 09:25-10:15)

## Why no binary manifest / Merkle digest (measured, not guessed)
- Real 54 MB manifest of this host (bun script on the live file): read 13 ms, packed parse 269 ms, full parse 240 ms, stringify 147 ms, write 135 ms; JS rows digest 1.6 s, native sealed digest 6 s cold.
- Real profiled `repo test-file` (proof-slot, `SEMIO_REPO_PROFILE=1`, load 53): `manifest.read` 318 ms, `manifest.publish` 187 ms, `manifest.digest` 1,121 ms = 1.6 s of 361 s. The rest of that run: `base.advance` self 307 s = 4 full listings of 194k files (70, 93, 63, 36 s, the run ended "taken while others kept editing" because a listing takes longer than the churn), `lane.materialization` 32 s, `execution.cut` 2.5 s.
- A Merkle digest also changes every digest in every receipt, cache key and the Rust digest worker for no gain; the digest framing stays.

## SC1b (what changed)
1. `🎡️rotation` (schema-first vectors + independent Python oracle, 4 tests): a path belongs to shard `sha256(path)[0:4] mod verifyShards` for ever; the shard of a run is its counter mod shards. After the journal rounds, one shard of manifest rows is re-read live; a row whose identity differs and that neither the run touched nor the journal names (checked against one more journal read, so a change after the last read is not drift) is proof of a silent journal: notice (en/de, `snapshot-rounds` catalogue) and a full listing (`fresh`). State carries the counter (`shard`).
2. Policy: `incremental.verifyShards` 32 (schema, en/de description), `fullVerifySeconds` 1800 -> 7200: the full listing is now the rare safety net, not every 30 minutes (each one cost 4 walks, 60-90 s each, at this load). Trade-off, stated: a new file a silently stalled journal never named is found by the 2-hour interval, or earlier when any changed row lands in the shard of a run (32 runs cover every row).
3. Advance tests: `slow` factor (load per core halved, 1..4, the formula of the other test budgets); the crash-recovery test gets `5000 * slow` ms; the "full verification is due" test uses the policy value instead of 31 minutes; two new integration tests (counter turns and a change the journal never named ends in a full listing, red on the old code; a journal-named change is not drift).

## Proof
- Rotation 4 pass; advance suite on an overlay of live + SC1b: 43 pass, 2 fail = the two known (/var realpath, dead-owner lock hang 120 s; both fixed by queued SN1b); the new spot-check test is red with live `advance/🟦️.ts`.
- Warm bench, overlay code (SC1b on live, without SN1a/SC1a) on a clone of the real base `main` + lane `repo-3`, real replica store, load 45-53, `SEMIO_REPO_PROFILE=1`:
| run | total | base.advance (rotation) | lane.refresh (materialization) |
|---|---|---|---|
| 1 catch-up, 176 files copied | 88.1 s | 29.4 s (7.0) | 58.1 s (43.1) |
| 2 warm, 0 changes | 52.8 s | 6.1 s (4.5) | 46.7 s (40.6) |
(without profile: 151 s / 86.9 s / 69.8 s for the first runs, same shape). Target 30 s for <2000 changes: NOT reached on this overlay (52.8 s) because SN1a is not in it; the 40.6 s materialization is exactly what SN1a (queued earlier in the chain) replaces by a 512-row sample (1.3 s measured by SN1): 52.8 - 40.6 + 1.3 = about 13.5 s. The 176-file run would be about 47 s (base.advance 29 s is mostly the journal catch-up of 10 minutes of fleet churn).
- Remaining cost inside the warm run: rotation 4.5-7 s (sha256 of every path + about 6k stats; shards 64 would halve the stats), lane.refresh self 5-12 s, base.advance self 1.6 s.

## Open
- Run the real chain end to end once SN1a, SC1a, SC1b have landed; the number to confirm is the warm `repo test-file` capture line.
- The 7200 s full listing still takes 4 rounds at 60-90 s on a fleet-churned tree unless SC1a (journal-driven rounds) has landed: land SC1a before SC1b.

ready to land: SC1a (/Users/ueli/semio-wave-sp/1206/SC1/a, queued after SN1h, precheck OK): a killed capture resumes from its sealed manifest instead of cloning the lane anew, later capture rounds read the journal instead of walking 194k files, a seeded lane is spot-checked. Not measured end to end (not landed); the clone part is SN1d's (queued), see numbers.

# SC1 (12/06 08:40-09:20): why `repo test-file` spent 726 s on 1052 changed files

## Both runs (T/🗑️generated/COORD/trampoline.txt and trampoline2.txt)
| run | log | what it was |
|---|---|---|
| 1 | "Cloning 194396 entries into lane main: seeding from sealed lane compile-health", 1052 copied, 21 removed, **3 rounds, 726.61 s** | lane `main` was NOT established: its manifest was an open stub, so `captureLaneV1` deleted the lane folder and re-seeded it from a donor, then ran the whole capture on it |
| 2 | 194569 files, 32 copied, 1 removed, 2 rounds, **36.52 s** | `main` established: no clone, no `cp`, the cheap path |
So cost is not nonlinear in the changed files (1052 vs 32 files is about 1 s of copying either way): run 1 paid a cold lane, run 2 a warm one. The elapsed 726 s is the cold-lane price.

## Where the 726 s go (measured on this host, load 43-48, not guessed)
- Whole-lane clone: the `cp -cR` of `landCloneTreeV1` (darwin) printed "Still cloning" at every 30 s step up to at least 360 s. The same lane (194k entries, 154k folders) cloned by ONE `clonefile(2)` call (python ctypes, same volume, same load): **20.9 s**. Parallelism is not the lever; the per-file process is. SN1d (queued) puts the native directory clone behind `landCloneTreeV1`, which removes about 340+ s of this.
- Removing the old lane folder before the re-seed: `rmtree` of the same 194k-entry folder **177 s**. SC1a avoids it (the folder is kept).
- Full listing of the closure (JS fallback, `snapshotEnumerateV1`, 194,570 files): **58 s** and **49 s** (two runs), plus 7.3 s for the effective roots. A lane that is not established has no `cut` (`captureLaneV1`: `cut=established&&!open?manifest:undefined`), so every one of the 3 rounds listed everything again: about 150 s.
- `snapshotUnmaterializedEntriesV1` in round 1: lstat of every lane file again (SN1 measured 69-75 s for the same call in the refresh path).
Sum of the parts is about 360 + 150 + 70 + manifest/hash work, equal to the 726 s seen. Run 2 (36.5 s) has none of those: one journal advance plus the lane refresh (SN1 measured base.advance 20 s and lane self 16 s: serialising and hashing the 54 MB manifest).
Why the lane was cold: an open stub is written at the first mutation (`beginMutation`) and removed only at the end; any kill in between (proof-slot deadline, cancel, OOM under this load, `fleet refused ... falling back local`) left the stub, and the next capture treated "stub" as "no lane". The cost of one interrupted run is therefore a whole clone, listing and check on the next one.

## SC1a (what changed, `📸️snapshot`)
1. `🪢️rounds` (new, schema-first vectors + independent Python oracle): `snapshotRoundSourceV1` (round 1 walks, later rounds follow the journal when there is one), `snapshotRoundDeltaV1` (change set from candidate paths), `snapshotSeededSampleV1`, `snapshotRecoveryV1`, `snapshotRecoveredEntriesV1`; own en/de catalogue `snapshot-rounds` (the shared snapshot texts file is in a conflicting chain, SC3s3d/SC4s1e/SC5s2e, so it is not touched).
2. Journal rounds: new port `since(round)`; `snapshotAdvanceV1` passes it on the full path: it reads the replica journal from the cursor taken BEFORE the first listing, so what changes after the listing is exactly what the next round re-reads (a path whose identity differs from the row is copied, a gone one removed, none = consistent). 2 rounds cost one journal read instead of 194k lstats. Without a journal every round still walks (same guarantee as before).
3. Kill recovery: before the first mutation the sealed manifest is cloned to `<lane>.recovery.json` (APFS clone, instant) and every announced batch of paths is appended to `<lane>.intent.log` before it is copied. A stub manifest with backup + folder is resumed: rows of the backup, announced paths lose their identity (re-copied or removed whatever the folder holds), round 1 lists once and checks the lane fully. No lane delete, no clone. Both files go away with the successful publish and with lane removal (prune lists).
4. Seeded lane: after a donor clone the round-1 materialization check reads `capture.seededSampleRows` (2048, policy + schema) evenly spread rows instead of 194k (the clone is physically the donor); a recovered or established lane keeps the full check.
Consistency kept: a run still reads only the snapshot sealed at capture; the journal rounds trust exactly what the advance journal path already trusts (replica journal exact up to its cursor); a lane with an open manifest never counts as sealed.

## Proof (stage overlay on the live checkout, nothing landed)
- `🪢️rounds/🧪️tests`: 6 pass; red without the change (2 integration tests fail on live `captureLaneV1`). Integration: a path moved after its copy and named by the journal is copied in round 2 (2 rounds, consistent), one not named stays unseen (documented trust); an interrupted capture (error at the 2nd copy) leaves recovery+intent, the next capture keeps the lane inode of an untouched file, copies fewer than all files, removes both files, and its digest equals a fresh capture's.
- Regression: `📸️snapshot/🧪️tests` 43 pass; `⏩️advance/🧪️tests` 40 pass + 3 fail: two known failures (/var vs /private/var realpath, dead-owner lock hang; both fail without SC1a, fixed by queued SN1b) and one crash-recovery test that times out at 5 s under load and passes in 4 s alone (`--timeout 120000`).
- Not run end to end: `repo test-file` on a real cold `main` (12 min) because the stage is not landed.

## Expected effect and what is left
- Cold lane after a kill: 726 s = clone 360 + 3x walk 150 + check 70 + rest -> with SN1d 21 s clone, journal rounds (1 walk 50 s), sampled check: about 90 s; with SC1a's recovery there is no cold lane after a kill at all (round 1 listing 50 s + copies).
- Warm capture target 30 s: run 2 shows 36.5 s with 32 changes; the remainder is base.advance 20 s + lane self 16 s (read, parse, write and digest of the 54 MB JSON manifest), SN1 follow-up 1. NOT done here: it needs an incremental/binary manifest and an incremental sealed digest (schema + both languages), a separate stage. The 30-minute `fullVerifySeconds` walk (about 50 s of listing, no copies) is also still inside the acquiring run; making it a background verification is the other lever for the <30 s target.
- No parallel clone was written: the measurements say one native directory clone (20.9 s) beats any partitioned `cp` (360+ s), so SN1d is the clone fix; if it is withdrawn, the partition is the fallback.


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
