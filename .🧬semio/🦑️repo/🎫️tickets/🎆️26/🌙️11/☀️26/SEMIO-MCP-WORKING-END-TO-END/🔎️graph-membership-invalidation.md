# 🔎 Graph Membership Invalidation

Root of the graph code: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/` (short: `G/`).

## Verified cause (partly)

- Verified by test: the plain rule `createPathRowMatcherV1(paths)` (`G/📥️inference/📦️project-nodes/♻️taken-memo/🟨️.mjs`) matched every `readdir` row whose path is a moved path or the parent of one. So any moved root child (a non-member `.gitignore`, `offload-reachable.json`, even a content-only edit that leaves the listing unchanged) or the root directory itself forgot every owner that lists the root. Test: `G/📥️load/🎯️moved-scope/🧪️tests/🟦️.ts` ("the plain rule forgets every root lister ...").
- Not verified: that the 47 paths of the log were these files. Moved paths are the paths of stale rows (`G/📥️load/🟦️.ts`, `moved=stale.map(row=>row.path)`), not file system events. 47 paths forgetting all 1413 owners is equally explained by exact `file`/`stamp` rows of the graph implementation files rewritten at 11:05 that every owner row names. That case is a true dependency and is still forgotten, by design. No memo could be dumped, so this stays a hypothesis.
- Directory mtime never entered the match; the listing fact is a digest of names and types. The mtime only keys a cache (`currentDirectoryStampV1`). The defect was the parent-listing mapping, which ignored whether the listing changed.

## Production path (item 3)

`createPassReuseV1` is called in `G/📥️load/🟦️.ts` (`const reuse=createPassReuseV1(...)`, round loop: `reuse.boundary({round:rounds,moved})`, moved = paths of stale rows). `createReadTakenMemoV1` is also created by `G/📥️load/🧭️registry-follow/🟦️.ts`. Three more forgetters apply the same rule to the same `moved`, and all three were changed:
1. taken memo (`evictReferencing`, the "owner(s) forgotten" count).
2. owner facts memo (`forgetOwnerFactsReferencingV1` / `evictOwnerFactsReferencingV1`, `G/📥️load/🟦️.ts`).
3. persisted forgotten paths (`G/📥️load/🪦️forgotten-paths/🟦️.ts`), which refused persisted records of every root lister across reads.

## Fix

- New `G/📥️load/🎯️moved-scope/🟦️.ts` (+ `🧬️schema/🔣️.json`): the scope. Listing signature = member entries (directories, links, and files that `graphMemberPredicateV1()` accepts, after `sourceTreeFilterV1`) by name and type; never mtime. `observe` records it when the memo remembers an owner's listing rows; `changed` compares now against it; unknown or missing is changed (a doubt forgets). `global` = taxonomy and build policy suffixes (taxonomy and graph-member policy stay global).
- `createPathRowMatcherV1(paths, scope)`: non-listing rows match by exact path; listing rows match only when `scope.listing.changed(dir)`; a global path matches every row.
- `evictReferencing(paths, {exact})`: `exact` is the plain rule. `G/📥️load/♻️pass-reuse/🟦️.ts` uses it when the same moved set arrives at two boundaries in a row, because then the finest rule left a stale row standing (a non-member name change alters the digest of a listing fact, so an unevicted trusted entry would stay stale). This bounds the extra cost to one boundary.
- Persisted forgotten paths: entries carry optional `listing:true`; listing rows are refused only for directories whose member listing changed, named rows only for non-listing kinds.
- Deliberately kept: exact rows of non-member files (e.g. `Cargo.lock` closure rows, `.gitignore` rows) still forget the owners naming them; a trusted memo entry skips row verification, so dropping them would be unsound.

## Known limit

A listing fact digest still includes non-member names. After a non-member file is added or removed, rows listing that directory are stale until the escalation of the repeated moved set (one extra boundary) or an owner re-take. Making the fact itself member-based is unsafe (plugins list `.rs` files and other non-members through listing rows) and was not done.

## Tests

- `G/📥️load/🎯️moved-scope/🧪️tests/🔣️.json` and `🟦️.ts`: language-agnostic case table (moved paths to forgotten owners), an independent Python implementation, picomatch as the third-party member oracle, 1413-owner churn test, real-directory test (non-member file, rewrite, utimes: no change; member added: change).
- `G/📥️load/🪦️forgotten-paths/🧪️tests`: case table and Python oracle updated for `listing` entries.
- `G/📥️load/♻️pass-reuse/🧪️tests/🟦️.ts`: live boundary: root churn forgets 0, same moved twice forgets all.
- Harness bindings updated (`movedRowRuleV1` parameter) in `🧪️tests/🕸️graph/{🧊️stale-facts,🌊️seal-under-churn,🩹️repair-rounds}`.
- Results: moved-scope 19 pass, forgotten-paths 5 pass, pass-reuse 4 pass, registry-reads memo 3 pass, resident pass-notice 3 pass.
- Not verified: taken-memo (3 files), stale-facts, seal-under-churn, repair-rounds, candidate. Every run failed before any test with `Short test sandbox root required` (`🧰️framework/🔨️modules/🏃️process/🧪️testing/🏖️sandbox/📁️root/🟦️.ts`, root longer than `maximumRootLength` on this host/session; also on a worker, also with TMPDIR=/tmp). It is environmental, not a test result; rerun them where the sandbox root fits. The three harness edits are unexecuted.
