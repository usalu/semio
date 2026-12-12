# Snapshot lane versus issued caller capabilities (os-hub:dev, 2026-12-08)

## Verdict on the cause (differs from the first analysis)

The four failures (`framework-os-shell-rs:typegen` and the `:wasm` tasks of editor, node-graph and surface) are not an issuer defect.
The issued capabilities are correct for the model the run is in. The run is a digest-mode snapshot: the receipt says
"The project graph is read from this snapshot; the command then runs on the working tree". In that mode the live checkout is
the one and only root of every issued capability (`workspaceRoot = live`, no `originalRoot`); `frozenOriginOfV1` correctly
answers `undefined` for the live root, because the receipt vouches only for candidates at or below the snapshot root.

The model's own guard for this mode is `projectSnapshotExecutionV1` (`🏗️build/📸️snapshot/🏃️execution/🟨️.mjs`, wired in
`runTaskGraphV1`, `⌨️command/🏃️task/🤝️shared/🟦️.ts`): the graph read from the held lane is projected onto the live tree
before it is pinned for Nx, so no task command names a lane path.

The guard compared paths with the held lane only. A graph is reused across lanes (selected and sealed publications are keyed
by graph identity, not by lane; both receipts of the two runs carry the same `graphDigest`), and it names the lane it was
first read under. Evidence (real data, not a model):

- failing run `hub-dev-2026-12-08-h.log`: receipts `repo-2.receipt.json` / `repo-5.receipt.json` (digest `428a2f0a9fd8`), held lane `repo-2` or `repo-5`;
  the paths in the failing commands name lane `repo` (`/Users/ueli/.l/3f08/s/repo/…`);
- the pinned graph chunk of `@semio-tech/framework-os-shell-rs` (`…/state/3f08bbea/b/g/m/snapshots/d7dbf152….gz`) and the chunks of the
  three wasm owners carry `/.l/3f08/s/repo/` in `execution.command` and `nativeOwnerCommand.arguments`;
- replaying the old projection on those four chunks with held lane `repo-2` leaves the lane path in all four; the new projection removes it from all four
  (`scan4` in the scratchpad; run with the managed bun).

Why a child then fails: the script runs from the lane it was told to run from (`repo <lane>/…/📜️script.ts`), its own location is
a lane path, while the capabilities (correctly) say live. `this.root` is the lane, `repoRoot` the live root, and every same-checkout law
(`🗂️workspaces/🦀️cargo/🟦️.ts:55/92`, `🕸️wasm/🔣️policy/🟦️.ts:91`) refuses a lane path for a live caller, as it must.

## Design picked

"Children never execute from a lane in digest mode" (the second alternative), implemented as an extension of the existing projection,
not as a second kind of issued capability. The first alternative (issue `workspaceRoot = lane`, `originalRoot = live` for a child) would put
every digest-mode command into the root-mode model, make the graph, stores and receipts of the live run lane-relative, and still be
wrong whenever the lane differs from the one the graph was read under. No same-checkout law was changed.

## Change

- `🏗️build/📸️snapshot/🏃️execution/🟨️.mjs`
  - `snapshotExecutionRootsV1` additionally answers `former`: every other lane folder beside the held lane (`snapshotLaneRootsV1`, the same
    definition the relocation of recorded facts uses), minus anything that is, contains or sits in the live root; omitted when empty.
  - `projectSnapshotExecutionV1` takes `former` and maps a path under the held lane or under any former lane to the same relative path of the live tree
    (`projectPath`); native-owner and process-owner shapes are bound against the lane that the command actually names (the held lane always,
    a former lane only when the command or cwd names it). A path under no named root, a wrong shape and a stranger folder stay unchanged.
