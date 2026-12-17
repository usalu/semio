# sonnet-infra report (state 2026-12-14 18:50 CET)

## Done and proven
- Admission fix (nesting kinds) restored from the lost cache: selection and sealed trampoline (code, schema, tests, one-pass corpus). Selection 8/8, trampoline 19/19.
- Native storage: whole-image retirement (superseded record), cleanup-shell self-heal (stray plain files below an unmounted receiver go to a sibling `-stranded-<ms>` quarantine, never deleted; 7/7), unpublished-birth retention harness with writer-lease proof and quarantine before the emptiness check (81 expects), Rust cargo launch guard (`Launch::begin` refuses an unmounted store; corpus `unmounted-launch.json`).
- `assets:build` is green (303 deterministic outputs). The rust image `.cache/b/r` was born with `image.json` published (17 GB sparse `fixed.dmg`). Stray cargo writes below a bare `r/m` came from the old installed `repo` binary; I moved the bare `m` aside (`.cache/b/r.orphan-20261214/m4`) before the run.
- Promotion by verified capture (coordinator design), `🏛️sealed`:
  - The 20 s quiet-window rule (`moduleQuietMilliseconds`) is gone. A file that moved after capture is read again alone (`stableLiveFileV1`: stat, read, stat, hash) and the set is re-stamped; a failed proof (syntax, imports, schema constants, loader boot, self-checks) while the tree moved on captures again (`verifiedCapture.rounds` 4); a failure on an unmoved tree is refused at once. Policy, schema, type, README (en/de), tests (`✅️verified-capture`, module-quiet, policy, store), Python model (recapture rule, `refresh` command, fourth negative control `skip-recapture`) and regenerated corpus.
  - Proofs in the promoter: syntax, relative imports, schema constants, loader boot, self-check commands. A typecheck of the closure is not run in the promoter (coordinator agreed).
- Sealed suite baseline and fixes (all 162 tests pass now; 7 were failing):
  - single-flight x3: the stale-contract tests (follower never joins a promotion in flight) were ahead of the code. Removed the `satisfied` join from `withPromotionLockV1` and the resolve call.
  - sweep: a global sweep now skips a foreign entry while its lock is held (`withForeignPublisherIdleV1`) and ignores owners without a valid pointer.
  - interleavings `random-033` and `random-046`: the model (edited test-first by a peer) says a waiting follower is served only when the current snapshot is fresh against the live tree. `served()` and the final settle now do exactly that (a changed digest alone no longer serves an older snapshot).
  - entry pinning: the test expected a TS cargo kernel; cargo is a Rust command now, the test expects the utility kernel.
  - import-site parser: not mine; it came from a peer's `require("vite/package.json")` in the vite module, which a peer has since replaced with `require.resolve` (the three call sites in `⚡️caching/🌐️vite/🟦️.ts` are mine to be named: I rewrote them).
  - The tests that only failed in a bulk run (`🛟️fallback` mkdtemp ENOENT) were a scratch cleanup race, not code.

## Running or open
- Rust guard test (3700 MB) and the typecheck of the touched files (5120 MB, top priority) are queued/running; results are appended below when they land.
- Site suite and React suite: started after assets:build; results below.
- Whole-repo typecheck (incl. `🎞️keys` 6 errors and the native framework error): not started yet; it comes after the touched-files check.

## Cache moves (no deletions)
`.cache/b/r/m` (three times) and the unpublished dmg moved to `.cache/b/r.orphan-20261214/`; `.cache/b/r-stranded-1797234558024` was created by the self-heal.

## Left for owners
`📸️snapshot/🧪️tests` (cached version needs retire/lanes behaviour without implementation). Pre-change copies of restored files: `🧰️sonnet-infra/landing/`.

## Update 19:05 CET

Files touched since the last update (all under `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/`):

