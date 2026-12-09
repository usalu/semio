# Model build failures: gis and stdio component prototypes

## 1. `semio-hub-gis-component:component:prototype`

Log: `🗑️generated/model-gis-2.txt`, lines 8821-8880. Two failures of the same family.

### Facts

- The run executes the sealed implementation snapshot (lane `~/.lv/o/3f08/s/repo`, bound by `SEMIO_SOURCE_SNAPSHOT_RECEIPT`) on the live working tree.
  The repository root of the issued caller is the live checkout, the code root is the lane.
- `schedulerCargoSelectionV1` derives the admission scheduler manifest from `import.meta.url`, so it names the lane:
  `~/.lv/o/3f08/s/repo/🧰️framework/.../🎟️admission/📦️packages/🦀️rust/Cargo.toml`.
- `sourceRootOfV1` (compiler ingress configuration) chose the root of a manifest as
  `request.sourceRoot ?? snapshotLaneRootOfV1(env)`. The scheduler preparation passes the live repository root as
  `request.sourceRoot`, so the `??` never reached the lane. The manifest is not inside the live root, the fallback was
  the live workspace, and `cargoWorkspaceForManifest(live, laneManifest)` threw `Cargo workspace path escapes repository`
  (`🗂️workspaces/🦀️cargo/🟦️.ts:99`). The descriptor emitter prerequisite wrapped it.
- The lane protocol digest of the admission package (`6f8f8820...`) differs from the live one (`85301744...`,
  edited by a peer at 17:38). Building the scheduler from the lane keeps it equal to the broker that the sealed code
  runs. Projecting the manifest to the live root would have built a scheduler that speaks another protocol than the broker.
- `Retained Cargo source checkout required` (native-transpile rebuild): `buildNativeTranspileV1` passes
  `this.implementationRoot` (the lane) as `sourceRoot`; `repositoryCargoSourceEnvironmentV1` accepted only the checkout,
  the caller's own command snapshot and retained `c/<id>` checkouts, never the lane the command is bound to.

### Fix

- `⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🚪️ingress/⚙️configuration/🟦️.ts` `sourceRootOfV1`:
  candidates are now `[request.sourceRoot, laneRoot(env), overlay]` and the first that contains the manifest wins.
- `⚡️caching/📦️artifacts/🏗️native-build/🟦️.ts` `repositoryCargoSourceEnvironmentV1`: the snapshot lane the running
  command is bound to (`snapshotLaneRootOfV1(process.env)`) needs no retained-checkout proof, like the caller's own snapshot.
- Tests (language-agnostic path-containment oracle, no shared code): `⚡️caching/📦️artifacts/🏗️native-build/🧪️tests/🧊️caller-source/🟦️.ts`
  gained two tests and the peer test is now hermetic (`{}` environment; it failed whenever the test ran inside a lane).

## 2. `semio-hub-stdio-component:component:prototype` (pid 14750)

Findings from the live process tree (pids 11271, 11318, 46782, 23886):

- Not a deadlock and no lock, lease or ledger wait. The `artifact:measurement` lines are heartbeats of
  `measureOwnedArtifactTreeV1` walking a fixed-cache tree (4 walks of about 4000 entries each, `nx:fixed-cache`).
  Each entry published progress and awaited `yieldContinuation`, about 0.16 s per entry under load, so every walk
  looked frozen for about 10 minutes at 0 % CPU.
- Attempt 1 of the run took 35 min and failed with "A task failed because its inputs were edited while it ran"
  (`🌎️hub/Cargo.toml`, the stdio `xlsx` Cargo.toml changed by peers); the whole attempt restarts. Attempt 2 repeats
  measurement, cargo preparation replans ("Prepared member roster changed"), host warden `danger` holdbacks and a
  1307-unit source admission pass.
- At the time of inspection attempt 2 was compiling (366 units) and in source admission, so it was left running
  instead of being killed (killing would have thrown away about 50 minutes of progress; the watchers wait for its pid).

### Fix

- `💾️storage/📏️measurement/🟦️.ts` `measureOwnedArtifactTreeV1`: progress publication and continuation yield now
  happen once per `MEASUREMENT_PROGRESS_INTERVAL_V1` (256) entries; cancellation is still checked at every entry.
- Test: `💾️storage/📏️measurement/🧪️tests/🟦️.ts` counts publications for a 1000-file tree and asserts that a
  pre-aborted control still refuses; the existing stat/glob oracle test is unchanged and passes.

## Files changed

- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🚪️ingress/⚙️configuration/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/🏗️native-build/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/🏗️native-build/🧪️tests/🧊️caller-source/🟦️.ts`
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/📏️measurement/🟦️.ts`
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/📏️measurement/🧪️tests/🟦️.ts`

## Test results

`repo test-file` of both test files: 2 passed, 0 failed (`🗑️generated/test-fixes-2.txt`).

## Build results

- stdio (`model-stdio-2.txt`, pid 14750): finished with exit code 0 after 3 h 40 min (`outside-task=12597 s` of 15797 s
  total: graph, preparation, measurement, retries). Not killed, because it was compiling by the time it was inspected.
- gis attempt 3 (`model-gis-3.txt`): passed graph and tool preparation, then failed with
  `Internal error: Owned capture requires its original signal (reference ed79f458)` raised by
  `captureOwnedCommandLiveV1` (`🎛️owned-execution/📥️capture/🟦️.ts`: `options.signal !== control.signal`) while peers were
  editing `💾️storage/🧱️fixed/🟦️.ts` (22:17) and the graph service restarted on changed code. The descriptor emitter
  and native-transpile errors did not recur in that attempt (it did not get that far, so they are not yet proven fixed in a real run).
  The offending caller that passes a signal other than the control's signal is not identified; the fault log is
  `.cache/f/faults/ed79f458.log`.
- gis attempt 4 (`model-gis-4.txt`): started, still waiting for the shared graph slice worker when this was written.
- note (`note-build-2.txt`, pid 18781): left running untouched; no error so far.

## Update (2026-12-09)

- gis attempt 4 failed at "Planning build tool storage" (nx storage planning, before any component task) with
  `Exact original parent child request required` (`storage.exact-original-parent-child-request-required`,
  `💾️storage/🟦️.ts` `readNativeStorageMountedChildV1`: the funded `compiler-state` child request has a parent identity
  mismatch or `maximumPhysicalBytes >= allocation.bytes`). The note build (pid 18781) printed the same message at the same phase.
  This is a storage-allocation consistency failure in the peer-owned storage layer, not the descriptor-emitter or
  transpile paths fixed above; those paths were not reached. Not yet investigated.

## Update (2026-12-09, journal refusal)

- Root cause: stale on-disk state, not schema overlap. `.cache/b/n/m/storage-events.jsonl` (nx image journal) held 206
  `{"type":"namespace-created",...}` rows (line 4 was the first). The writer of that event was removed by peers (sibling
  child model, "never a nested namespace"); only a refusal test still names it. No `Event` oneOf branch accepts the type, so
  0 branches matched (the empty path was the root object).
- Diagnostics fixed: `🧬️schema/✅️validator/🟦️.ts` oneOf failure now reports the matched count and the first error of every
  branch; `💾️storage/📜️journal/🟦️.ts` projection names the journal line number and text; `💾️storage/🟦️.ts`
  `readCleanupJournal` names the journal path. Test: `🧬️schema/✅️validator/🧪️tests/🟦️.ts` asserts the message against
  AJV's verdict.
- Stale state discarded as DATA (no migration code): the 206 `namespace-created` rows (state-neutral rows) were removed from the
  journal; before/after copies are `🗑️generated/storage-events.nx.before.jsonl` / `.after.jsonl`; the filtered journal replays
  under the current `nativeStorageEventV1` (`🗑️generated/replay-journal.ts`: 819 events, 4 live allocations).
  `repo cache gc --dry-run --area=nx` and `repo doctor --only=storage` do not see or reclaim this journal.
- Gateway `repo run @semio-tech/framework-os-mcp-rs:build`: attempt 1 passed storage planning (journal fixed), then failed in
  cargo with `cannot update the lock file Cargo.lock because --locked was passed` (a peer rewrote Cargo.toml/Cargo.lock mid-build;
  the tool reported the lock "current again"); attempt 2 (`🗑️generated/jr-gateway-2.txt`) finished with exit 0.
- Note and gis component builds were then started sequentially in one detached chain: `🗑️generated/jr-note-3.txt`, then
  `🗑️generated/jr-gis-1.txt` (each ends with an `EXIT <code>` line). Graph slice reads take 10-60 min under peer churn.
- An earlier note attempt was killed by my own `timeout 900` (exit 143) and a second was cancelled by me to free the single
  graph slice worker for the gateway build; neither is a product failure.

## Schema validator oneOf refusal test run

- Cause: `✅️validator/🧪️tests/🟦️.ts` is a prover module (exports `proveJsonSchemaSubsetContractV1`, imports no `bun:test`). `repo test-file` declares a runner only from a test-API import, so it refused the file ("imports none and is owned by nobody"). The MCP `test_file` tool could not start the `repo` executable here, so the CLI was used.
- Fix: added the bun:test entry `✅️validator/🧪️tests/🔬️contract/🟦️.ts`, which calls the prover. No runner-rule or special-case change was needed.
- Command: `repo test-file -- "🧰️framework/🔨️modules/🧬️schema/✅️validator/🧪️tests/🔬️contract/🟦️.ts"`
- Result: 1 passed, 0 failed (AJV oracle, oneOf refusal regex, corpus, node bundle cross-check). No validator or test fix was required. No native or Cargo build was started.
- Note component `semio-hub-note-component:component:prototype`: exit 0 (`🗑️generated/jr-note-3.txt`; one automatic implementation-change restart, several
  admission waits for grant growth, no storage refusal).
- gis component: started 06:20 CET after note, `🗑️generated/jr-gis-1.txt`; result pending at the time of writing.

## gis build 1: "Cleanup metadata directory escapes actual backing" (fault df97bf33)

- Symptom: `repo run semio-hub-gis-component:component:prototype` (`🗑️generated/jr-gis-1.txt`, 06:52) failed in `nx:graph-capacity` with `RepositoryPartitionRefused` for partition nx; the real error is in `.cache/f/faults/df97bf33.log`: `Cleanup metadata directory escapes actual backing`, thrown by `syncNativeCleanupDirectoryV1` from `retirePersistentNativeFundedChildV1` (cleanup/command) via `withRecoveredNativeCreatorClaimV1`.
- Root cause (not an image, `/private` or symlink issue): funded children are host-level siblings `<parent directory>-<hash>` (`.cache/b/n-<hash>`, see `storage/📍️sibling`), but the retirement/disposable paths still passed the parent image's mounted root (`.cache/b/n/m`) as the root for `dirname(child)` (`.cache/b`). That directory is beside the parent image, outside `m`, so `relative(root, directory)` leaves root. Same stale pair in 5 places: persistent retire (cleanup/command), persistent disposable settle (cleanup/command, `withPersistentNativeDisposableChildStorageV1`), persistent funded-claim retire (cleanup/command), and the fixed (POSIX) twins `retireFixedNativeFundedChildV1` and `syncFixedDisposableParentV1` (fixed).
- Fix: new `syncNativeSiblingParentDirectoryV1(child, check)` in `cleanup/♻️retirement/💾️durability` (host parent as its own root; same bounded-ancestry and same-device checks stay), all five callers use it; the check was not loosened. The error now names both paths: `... escapes actual backing: directory <d> is outside root <r>`.
- Regression test: `cleanup/🧪️tests/🟦️.ts` ("sibling child retirement flushes its host parent directory ..."): old pair (mount root, host parent) is refused with both paths in the message, the helper succeeds and refuses a missing parent. `repo test-file`: 3 pass, 0 fail.
- A peer had already changed the persistent retire call (line 255) to `(dirname(directory), dirname(directory))` at 06:53; this generalizes it.
- gis attempt 1 (`🗑️generated/jr-gis-1.txt`) failed with `Cleanup metadata directory escapes actual backing` (fault df97bf33):
  `retirePersistentNativeFundedChildV1` (`💾️storage/🧹️cleanup/🎛️command/🟦️.ts`) flushed `dirname(child)` against the parent
  image mount root, but a sibling child `.cache/b/n-<hash>` lives in `.cache/b`, outside that mount. Fix: flush the child's own
  host parent (`syncNativeCleanupDirectoryV1(dirname(directory),dirname(directory),check)`). Test:
  `💾️storage/🧹️cleanup/🧪️tests/🟦️.ts` (sibling parent flushes; the mount root still refuses with "escapes actual backing"), 3 pass.
- gis attempt 2 (`🗑️generated/jr-gis-2.txt`): exit 0 after ~2 h 20 min. Final: gateway exit 0, note exit 0, gis exit 0.
- gis build 2 (`🗑️generated/jr-gis-2.txt`, started 06:54 with the same command, ran about 80 min including graph slice, nx and 696 native units): `EXIT 0`. No further infrastructure error (the Rust image `.cache/b/r/m` ENOSPC reported by the coordinator was freed by another agent before cargo needed it; 22 GiB free at the end).
