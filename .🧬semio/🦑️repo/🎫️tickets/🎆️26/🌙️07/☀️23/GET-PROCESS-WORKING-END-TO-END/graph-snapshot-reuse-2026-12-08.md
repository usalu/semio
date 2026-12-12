# Graph snapshot reuse and graph identity

Date 2026-12-08. B = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build`.

## Cause

A graph read is keyed by the digest of the whole source cut (181,758 files). That digest is in the plan job key (`B/🏡️resident/🏛️service/🌐️host/🟨️.mjs` `jobKeyV1`), the in-flight read share key (`B/🏡️resident/🔌️ports/🧭️plan/🟨️.mjs` `readKeyV1`) and the slice pool keys (`shareKeyV1`, `baseOf`), all through `snapshotKeyV1` in `B/📸️snapshot/📌️read/🟦️.ts`. A peer edit of any one file changes that digest, so the key changes and the graph is planned again. A cut that the capture could not make consistent (peers still editing after 4 rounds) was not bound at all (`snapshotPlanRootsV1`, digest mode), so the read fell back to the live tree.

Host log evidence (`host-a4662f5d1653.log`, `[graph-snapshot]` lines): five different digests (32b66027, 8ecc20ba, 6f819ce8, e8752bfc, b2a88023) within about 6 hours, each read planned separately. The same digest on different lanes (repo-2, repo-3) was shared correctly, so the identity, not the sharing, was the problem.

Children already inherit the parent's receipt (`SEMIO_SOURCE_SNAPSHOT`, `_RECEIPT`, `_LIVE_ROOT`; `snapshotDueV1` never captures again inside a marker or an issued process invocation). The handle exists; what moved was the key it produced.

## Fix

The key now names the graph identity: the digest of only the project manifests and task configurations of the cut.

| Where | What |
|---|---|
| `B/📸️snapshot/🕸️graph-identity/🧬️schema/🔣️.json` (new) | Policy: basenames and suffixes of graph files (superset of `manifestBasenames` in `⚡️caching/🔣️policy.json`, plus nx.json, .nxignore, go.mod, go.work, pyproject.toml, BUILD.bazel, MODULE.bazel, WORKSPACE). |
| `B/📸️snapshot/🕸️graph-identity/🟦️.ts` (new) | `snapshotGraphPathV1`, `snapshotGraphDigestV1` (snapshot digest framing over graph files only), `snapshotGraphQuietV1`, row readers for plain and packed manifests. |
| `B/📸️snapshot/🟦️.ts` `captureLaneV1` | Receipt gets `graphDigest` and `graphConsistent` (true when the last round moved no graph file). |
| `B/📸️snapshot/⏩️advance/🟦️.ts` | Persistent snapshot state and advance result carry `graphDigest` (recomputed only when a generation changed rows, else kept) and `graphConsistent` (last journal batch had no graph file); lane receipts copy them. |
| `B/📸️snapshot/🧬️schema/🔣️.json` | Receipt: optional `graphDigest`, `graphConsistent`. |
| `B/📸️snapshot/📌️read/🟦️.ts` | `SnapshotReadV1.graph`; `snapshotPlanRootsV1` binds an inconsistent digest-mode cut when `graphConsistent`; `snapshotKeyV1` returns `graph ?? digest ?? null`; `snapshotReadHeldV1` validates `graph`. |
| `B/🏡️resident/🧬️schema/🔣️.json` | Plan frame `snapshot.graph` (closed schema). |

Effect: a parent and every child (same receipt), and any top-level run started while unrelated files change, share one graph read as long as no manifest or task config moved. A manifest edit changes the identity and re-plans.

## Tests (all passed through `repo test-file`)

- `B/📸️snapshot/🕸️graph-identity/🧪️tests/🟦️.ts` with fixture `🔣️.json`: 8 tests, 55 assertions. Classification fixture (language-agnostic), digest equal to an independent Python SHA-256 oracle that reads the policy from the schema file, caching-policy basenames law, quiet predicate, key sharing, real captures (oracle over the captured bytes; unrelated edits keep the graph digest, a manifest edit moves it; endless source churn leaves the cut graph-consistent, endless manifest churn does not), `snapshotPlanRootsV1` with real receipt files.
- `B/🏡️resident/🧪️tests/📌️snapshot-read/🟦️.ts`: new end-to-end test through the host service: parent and child with different digests and one graph identity are one load; a different graph identity is a second load. 4 pass.
- Existing `B/📸️snapshot/🧪️tests/🟦️.ts` (42), `⏩️advance/🧪️tests/🟦️.ts` (43, expectation of the read object extended by `graph`), `🏃️execution/🧪️tests/🟦️.test.ts` (4) pass.
- `repo typecheck`: no error in the touched files; 3 errors elsewhere (`📌️read/🧪️tests` REPO_ROOT, `🥂️bless/🧪️tests`), not from this change.

## Measurements

| What | Before | After |
|---|---|---|
| `repo run os-hub:dev --dry-run`, cold | killed at 1500 s still planning (2041 of 1551 admitted owner checks, 0 memoized; log in `🗑️generated/gsr-dry-1.err`) | not changed: `--dry-run` takes no snapshot, so it never used the key. The cold plan is a full plan either way. |
| Snapshot digest across generation 351 to 352 (about 12 min of live churn, 181,758 files) | digest 71c5d633 to 8781989f (changed) = new plan | graph identity 4eb42350 unchanged = same key, no new plan |
| Loads for parent plus child with different digests, same graph (host test) | 2 | 1 |
| Cost of the graph digest in a capture | none | 82 ms over 181,758 entries; it equals the value stored in the state |

I did not run a real `os-hub:dev` (it starts a dev server and a multi-hour plan), so the 2 h and 20 min figures have no measured "after". The measured claim is key stability and load count.

## Not done and risks

- The graph can depend on imports inside source files. A slice planned from cut A serves a request of cut B with the same graph identity even if a peer changed imports between them; the task itself still runs on the live tree. Widen the schema list if a source class must re-plan.
- `GENERATION_PIN` still excludes `nx` (tools `bazel`, `semio` only) and `projectOwnedBuildChildEnvironmentV1` deliberately clears the pinned graph path of neutral children. They now share through the key instead of through a pin; I did not change either.
- `graphDigest` is optional in the receipt schema (a producer that does not declare it falls back to the full digest). The persisted `main.state.json` of an older generation is recomputed once on the next advance.
- The repo and semio MCP servers failed to connect, so no ticket was opened or closed via `ticket_open`/`ticket_close`; work was recorded in this existing ticket folder. `🗑️generated` holds logs (`gsr-*`) and was kept.

## Follow-up 2026-12-08 (coordinator): the live `os-hub:dev` second read

Status: diagnosed, not fixed. The graph-identity change above does not reach this failure, and I did not ship a second code change because I could not prove a cause for the last item below. Evidence is in `🗑️generated/gsr-dry-1.*`, `gsr-dry-2.*` and the host log `host-fa1a266c0d3a.log`.

### 1. Why the graph identity did not hold

- `--dry-run` and the child retry paths take no snapshot (`snapshotDueV1` refuses `--dry-run` and anything started inside an issued process invocation), so there is no `graphDigest` to key them. The change only helps reads that carry a receipt, that is real `repo run` and `run-many` commands.
- Even with a receipt, a child that runs another closure has other `arguments` and `targets` in `jobKeyV1`, `readKeyV1` and `shareKeyV1`. That is by design (a different closure is a different read), so a failing child that restarts as `repo run <other target>` is a new job. Sharing between such jobs can only come from persisted per-owner work, not from the key.
- The scope that stores per-owner work includes the lane path: `buildGraphScopeKeyV1(selection, sourceRoot)` in `🕸️graph/🚪️admission/🟦️.ts` hashes the selection plus the source root. The snapshot lane a run gets (`repo`, `repo-2`, `repo-3`, `repo-4`) depends on which lane is free. There are 43 scope folders under `b/g/m/inference/selections`, four of them with 1,600 or more owner folders each. A run on a new lane starts with an empty `np` store for the same selection.
- The persisted `np` store is almost empty: of 43 scopes only one holds more than 5 record files (10), and the `<key>.json.records` folders are empty. `ownerRecordsPresentV1` looks for `<key>.json`, so the plan line says `owner records present: 0 of 1635` in every run, including right after a plan that sealed. I did not find why records are not kept (optional publications that the graph store declines, or pruning); `storage-events.jsonl` shows a 3.2 GB `artifact-publication` reservation regrown to 5.4 GB, so the store is under budget pressure.

### 2. What "owners taken" costs per owner (measured)

| Phase | Measurement |
|---|---|
| Inference of 1635 owners when running (`Inferring projects` in the host log of the finished plan) | 100 owners per 10 to 15 s, about 0.15 s per owner, 240 s in total, after 950 s of file inventory |
| Same phase in the warm dry-run 2 (`taken N of 1635`) | 141 to 499 in 56 s, 499 to 705 in 55 s: 3.7 to 6.4 owners per second, about 0.2 s per owner; 1471 of 1635 at 893 s |
| Inventory pass (`scanning the owners`), warm | 1,576 owner checks, 1,521 restored from checkpoints, 55 discovered, in about 10 minutes (13:13 to 13:23) |
| Same pass when the ledger vouches the owners | `[owner-vouch] end` skipped 1,151,923 row probes, 2,045 owners from checkpoints, 244 discovered |
| Coordinator run | 871 of 1635 in 5,688 s: 6.5 s per owner, about 30 times the measured pace, so that run was waiting (memory grants, swap, restarts), not computing |

So the per-owner work is not 90 minutes of compute. The cost is the repeated passes: each slice worker restart (`slice-release` for memory, caused by the heavy owners `dsl-derive-rs` 254k rows, `s-dev-composition` 192k, `os-hub` 76k run in the parent because no 4096 MB child fits) re-enters the inventory pass and re-verifies restored owners; and the queue for a 4.3 GB grant (waits of 60 to 363 s).

### 3. Is the inventory already incremental and persistent?

Mostly yes, and the warm run proves it: `0 restored owner checkpoints` in the cold run (killed at 1500 s) became `589`, then `1,506` of 1,560 owner checks in dry-run 2, taken from the checkpoints the killed run had written. The mechanisms are in place: owner checkpoint packs (`🕸️graph/📥️load/💾️owner-checkpoint`), the vouch ledger `owners.vouched.json` (`🪪️owner-vouch`, 2,414 owners, flushed every 64 owners or 15 s, journal-checked), the admission memo `<scope>.admission.json` and sibling-scope seeding. The gaps seen:

- The vouch ledger opened with `vouched 0` on 3 of 11 worker starts (alternating with 688 and 2,414), so those restarts re-verified every restored owner. The log does not say why (stored ledger refused, journal answer not exact or beyond its 5 s timeout).
- The `np` owner records are not persisted (above), so each completed plan infers all 1,635 owners again, about 4 minutes on a quiet host.
- The scope includes the lane path, so checkpoints reach other lanes only through sibling lookup, and `np` records and the admission memo do not.

### 4. Timings (planning-only path: `repo run os-hub:dev --dry-run`)

| Run | Result |
|---|---|
| Cold (dry-run 1, 10:45) | killed at 1500 s; still in the inventory pass |
| Warm (dry-run 2, 13:13), started on the checkpoints of the killed run | inventory pass about 10 min, owner take phase reached 1471 of 1635 at 893 s into its slice, then a further attempt began; at 13:50 (37 min) still not finished, and ended by its 2400 s timeout at 13:53 (`gsr-dry-2.time`) |

I could not reach a completed warm figure, so the claim "warm planning is faster" is only supported as: the first pass of the warm run needed about 10 minutes for an inventory that the cold run had not finished in 25.

### Recommended next changes (not made)

1. Drop the lane path from `buildGraphScopeKeyV1` and rebase the stored rows between lanes for the `np` records and the admission memo, as the checkpoint already does through `rebaseBetweenRootsV1`.
2. Find why `np/<key>.json` records are not kept (optional-publication gate in `withBuildGraphOptionalPublicationsV1`, the `graph` image budget) and keep them, so a completed plan is warm.
3. Make the vouch ledger refusal visible (reason in the `[owner-vouch] open` line) and raise its 5 s journal timeout under load.
4. Run the three heavy owners last in a worker of their own so their memory does not restart the whole pass.

## Follow-up 2 (2026-12-08): four root causes, fixes and tests

### 1. Why owner `np` records are not persisted (proven by trace)
Instrumentation: `optional-trace.jsonl` beside the graph store (rotated at 1 MiB) now records every optional publication (`published` or `declined` with reason, bytes, quota) and every inline eviction (`evicted`, ms, group and unit reports).
Evidence from the live store (1,523 rows): 1,516 declines, all `retained-quota`; 7 publications. The ledger sat at 1,073,741,583 of 1,073,741,824 bytes. The eviction rows show why it never recovered: the pass saw 6 groups, all 5 to 6 of them "protected" (written within 10 minutes, because several runs and lanes wrote their own per-lane scope at once), and the own-group unit pass had nothing to retire. Group-level LRU is all-or-nothing, so a group that is written all the time is never reclaimed and a full quota declines every owner record.
Fixes: (a) scope is lane independent (item 3), so lanes stop multiplying groups; (b) `retireBuildGraphOptionalGroupsLruV1` gains `units:true`, a second pass that retires the idle units of protected groups under each group's lease (units written within the protected time stay); the inline eviction uses it.
Tests: `optional-trace` (`📥️inputs/💾️storage/🧭️trace`, CPython reader, rotation), and the new case in `♻️lru/🟦️.ts`. Both pass.

### 2. Why the vouch ledger opened empty on worker restarts
One shared `owners.vouched.json` was overwritten or deleted by readers of other feeds, and the immutable feed was keyed by lane path, and the worker did not know the snapshot digest. Fixes: one ledger file per change-feed epoch (`ownerVouchFileV1`), at most `keepLedgers` (8) kept; explicit `reason` (`no-cursor`, `cursor-timeout`, `no-ledger`, `ledger-invalid`, `ledger-key`, `since-timeout`, `since-inexact`) in `counts()` and the log; the immutable feed identity is the snapshot content digest (worker gets `SEMIO_GRAPH_SOURCE_DIGEST`); owner ids are root-relative (`ownerRowsDigestV1(owner,rows,root)`), so another lane vouches the same owner. The timeout was not raised.
Tests: owner-vouch `🟦️.ts` (per-epoch isolation, reasons, root-relative digest vs CPython), shared-ledger (pruning), immutable (per-source ledgers, CPython model). All pass.

### 3. Scope independent of the lane
`buildGraphScopeKeyV1(selection)` hashes the selection only. Rows are rebased between lanes by `snapshotLaneRootsV1`/`teachSnapshotLaneRootsV1` (`📸️snapshot/🛤️lane-roots`), called in the loader and the farm service. No compatibility layer. Tests: registry-reads (7 pass), lane-roots with CPython root-prefix oracle (pass), held-snapshot scope test (pass).

### 4. Heavy owners
The heavy-owner fallback now flushes the checkpoint and the vouch (`flush(true)`, `flush()`), so a memory restart re-enters with those owners vouched instead of in the inventory pass. Only unit-level coverage via the vouch tests; no dedicated heavy-owner test yet.

### Not verified (honest limits)
- No cold/warm/other-lane timings: every planning run was blocked for 4 to 7 minutes and more behind other machines' slice worker (1 of 1 pool slots occupied), and `os-hub` has no `lint` target, so `run-many --targets=lint` fails the plan schema after the read. Needs a quiet host and a real target.
- Suites that extract `loadBuildGraphAttemptV1` (held-snapshot read tests, seal-under-churn, candidate, stale-facts, repair-rounds) currently fail on `scopeBudgetGuardV1` / `inventoryHandoverV1`, free identifiers another change added to the loader without binding them in those worlds. I added the `teachSnapshotLaneRootsV1` binding to those worlds; the rest belongs to that change.
- Logs stay in `🗑️generated` (gsr-tests-*, gsr-rm-*).

## Follow-up 3 (2026-12-08): graph-read suites green, heavy-owner flush test

The loader's functions are extracted and run in test worlds with an explicit binding per free identifier. The loader gained five identifiers from my change and from the concurrent loader changes; the dependency injection of the loader itself is complete (every one is a plain import), only the worlds lacked bindings. Bound in the four worlds (`seal-under-churn/🏗️world.ts`, `candidate`, `stale-facts`, `repair-rounds`):
- real implementations: `scopeBudgetGuardV1`, `inventoryHandoverV1`, `flushOwnerProgressV1` (read only global env or pure, so they are inert in a world)
- virtual-tree stubs: `teachSnapshotLaneRootsV1` (no-op), `buildGraphPresentMembersV1` (all files present, the worlds have no disk), `registryAskV1` (`{registryDigest:"registry"}`, what the farm tests assert).

Heavy-owner flush, fixed at the source: the duplicated `try{checkpoint.flush(true)}try{vouch.flush()}` in the abort handler and the heavy-owner fallback is now one function, `flushOwnerProgressV1(holders)` (`📥️load/♻️owner-recycle`), which flushes each holder on its own so one failure never keeps the other from landing. Test `♻️owner-recycle/🧪️tests/🟨️flush`: fixture of 5 holder combinations against an independent CPython model, and a real vouch whose owners were recorded below the flush threshold, flushed next to a failing checkpoint, then reopened and found vouched with no refusal reason. 2 pass.

Results (direct bun run and `repo test-file`): held-snapshot 4/4, seal-under-churn 5/5, candidate 2/2, stale-facts 3/3, repair-rounds 35/35, owner-vouch 7/7, inventory 11/11, flush 2/2, lane-roots, trace, LRU all pass. The earlier "not verified" limit on these suites is closed. Cold/warm/other-lane timings are still not measured (host contention, no valid cheap target for `os-hub`).
