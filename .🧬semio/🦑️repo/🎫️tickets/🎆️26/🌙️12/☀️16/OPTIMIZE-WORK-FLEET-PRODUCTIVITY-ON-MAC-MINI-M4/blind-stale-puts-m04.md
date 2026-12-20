# Blind stale puts (2026-12-19)

## Verdict
Blind puts (`base: null`) that re-assert an older content of an existing path are not a g1-m04 accident only: the store holds **80** of them since 2026-12-17 (non-`.git` paths, previous event of the path a put of other content, content equal to an earlier put of the path). **31** are still the fleet head of their path. By origin (all / still head): g1-m03 3/0, g1-m04 38/22, g1-m05 25/9, g1-m07 1/0, g1-m11 1/0, g1-m12 1/0, g1-m15 6/0, g1-m17 5/0. g1-m04 and g1-m05 published them in bursts (one second, consecutive counters), which is the signature of a replica that publishes its leftover tree right after a rebaseline or a manifest loss.

## Why the server never republished package.json
The register row of g1-server for `package.json` is 6b19dbd3 and the disk is 6b19dbd3: the server held the blind put of g1-m04 back (`ring_holds`, audited in `.cache/f/held-stale.jsonl`, no `reason`, `head` 6b19dbd3), so its manifest and register never moved. In `publish_paths` a file whose hash equals the register row is a `touch` (stamp refresh), never a put. Rewriting the file in place therefore cannot publish: the replica has nothing to say. The fleet split is by judgement: replicas with the content in their ring held the put, rebaselining or receive-only replicas (`admit` skips `hold_stale_puts` while `receive_only` or a rebaseline marker exists) and replicas without the ring applied it. A republish needs an event with a base that is the stale head (a deliberate revert, admitted by every receiver), which only an explicit intent can justify (an automatic one would also revert genuine puts a guard held wrongly, see `replica-lost-files.md`).
Current state: `package.json` head is `1797686716901-000000-g1-server` 6b19dbd3 (base 0940c5a6, a later edit pair from the server); disk and head agree; the m04 put is no longer the head.

## Root cause in the engine
1. m04 published 38 blind puts of older content (and about 770 blind puts in total in the 12-18 17:1x-17:2x burst, 179 more at 12-19 04). A put is blind when the register has no usable row for the path (`current` is `None` or `unverified`) and the manifest does not hold the path back (`manifest_queued` false) or does not know it.
2. Every guard of `publish_paths` that rejects old content reads the replica's own state (manifest head, register row, ring, apply queue): `unproven_revert_is_stale` and `ring_holds` need a head that differs from the content; a replica whose manifest lags (or lacks the path) sees its leftover file as "equal to the head" or as a new file.
3. The receiving side cannot repair it: receive-only/rebaselining replicas apply every put, the others judge by their own ring.
Fix (engine, `publish_paths`): a put with no base whose bytes are already in the store is refused when the **journal** (every retained segment of every origin, independent of the manifest) shows the newest event of the path is a put of other content and an older put of the path carried exactly these bytes (`blind_republish`). The bytes go to `lost/`, the register takes the manifest head if any, the path is queued, `stale-base-write` is noted. A path whose newest event is a delete, a path without history and genuinely new bytes are untouched; a revert on the head has a base and is untouched.
Not proven: the exact branch of m04 (its daemon log is not in the store). The guard is independent of the branch.