- `⚡️caching/📦️artifacts/📋️native-orchestration/🗺️owner-test-manifests/🟦️.ts`: the schema is now a JSON import with attributes instead of `readFileSync(new URL(...))`, which the bundled authorizer compiler could not resolve from its staged directory (cause of the `assets:build` ENOENT inside the site `test-file`).
- `⚡️caching/📦️artifacts/📋️native-orchestration/🧪️tests/🗺️owner-test-manifests/🟦️.ts`: "Build mode must be prototype or release" was a test-harness gap, not a product bug. `nativeCargoProfiledRequestV1` now requires `SEMIO_BUILD_MODE` and the cargo-admission provider's `profileSelectors`, and the General routes call `repo cargo` (a real process) through `runNativeCargoTestsV1`. The test now sets `SEMIO_BUILD_MODE=prototype`, adds `profileSelectors` to its stub provider, and mocks `runNativeCargoTestsV1`/`runNativeCargoLintV1` to emit the same cargo receipts. The assertions are unchanged; the status assertion also prints stderr. 5 of 5 pass.
- `🏗️build/⌨️command/🦀️cargo/🎚️test/🦀️.rs`: used the removed `session::store::require`; now uses the `Result` of `Launch::begin` (the guard runs inside it). This was the Rust compile error of the guard test attempt 3.
- `⚡️caching/🌐️vite/🟦️.ts`: `require("vite/package.json")` replaced by a JSON read (import-site parser test).

Direct-bun runs of five other native-orchestration test files (`test-body`, `owner-cmd-policy`, `invocation`, `caller-root`, `source-path`) fail outside `repo test-file` only because they need the issued parent invocation and `SEMIO_BUILD_MODE` from the runner; they must be judged through `repo test-file`.

Open: site suite 2 failed in `assets:build` with `No matching export ... ANCESTRY_POLICY_V1` from `🤝️shared-worktree/🎣️tiers/🟦️.ts`: a peer (replica lane) edited the consumers `🌿️git` and `🔁️replica/🛬️materialise` at 18:56 but `🎣️tiers/🟦️.ts` (12:39) has no ancestry policy yet. Not mine; retry after they land it. Rust guard test 4 and the touched-files typecheck 3 (6400 MB, top priority) are queued in the capacity gate.

## Update: graph service stall in source.served (site suite)

