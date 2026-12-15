# Capacity starvation fix (2026-12-14)

Code root: `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/` (the product wrapper under `🛍️products/🦑️repo/.../🌡️host-capacity/` only sizes requests).

Note: `repo capacity status` was empty when checked (no waiters left), so the snapshot could not be re-observed; every cause below is confirmed from source and reproduced with the snapshot numbers.

## A. Unsatisfiable cargo request waits for ever

Root cause, `⛓️hold-and-wait/🟦️.ts` `hostLeastMegabytesV1` (line ~49 before the fix): the least need of a request without `minimumMegabytes`/`floorMegabytes` was only the policy minimum (512 MB). The gate (`🎫️gate/🟦️.ts:532-534`) feeds that into `hostUnreachableSinceV1`/`hostRequestUnreachableV1`, so a cargo request of 713 + 1 x 5944 = 6657 MB counted as reaching (512 <= possible) and the 180 s `memoryUnreachable` refusal never fired. `hostPossibleMegabytesV1` also ignored the interactive reserve the decision always keeps back (`reachableMegabytes` 3546 vs gate figure), so gate and decision disagreed on reach.

Fix: `hostLeastMegabytesV1` now returns the own need at the fewest jobs (fixed + minimumJobs x perJob), lowered by a declared floor/minimum, never below the policy minimum; `hostPossibleMegabytesV1` caps drained memory at total minus interactive reserve. The request is refused with `memoryUnreachable` after `wait.unreachableMilliseconds` (180 s, below `agingMilliseconds` 300 s).

Left as is on purpose: the decision's bounded barrier (`📏️decision/🟦️.ts` `hold()`/`reserved`, at most `wait.agingMilliseconds`) for a head that is not draining. Removing it broke the seeded oracles `🚦️starvation` (foreign memory that dips) and the SQLite oracle in `🧪️tests/🟦️.ts`, because those intentionally reserve for foreign memory that comes back. The hold is bounded by the refusal above (180 s < 300 s). The existing `🪨️unachievable-head` contract (batch stream held until aging) stays.

## B. Growth waits for the exact target

Root cause, `📏️decision/🟦️.ts` `decideHostCapacityV1`: the reduced start for a booked grant (`booking>=minimum`, reason `shrunk`) only ran for `waiter.rebuild!==undefined`. A grow quote of `placeInPlace` (`🎫️gate/🟦️.ts` ~826, `upgrade:true`, `minimumMegabytes=before+least`) skipped it and `shrinkable` is false for booked grants, so only the full target could be admitted.

Fix: the branch now also runs for `waiter.upgrade===true`, so the grow takes `min(target, held + free observed, free budget)` when that reaches the minimum (snapshot: 512 held + 1812 spare = 2324 MB, minimum 2048, target 2925).

## C. Past the wait limit against a service that never ends

Root cause, `🔼️upgrade/🟦️.ts` `upgradeHostGrantV1`: past the deadline it only appended a note (`hostUpgradeDeadlineNoteV1`); nothing decided. 

Fix: new pure `hostGrowthPastDeadlineV1` (`⛓️hold-and-wait/🟦️.ts`) counts `interactive-service` grants as foreign; once the deadline passed and the whole minimum cannot fit even if every finite grant ended, `upgradeHostGrantV1` throws the typed refusal `growthBlocked` (schema `🧬️schema/🔣️.json`, en and de, with remedies: stop dev server, slice the plan, offload to fleet). The run keeps its reservation. While the minimum can still come, it keeps waiting.

## Files

- `⛓️hold-and-wait/🟦️.ts` (hostPossible, hostLeast, new hostGrowthPastDeadlineV1)
- `📏️decision/🟦️.ts` (upgrade shrunk branch)
- `🔼️upgrade/🟦️.ts` (growthBlocked refusal)
- `🧬️schema/🔣️.json` (growthBlocked error, en/de)
- `🧪️tests/🟦️.ts` (placeholder values of the message test)
- new `🧪️tests/🛟️capacity-starvation/` (`🟦️.ts`, `🧫️fixtures/🔣️.json`, `🧬️schema/🔣️.json`, Ajv-validated)

## Test results

