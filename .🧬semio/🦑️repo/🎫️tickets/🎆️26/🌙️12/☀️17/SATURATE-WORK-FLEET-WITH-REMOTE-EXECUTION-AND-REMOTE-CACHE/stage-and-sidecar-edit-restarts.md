# Edits of the replicated tree: stage restarts and sidecar restarts (2026-12-20)

Roots: `BUILD` = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build`, `RE` = `BUILD/🌐️remote-execution`, `SC` = `RE/🛰️sidecar`, `READY` = `SC/🚦️ready`.
Read first: `remote-operation-lost.md` (section 4, the two open items), `lossless-sidecar-handover.md`, `worker-implementation-refresh.md`.

## 1. What really holds the workers (measured, not assumed)

`repo fleet status --origin=g1-m20` at 02:51 UTC: `stage repo-mcp (2/6), attempt 2894, last 12 h in this stage: 2 failed, 2 stopped as stalled (50 min run), the replica of this machine still has 973 fleet events to apply, so the checkout is incomplete; stage repo-mcp waits until the replica has caught up, first error: the repo install failed (exit status: 143)`. So the six `working` workers were held by three different things, only one of them the tree:

| Cause | Workers seen | Handled here |
|---|---|---|
| Whole-tree quiet rule: `readySettleV1` waited for 20 s without ANY write of the replicated tree (`treeSeen.stamp` is the listing of the whole store), at most 300 s, before EVERY stage; six stages, so a never-quiet tree cost up to 30 min per pass and the digest recorded after the pass was already stale | m04, m06, m16, m20, m21, m22 | yes (section 2) |
| Replica backlog (`replica-catching-up`, 973 events) and a stage ended by SIGTERM (exit 143) | m20, m18 | no, existing guards |
| Storage refusals of the native image (`existing-native-image-inactive`, `Top-level existing Native image receiver required`), host memory critical (swap 6.5 GB, compressed 17 GB) | m21, m08, m12 | no |

The scheduler (`00:17:26`) restarts for `🌡️host-capacity/🧹️relaunchable-services` came through the closure of the sidecar, not through a stage (section 3).

## 2. Stage quiet time scoped to the stage (`READY/🧱️stage-quiet`)

Rule (schema first, `🧬️schema/🔣️.json`, texts en/de): a stage waits only while ITS OWN input digest (the closure the stage declares: bootstrap assets, native sources, manifests and lock, source roots; `readyDigestsV1` already hashes exactly these) changed less than `settleMilliseconds` (20 s) ago, and never longer than `settleMaximumMilliseconds` (300 s) after the stage first went stale (a bounded deferral like the bounded promotion deferral, counted from the first stale look, not from the last edit). Edits outside the stage's inputs never hold it. The stage records the digest of its cut when it starts, so an edit during its run completes against that cut and starts the stage again later only when its own inputs changed since the cut. A worker that is Ready stays Ready while that re-check waits (`refreshing`, unchanged `readyRefreshV1`, `refreshMaximumAgeMilliseconds` 7 d).

Code: `READY/🧱️stage-quiet/🟦️.ts` (`readyStageWatchV1`, `readyStageQuietV1`, `readyStageQuietLineV1`), wired in `READY/🟦️.ts` `runReadyV1` (a `stageWatch` per stage, fed with `done[stage]` each turn; the whole-tree `writeSeenMs` and `settleSince` are gone; `treeSeen` stays for the source-transient retry).

Tests (all pass, `bun test READY/🧱️stage-quiet`, 7 tests): hand-written vectors `🧪️vectors.json` plus an independent Python replay `🐍️.py` over the same vectors; loop tests `🧪️tests/🔄️loop.test.ts` drive `runReadyV1` with a tree stamp that changes every second: foreign edits start the stale stage at once and the worker never reports `ready:false`; edits of its own inputs hold it exactly until they were quiet 20 s; inputs that never stop changing delay it by at most the 300 s bound. Existing suites unchanged and green: `🧠️amnesia` 5, `🔄️refresh` 19, `🌅️first-ready` 7, `🌬️source-in-flux`.

Concurrent writers: from 03:19 to 04:00 CET another agent rewrote the files of `🧱️stage-quiet` (a peer module with `WaitingText` in the schema while my `🟦️.ts` read `Policy`, then its own oracle with a SQLite model). In that window the replicated code threw on the first wait, and 15 of 22 workers showed `loop-failed` (readiness role ended with status 1, try 13 in a row); they recovered within minutes after the module was consistent again (m03, m07, m10, m13, m14, m17 Ready at 04:25). I did not edit the module after 04:00; the peer's version is the one in the tree and passes its 7 tests. It must stay one owner's file.

## 3. Sidecar restart closure from the real import graph (`SC/🧮️closure/🌳️runtime`)

Measured with the closure watch: scheduler 503 files (47 under `🌐️remote-execution`, 456 foreign), cache 3 475, agent 3 614. The static scan follows every literal import of the dispatcher (`SC/🟦️.ts`, which is both launcher and entry of every role) and counts a file whether or not anything of it can run. Two real causes:

1. The dispatcher imported the idle compaction loop (`🧹️cache-gc/🛌️idle/⏲️loop`) statically although only the agent and the cache run it (`IDLE_COMPACTION_ROLES_V1`): 145 files, among them the host-capacity warden chain, were in the closure of the scheduler for nothing.
2. The scan cannot know which imports a module uses: a module that is imported but contributes nothing (no used export, no effect) is in the scan, not in the bundle.

Change (schema first, `SC/🧬️schema/🔣️.json` `runtime`: `roles` [scheduler, cache], `loads` {module: roles that load it}, `timeoutMilliseconds`, `record`, texts en/de):
- the dispatcher loads the idle loop by `import()` guarded by `runtime.loads`; `remoteExecutionSidecarEntriesV1` adds `sidecarRoleLoadsV1(role)` so the agent and the cache still watch it;
- `SC/🧮️closure/🌳️runtime/🟦️.ts`: `sidecarRuntimeFilesV1` asks the bundler of the runtime (`Bun.build`, metafile, `bytesInOutput > 0`, a plugin leaves the modules of other roles external) for the files that really make up the entry; `sidecarRuntimeKeptV1/KeepV1` keep the set in `.cache/f/sidecars/<role>.runtime-closure.json` while every file of it has its bytes (then the bundler would reach the same files, so a foreign edit outside the set costs no build);
- `createSidecarClosureWatchV1(..., {runtime})`: the closure is the entries plus that set, nothing is followed; `remoteExecutionSidecarRuntimeWatchV1(role)` returns it (the child of the scheduler and the cache awaits it at start and logs `the restart closure holds N files ... (the static scan reached M)`), and the whole static closure again, with one line, when the bundler cannot build (a half-written edit) or is too slow. The debounce, the edit-rate stretch, the `scope.own`/`scope.foreign` rules, `scope.inert` and the load check (`verify`) of `lossless-sidecar-handover.md` are untouched. The agent is not narrowed (its closure feeds `repo fleet status`).

Numbers (this tree, cwd = repo root): scheduler 359 -> 320 files, cache 3 478 -> 1 343, scan before the lazy idle load 503 -> 359 for the scheduler. Honest limit: the scheduler really loads and runs the host-capacity gate (`🌡️host-capacity/🎫️gate`, warden, relaunchable services are in its bundle, not tree-shaken), so an edit of those files still restarts it under the foreign rule (quiet 30 min, at most 2 h, one per 30 min); the 00:17:26 file is one of them. What no longer restarts it: every file that is imported but unused, the idle compaction and its chain, every other role's module, the readiness role (`inert`).

Tests: `SC/🧪️tests/🌳️runtime/🟦️.ts` (5 tests, all pass): vectors `🔣️.json` (roles narrowed, modules per role) against `🐍️.py` reading the schema; a temp world where an imported-but-unused module, its import and a dynamic import of another role are not in the set and edits of them leave `changed()` false, edits of a used module and of a module with a top-level effect restart; a broken file gives a problem (fallback) and a kept record is used only while every file has its bytes; the real scheduler holds no idle-loop file, the cache and the agent do, and every file of the narrowed scheduler set is a file the bundler keeps. Existing: `🎯️scope` 34, `🔬️load-gate` 9, `🔁️restart` 26, `⏲️rate` 3, `🫳️drain` 4, `🤝️handover` 4 (1 flaky under load once) pass; `🧮️closure` 5 of 8 (the real-process tests fail under the host load and on the agent copy, as before this work; "different closures" passes alone with `--timeout 60000`), `🌗️foreign-wait` 28 of 29 (the known expectation of the old 5 min).

## 4. Promotion and rollout

The sealed capture refuses a computed entry site that the authorizers schema does not declare (`join(import.meta.dir, ROLE_MODULES[role], ...)` was declared once; my first version had four): reduced to the one declared site (`BUILD_LIBRARY` is a literal `join(import.meta.dir,"..","..")`).

See section 5 for the state of the promotion.

## 5. State at the time of writing (03:40 UTC)

Promotion: exit 0 at the 7th attempt, 03:40:11Z (`stage-edit-promote.sh`, retry every 45 s, `🗑️generated/stage-edit/promote.status`). The first two attempts were blocked by my own computed-entry-site finding (fixed), five by `promotion-in-flight` of other agents' promotions (`repo run repo-mcp:install` of another agent ran 30 min and held the entries; host memory `critical`, swap 6.5 GB). The 30 minute verification below therefore ran BEFORE the promotion: the sidecars do not need it (both run from the live tree and restarted by their own rule onto the new code: cache 02:23Z, scheduler 02:36Z and 02:50Z) and the workers' readiness role took the stage rule by replication.

Roll (03:40Z): `repo fleet collect g1-m02 g1-m07 g1-m08 g1-m10 g1-m11 g1-m12 g1-m13 g1-m14 g1-m15 g1-m16 g1-m18 g1-m20 g1-m21 g1-m22 --what=implementation --no-wait`: 14 requests written (`repo fleet collect status <id>`), idle workers only; g1-m03 (2 running), g1-m06 (8) and g1-m17 (1) ran remote actions and were not asked, so no build in flight was cut. `implementation-refresh` was not issued yet (it follows the answers of `implementation`), and the Ready count after the roll was not measured.

Verification window 03:11Z to 03:40Z (`stage-edit-watch.sh`, `repo fleet why-not-ready` every 2 min; Ready = "reports setup ready and is registered with the scheduler"):

| UTC | 03:11 | 03:15 | 03:17 | 03:21 | 03:25 | 03:29 | 03:34 | 03:36 | 03:38 |
|---|---|---|---|---|---|---|---|---|---|
| Ready of 22 | 9 | 9 | 5 | 8 | 8 | 8 | 7 | 8 | 0 (scheduler probe failed for all) |

- Target of 14 Ready workers: NOT met (7 to 9). The stage rule is in place, but the workers that stay `working` are no longer held by the whole-tree quiet rule; at 03:30Z they are held by: `[green] the live tree could not be promoted and no green generation of darwin-arm64 could be adopted (incompatible)` for m08, m12, m16, m20, m21 (the worker cannot promote the live tree, the same promotion that fails here when a peer's edit is half landed or another promotion holds the entries), `native` capacity grant of an older format (m18), `replica-catching-up` (m22), `scheduler registration could not be verified` flips of the probe under host load (m02, m03, m07 at 03:38), unverified/no record (m01, m04, m05, m06, m09, m11), retired (m19). The next lever is the promotion, not the quiet time: a worker must be able to adopt the newest GREEN generation when the live tree cannot be promoted (it says `incompatible`), and promotions of dozens of agents must not hold the entries for 30 min.
- Scheduler hand-overs caused by edits in the window 03:08Z to 03:40Z: zero (`scheduler code changed, restarting` lines: none; the log total stayed at 73). One process start at 03:15:10Z without a code-change line (restored 5 operations from the journal, workers joined again within 6 s): the host ended the process, not an edit. Before the window, with the narrowed closure: 02:36Z (foreign, files of `🗃️sqlite` that the scheduler loads, deferred 2072 s) and 02:50Z (own: `🚀️offload/🛰️remote-operation` policy, 270 s). The cache restarted at 03:09Z and 03:35Z for files in its narrowed set (checkout-snapshot, native-build inputs: it loads and runs them).
- 30 minutes with zero foreign-caused scheduler hand-overs held, but it is not a guarantee: the foreign rule still lets an edit of a file the scheduler really loads (the sqlite writer, the host-capacity gate) restart it after 30 min of quiet. Making that stricter (for example foreign quiet 4 h) is the owner's decision in `scope.foreign.scheduler`.

## 6. Open

1. Promotion contention (above) and the worker promotion `incompatible` are now the first blockers of the fleet; both need an owner.
2. `🧱️stage-quiet` has two authors (see section 2); keep one.
3. `🧮️closure` real-process tests and `🌗️foreign-wait` fail as before this work (host load; the agent copy; 5 min expectation), not touched here.
4. The scheduler and cache narrowing run a bundler at the start of the child (0.3 to 7 s warm, 20 s under load); the kept record skips it while no file of the set changed.
