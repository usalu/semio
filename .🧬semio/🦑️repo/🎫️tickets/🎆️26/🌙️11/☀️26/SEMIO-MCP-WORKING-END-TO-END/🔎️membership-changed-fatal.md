# 🔎️ Why BUILD_MEMBERSHIP_CHANGED Was Fatal (reference e771f5fa)

## Evidence

- Service log `host-cae6499f04a8.log` line 16826: `request-failed e771f5fa ... code=BUILD_MEMBERSHIP_CHANGED`, naming `📤️publication/🎯️source/🟦️.ts` and `📸️stale/🟦️.ts`. Stack: `buildGraphMembershipV1` (`📁️workspace`, `lstat` of a member) <- `inventory` (`📥️load/🟦️.ts` line 354) <- `sliceReadStepV1` <- `settleInventoryRoundsV1` <- `loadBuildGraphAttemptV1`. Every progress line of the read says `(attempt 1)`.
- The read was bound to the command snapshot, not the live root: `[graph-snapshot]` for the command digest names `sourceRoot=/Users/ueli/.l/3f08/s/main`, `workspaceRoot=/Users/ueli/Documents/semio`. The paths in the stack are the implementation (workspace) code, not the project root. The lane folder has `🎯️source` and `📸️stale` as empty directories (no files), the live tree has neither.
- So the `lstat` that failed ran against the snapshot, for members that the snapshot never held.

## Root cause

1. The member list of the inventory (`files=admission?.files`) comes from the admission memo, restored owner checkpoints and memoized owner facts. They are scoped by the snapshot **folder** (`buildGraphScopeKeyV1(selection, sourceRoot)`), and the folder is a persistent lane reused by every digest (`s/main` for all digests in the log, "0 copied, 0 removed"). The memos therefore carry members of an earlier cut that the new cut does not hold (the other agent's refactor had deleted them). The membership hash is the first step that touches each member itself, so it fails there.
2. `settleInventoryRoundsV1` threw before calling `follow`: `if(ports.immutable===true)throw error;` was the first line of the catch. `immutable` (= `sourceRoot!==undefined`) assumed that a failure of a snapshot read can only be a defect, because "nothing can move". That is true for edits, false for remembered facts of an earlier cut of the same folder. `follow`, the dirty set, `forget` (owner facts) and the repair rounds were never consulted, and the typed error reached the resident service as an unexpected failure.
3. Lines 354/372/392: 354 is the failing hash, 372 the `settledInventory` closure whose `follow` returns `membership:true` and the paths (never reached), 392 the verified-selection branch that already returns `undefined` for the same code (absorbed there, not here).

## Fix

- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️load/🔁️inventory-rounds/🟦️.ts`: `settleInventoryRoundsV1` classifies the failure first. For an `immutable` read a membership change that names paths is the snapshot's membership winning over a remembered fact: the owners that read the named paths are forgotten (`forget` may now be async), observed again against the snapshot in the next attempt, no pause, nothing becomes volatile (the members are simply not in the cut). A path named a second time, a failure without path, a non-membership failure, or more than twice `inventoryRounds` rounds stay defects. Live reads keep their existing follow/volatile/lenient machinery unchanged.
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️load/🟦️.ts`: the `forget` port also persists the paths (`forgetPersistedPathsV1(forgottenFile, paths)`) for a snapshot read, so restored owner checkpoints of the earlier cut are refused in the next attempt, as the live repair path already does.

## Tests

- New: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️load/🔁️inventory-rounds/🧪️tests/🫥️snapshot-membership/` (`🔣️.json` scenarios, independent Python oracle `🐍️.py` for attempts, dropped, forgotten owners, resulting members; `🟦️.ts` over a real folder and the real `buildGraphMembershipV1` `lstat`), for snapshot and live reads, plus the defect bounds (same path twice, no path).
- Updated: `🔁️inventory-rounds/🧪️tests/🟦️.ts` (immutable defect test split: no path ends at once; same path again ends after exactly one follow with only its readers re-observed).

## Not claimed

- Memo scope is still the folder, not the digest, by design (reuse between cuts of one lane); the fix makes that reuse safe instead of removing it.
- Live reads: the existing throw sites (`lenient&&membership`, path already tolerated, round cap without lenient ports) are unchanged; none of them was involved in this failure.
- The cold read takes about 25 minutes here, so no end-to-end `repo run` was repeated (forbidden for this task).

## Addendum: build 25 (reference f1784bb0) - the first fix was incomplete

### Why forgetting did not converge

`files` of an inventory is `admission?.files` (`🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️load/🟦️.ts`, the `catalog` step of `inventory`); only without an admission it comes from `workspaceBuildFilesV1` (a real walk). `admission` is `candidate`: either `remembered.admission` (admission memo or retained cut) or the result of `closeBuildOwnerAdmissionV1`, which unions the `files`/`observedFiles` of the memoized owner facts (890 memoized, 7 discovered in build 25). `forgetOwnerFactsReferencingV1` evicts only owners whose observation **rows** name the path or its parent listing. An owner can list a member in its facts (a fixture or watchdog JSON read through a pattern or an input declaration) without a row for it, so the owner stayed memoized, its facts re-entered `files` in the next round and the same paths were named again; my "second naming is a defect" rule then ended the read.

### Fix: the member list is reconciled against the snapshot's real tree

- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📁️workspace/🟦️.ts`: new `buildGraphPresentMembersV1(root, files)` (lstat in batches of 64, regular files only) returns `kept` and `absent`.
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️load/🟦️.ts`: for a read with `sourceRoot`, right after the admission is obtained (discovery, admission memo or retained cut) and **before** it is published or used, `files` and `observedFiles` are reconciled against the snapshot. Absent members are dropped from the admission itself, so the published admission memo, the `unchanged` comparison, `discoverOnce(basis)` and the membership hash all see only members of the cut. The owners that read them are also forgotten in memory and persistently (`forgetPersistedPathsV1`) as hygiene, and one `[graph-snapshot-members]` line names the dropped count and first paths. The read converges in the same attempt; a legitimately absent path is never a repeat.
- The settle rule from the first fix stays as the safety net for a path that still fails after reconciliation (a real defect: present at the check, gone at the hash cannot happen in a held snapshot).

### Tests

`🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️load/🔁️inventory-rounds/🧪️tests/🫥️snapshot-membership/`: the fixture gained, per scenario, the oracle values `reconciledAttempts` (1) and `absent`. New test per scenario: the memo keeps naming the absent members in every attempt (forget is a no-op), the real `lstat` reconciliation drops them, one attempt, nothing forgotten, members equal the oracle's, no volatile.

### Results

`repo test-file` on `🫥️snapshot-membership/🟦️.ts`: 13 pass, 0 fail (snapshot a9bf1510ef70). The earlier `🔁️inventory-rounds/🧪️tests/🟦️.ts` (14 pass) was not re-run after this addendum; the `📥️load/🟦️.ts` change itself is covered only by the reconcile helper test, not by an end-to-end `repo run` (not allowed here).