Before the fix (HEAD copies of decision and hold-and-wait, same test): 3 pass, 5 fail: A least need 512 instead of 6657; B growth `wait` instead of `admit`; C three cases fail (function absent).
After: `🛟️capacity-starvation/🟦️.ts` 8 pass, 0 fail.
Neighbours after: `⛓️hold-and-wait` 17 pass, `🧪️tests/🟦️.ts` 31 pass, `🚦️starvation/🪨️unachievable-head` 3 pass, `🪂️easy-backfill` 5 pass 1 skip, `🌱️upgrade-grow/🥒️.feature` 3 pass, `⛓️hold-and-wait/🚪️gate` 3 pass.
Failing and not caused by this change: `🚦️starvation/🟦️.ts` "shipped policy sets the times" (policy has headOfLineMilliseconds 1800000, fixture expects 300000), `🔼️upgrade/🚪️gate/🟦️.ts` (declares tests, runs none) and `🔼️upgrade/🥒️.feature` (taxonomy: unexpected directories 👥️agents, 🌱️grow).

## Left

- Rust mirror and `notice.rs` were not touched or run (no cargo); `growthBlocked` has no Rust renderer yet.
- No end-to-end test of `upgradeHostGrantV1` throwing `growthBlocked` (needs the ledger ports); the pure decision is tested.
- The pre-fix 5 minute hold of later batch requests behind an unreachable head is bounded, not removed (see A).
- No typecheck was run.

## Finish pass (2026-12-14)