## Repair
- Quarantine detection: `staleContentVerdictV1` / `stale_content_is_stale` now also treat a put on **no base** as stale when its content equals any earlier content of the path (journal order, `earlier`), and the predecessor being the Git HEAD no longer hides older contents (rank of the predecessor is its journal position). `quarantineStalePutsV1` reads every retained segment of every origin (was: the last 3 and a 6 h history), ignores `.git/` and `.cache/`, and the `repo replica quarantine` command no longer passes the Git HEAD as "oldest content": with it, the genuine admission file of g1-m17 (0c9e3658, the one m08/m06 miss) was flagged as stale (HEAD already holds the newest content), which would have regressed it.
- New outcome `reasserted`: the replica already holds the replaced bytes (it held the stale put back). The bytes are rewritten (fresh stamp), a row `{path,sha256,base,hlc}` is queued in `.cache/f/reassert-queue.jsonl` and the engine publishes it as a put of that content on the stale content as base (`publish_reasserted` each follow turn, and `publish_paths` for the scanned paths); `restored` stays as before (stale bytes under `lost/`, replaced content back, published as an ordinary edit).
- Run on g1-server (script `blind-stale-puts-quarantine.ts`, same function the command calls; the installed `repo` binary runs older code and reported 0 candidates, a new native image/TS install is needed for the CLI itself): origins g1-m04, g1-m05, g1-m11 since 2026-12-17T00:00Z: **40 candidates, 1 restored, 39 reasserted (queued)**. The restored put (`stock-publication-after-dependency-settlement.md`, 125eee4a) is already published by g1-server (`1797687911623-000000-g1-server`); `📜️script.ts` was also republished (451a84ac) as an ordinary edit. The 39 queued rows wait for a daemon with the new engine code (`.cache/f/reassert-queue.jsonl`); the running native daemon ignores the file. After the next native rollout run `repo replica status` and check that the queue file is gone and the paths have new g1-server puts.
- Left alone: 16 further candidates of g1-m03, g1-m07, g1-m12, g1-m15, g1-m17 (single, scattered puts, mostly on an older known base: deliberate or unproven, not a rebaseline burst). Re-run the script with those origins to list them (dry run is the default).
- Fleet gate: g1-m04 stays `sync-off` until the new native image runs there.

## Files (under `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/`)
- `🎣️tiers/🟦️.ts`, `🎣️tiers/🦀️.rs` (`staleContentVerdictV1`, `stale_content_is_stale`), `🎣️tiers/🧬️schema/🔣️.json` (`StaleContentCase` EN/DE), `🎣️tiers/🧪️tests/🧫️fixtures/🔣️.json` (7 new vectors, 1 vector flipped), `🎣️tiers/🧪️tests/🐍️.py`, `🎣️tiers/🧪️tests/🗃️recovered.test.ts` (independent SQLite oracle).
- `🔁️replica/🚧️quarantine/🟦️.ts`, `🔁️replica/🚧️quarantine/📖️texts/🔣️.json`, `🔁️replica/🚧️quarantine/🧪️tests/🟦️.ts`, `🔁️replica/⌨️command/🟦️.ts`.
- `🔁️replica/⚙️engine/🦀️.rs` (`take_reassertions`, `keep_reassertions`, `append_reassertions`, `publish_reasserted`, `blind_republish`, publish branch), `🔁️replica/⚙️engine/🛬️follow/🦀️.rs` (one call), `🔁️replica/⚙️engine/🧪️tests/🦀️.rs` (2 scenarios).
- Ticket: `blind-stale-puts-scan.py` (the audit), `blind-stale-puts-quarantine.ts` (the run).

## Tests
- tiers: bun 487 pass, 0 fail; `🗃️recovered.test.ts` (SQLite oracle) 1 pass; Python oracle 0 mismatches; cargo `semio-framework-replica-tiers` 29 passed.
- quarantine bun: 4 pass (new: blind older content, reassert queue, never-seen content kept).
- engine `--test scenarios` (whole suite, load 100+): 183 passed, 1 failed, 11 ignored; the failure `the_content_compare_of_a_resync_is_bounded_resumable_after_a_restart_and_ends_the_marker_only_when_done` (compare/rebaseline area of the other agent, time-bounded) passes alone (1 passed); the 2 new scenarios (`a_blind_put_of_an_older_content_over_a_newer_head_is_never_published_by_a_replica_that_is_behind`, `a_replica_that_held_a_stale_put_back_republishes_its_bytes_on_the_stale_content_when_the_quarantine_queues_the_intent`) pass. The daemon crate was not rebuilt.

