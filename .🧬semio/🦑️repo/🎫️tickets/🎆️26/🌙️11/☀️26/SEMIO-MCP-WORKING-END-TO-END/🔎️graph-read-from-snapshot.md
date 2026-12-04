# 🔎️ Graph Reads From the Command Snapshot

Code root `BUILD` = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/`. Log: `🗑️generated/gw-component-build22.txt`.

## Where the live tree was observed

- `repo run` is `digest` mode (`BUILD/📸️snapshot/🔣️.json`): `snapshotRunV1` captures a lane (a copy-on-write clone of the closure, leased until `finish`), prints "Recorded source digest ...", puts `SEMIO_SOURCE_SNAPSHOT` (digest), `SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT` and `SEMIO_SOURCE_SNAPSHOT_RECEIPT` (file with `snapshotRoot`) into the command environment and keeps running on the live tree. Nothing consumed the lane.
- The client asks the resident service (`BUILD/🏡️resident/🚪️client/🛰️plan/🟨️.mjs`, frame `PlanRequest`) with `root` = live checkout. The service passes `workspace.root` to the planner port (`🔌️ports/🧭️plan`), which calls `loadSlice` (`BUILD/⌨️command/🌐️host/🟦️.ts`) and the slice pool (`🏗️composition/🌐️host/👷️slice-pool`). One worker process per load runs `loadBuildInvocationGraphV1(workerData.root, ...)` (`👷️worker.ts`).
- In that worker `loadBuildGraphAttemptV1` (`BUILD/🕸️graph/📥️load/🟦️.ts`) walks and hashes the tree under `root` (`settledInventory`, "checking the file inventory of the tree (attempt N)"), then after every pass over the owners walks it again (`settledInventory(true)`) and re-verifies every observed row (`verify`, about 700k rows). A changed row starts the next pass ("a new pass over the owners starts (round N)"). Attempts and rounds were therefore a function of peer edits, not of the read.

## Design: two roots, never one

A first version handed the lane (the snapshot folder) to the worker as `root` and relied on `SEMIO_MACHINE_STATE_DIRECTORY`. The real build refused it (`Exact Original workspace required`, `readInactivePublicationDataV1`, reference 7179661f): the graph store, the cache partitions and the publication custody all derive from `root`, and the snapshot is no workspace. The request now carries two typed roots end to end, and no consumer receives a single ambiguous one:

- `root` = the workspace: always the original checkout. It owns the implementation identity, bootstrap sources, compiler runtime entries, the slice report, the graph store and its writer custody, cache partitions, publication, native image and fleet. The worker process starts in it.
- `sourceRoot` = the project source: the snapshot folder, present only for a load bound to a snapshot. Only reads of project files use it (owner registry, inventory and membership, owner discovery and farms, volatile paths, journal feed, observation rows).

Audit of the consumers (`loadBuildGraphAttemptV1` in `BUILD/🕸️graph/📥️load/🟦️.ts`, `projectRoot = options.sourceRoot ?? root`):

| consumer | root |
|---|---|
| `buildGraphPathV1`, `repositoryBuildGraphWriterDirectoryV1`, `portableInputs` (closure store), `withRepositoryCacheStoreV1`, `withRepositoryBuildGraphSelectionV1`, `withBuildGraphStateV1`, publication, fleet, `readSealedBuildGraphV1`, `readVerifiedBuildGraphSelectionV1` (store part) | workspace |
| `readBuildOwnerRegistrySourceV1`, `askOwnerRegistryV1`, `workspaceBuildFilesV1`, `buildGraphMembershipV1`, `journalMembershipRecordsV1`, `connectChangeJournalV1`, `journalCleanRowsV1`, `openOwnerVouchV1`, `discoverBuildGraphV1`, `ownerFactsFarmV1`, `ownerFactsHeavyV1`, `discoverBuildOwnerAdmissionFactsV1.workspaceRoot`, `followedPathsV1`, `membershipChangePathsV1`, volatile joins, idle/pin path shortening | project source |
| generation read (`kind: all`, `SEMIO_BUILD_GRAPH_SLICE_READ=generation`, `overlayOnly`) | workspace (named snapshot-less read; the generation host mixes both and was not split) |

Code paths:

1. Client (`🚪️client/🛰️plan/🟨️.mjs`): `snapshotReadOfV1` (`BUILD/📸️snapshot/📌️read/🟦️.ts`) returns `{digest, root}` from the consistent `digest` receipt of this checkout and adds `snapshot` to the frame. No receipt (live command, inconsistent cut, root mode) means no field.
2. Schema (`🏡️resident/🧬️schema/🔣️.json`): `PlanRequest.snapshot` (closed object) and the bilingual refusal `host-unknown-snapshot`. Read share key: field `snapshot`.
3. Service (`🏛️service/🌐️host/🟨️.mjs`): `jobKeyV1` includes the digest; a snapshot that is not an existing real directory outside the live root is refused `invalid`/`never`. `frame.snapshot` goes to the planner port (`readKeyV1`, `loadSlice`).
4. Pool (`👷️slice-pool/🟨️.mjs`): `shareKeyV1` and `baseOf` include the digest. `snapshotWorkerV1` returns worker data `{root: workspace, sourceRoot: snapshot folder, snapshot: digest}` and an environment without any snapshot marker, receipt or live root (nothing can map a path back through a command's receipt), plus the machine state directory of the workspace so even a cache path reached through the snapshot lands in the original caches.
5. Worker (`👷️worker.ts`): every call takes `workerData.root` (workspace); `workerData.sourceRoot` goes to `loadBuildInvocationGraphV1` as its last argument, and `snapshotBindDependenciesV1` binds the workspace packages of the snapshot's `node_modules` to the snapshot first (the persistent snapshot folder carried links into another checkout, so a package import escaped the cut: "Selected compile source escapes workspace").
6. Loader: `loadBuildInvocationGraphV1(..., sourceRoot)` puts `sourceRoot` into the options; `loadBuildGraphFromSourceV1` opens `withBuildGraphProjectSourceV1(workspace, sourceRoot, ...)` (`BUILD/📥️inputs/💾️storage/🟨️.mjs`) around the unpinned read. Inside it a store entry point handed the snapshot's project source resolves to the workspace (`graphDatasetWorkspaceV1`), so writer custody, graph data directories and publication are the original's even for the hundreds of inference call sites that still say `workspaceRoot`; `projectSourcePathV1` maps the implementation's own tool scripts (`LIBRARY_ROOT`, the cargo driver closure) into the cut, because a graph that is a function of a snapshot reads them there ("Command import escapes workspace"). `immutable` is no option any more: it is `sourceRoot !== undefined`; the attempt makes one inventory attempt, skips `verify` and throws a failed discovery instead of repairing it.
7. Text: `capture.done.digest` says the project graph is read from the snapshot and the tasks run on the working tree; `read.bound` and `read.missing` (en/de).

## Real runs (`repo run semio-hub-note-component:component:prototype`)

Each run went through the resident service and publication; after every fix the service was stopped (`repo service host stop`, 0 running) so the next run loaded the new code. The failures in order, and what each one showed:

1. `Exact Original workspace required` (`gw-component-build23.txt`): the lane was the worker's workspace. Fixed by the two roots above.
2. `Declared repository runtime entry required`: only a stale service whose pool still handed the lane as `root`; gone after the restart.
3. `Original bounded graph writer custody required` (owner `semio-hub-note-component`): inference calls the graph writer with its `workspaceRoot`, which is the project source. Fixed by the projection `withBuildGraphProjectSourceV1` (a store entry point resolves the snapshot to the workspace).
4. `Command import escapes workspace: …/🧩️artifact-package/🔌️provider/🟦️.ts`: the implementation's tool scripts (`LIBRARY_ROOT`, live) were walked relative to the lane. Fixed with `projectSourcePathV1` at the six places that turn an implementation script into a workspace-relative path (script inputs, project assembly, component and playground targets, the closure runner); the implementation identity (revision, bootstrap, source analyses) deliberately stays live.
5. `Selected compile source escapes workspace: ../repo-4/…`: the persistent snapshot folder's `node_modules` workspace links pointed into another checkout. Fixed by `snapshotBindDependenciesV1` at worker start (what the capture does when it cuts the snapshot).
6. `Build command Source escapes workspace` (owners `workspace`, `dsl-derive-rs`, …): same cause as 4 in `📥️inputs` and the assembly of native drivers; fixed with the same mapping.
7. `Build membership changed during discovery: …/.🧾️store/wasm.json` (generated files the live tree holds and the cut never had): an admission memo written by a read of the live tree answered a read of the snapshot, because the scope was keyed by the selection alone. `buildGraphScopeKeyV1(selection, sourceRoot)` now names a scope per snapshot folder (the live scope is unchanged); a read of the snapshot never meets a record of the live tree.

Result of `gw-component-build24.txt` (the run is left running; it waits for capacity): `graph: plan answered and verified`, one inventory attempt (every progress line says `(attempt 1)`), zero `[graph-repair]`, `[graph-retry]`, `[graph-idle]` or "a new pass over the owners" lines, the build then planned `tasks: 1 stale, 0 up to date`. The first read under a new scope is a cold read (about 12 minutes here: 843 owners taken); the next read of the same folder is served by the scope's memo.

## What stays, and for which reads (named)

The live-churn machinery is NOT dead: `settleInventoryRoundsV1` follow, `verify`, the repair rounds, `idleChangeV1`, volatile sealing and the seal verdict `sealedWithLaterChanges` stay, now only for reads without a held snapshot:

- the queries of the service and the MCP tools (`graph`, `affected`, `show_projects`, `graph_policy=current`), and every command outside the snapshot policy (the policy lists `cargo`, `test-file`, `typecheck`, `test`, `run`, `run-many`);
- `SEMIO_SOURCE_SNAPSHOT_MODE=off`; a capture that failed (`capture.failed`, `base.absent`); a cut that was inconsistent; overlay roots;
- the in-process fallback of a `digest` command that reads its own live root (no `sourceRoot`).

## Tests (all pass with the bundled bun, individually; see the note at the end)

- `BUILD/📸️snapshot/📌️read/🧪️tests/` (`🔣️.json`, independent oracle `🐍️.py`, `🟦️.ts`, Ajv against the authored schema): receipt binding, held root, usable snapshot, worker data and environment, keys, frame schema, and the plan port with two digests (both loads start at once, same digest is one load).
- `BUILD/🏡️resident/🧪️tests/📌️snapshot-read/🟦️.ts`: real client, real service, real planner port. Different digests are two concurrent loads naming their own lane; two agents with one digest are one load; a vanished lane is refused in both languages and nothing is loaded.
- `BUILD/🧪️tests/🕸️graph/📌️held-snapshot/` (`🔣️.json`, `🐍️.py`, `🟦️.ts`) over the real `loadBuildGraphAttemptV1` and the real owner facts memo (the world model was moved unchanged to `🧪️tests/🕸️graph/🌊️seal-under-churn/🏗️world.ts`, with `snapshot`, `retake` and a 2 ms churn period added):
  - 60 worlds, the live tree edited every 2 ms of the read (more than 10 edits each): exactly one scan, zero `[graph-repair|retry|idle]` lines, every owner observed and inferred once, seal `quiet`, and a graph equal to the graph of a quiescent world; the same churn on the live tree costs more than one extra round per world on average (control).
  - Two snapshots that differ in one file (source of one owner, manifest of one owner, the shared tooling, an unrelated file): only the owners the Python oracle names are observed or inferred again, the rest are served by the memo, and the graph equals a fresh read of the second snapshot.
- `BUILD/🕸️graph/📥️load/🔁️inventory-rounds/🧪️tests/🟦️.ts`: a real walk and hash of a lane copy of 40 owners while the live tree is rewritten every millisecond: one attempt, nothing forgotten, digest equal to the digest of an untouched reference copy; and an immutable read ends at once on a failure.
- Two-root regression tests: `🧪️tests/🕸️graph/📌️held-snapshot` (`roots` case, oracle `🐍️.py`: every project read of the real attempt goes to the snapshot, every store path to the workspace, and both are the workspace without a snapshot); `📥️inputs/💾️storage/🧪️tests/🪞️project-source` (a store entry point handed the snapshot resolves to the workspace only inside the projection, two distinct absolute roots are required, another snapshot never nests); `📸️snapshot/📌️read/🧪️tests` (`workers` case: worker data keeps `root` = workspace and adds `sourceRoot`, no marker survives, the machine state directory is the workspace's); `🏡️resident/🧪️tests/👷️slice-worker-scope` (the worker passes `workerData.root` to every store and `workerData.sourceRoot` only to the loader).
- Updated for the new shape: read-share key fields, `🎚️notices` fixture text, `👷️slice-worker-scope` (the worker source order test), the two extracting harnesses above.

## Limits and follow-ups (not claimed done)

- Publication is keyed by the snapshot folder, not by the digest. `selected/<scope>.json`, `.authority.json`, `.admission.json` are scope-keyed and the scope now includes the source root (`buildGraphScopeKeyV1`), so the live tree and each snapshot folder publish apart. Within one folder a record is verified by its authority receipt (membership digest and rows), so a reader of another digest never takes a wrong graph, it misses; the plan memo, the job, the read share and the pool are keyed by digest.
- Reuse across snapshots is content-addressed (rows carry file facts, the memo holds an owner while its rows hold) and works when the lane folder is the same, which is the usual case for one agent (`repo-<agent>` lane reuse). Between two lane folders (two agents) the recorded rows name different absolute paths: generations and fleet indexes relocate through `adoptRecordedRootsV1`, the admission memo and the selected publication do not. The clean fix is to record rows under the live root while reading the lane (a read-side path mapping in `observedFs`), which touches every reader and was not done blind.
- The lane copies the closure (`roots`, `rustRoots` minus heavy members, root files) and links the rest of the checkout. Files outside the closure (for example `offload-*.json` in the excluded list, heavy Rust members) are live behind links: not frozen, and with `immutable` their later change is no longer named in the seal verdict. A read that cannot find a file because it lies outside the closure raises the existing `snapshotFaultOfV1` message.
- Writer custody (`withBuildGraphStateV1`, the graph writer lease of the store) is one per store, so two loads that publish the same scope still take turns there; the service itself never blocks one snapshot on another.
- The revision capture hook around the slice load (`createRevisionCaptureHookV1`) is the service's own bounded capture and still looks at the live tree; it was not part of the churn in the log.
- The farm children and the heavy-owner child (`ownerFactsFarmV1`, `ownerFactsHeavyV1`) are separate processes without the projection; a walk there that meets an implementation script outside the cut fails and the read falls back to the parent (`[graph-owner-farm] fallback: parent`), as it already does for any child failure.
- The generation read (`kind: all`, generation slice read, overlay) is not bound to the snapshot: its host mixes journal, cursor and store roots. It reads the workspace and keeps the live-churn machinery.
- Not run: a typecheck of the whole library (`tsc` runs out of memory on this host). Raw bun runs are cancelled by the host warden while the host is in danger ("unadmitted", `alarms.jsonl`), so the 200-world files finish only when run per test; each test passes on its own.