- Typecheck (`repo typecheck --no-importers`, 6 files: hold-and-wait, decision, upgrade, capacity-starvation test, upgrade gate, tests/🟦️.ts): 0 errors, 0 declaration drifts.
- Rust mirror: `🎫️gate/🚪️selection/notice.rs` gained `GrowthBlocked` + `growth_blocked_refusal` (EN / DE joined like `unreachable_refusal`, filled from the catalogue's `errors.growthBlocked`) and a unit test. `cargo test -p semio-framework-capacity-run-admission --lib growth_blocked` (no other cargo running, memory free 58%, parallelism 1): 1 passed. Only the renderer is mirrored: the Rust gate has no upgrade wait loop (the loop is TS only), so nothing in Rust throws it yet.
- End-to-end test: `🧪️tests/🛟️capacity-starvation/🟦️.ts` runs `upgradeHostGrantV1` through in-memory ledger ports (fake clock past the interactive deadline, service grant holding the rest) and asserts `HostCapacityRefusedV1` with refusal `growthBlocked`, values, EN/DE texts and the waiter removed. 10 pass, 0 fail (EN and DE case).
- Pre-existing failure 1: policy and fixture disagreed. Right value is 300000: `⚖️fair-admission` asserts `headOfLineMilliseconds <= agingMilliseconds` (300000) and the starvation oracle is proved for 300 s. Fixed in the shipped `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json` (1800000 -> 300000). The fixture stays independent (the Python oracle reads it); the guard test compares fixture and policy. `🚦️starvation/🟦️.ts`: 9 pass.
- Pre-existing failure 2: `🔼️upgrade/🚪️gate/🟦️.ts` is a helper imported by the feature adapter but imports `bun:test`, so the runner counts it as a suite with 0 tests. It now registers its twelve gates as tests under `if(import.meta.main)` (never when imported): 12 pass, 0 fail. Feature `🔼️upgrade/🥒️.feature`: 6 pass.
- Pre-existing failure 3: taxonomy breach `👥️agents` / `🌱️grow` is not in the live tree (those cases already live as `👥️upgrade-agents`, `🌱️upgrade-grow`). The checker reads the pinned snapshot lane `~/.lv/o/3f08/s/repo-3`, which still had two empty directories left from the rename (the snapshot sync prunes files, not empty directories). Removed the two empty dirs there (`rmdir`); feature now passes. The sync should prune empty directories (not changed here).
- Other: `🟦️.ts` 31 pass, `🌱️upgrade-grow` feature 3 pass, `👥️upgrade-agents` feature 5 pass.

## Leftovers

- `⚖️fair-admission/🟦️.ts` test "no smaller run and no growth ... aged head" fails (2 of 5 before my change failed, the policy one now passes): at 301000 ms the growth requests `growth0000000001/2` are admitted ahead of the aged head. Identical failure before this pass; the decision file is also being edited by others (install/freeLoad hunks), so not touched. Probably the bounded barrier (hold at most `agingMilliseconds`, see A) vs. this test's expectation until `starvedMilliseconds`.
- Snapshot sync does not prune empty directories (root cause of the taxonomy breach).
- Rust has no `growthBlocked` thrower (no upgrade loop in Rust).

## Leftover pass (2026-12-14)

### 1. Fair admission: growth ahead of an aged head

Contract (schema `wait.headOfLineMilliseconds` = 300000 = `agingMilliseconds`, test header, `starvedMilliseconds` ends it): from `headOfLineMilliseconds` the oldest headable request holds the line until it starts or until `starvedMilliseconds`; a newer request, a growth included, that would take the room the head needs waits behind it unless it fits beside the head. Exception, which the test pins too: the growth of a grant that ran before the head arrived is never held, because the head waits for exactly that grant to end.

Cause: `📏️decision/🟦️.ts` `decideHostCapacityV1` exempted every growth (`isGrowth`) from the line check (`lineOpen`), and growths are ordered first, so the head never held them. The doc of `hostGrowthOfV1` ("before every request that starts new work") was right only for a parent older than the head. The new minimum-honouring upgrade branch was not the cause (it runs after the line check and is untouched by it).

Fix: the line check now exempts a growth only when its parent grant was admitted before the head arrived (`grant.admittedAtMs<lineOpen.arrivedAtMs`); the doc of `hostGrowthOfV1` says so. Code only, no test change.

### 2. Snapshot sync and empty directories

`📸️snapshot/🟦️.ts` `snapshotRemoveFileV1` already pruned the folders a removed file leaves empty (journal, listing capture, lane refresh). Gap: a path that is a folder (journal names a deleted folder, the lane changelog names it) was never removed (the journal skipped it, `rmSync` on a folder throws). Now `snapshotRemoveFileV1` also takes a folder (removes every empty folder below it, never a file, then the emptied ancestors), and `⏩️advance/🟦️.ts` removes a vanished folder of the persistent snapshot and records it in the changelog so the lanes follow (not when files below it are in the same batch: that would force a whole lane clone).

Test: `📸️snapshot/⏩️advance/🧪️tests/empty-directories.test.ts` + `empty-directories.vectors.json` (folder rename, deleted folder with empty folders below, empty folder in a folder that keeps a file); after every step the folders of the persistent snapshot and of the lane root equal the vector and Python `os.walk` (third party) finds no folder without a file.

The two phantom folders `🔼️upgrade/👥️agents` and `🌱️grow` were still in the persistent snapshot `main` (since Dec 9, before the prune existed) and in lane `repo`, from where every new lane copies them; removed with `rmdir` in `main` and `repo`. Other phantom folders remain in `main` below `✏️s/🔌️plugins/.../🪆️subsets/...` (empty `🧪️tests/🔬️unit`, `✅️checks` ...; not in the live tree): no checker flags them, no sweep exists for folders that were stale before the prune (no legacy support by design).

### 3. Also fixed

`🧪️tests/🔼️upgrade/🤝️mutual/🟦️.ts` (helper of the feature adapter, ran as a suite with 0 tests): registers its two cases under `if(import.meta.main)` like the gate helper; 2 pass.

### Results (all via `repo test-file`)

fair-admission 5/5; main `🧪️tests/🟦️.ts` 31; `🛟️capacity-starvation` 10; `🚦️starvation` 9; `🔼️upgrade` gate 12; `🔼️upgrade` feature 6; `🌱️upgrade-grow` feature 3; `👥️upgrade-agents` feature 5; `🔼️upgrade/🤝️mutual` 2; hold-and-wait 17 (+ gate), unachievable-head, easy-backfill (5 pass 1 skip), backfill, head-yield, head-of-line, growth-barrier, in-place/own-pid growth, unit-peak, claim-growth, shipped-policy, exclusive-key, run-slots, lent/allowance backfill, SQLite oracle: all pass (33 files, 30 pass, 3 fail = below). Snapshot: `⏩️advance/🧪️tests/🟦️.ts` 47, `📸️snapshot/🧪️tests/🟦️.ts` 46, new `empty-directories.test.ts` 1.

### Left

- `📏️decision/🧪️tests/🟦️.ts` "a session over its budget uses memory no competing session can use, and still serves a competitor that fits" (wait:memory instead of admit) and `⚖️fair-admission/🧾️wait-equation/🟦️.ts` "the incident shows the terms it used to hide" (`laneMegabytes` 0): both fail identically with my decision change reverted, so not caused by it; they belong to the uncommitted session-cap / lane-megabytes work of others.
- No negative run of the new snapshot test against the old `snapshotRemoveFileV1` (the folder case: old code never touched a named folder).
- No sweep for stale phantom folders in `main` below `✏️s/🔌️plugins`.