- `🟨️.d.mts` carries the `former` field.
- tests (`🏗️build/📸️snapshot/🏃️execution/🧪️tests/🟦️.test.ts`, fixture `🔣️.json` `former`):
  - held lane, former lane and stranger folder owners: the projected arguments run under bun and print `live`, `live` and `stranger`; esbuild's metafile is the independent oracle for the resolved file;
  - a process-owner wrapper whose driver and script name a former lane projects to live; the same graph without `former` stays identical (same object);
  - `snapshotExecutionRootsV1` answers exactly the sibling lane folder (`earlier`), not the `.lock`, hidden or file entries.
  - result: 6 pass, 0 fail, 70 expects (`bun test` with the managed bun; the `repo test-file` request queued behind other agents' capacity for more than 30 minutes and was withdrawn).

## Not covered (separate shapes, left as they are)

- `@semio-tech/framework-os-dev:*-generator-*` / `*-verfolgen-*` targets run `repo "<lane>/…/🦀️cargo/📜️script.ts" runtime-input-check <b64>` directly and
  `workspace:lint-policy` has an absolute lane `cwd` with a relative command: neither is a recognised owner shape of the projection; they are not in the
  `os-hub:dev` closure that failed.

## Live verification and the `os-hub:build-dev` defect (appended 2026-12-09)

### Lane tasks (verified live)
Run `i` (lane `repo-3` held) and run `l` both passed `framework-os-shell-rs:typegen` and the `:wasm` tasks of editor, node-graph and surface (`framework-actor-rs:typegen` too). The old projection left the lane path in all four failing projects on a replay of the real pinned chunks; the new one clears them.

### `os-hub:build-dev`: second, independent defect
Cause: since commit 687 the native-build plan requires every output to lie inside the compiler storage (`requireNativeStoragePathV1(storage.backing.root, ...)`, native-build `🟦️.ts` plan check and `captureCargoArtifacts`). The Hub `build` and `build-dev` scripts and the MCP `build-release` script still passed a workspace `output: "dist/..."`, so every run was refused with "Native storage path escapes enforcing boundary". The compiler's default output is already `publishedCargoArtifactDirectoryV1` inside storage; the explicit workspace outputs were stale callers.

Fix (clean, no law weakened):
- New shared helper `stagePublishedCargoDeliverableV1` / `copyPublishedCargoDeliverableV1` in `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/🏗️native-build/📥️published/📤️deliverable/🟦️.ts`, re-exported by `@semio-tech/repo-lib/cargo`. It copies the held published executable (plus named siblings) into the Nx deliverable directory through a staging directory and one rename.
- `🌎️hub/🎛️commands/🏗️build-and-dev/🟦️.ts`: `build` and `build-dev` build without `output`, then stage through the helper (`os-hub` and `os-hub.sources.json`).
- `🌉️mcp/📦️packages/🦀️rust/📜️script.ts`: `BuildReleaseScript` likewise (`dist/build-release`).
- A grep of `🧰️framework` and `🌎️hub` found no other caller passing a workspace `output:`.
- Tests: `📤️deliverable/🧪️tests/🟦️.test.ts` (whole swap and mode kept; missing name leaves the destination untouched), 2 pass.

### Live status of the `os-hub:dev` run
- Run `k`: got past the old refusal; Cargo compiled and published 590 units, then `ENOSPC` in the shared 40 GiB compiler image (99 % full).
- Run `l`: all four lane tasks passed; `build-dev` hit `ENOSPC` again (image 89 % full while other agents compiled).
- Run `m`: started after the image dropped to 30 % use; queued in `repo capacity` for more than 2.5 h behind other agents (priority wait), not yet admitted. Not yet verified: the `build-dev` copy step, the Hub on 8787 and its pid.

### Operational findings
- `repo cache gc` cannot evict units while other agents' compilers hold the profile ("7326 held by running compilers"); it freed only about 3.5 GiB.
- A failed run must have its whole process tree gone before the next starts (a leftover run held 3.7 GB in the memory gate).

## Same-size manifest edit not picked up by the snapshot (appended 2026-12-09)

### How the snapshot decides a file changed
- Capture and verdict identity is `size:mtime-ns:inode:exec:link` (`snapshotIdentityV1`; Darwin `getattrlistbulk`, POSIX `lstat`, Windows file index). It is nanosecond-exact, so a same-size edit with a new mtime is a change. Proven by the new `📋️inventory/🧪️tests/same-size.test.ts` (in-place edit, same size, same inode: copied, lane holds the new bytes). The capture layer is not the defect.
- The persistent base (`main` lane) advances event-driven (`⏩️advance`): it only looks at paths the replica journal names plus `extraPaths` (command-line paths and the selected Cargo manifest's own subtree), and relists the whole closure only every `fullVerifySeconds` (1800 s). Edits without a journal event stay unseen between full verifications by design.
- Evidence from the incident (`voids.jsonl`): the end-of-command verdict (full fingerprint delta) already reported `changed:1` for `🌳️intrinsic/📦️packages/🦀️rust/Cargo.toml` (void), while every following acquire reused digest `218ba3dc9873` with 0 copied: the base manifest still held the original fingerprint (1692 bytes, Nov 21 mtime) and the journal had no event for that path. Cargo reads the manifests of the whole path-dependency closure, but `snapshotCargoArgumentInputsV1` only verified the selected manifest's own subtree, so a dependency crate's `Cargo.toml` was never in `extraPaths`.

### Fix
`snapshotCargoArgumentInputsV1` (`⏩️advance/🟦️.ts`) now also names the live `Cargo.toml` of every transitive path dependency (`dependencies`, `dev-dependencies`, `build-dependencies`, per `target`, `workspace = true` through `[workspace.dependencies]`, and the declared workspace root). They enter `extraPaths`, which the acquire verifies by fingerprint against the live tree whatever the journal says. Live probe: for the Hub manifest this names 4431 manifests in about 3.5 s and includes the intrinsic crate's manifest.

### Tests (language-agnostic, fixture driven)
- `⏩️advance/🧪️tests/🔣️cargo-dependency-closure.json` plus a new test in `⏩️advance/🧪️tests/🟦️.ts`: a same-size edit (two table headers swapped) of a dependency manifest, no journal event; the acquire copies it, an unreachable manifest edit stays as the journal left it. Whole suite: 46 pass, 0 fail.
- `📋️inventory/🧪️tests/same-size.test.ts` (needs `SEMIO_TEST_SNAPSHOT_WORKER`): 1 pass.
- The intrinsic `Cargo.toml` was reverted by the coordinator, so nothing was removed from it and it was not touched.

### Verdict feedback (the former known limit, now closed)
- A `void` end-of-command verdict now records its `changed` paths (`🥀️stale/🟦️.ts`, one JSON line per verdict in `<base>/main.stale.jsonl`, append-only). The next `snapshotAdvanceV1` adds them to the paths it verifies against the live tree (fingerprint compare, copy if different), whatever the journal says, and a full relist covers them too. Verified lines are settled exactly (rename away, append the rest back), so a verdict recorded meanwhile is kept; hostile or unclean paths are ignored.
- Wired in `🟦️.ts` (record after the verdict) and `⏩️advance/🟦️.ts` (read, verify, settle).
- Fixture test `⏩️advance/🧪️tests/🔣️stale-verdict.json` plus a test in `⏩️advance/🧪️tests/🟦️.ts`: a silent same-journal edit is unseen by an ordinary acquire, seen by the very next acquire after the verdict records it, settled afterwards, and a line recorded during a settle survives. Advance suite 47 pass, 0 fail; the rest of the snapshot tree passes except `a declined native clone uses the ordinary fallback` (`🪟️copy`, not touched by this work; the installed `repo` binary is used as worker).

## Test root causes: native clone and root canonicalization (2026-12-09)

1. **`🪟️copy` test "a declined native clone uses the ordinary fallback"**: `nativeDirectoryClone` (the bridge to the native `--clone-source-snapshot-v1` actor) had no caller at all, so `snapshotCloneTreeV1` and `landCloneTreeV1` never asked the native actor and went straight to `cp -cR`; the marker the decline wrapper writes was never produced. Fix: `landCloneTreeV1` (`🚉️land/🪟️overlay/🟦️.ts`) now asks the native actor first on darwin and falls through to `cp -cR` and then the ordinary copy when it declines or fails; an abort still propagates. Result: `native-clone.test.ts` 4 pass, 4 skip (native-binary cases), 0 fail.
2. **`/tmp` versus `/private/tmp`**: `snapshotExecutionRootsV1` returned `live` as a realpath but `source` and `former` as written, and compared the receipt's snapshot root without realpath. Now the admission check compares realpaths on both sides, and `live`, `source` and every `former` root are returned canonical. `projectSnapshotExecutionV1` matches graph paths against each origin in both its written and its canonical form, so graphs recorded under either spelling project correctly. The tests compare against `realpathSync` of their fixtures and pass with `SEMIO_TEST_ARTIFACT_DIR=/tmp/...` (6 pass).

Whole snapshot tree (every `🧪️tests` suite, run per file, `SEMIO_TEST_ARTIFACT_DIR=/tmp/...`): all pass except cases that need the environment, not code:
- inventory, manifest, digest native-worker tests (7): `~/.local/bin/repo` is the launcher only ("needs the full native command ... repo run repo-mcp:install"); the full native command is not installed on this machine.
- `🎯️source` front door and `🧊️frozen` typecheck-file-list (2): they spawn `repo`, which waits in the `repo capacity` memory gate behind other agents' reservations and exceeds the 5 s test timeout.
Logs: `🗑️generated/snapshot-suites-2026-12-09.log`.

## Editor `:wasm` task idle for 17 minutes in run n (2026-12-09)

Finding: not a deadlock. `repo leases status` reported 0 waiting and 0 deadlock cycles throughout. The wasm script (pid 55172) held its toolchain and image leases but had no lane: `readPoolV1` showed the only free-able compiler lane `p033718` claimed by the 22 minute `repo cargo check -p semio-framework-value ...` job (pid 17835, log `🗑️generated/check-fw1-2026-12-09.log`, progressing, cargo source admission 73 of 73) and `q3049af` a retained product lane. The wasm script polled the lane pool (about 1 percent CPU, idle in kevent, no compiler child) and took `p033718` as soon as the check released it: at 07:55 it held `semio.cargo.custody-lease` exclusive and the four `semio.compiler.cpu/v1` slots.
Evidence trail: `sample 55172` (idle main thread), `lsof` of the lease sqlite files (`queued-original` claims are satisfied tickets, not waits), `repo leases status`, and `🗑️generated/pool-probe.ts` (pool lanes with claim holders: pid, command, age).
Root cause of the silence: the pool wait is a poll loop outside the lease queue (so `repo leases status` lists no waiter), and its notices went once to stderr, which nx buffers until the task ends. The all-lanes-busy branch (`poolBusy`) reported only once; only the same-crates branch repeated.
Fix: `🏊️pool/🟦️.ts` now repeats the busy notice every `twinNoticeMilliseconds` as `poolBusyWaiting` with the live lane count, the holders (pid, agent, session, command, age) and the seconds waited; the message exists in English and German in the lane schema and is covered by the operator-message test. Admission suite 15 pass, message test pass.
Open: the notices still travel on stderr, so under nx's buffered output they appear when the task finishes; making a pool wait visible in `repo leases status` needs a registered waiter row in the lease layer, which I did not add because the pool code is being edited by another agent right now.

### Lane-pool waits in the lease layer (follow-up, 2026-12-09)

- `🔒️leases/🧭️order/🟦️.ts` gained `publishExternalLeaseV1({directory,resource})`, re-exported from `🔒️leases/🟦️.ts`: it publishes a wait (exclusive) or a hold (shared) on a resource arbitrated outside the lease files. The entries live in an `external` ledger beside `holds` and are included only in the registry snapshot: they take no part in an order check, are not inherited by children and sit on a task of their own that holds nothing, so they cannot refuse a build or close a wait-for cycle (hold-and-wait is `enforce`, which is why they are not ordinary holds).
- `🏊️pool/🟦️.ts`: `acquirePooledLaneV1` takes an optional `publication` port; by default it publishes into the lease directory of the store (`leaseDirectoryOfStoreV1`, none for a store without one, as in tests) on the resource `compiler-lane-pool:<root>`: `waiting()` in the busy branches, `held()` when a lane is taken, `release()` on lane close and on any throw. Every lane holder is therefore a blocker of every waiter in the report.
- Tests: `🧪️tests/📋️status/🟦️.ts` (published wait and hold appear in the report with waiter, blocker `7/1`, waited seconds, no cycle, nothing in `heldLeasesV1` or the inheritance environment; ledger empty after release); `🏊️pool/🧪️tests/🚦️admission/🟦️.ts` (real pool filled to `maximumLiveLanes`, a fake publication records `waiting`, then `held`, then `release`; the busy notice repeats as `poolBusyWaiting` with live, maximum, holder pid and seconds). Both suites pass (leases status 5, admission 16).
- Live: a probe process (`🗑️generated/lane-wait-live-probe.ts`) published a hold and a wait; `repo leases status` listed "1 waiting", the HELD row and `WAITING exclusive compiler-lane-pool:... waiting for <holder>` with the seconds.
- Limits: `repo leases status` shows the waiters; `repo capacity status` lists only the machine admission queue and was not extended (the pool wait is not a memory wait). Processes started before this change (the running check, run n) publish nothing, so their lane holds are not listed until they restart; the stderr notices still name them through `laneHoldersV1`.