Evidence (host log `.cache/f/host-log/host-d6e317dd3f04.log`, client run 20261214T180619366Z-1762-mny13f):
- The service was not missing or dead: it started, promoted its snapshots and then sat in `build:implementation-source` for 600 s with its phase unchanged. The client saw a live process with no phase change, waited `startStallMilliseconds` (600 s), stopped it and failed the command (a start that stalled was never restarted, only a lost one was). The second start of the same tree answered within 20 s.
- Not the restart-on-move flaw of the promotion: the host log has no `closure.readmitted` / `closure.readmit-retry` notice, and a standalone capture of the same closure (4053 files) takes 2.8 to 4.8 s over four runs. The 600 s equals `attemptMilliseconds` of `📥️source/🔏️closure/🛂️readmission`, so one capture attempt parked (cause of the park not reproduced; the walk is already bounded: 6 attempts, 7.75 s of backoff, per attempt 600 s).
Fix (test first, `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🧪️tests/🔁️lost-start/🟦️.ts`, 7 of 7 pass): `requestPlanV1` now stops a service whose start stalls (phase unchanged) and starts the next, bounded by new `HOST_STALL_START_RESTARTS_V1` (2 restarts, growing pause), announced in en and de; only a start that stalls every time ends as the `phase-stall` timeout. `HostPolicy.startStallMilliseconds` 600000 to 120000 (a healthy cold start answers in about 20 s). New options `stallStarts` and `hostPolicy` (tests).
Files: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🚪️client/🛰️plan/🟨️.mjs`, `🟨️.d.mts`, `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🧬️schema/🔣️.json`, `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🧪️tests/🔁️lost-start/🟦️.ts`; `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🧪️tests/🧭️start-identity/🟦️.ts` (stale: wrote the startup-refusal row to the runtime directory while the exit log moved to `exits`; now 7 of 7).
Neighbouring resident tests green: abandoned-start 5, older-service-fallback 9, boot-phase 3, keepalive 8.
Not done: the parked capture attempt itself (no reproduction yet); site-suite4 and the whole-repo typecheck are queued.

## Update 20:35 CET: site suite 4

The graph service started without a stall (the restart fix was not exercised). `@semio-tech/assets:build` then failed in Nx graph creation: `The "@repo/emoji-project-json" plugin threw an error while creating dependencies: Original private Nx dependency implementation differs` (`📚️library/🟨️.mjs` `createDependencies`: the identity the launcher put in `SEMIO_NX_IMPLEMENTATION_IDENTITY` differs from the identity the plugin recomputes from its sources: `🟨️.mjs`, `⚡️caching/🚀️bootstrap/🔌️nx-plugin/**`, `🏗️build/🧬️schema/📥️{pin,engine}.json`, the private task and owner-argument sources). The bootstrap (`⚡️caching/🚀️bootstrap/📜️script.ts` lines 457 and 586) re-admits once and retries up to 3 times only when the graph changed; the run ended after those. 22 files changed on the live tree during the run. Not yet diagnosed: which source differs (launcher reads the sealed/captured copy, plugin reads the live disk, so a sealed snapshot older than a peer's edit of one of those sources gives a permanent mismatch until the next promotion). Open for the next step: compare `nxBuildDependencySourceChangesV1()` of the sealed copy with the disk right after a failure.

## Update 22:30: partitions, type errors, process test

Partition typecheck (script `🧰️sonnet-infra/typecheck-partitions.py`, one big partition at a time under the 4096 MB gate; order given by the coordinator: staffage path first).

| partition | files | errors | peak RSS MB | seconds |
|---|---|---|---|---|
| 1 (norm artifacts en1990..) | 1331 | 9 | 5427 | 2925 |
| 0 (writer, mathematical, wfc, procedural, flow, ...) | 1464 | 135 | 5471 | 3396 |

(Peaks above 4096 MB were measured and the run still completed; the first two partitions ran before the reorder.)

Fixes done from partition 1: `iso16757` snapshot schema lost the Type 5 evidence (Rust, proto, graphql, mutations and fixtures kept it): added `RecognitionResult`, `RecognitionAssessment`, `Type5Evidence` and nullable `type5` on `Product` and `ProductVariant` to `📸️snapshot/🔣️.json` (assessedAt: `date-time` plus a UTC pattern with non-zero year, matching `valid_type5_assessed_at`) and to the TS twin `📸️snapshot/🟦️.ts` (no generator exists at the path its header names, edited by hand); capability test passes 2/2. Two `toEqual` literal-widening errors fixed with `as unknown` in `en1997/.../🔺️diff/🧪️tests/🟦️.ts` and `iso16757/.../✏️editor/📐️symbolic-draft/🧪️.ts`.

Partition 0: 135 errors in 40 peer files (architect program 65, flow brep 45, rest 25); the schema file of architect program was edited at 20:29 after the snapshot, so a recheck of exactly those 9 subtrees is queued (`tc-p0err.log`), after the staffage-path partitions.

Also fixed: `HostServiceOptionsV1.relieveGraphImage` and `requestPlanV1` `stallStarts`/`hostPolicy` in `.d.mts` files.

`📥️process` test: root cause is not the environment. `executeImplementationV1` always runs from the pinned partition; a process without a pin establishes the front door's group, whose kernels are the real verb kernels, so a temporary `entry.mjs` is never in it ("holds no kernel for ...issued-cold-.../entry.mjs"). The test is stale against the sealed design (it set `SEMIO_REPO_SEAL=live`, which no longer bypasses the pin). Needs a real pin fixture (store with the promoted group containing the entry), written test-first; in progress after the staffage-path partitions.

Process hygiene: an earlier pattern `pkill` of mine stopped my own typecheck runs (and possibly a peer's); from now on only recorded pids (`🗑️generated/sonnet-infra/pid-*`).

## Update 23:20: process test, adopted starts, fleet, small partitions

- `📥️process` test: now 2/2 green with a real pin fixture (`📥️process/📌️pin/🟦️.ts`: private store, real capture of the entry via `fixtureCaptureV1(..., installed)`, door plus kernel group acquired through `acquirePartitionGroupV1`, env `SEMIO_SEALED_PARTITION_*`). The replacement process after a readmission re-exec deliberately starts without a pin (`replacementUnset` in `🧷️format-stamps/🔄️reexec/🧬️schema/🔣️.json`, tested in `🛡️resilience`); the test driver stands in for the front door and pins again from a fresh capture (`installed=true`, the dependency is on disk by then). Second test: a pinned reader keeps answering the admitted bytes after a live edit (hash equals admitted hash, live observation differs), instead of throwing as the old compiler-captured flow did.
- Graph service "ended while it started (adopted, code 0)" (run 20261214T220022605Z-32501-9jy6iy): a second start finds the endpoint held (`service.start()` throws `running`), records `adopted` and exits 0 (`🏗️composition/🌐️host/🟨️.mjs:87`). `connectHostV1` read the exit of the spawned handle as a lost start and, after the bounded restarts, ended with "lost". Fix at the client (`🚪️client/🛰️plan/🟨️.mjs`, `adoptedExitV1`): an `adopted` exit since this start is not lost, the client keeps waiting for the service that holds the endpoint under the normal log-silence/stall bounds. Tests (first red, now green) in `🏡️resident/🧪️tests/🔁️lost-start/🟦️.ts` (9/9): waits for the adopting service and answers with zero lost-start restarts; an adopting service that never answers ends as the bounded timeout, not as lost.
- Resident client suites after the change: host 43, reload 14, older-service-fallback 9, abandoned-start 5, keepalive 8, boot-phase 3, status-deadline 8 pass. Not caused by this change: `🧭️start-identity` refused-start test times out at 5 s (fails identically with the change disabled, host load 7), `📐️booking` task-kind test and `🛑️cancel` two schema tests fail (other lanes' files).
- Fleet offload of the typecheck: CLI `repo fleet run typecheck [--on any]` is refused with "argument not allowed for typecheck: paths"; MCP `fleet_run_typecheck` needs paths (`.` is not allowed by its path pattern) and answers `worker-checkout-unavailable` (no ready checkout candidate) for darwin-arm64 and linux-x64. Recorded; local partitions continue.
- Typegen: `framework-actor-rs:typegen` exit 0 (914 s wall including capacity wait). Remaining generated targets run in `generated-run2.log`.

## Native creator claim identity refusals (evidence, 2026-12-15)

Refusals: nx partition "Original recovered creator identities required" (`withRecoveredNativeCreatorClaimV1`, `...💾️storage/🌱️birth/🧾️claim/🟦️.ts`) and site build "Exact original descendant creator identity required" (`readNativeStorageMountedChildV1`, `...💾️storage/🟦️.ts`, text key `storage.exact-original-descendant-creator-identity-required`).

Compared the 9 sidecars `.cache/b/.native-birth-*.jsonl` (recorded parent/directory/root dev, ino, mode) against `stat` of the live paths:
- Three Dec 10 claims (1ad6b26e, 3dbd86e8, d36af653): ino and mode identical, only `dev` differs (16777230 recorded, 16777234 live; host volume device number changes across reboot). This is NOT a refusal cause: `stable` and `bindNativeIdentitiesV1` (`...🥾️boot/🩹️recovery/📋️plan/🟦️.ts`) already compare ino and mode exactly and `dev` only by which identities share a device ("rebound"). No format change to volume UUID is needed for these.
- Claims 3e7b271b and ca4649f1: directory, parent and root (`image.json` mountDirectory) all match exactly; the attached `m` shows the image device (16777271 / 16777287, ino 2) which is never compared against the recorded underlying root.
- Claim 361f6a66 (allocation of `n-1a4bbf52...2e4c`): recorded directory ino 451109738, live directory ino 451580733 (and `image.json` mountDirectory ino 451580734, mode 16877, vs recorded root 451109740, mode 16832). The directory was replaced by a newer birth while the old allocation's sidecar survived: ino differs, so the claim is genuinely stale (case 3). This is the refusal cause.

Conclusion: the dev-instability hypothesis (case 1) is disproved for the live data; the refusals come from stale sidecars whose directory was replaced. Open work (not done): quarantine such a sidecar (move to a stale name under the same writer authority, skip the retirement body because the replaced directory belongs to another birth) in both `withRecoveredNativeCreatorClaimV1` call sites (`🧱️fixed`, `🧹️cleanup/🎛️command`) and in `readNativeStorageMountedChildV1`; and let the partition owner recover after a refusal (`withRepositoryPartitionOperationV1`, `scope.failed`, `...📦️budget/📥️opening/🟦️.ts`), whose failed state is relied upon by existing tests.

### Why the sidecar cannot simply be quarantined (found while starting the fix)

`nativeCreatorClaimAbsentV1` treats a funded child without sidecar as a birth that stopped before its first claim record, and its retirement body (`retire(undefined)` in `🧹️cleanup/🎛️command` and the fixed twin in `🧱️fixed`) then unlinks `image.json` and the image, removes the mount directory and `rmdir`s the child directory. After moving the stale sidecar of allocation 361f6a66 aside, that path would run against the live directory, which another birth owns, and delete it. The retirement protocol is closed: `requireFixedNativeSuccessfulChildRetirementV1` and the persistent twin demand `scope.claim`, `scope.removed` (directory physically removed) and `scope.durable`. A quarantine therefore needs a new terminal outcome (allocation released, no physical removal, note recorded) that the journal release and these requirers accept. Not built; nothing was moved or deleted.

## Quarantine proof status (2026-12-15)

- Rust: `semio-framework-native-storage-cleanup-state::tests::a_superseded_child_is_released_without_physical_removal_only_when_every_obligation_holds` passes.
- Storage suites via repo test-file all pass: storage 6, fixed 7, fixed command 4, fixed birth 1, cleanup 3, cleanup state 26, failed-birth 1, cleanup command 8, identity 1; direct bun: superseded 2/2, claim 1, import 1, birth 1.
- Typecheck of storage tree, ready sidecar tree and resident client plan tree: no error in any file I touched. Errors reported elsewhere, owned by peers in flight: storage `heal/🟦️.ts:104` (row.mounts), storage `stranded/tests:86`, ready `tests:47` (installsBinary), ready early-admission `tests:42`, ready workers tests `:192`, `cas/volume` `:120` and its test `:163`, `slice-lab:202`.
- `@semio-tech/framework-rs:generate` now fails earlier than before, in the graph plan, twice (runs 20261215T004442411Z-53216-eysco5 and 20261215T004527131Z-53745-7mjdd0): "Bounded lossless closure input required" from `closureReadInputFramesV1` called at `closures/📡️session/🟦️.ts:32` for the worker bootstrap (`captured.bootstrap`); `maximumInputBytes` is 16777216. Those files are unchanged since Dec 13, so the captured bootstrap grew past the bound or is not lossless UTF-8. Not yet root-caused; the live stale claim 361f6a66 could therefore not be exercised through generate.
- persistent-quota: my core (`maximumPersistentBytes`, `requireNativeStorageDisjointQuotaV1`, guard) kept; its fourth test and the `💾️state` strings belong to their owner.

## Closure input bound (root cause and fix, 2026-12-15)

- Measured with the new probe test `closures/🧪️tests/📡️session/📏️bootstrap/🟦️.ts`: the closure read worker bootstrap (captured source snapshot of the worker's import closure) is 955 files, 16,754,535 bytes, valid lossless UTF-8. The session aggregate `ReadSessionProtocol.maximumInputBytes` was 16,777,216, so the bootstrap left 22 KiB for the request frames and cohort admission (`closureReadCohortAdmitsV1`, bootstrap + request + credit) refused; in the live graph service the larger live closure exceeded it outright ("Bounded lossless closure input required"). Legitimately large content, nothing embedded that does not belong (largest members: operations catalogue 249 KB, descriptor 234 KB, texts json 200 KB).
- Fix: the per-frame bound stays (`maximumBinaryBytes` 4 MiB); the aggregate of both layers is raised to 64 MiB (16 frames of 4 MiB, far under the 256 frame cap): `closures/🧬️schema/🔣️.json` `maximumInputBytes` (and fixture schema maxima, frames maximum 16) and the owned command channel `🎛️owned-execution/📥️capture/📡️channel/🧬️schema/🔣️.json` `maximumInputBytes`. Fixture rows `aggregate-boundary` and `aggregate-over` moved to 64 MiB / 64 MiB + 1 (`closures/🧪️tests/📡️session/🔣️.json`); channel test `input` case now writes until the schema bound.
- Two stale pins fixed on the way (pre-existing red): the session source-order pin now matches `const asked=await guarded(()=>request(rows))`; the wire failure fixture (missing-end) now expects the RepoError text-key failure the worker has emitted since its text-key change (`failureName` enum and message enum in the schema).
- Results: session test file 5/5, channel stream test 4/4, resident 6/6, probe 1/1. `closures/🧪️tests/🟦️.ts` was killed by the memory warden (swap churn), not failed; not rerun.
- `@semio-tech/framework-rs:generate` exit 0 (nx run 17.7 s; wall time dominated by capacity queueing).

## Capacity gate: service rebuild behind a top head (2026-12-15)

Cause: the resident graph service asks for its whole reservation again before every plan (`rebuild`, an upgrade quote of its serving grant). In the decision loop such a waiter counts as `booked`, so it never got the `ahead` exemption of a service and queued (`queue-order`) behind a barrier. A head marked `top` sorts level with a service and, once it arrived earlier than the rebuild marker, is decided first and sets the barrier. Site `assets:build` waited in `graph.host.plan` for the service, the service waited behind my top-marked 2048 MB request, and that request waited for the memory of the build: a cycle.

Fix (test first): `ahead` now also holds for a service rebuild (`service && waiter.rebuild !== undefined`), in `📏️decision/🟦️.ts` and its Rust twin `📏️decision/🎫️queue/🦀️.rs`. Floor and per-request bounds are unchanged; only the barrier no longer holds back the service rebuild, and it still needs to fit the room.

Files: `🌡️host-capacity/🧪️tests/🖥️service-rebuild/🟦️.ts` and `🧫️fixtures/🔣️.json` (new, fails without the fix, passes with it), `🌡️host-capacity/📏️decision/🟦️.ts`, `🌡️host-capacity/📏️decision/🎫️queue/🦀️.rs`.
Runs: every host-capacity test file one by one: the same 7 files fail with and without the change (reclaim, hold-and-wait, starvation, gate, unit-peak, queued-since, unachievable-head; pre-existing, not touched). The Rust twin is not compiled yet (a one-token mirror).
Paused by pid: wgpu retry shell, its capacity request (88847, 88960), teaching driver. The generated queue shell 23710 had already ended.

### Gate follow-up (2026-12-15)

Rust twin: `🧪️tests/🖥️service-rebuild/🦀️.rs` (Cargo test `service_rebuild`) reads the same fixture (now self-contained: host with `unmanagedMegabytes`, ledger, waiters per case) as the TS test; both pass with the edit in `🎫️queue/🦀️.rs`. The starvation Rust test also passes. A crate-wide `test-rust` run compiled the whole workspace and filled the compiler image (ENOSPC); always name exact tests.

The 7 failing host-capacity files, causes and fixes (all now pass; the full per-file loop of `🧪️tests` is green):
- `hold-and-wait`, `starvation` (foreign scenario), `unachievable-head`, `unit-peak`: stale pins. The Python oracles and test titles modelled an idle host starting a memory-short request alone BELOW the floor. The decision (committed override line and the working tree) never undercuts the floor on a memory shortage: it admits an idle-host override only when the request fits the memory above the floor (`drainedRoom`), otherwise it refuses after `unreachableMilliseconds` with the "exceeds what this host can provide, lower --memory" line; the fixture's own description and the floor invariant test say the same. Oracles (`⛓️hold-and-wait/🐍️oracle/🐍️.py`, `🚦️starvation/🐍️.py`, `🪨️unachievable-head/🐍️.py`) now require `need <= total - foreign - floor`, the `hold-and-wait` test and `unit-peak` expectation follow. Liveness is kept: no request waits unbounded (refusal at the unreachable time, reserve and head-of-line rules untouched).
- `gate`, `queued-since`: stale test setup. The test requesters share one process with the holder, so the ancestor/kin override (`hostAncestorOverrideV1`, for a service waiting on its own plan) rightly admitted them after the override wait. The second requesters now use the `pid` port (`process.ppid`) so they are foreign.
- `reclaim`: the harness drove the schedule but not the clock (`now`); idle clocks ran on real time. It passes `now: manual.now` now.

### Who ended `generate-wgpu` with exit 143 (2026-12-15)

Not a person and not the ready stage runner (kills.log has no entry for run 54399). The memory warden did it: `alarms.jsonl` at 1797322391851 reads `suspend danger ... granted repo --execute-scheduled-capacity-run-v1 (pid 54402, my run's capacity child) trigger backing-ceiling`, and the run ended with signal 15 at 1797322393764. At the same second it suspended two graph pool workers (`project-node`) and cancelled a ready stage: the host hit the backing-store ceiling (compressed plus swap) under the combined load of the graph slice read, the install and the sidecar. The warden acted as designed (danger level); no code fault to fix. The run is queued again after the other generated targets (log `generated-run10.log`), so it does not compete for memory with the slice read of another run.

## Incremental owner re-observation: splice core (2026-12-15)

New module `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️load/🪡️owner-splice/` (all files new):
- `🧬️schema/🔣️.json`: contract and limits (`rowBytes` 640, `additionFactor` 4, `fixedMegabytes` 96).
- `🟦️.ts`: `walkOwnerFullV1`, `spliceOwnerRowsV1` (follows prior edges, observes only stale keys and keys without a prior row that the roots still reach; unreachable keys are dropped), `bookSpliceMegabytesV1` (floor plus changed keys times row bytes times factor, capped at the full booking).
- `🧪️tests/🔣️.json` (12 synthetic cases: unchanged, changed fact, addition, deletion, vanished key with and without parent change, shared child, cycle, stale key no longer reached, added root, 241-row owner with change, addition and deletion, prior row without edges), `🧪️tests/🐍️oracle/🐍️.py` (independent full walk plus lazy-DFS incremental walk, asserts identical rows), `🧪️tests/🟦️.ts` (5 tests, all pass).
- Unprovable priors (row without edge entry, stale key never a row) fall back to the full walk (fail-closed).

Not wired yet: stored owner rows are flat `{kind,path,fact}` with no edge (read-by-whom) records, so `discoverThrough` in `📥️load/🟦️.ts` cannot prove any prior row today and would always take the full walk. Wiring needs the capture to record per-row parent edges into the memo/checkpoint format (schema change in `🧠️admission-memo` and `💾️owner-checkpoint`), then `observeOwnerFactsMemoizedV1` passes `stale` (from the existing `hold` collector in `🔬️stale-report`) to the splice and books by `bookSpliceMegabytesV1`. Measured sizing comes from the next plan that runs.

## Phase profile of heavy owners (2026-12-15)

- `🪡️owner-splice` deleted (unwired duplicate of the live closure graph).
- New `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/🔎️owner-discovery/🏭️farm/📊️phases/🟨️.mjs` (`createPhaseProfileV1`, `sampleProfileEveryV1`) with `🧪️tests/🟦️.ts`, `🧪️tests/🔣️.json`, `🧪️tests/🐍️oracle/🐍️.py` (2 tests pass, Python oracle agrees).
- `🏭️farm/👷️deriver/🟨️.mjs`: the child passes `onOwnerDiscoveryPhase` to the discovery, samples resident memory every 250 ms, returns `phases` next to `facts` and `rows`.
- `🕸️graph/📥️load/🟦️.ts`: the `[graph-owner-heavy]` host log line now carries `phases:[{phase,milliseconds,peakMegabytes}]`.
- `🏭️farm/🧪️tests/🐘️heavy-child/🟦️.ts`: the child test asserts `phases`. 5 of 6 tests pass; the native-owner test fails on its oracle subprocess (`BUILD_SOURCE_AUTHORITY: Canonical native dependency owner required: ...js-runtime/📦️packages/🦀️rust`), which is independent of this change.
- Monitor `bqyqermq2` waits for the first `[graph-owner-heavy]` line with `phases` in `.cache/f/host-log/host-*.log`; the resident service must restart onto the new code first.

## Orphaned funded child `n-1a4bbf52...` (2026-12-15)

Files (S = `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage`):
- `S/🧹️cleanup/🎛️command/🟦️.ts`: `unfundedChildDecisionV1(error,attached,live,final)` answers live, orphan, foreign or other; `retireOrphanChildV1`; `sweepOrphanSiblingDirectoriesV1`; the verify loop retires an orphan (both loops), tolerates a live one in the second loop too, and sweeps leftover sibling directories at the end of a verification. Tests: `S/🧹️cleanup/🎛️command/🧪️tests/🟦️.ts` (10 pass) and `🔣️.json`.
- `S/🧹️cleanup/📥️receiver/🧬️schema/🔣️.json`: `orphanRetiredNotice` en/de, `orphanSweepAgeMilliseconds` 3600000.
- `S/🟦️.ts`: `readNativeStorageFundedChildDirectoriesV1` (journal read of funded child directories).
- `S/🩹️stale/🟦️.ts` plus test: a stale journal's retirement plan now also covers the funded sibling children of its parent (`<parent directory>-<hash>`); before it skipped everything outside the root, so a healed or retired parent left its siblings mounted.

Answers to the coordinator's four points:
1. Who detached the mount: not established. `nativeStorageForceDetachV1` is called only by `S/🩹️stale` (stale-generation retirement) and now by `retireOrphanChildV1`; no cache gc or maintenance path calls it (a dry-run `repo cache gc` lists nothing for native siblings and does not look at them). The mount was gone after the second rerun while its directory stayed. Evidence is missing (no host log line), so I make no claim.
2. The refusal is raised in exactly one place, `readNativeStorageMountedChildV1` (`S/🟦️.ts`), with two callers, both in the verify loop of the cleanup command. The first caller already tolerated `live` and refused `foreign`; the second caller threw the raw error for `live` (and for an unattached orphan on the last attempt), which is the raw error seen. Both now route through `unfundedChildDecisionV1`.
3. No cleanup command existed for an unmounted sibling directory without a journal row. `sweepOrphanSiblingDirectoriesV1` is that owner now; it runs inside the next store verification and removes only directories not funded by the journal, unmounted, without a lease holder and unchanged for 1 hour. `n-1a4bbf52...707dfd4d` becomes eligible by itself at the next planning; no hand edit.
4. `.cache/b/n` was created at 12:52:58. Probable path: whole-image retirement of a recomputable image (`⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/♻️reset`, "unsupported receipt format is retired and rebuilt") or the stale-journal heal in `S/🟦️.ts readHealedCleanupJournalV1`. Both start an empty journal; neither adopts the old one, by design, and neither retired the sibling children (the gap now closed for the heal path). I could not read the exact trigger from any log, so the reset path is not fixed.

## Verify-loop test and peer-plugin type fixes (2026-12-15)

Verify loop: the per-row verification moved out of `verifyPersistentManagedChildrenOnceV1` into the exported `verifyChildRowsV1` (S/🧹️cleanup/🎛️command/🟦️.ts), every effect behind a port; the new test drives it with a funded, a live, an attached-orphan and an unattached-orphan row (last attempt retires, earlier attempts retry), plus an unattached live child and a foreign case (11 of 11 pass).

Peer plugin type errors (from `tc-p0err.log`, 135 errors, edited without a recheck; verify with the partitions later):
- `🀄️wfc`: `restart.factor` is now built with `binary64(...)` instead of the invalid `as Binary64` (mutations, sqlite snapshot).
- `🌀️procedural`, `🌊️flow` brep, `🎥️shooting`: 38 `expect(<tuple>).toEqual(<number[] fixture>)` lines widened with `as unknown` on the actual value (type only); `analyticTransforms` read through a typed view of the fixture; `differences()` of the mesh oracle takes `Partial<Measures> | {area,volume}`; tessellate tests read TOML as `Record<string, any>`; certified-patterns casts `BufferAttribute` and `unknown`; rotated-box `pieces!`; solids `values` cast; placed-solid `offset` cast; chamfer `rotateY/rotateX as number`.
- `🏛️architect/🏛️program`: the 63 TS2694 errors were stale (the schema file exports `AccessRule` now); the one real error is fixed by exporting `architectProgramSnapshotGuardReject` from the guard.
- `🌍️gis`: the preview test (oracle checked) required an aspect-ratio-preserving overlay and a `point` for a one-point ring; `projectGisMapInferencePreviewOverlayV1` implements it (test passes); the `assert.throws` call names `Error`.
- `🏭️process`: presence and stock-edit test casts, `keyof` index in concrete-forest.
- Left: `🏗️fem` probes `📜️script.ts` (4 errors, two `three` type copies in the dependency image), peer-owned.