## The 80 blind puts of older content (path, sha, hlc)
| time (CET) | origin | state | blind sha | replaced sha | hlc | path |
|---|---|---|---|---|---|---|
| 12-17 02:44:27 | g1-m15 | superseded | `9fbdde66` | `e3dfffbe` | 1797471867190-000000-g1-m15 | `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️19/DEV-WFC-WORKING-FOR-ALL-ARTIFACT-EDITORS/verification-2026-12-16.md` |
| 12-17 02:46:04 | g1-m17 | superseded | `9fbdde66` | `2a81c0b0` | 1797471964611-000000-g1-m17 | `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️19/DEV-WFC-WORKING-FOR-ALL-ARTIFACT-EDITORS/verification-2026-12-16.md` |
| 12-17 02:50:11 | g1-m03 | superseded | `9fbdde66` | `2a81c0b0` | 1797472211790-000000-g1-m03 | `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️19/DEV-WFC-WORKING-FOR-ALL-ARTIFACT-EDITORS/verification-2026-12-16.md` |
| 12-17 02:50:40 | g1-m03 | superseded | `9fbdde66` | `cc89434f` | 1797472240012-000000-g1-m03 | `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️19/DEV-WFC-WORKING-FOR-ALL-ARTIFACT-EDITORS/verification-2026-12-16.md` |
| 12-17 02:51:45 | g1-m15 | superseded | `9fbdde66` | `2a81c0b0` | 1797472305924-000000-g1-m15 | `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️19/DEV-WFC-WORKING-FOR-ALL-ARTIFACT-EDITORS/verification-2026-12-16.md` |
| 12-17 02:55:50 | g1-m15 | superseded | `9fbdde66` | `2a81c0b0` | 1797472550828-000000-g1-m15 | `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️19/DEV-WFC-WORKING-FOR-ALL-ARTIFACT-EDITORS/verification-2026-12-16.md` |
| 12-17 03:25:15 | g1-m07 | superseded | `fddc6c52` | `ced70f82` | 1797474315989-000000-g1-m07 | `🌎️hub/Cargo.lock` |
| 12-17 05:03:38 | g1-m12 | superseded | `ce99fd5b` | `fddc6c52` | 1797480218304-000000-g1-m12 | `🌎️hub/Cargo.lock` |
| 12-17 05:04:16 | g1-m17 | superseded | `ce99fd5b` | `fddc6c52` | 1797480256469-000000-g1-m17 | `🌎️hub/Cargo.lock` |
| 12-17 05:28:36 | g1-m17 | superseded | `5e368baf` | `fddc6c52` | 1797481716325-000000-g1-m17 | `🌎️hub/Cargo.lock` |
| 12-17 05:30:39 | g1-m17 | superseded | `5e368baf` | `d8b82c30` | 1797481839736-000000-g1-m17 | `🌎️hub/Cargo.lock` |
| 12-17 09:45:47 | g1-m15 | superseded | `641aa83d` | `ce99fd5b` | 1797497147406-000000-g1-m15 | `🌎️hub/Cargo.lock` |
| 12-17 10:01:41 | g1-m15 | superseded | `286f6fbc` | `5e368baf` | 1797498101497-000000-g1-m15 | `🌎️hub/Cargo.lock` |
| 12-17 10:57:12 | g1-m03 | superseded | `04b988e2` | `a95a366c` | 1797501432986-000000-g1-m03 | `🌎️hub/Cargo.lock` |
| 12-17 10:58:30 | g1-m17 | superseded | `a95a366c` | `41a4c9a1` | 1797501510655-000000-g1-m17 | `🌎️hub/Cargo.lock` |
| 12-17 16:04:29 | g1-m05 | superseded | `1444de73` | `3b1fff8e` | 1797519869193-000000-g1-m05 | `✏️s/🔌️plugins/📕️norm/🧪️tests/📥️insert-bindings/🥒️.feature` |
| 12-17 16:04:29 | g1-m05 | superseded | `f755967a` | `4b3102e4` | 1797519869193-000001-g1-m05 | `✏️s/🔌️plugins/📕️norm/🧪️tests/🩹️sparse-patch/🥒️.feature` |
| 12-17 16:04:29 | g1-m05 | superseded | `339d5302` | `05fca1e7` | 1797519869193-000002-g1-m05 | `✏️s/🔌️plugins/📕️norm/🧪️tests/🧬️mutation-aggregate/🥒️.feature` |
| 12-17 16:04:29 | g1-m05 | superseded | `1f0c265a` | `c9d58aca` | 1797519869193-000003-g1-m05 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🧪️tests/🧭️journeys/🦀️.rs` |
| 12-17 16:04:29 | g1-m05 | superseded | `da464152` | `493beb34` | 1797519869193-000004-g1-m05 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🤖️journey-driver/🦀️.rs` |
| 12-17 16:04:29 | g1-m05 | superseded | `8f2b2e1c` | `eb87069f` | 1797519869193-000005-g1-m05 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🤖️journey-driver/🏋️load/🦀️.rs` |
| 12-17 16:04:29 | g1-m05 | superseded | `cab2163c` | `a15f7686` | 1797519869193-000006-g1-m05 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🧪️tests/🧭️membership/🟦️.ts` |
| 12-17 16:04:29 | g1-m05 | superseded | `4c77ed05` | `34062e68` | 1797519869193-000007-g1-m05 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🔮️oracles/🔣️.json` |
| 12-17 16:04:29 | g1-m05 | superseded | `8cd5c6fe` | `167e5611` | 1797519869194-000000-g1-m05 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🦀️.rs` |
| 12-17 16:04:29 | g1-m05 | superseded | `dc255a8c` | `7f405961` | 1797519869194-000001-g1-m05 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/🚪️admission/💰️budget/🧬️schema/🔣️.json` |
| 12-17 16:04:29 | g1-m05 | superseded | `a9cb310c` | `ea3b267c` | 1797519869194-000002-g1-m05 | `🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/🧱️flow-host-model/📦️packages/🦀️rust/Cargo.toml` |
| 12-17 16:04:29 | g1-m05 | superseded | `a32b44cd` | `de6c05ef` | 1797519869194-000003-g1-m05 | `🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🕸️wasm/🎬️actions-a/🗜️preview-toggle-clusters-and-export/🦀️.rs` |
| 12-17 16:04:29 | g1-m05 | superseded | `faa49422` | `e1c153a7` | 1797519869194-000004-g1-m05 | `🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🧩️extensions/🕸️wasm/📦️packages/🦀️rust/Cargo.toml` |
| 12-17 16:04:29 | g1-m05 | superseded | `cd02656e` | `757d7f40` | 1797519869194-000005-g1-m05 | `🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🧩️extensions/🕸️wasm/📥️request/🦀️.rs` |
| 12-17 16:36:51 | g1-m11 | superseded | `900641d8` | `16c3e6f5` | 1797521811266-000000-g1-m11 | `🎓️teaching/🏛️architecture/🧍️staffage/🎯️targets/⚛️react/🔨️modules/🏠️overview/🟦️.tsx` |
| 12-17 16:38:57 | g1-m15 | superseded | `16c3e6f5` | `900641d8` | 1797521937563-000000-g1-m15 | `🎓️teaching/🏛️architecture/🧍️staffage/🎯️targets/⚛️react/🔨️modules/🏠️overview/🟦️.tsx` |
| 12-17 19:14:24 | g1-m04 | live | `8c7e64d2` | `989b2854` | 1797531264000-000000-g1-m04 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/🎯️placement/🧪️tests/🟦️.ts` |
| 12-18 17:16:46 | g1-m04 | live | `afd1d7f3` | `16599cb9` | 1797610606663-000000-g1-m04 | `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/SEMIO-MCP-WORKING-END-TO-END/sdk-current-surface.mjs` |
| 12-18 17:16:46 | g1-m04 | live | `03c5afbf` | `3f308f3e` | 1797610606663-000001-g1-m04 | `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️17/SELF-IMPROVING-WORK-FLEET-WITH-WORKER-BLOCKER-REPORTS/blockers-typescript-twin.md` |
| 12-18 17:16:46 | g1-m04 | live | `8b509a4f` | `e759d8c5` | 1797610606663-000002-g1-m04 | `🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/📡️stdio/🚪️gateway/🧪️tests/warm-readiness.test.ts` |
| 12-18 17:16:46 | g1-m04 | live | `3a2fbd7a` | `9723d658` | 1797610606663-000003-g1-m04 | `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/SEMIO-MCP-WORKING-END-TO-END/catalog-reconciliation-2026-12-17.md` |
| 12-18 17:16:46 | g1-m04 | live | `02673e49` | `3e12ad0b` | 1797610606663-000004-g1-m04 | `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/SEMIO-MCP-WORKING-END-TO-END/causal-actor-compile-repair.md` |
| 12-18 17:16:46 | g1-m04 | live | `46f9e4dd` | `4d3395f0` | 1797610606663-000005-g1-m04 | `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️13/FULLY-CONTROLLABLE-FEM-MESHING-AND-FULL-FEATURED-ANALYSIS/fem-distributed-load-lifecycle.ts` |
| 12-18 17:16:46 | g1-m04 | live | `a478a7a3` | `f6a13055` | 1797610606663-000006-g1-m04 | `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/SEMIO-MCP-WORKING-END-TO-END/sdk-current-surface.test.mjs` |
| 12-18 17:16:46 | g1-m04 | live | `e7a4e20c` | `a701ae8f` | 1797610606663-000007-g1-m04 | `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/SEMIO-MCP-WORKING-END-TO-END/catalog-reconciliation.mjs` |
| 12-18 17:16:46 | g1-m04 | superseded | `b80d6fc2` | `8184ed12` | 1797610606663-000008-g1-m04 | `🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🧪️tests/🔭️publication-revalidate/serving-receipt.test.ts` |
| 12-18 17:16:46 | g1-m04 | live | `8b314f10` | `125eee4a` | 1797610606663-000009-g1-m04 | `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/SEMIO-MCP-WORKING-END-TO-END/stock-publication-after-dependency-settlement.md` |
| 12-18 17:16:46 | g1-m04 | live | `f4897700` | `f4499287` | 1797610606663-000010-g1-m04 | `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/SEMIO-MCP-WORKING-END-TO-END/catalog-reconciliation.test.mjs` |
| 12-18 17:18:34 | g1-m04 | superseded | `8df7b777` | `84eef8c7` | 1797610714842-000002-g1-m04 | `🧰️framework/Cargo.toml` |
| 12-18 17:18:34 | g1-m04 | live | `20ab389e` | `c018bd05` | 1797610714842-000003-g1-m04 | `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️17/SELF-IMPROVING-WORK-FLEET-WITH-WORKER-BLOCKER-REPORTS/blockers-scenarios-source.py` |
| 12-18 17:18:34 | g1-m04 | live | `ab8f9d18` | `0a58d7f4` | 1797610714842-000004-g1-m04 | `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️17/SELF-IMPROVING-WORK-FLEET-WITH-WORKER-BLOCKER-REPORTS/design.md` |
| 12-18 17:18:34 | g1-m04 | superseded | `89b19c25` | `190bdb65` | 1797610714842-000005-g1-m04 | `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️17/SELF-IMPROVING-WORK-FLEET-WITH-WORKER-BLOCKER-REPORTS/summary.md` |
| 12-18 17:18:34 | g1-m04 | superseded | `f5ccd739` | `af1989c9` | 1797610714842-000006-g1-m04 | `Cargo.toml` |
| 12-18 17:18:34 | g1-m04 | live | `9a6e630d` | `451a84ac` | 1797610714842-000007-g1-m04 | `📜️script.ts` |
| 12-18 17:18:34 | g1-m04 | live | `8d0a34be` | `8fc6fa43` | 1797610714842-000008-g1-m04 | `📋️build-owners.json` |
| 12-18 17:20:39 | g1-m04 | live | `7d45eaae` | `6b19dbd3` | 1797610839278-000087-g1-m04 | `package.json` |
| 12-18 17:20:39 | g1-m04 | superseded | `4a150837` | `0526d51a` | 1797610839278-000088-g1-m04 | `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🪪️execution-lease/🟦️.ts` |
| 12-18 17:20:39 | g1-m04 | superseded | `c1428a5c` | `e9b1a854` | 1797610839278-000089-g1-m04 | `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧷️actor-reservation/🟦️.ts` |
| 12-18 17:20:39 | g1-m04 | superseded | `7a80f9e6` | `e0a8556d` | 1797610839279-000000-g1-m04 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📂️paths/🧪️tests/📍️placement.test.ts` |
| 12-18 17:20:39 | g1-m04 | superseded | `ad1efb4e` | `2e52a317` | 1797610839279-000001-g1-m04 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📂️paths/📍️placement.ts` |
| 12-18 17:20:39 | g1-m04 | superseded | `228585b8` | `e3a52d32` | 1797610839279-000002-g1-m04 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🧪️tests/🟦️.ts` |
| 12-18 17:20:39 | g1-m04 | live | `9759c063` | `2f05ac83` | 1797610839279-000003-g1-m04 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🚦️trampoline/📟️refresh.ts` |
| 12-18 17:20:39 | g1-m04 | superseded | `81431e2a` | `9be1134e` | 1797610839279-000004-g1-m04 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🚦️trampoline/🧪️tests/foreground-capacity.test.ts` |
| 12-18 17:20:39 | g1-m04 | superseded | `bfa79622` | `f9780a1d` | 1797610839279-000005-g1-m04 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🔁️promoter/🎟️capacity/🧪️tests/🟦️.ts` |
| 12-18 17:20:39 | g1-m04 | superseded | `53f8f0a1` | `1fe4df7a` | 1797610839279-000006-g1-m04 | `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️host/🧮️commitment/🧪️tests/♻️recovery.json` |
| 12-18 17:20:39 | g1-m04 | superseded | `8ea3002b` | `f588c32e` | 1797610839279-000007-g1-m04 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🍎️substrate/🌱️birth/🧪️tests/🟦️.test.ts` |
| 12-18 17:20:39 | g1-m04 | superseded | `c21c9cf5` | `02b1c6ad` | 1797610839279-000008-g1-m04 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🍎️substrate/🌱️birth/🧪️tests/🪙️funded.test.ts` |
| 12-18 17:20:39 | g1-m04 | superseded | `93207ca5` | `5e22f78e` | 1797610839279-000009-g1-m04 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🍎️substrate/🌱️birth/🧪️tests/claim.test.ts` |
| 12-18 17:20:39 | g1-m04 | live | `c285d4a4` | `a63c972c` | 1797610839279-000010-g1-m04 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/📸️cut/🌱️bootstrap/🧪️tests/frames.json` |
| 12-18 17:24:43 | g1-m04 | superseded | `c8e3573e` | `362665df` | 1797611083431-000000-g1-m04 | `✏️s/Cargo.lock` |
| 12-18 17:24:43 | g1-m04 | live | `7893bd8b` | `a9b01772` | 1797611083431-000001-g1-m04 | `🎓️teaching/Cargo.lock` |
| 12-18 17:24:43 | g1-m04 | live | `4c64294b` | `250dbafe` | 1797611083431-000007-g1-m04 | `🏢️semio-tech/🎡️play/📋️project.json` |
| 12-18 17:24:43 | g1-m04 | live | `c7414383` | `15ea66dc` | 1797611083431-000020-g1-m04 | `🏢️semio-tech/🎡️play/🔨️modules/📦️site/📜️script.ts` |
| 12-18 17:24:43 | g1-m04 | live | `1e261cd2` | `6ff53a72` | 1797611083431-000023-g1-m04 | `🏢️semio-tech/🎡️play/🔨️modules/📦️site/🟦️.ts` |
| 12-18 21:02:21 | g1-m05 | live | `f77f3253` | `90326364` | 1797624141671-000000-g1-m05 | `🧰️framework/🔨️modules/🎭️actor/🖼️wire-turn/📥️claimed-download/🧪️tests.test.ts` |
| 12-18 21:02:21 | g1-m05 | live | `3a4f5e9f` | `6d5af650` | 1797624141671-000001-g1-m05 | `🧰️framework/🔨️modules/🎭️actor/🖼️wire-turn/📬️typed-operation/🧪️tests/🔣️lanes.schema.json` |
| 12-18 21:02:21 | g1-m05 | live | `3c313eed` | `d2ed68d9` | 1797624141672-000000-g1-m05 | `🧰️framework/🔨️modules/🎭️actor/🖼️wire-turn/📥️claimed-download/🟦️.ts` |
| 12-18 21:02:21 | g1-m05 | live | `0ac4abd8` | `4fb2c2a8` | 1797624141672-000001-g1-m05 | `🧰️framework/🔨️modules/🎭️actor/🖼️wire-turn/📬️typed-operation/🧪️tests/🔣️lanes.json` |
| 12-18 21:02:21 | g1-m05 | live | `55ce7c3d` | `f74ce6d8` | 1797624141672-000002-g1-m05 | `🧰️framework/🔨️modules/🖱️ui/🧱️elements/🔘️Radio/keyboard.test.tsx` |
| 12-18 21:02:21 | g1-m05 | live | `2f3efc9c` | `2f73209a` | 1797624141672-000003-g1-m05 | `🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🎓️introduction/💬️coachmark/🟦️.tsx` |
| 12-18 21:02:21 | g1-m05 | live | `f60b6ff0` | `b3ff5ba3` | 1797624141672-000004-g1-m05 | `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️23/ARCHITECTURE-COURSE-REDEPLOY-READINESS/ui/ui-requests.md` |
| 12-18 21:02:21 | g1-m05 | live | `f625d992` | `2982d9a3` | 1797624141672-000005-g1-m05 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🛠️preparation/🧪️tests/🔒️closed-receipt/🟦️.ts` |
| 12-18 21:02:21 | g1-m05 | live | `3a766bc4` | `db613ea8` | 1797624141672-000006-g1-m05 | `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️23/ARCHITECTURE-COURSE-REDEPLOY-READINESS/ui/wp-d2-play.mjs` |
| 12-18 21:05:27 | g1-m05 | superseded | `d0149ae4` | `bd848e13` | 1797624327722-000005-g1-m05 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🍎️substrate/🌱️birth/🎛️owner.ts` |
| 12-18 21:05:27 | g1-m05 | superseded | `6e0a09c2` | `f1595ff8` | 1797624327722-000009-g1-m05 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🍎️substrate/🌱️birth/🟦️.ts` |

## Case 2: broken `nx@23.2.0.patch` pinned fleet-wide (2026-12-19 16:5x)
Journal puts of the path (all origins, retained segments; no `held-stale.jsonl` row on g1-server, no release row, no drift record for it):
| time | hlc | origin | sha | base |
|---|---|---|---|---|
| 12-17 18:21:41 | 1797528101300-000000-g1-m16 | g1-m16 | 12b43fcb | e37e5cab |
| 12-18 04:24:34 | 1797564274839-000000-g1-m14 | g1-m14 | c78fe448 (broken hunk) | 12b43fcb |
| 12-18 04:24:40 | 1797564280710-000000-g1-m14 | g1-m14 | aa33297c | c78fe448 |
| 12-18 04:25:41 | 1797564341184-000000-g1-m14 | g1-m14 | 7c14dc0f | aa33297c |
| 12-18 04:26:11 | 1797564371316-000000-g1-m14 | g1-m14 | 3a6c5374 (= Git HEAD, valid) | 7c14dc0f |

Findings:
1. A chain of four puts by one origin, each on the previous one as base (a base equal to the head), 6 to 61 s apart, head age far below the 900 s grace. The StaleWriter rule and `ring_holds` cannot hold any of them: both need a base that is an older content of the ring and not the head. The content 3a6c5374 is new (git history: e37e5cab, 12b43fcb, 3a6c5374), so `lineage::stale` does not know it either. A replay with the real engine (`a_self_correction_chain_of_one_origin_within_seconds_becomes_the_head_whatever_the_arrival_split`, three arrival splits, the last put also equal to the very first content) converges on the last put every time: the hypothesis "a self-correction of the same origin counts as stale writer" is refuted, no rule change was needed or made. The test stays as a regression.
2. State of the workers (g1-m13 attest at 16:3x): cursor on g1-m14 past segment 130 (the chain lives in segment 129), `queue` 0, `unappliable` 0, `driftAudit holding` 0, `manifestBasis` journal, but converge record "shared files differ from the fleet, manifest, not healed". Every worker's newest snapshot (g1-m04 `…684374590`) lists the path as c78fe448 with the m14 hlc of the first put, so the replicas' folded manifests ended on c78fe448 although the journal holds three newer puts. The exact judgement that dropped them on the workers (code fffd2925) is not in the store (their `held-stale.jsonl` and logs are local and the mesh `shell` verb is refused by the fleet gate); the server (code 75368418) has 3a6c5374 on disk and head. Not proven; the reassert below does not depend on it.
3. Repair through the product: new `repo replica quarantine --reassert --path <p>[,<p>] --stale <sha> [--dry-run]` (function `reassertHeadPathsV1`, EN/DE texts, test in the quarantine suite): for a path whose newest journal event is a put and whose file here holds exactly that content, it queues `{path,sha256,base:<stale>}` in `.cache/f/reassert-queue.jsonl`; the daemon publishes the bytes as a deliberate revert on the stale head (receivers that hold the stale head admit it, base = head). Run on g1-server with `reassert-nx-patch.ts` (same function; installed `repo` is older): the daemon (native 75368418, which has `publish_reasserted`) published `1797695194091-000000-g1-server` put 3a6c5374 base c78fe448 within a minute. The 39 reasserts queued earlier for g1-m04/m05/m11 were consumed the same way: 39 of 40 are the journal head now (`build-owners.json` was changed again by the server since).
4. Verification: g1-m13 (code 75368418) has read the whole g1-server journal (segment 1485 end), `ready.json` is `ready`, stage dependencies refreshing, `ready-log-dependencies.txt` (16:49) no longer names c78fe448; g1-m07, g1-m14, g1-m15, g1-m17 are ready and clean, g1-m10 is running dependencies clean. g1-m02 (code fffd2925) and g1-m12 (177afe0b) have not read the new put yet (old native), g1-m11 is ready but still shows c78fe448 in an older log. They follow with the promotion; check `ready-log-dependencies.txt` for c78fe448 afterwards. A rebaseline of them is not needed unless the check still fails after the promotion.
Files: `🔁️replica/🚧️quarantine/🟦️.ts` (`reassertHeadPathsV1`), `🔁️replica/⌨️command/🟦️.ts` (`--reassert --path --stale`), quarantine texts and test, engine test `a_self_correction_chain_...`; ticket scripts `reassert-nx-patch.ts`, `mesh-shell.mjs` (refused by the gate).
