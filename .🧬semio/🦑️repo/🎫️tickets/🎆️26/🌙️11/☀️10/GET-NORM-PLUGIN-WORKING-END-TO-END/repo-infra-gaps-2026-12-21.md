# Repo infrastructure gaps E3 and E5, 21 December 2026 (read-only investigation)

No source was edited and no cargo build was run.

## E5. Who overwrites the VDI inference manifest

Path: `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏭️vdi3805/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📦️packages/🦀️rust/Cargo.toml`.

- The "stale body" (sha256 `b208c53f...`) is byte-identical to the git HEAD blob of that path (commit `d9a463a0f42c`). The live repair is `8ddd86d1...`.
- The store journal (`/Volumes/semio-store/v1/origins/g1-server/segments/*.jsonl`) shows the writer: origin **g1-server** publishes puts of `b208c53f` with `base = 8ddd86d1` (the current head, so the replica admission guards `ancestorPutVerdictV1` and `stale_over_delete` treat them as genuine authored edits). Times (UTC): 12-18 20:09, 12-19 23:33, 12-21 02:47, 03:47, 04:48:57 (the 04:49 incident). The 04:48:57 put replaced `8ddd86d1`; the replica kept the lost repair in `.cache/f/lost/1797828537916-ee3085379490/Cargo.toml`.
- It is not a conflict-ledger loss, not m04's blind republish and not a generator (no generator exists for this manifest, see `base-vdi-lock-discrepancy-audit.md`).
- It is a systematic revert to the committed state on the group server: every Cargo.toml/Cargo.lock set it publishes carries HEAD bytes (the 02:47 batch restored 40 Cargo.lock files; the VDI Cargo.lock `9aa4a564` equals the HEAD blob). The same activity continues now: in the last 3 hours 26 Cargo.toml puts from g1-server equal HEAD blobs (latest 18:53 UTC), and the identical mechanism overwrote the fleet-status readiness fix on 12-20 16:37 (`handover-clashes.md` of the OPTIMIZE-WORK-FLEET ticket).
- The concrete process on g1-server could not be identified: mesh/ssh to 192.168.178.70:22977 fails from this machine with "No route to host" (see E3), so the server's disk and processes were not inspectable. The replica `--handover` is not evidenced; the puts are ordinary edit puts of the server's disk bytes, not reasserts.

Fix path: someone with a terminal on g1-server must find what rewrites tracked Cargo manifests/locks to HEAD there (candidates: GitKraken or other git client discard/stage actions on the archivist, `repo commit`/stage flows, a cargo lock settle that restores committed files). Until then the repair is reapplied by hand and the live file is correct now (`8ddd86d1`, both dependency rows present). A durable repo-side guard would be an admission rule that holds a put of a committed-ancestor blob over a head that is newer than the commit even when `base == head`, from the origin that holds the git stage; that needs Rust/TS changes in `🎣️tiers` and was not attempted without a compile slot.

## E3. Fleet store unreadable

Reproduced: `repo fleet why-not-ready` (all origins) prints "The fleet store could not be read." deterministically; each single origin (`why-not-ready g1-mNN`) works; `repo fleet status --section fleet` says "No route to host (os error 65)".

Root causes:
1. Whole-roster read exceeds the fixed 5000 ms store-gate deadline. NFS latency is about 0.6 s per operation here; reading 22 origins sequentially took 13 s. `🩺️why-not-ready/🦀️.rs::read` is sequential and `⌨️command/🦀️.rs` uses `store_gate::read_bounded` (one wall-clock deadline). `📦️roster/🦀️.rs` (`read_roster_batches`, `ROSTER_FLIGHT`) with tests exists but is not wired (no `mod roster`), and the store-timeout/single-pass work authored on 12-20 on g1-m03 was overwritten by the g1-server revert described in E5. Fix: wire `read_roster_batches` (parallel, stop-aware) into `read` and use `store_gate::read_progressing` (idle-limit instead of total deadline) in `run_readiness`; needs a compile slot.
2. Direct connections to the server LAN address fail from this agent process tree (`ping`, `nc`, `ssh -p 22977` all "No route to host" while the kernel NFS mount works and the ARP entry exists). That points to macOS Local Network privacy for the process tree that launched the agent (or dual-homed en0/en1 on one subnet), not to a server outage. The server writes `activity.json` every few seconds. Verify from the user's own terminal (`nc -z 192.168.178.70 22977`); grant Local Network access to the host app if it succeeds there.

Workaround: named reads (`repo fleet why-not-ready g1-m03`) work; acceptance stays on the native route.

## E1/E2 and other (e) items
See "E1/E2 investigation (third pass)" below.

## Implementation (second pass)

### E3 fix
Root: whole-roster readiness read in one sequential pass under a fixed 5000 ms total deadline.
- `🚢️fleet-status/🩺️why-not-ready/🦀️.rs`: declares `mod roster` (`📦️roster/🦀️.rs`, `ROSTER_FLIGHT`, `read_roster_batches`), adds `read_stoppable` (single physical observation, parallel batches of `policy.rosterParallelism` = 8, cooperative `stopped` after every entry, row and batch, typed `store-timeout`); `read` stays as the non-stoppable wrapper.
- `🚢️fleet-status/⌨️command/🦀️.rs`: `run_readiness` now uses `store_gate::read_progressing` (idle-limit, not total deadline) so a slow but advancing roster completes; a stalled one reports `store-timeout`, not `store-unavailable`.
- `📥️readers/🔌️context/🧭️native/🦀️.rs`: re-exports `read_progressing`.
- `🩺️why-not-ready/🔣️.json`: `policy.rosterParallelism` and the bilingual `store-timeout` error text.
- Test: `a_parallel_roster_read_keeps_sorted_order_and_reports_progress_and_abandonment` reuses the language-agnostic fixture `🧪️tests/📦️roster/🔣️.json`, whose SQLite oracle (`🐍️.py`) already verifies order and first batch; the existing `roster` unit tests now compile into the crate.

### E5 guard
A peer put that returns a path to committed git bytes over uncommitted work is held.
- Rule (`AncestryCase`, schema `🎣️tiers/🧬️schema/🔣️.json`, new field `headCommitted`): hold iff the put is not the head, its git blob is a committed ancestor, no reassert, and (its base is not the head OR the head's blob is not committed). Previously `base == head` always applied, which is why the g1-server puts passed. A deliberate revert between two committed versions (head committed) still applies; a reassert always applies.
- Twins: `ancestorPutVerdictV1` (`🎣️tiers/🟦️.ts`), `ancestor_put_holds` (`🎣️tiers/🦀️.rs`), oracle `🎣️tiers/🧪️tests/🐍️.py` (321 vectors, 0 mismatches), fixture `🧪️tests/🧫️fixtures/🔣️.json` (+3 vectors: the VDI incident holds, committed head applies, reassert applies; the existing rows gained `headCommitted`).
- TypeScript apply site `🔁️replica/🛬️materialise/🟦️.ts` (`heldAncestorV1`) now reads the head blob and no longer exits early on `base == head`.
- Rust follower `🔁️replica/🛬️engine-follow/🦀️.rs`: new `rolls_back_uncommitted` called in `put` before the merge/hold flow. To keep git off the hot path it only runs when the lineage of the path already superseded the incoming content; it then reads the committed blobs of that path, holds via `ancestor_put_holds`, keeps the local file (`keep_local`, so the next publish puts the local content back on top and the fleet converges) and appends a `held-ancestor` row to `.cache/f/held-stale.jsonl`. The follower has no event base, so it passes the local content as base: only the uncommitted-head term can hold there.
- Limit: a peer running an old build still publishes the bad put; receivers with this build hold it. The writer on g1-server is still unidentified (E5 above).

### E5 follower path (third pass)
`🔁️replica/🛬️engine-follow/🦀️.rs`: `rolls_back_uncommitted` is a thin wrapper over `rolls_back(worktree, store, wall_ms, lineage, path, hlc, sha256, target)`, so the guard is testable without a Follower. New tests (`🧪️tests/🦀️.rs`) run `git init` in their own temp directory: committed bytes over uncommitted work are held, the local file is kept and `.cache/f/held-stale.jsonl` gets a `held-ancestor` row; a revert between committed versions, never-committed content and an unknown lineage all apply (the last without starting git). TS side: `heldAncestorV1` and the tiers vectors pass `headCommitted`; `🧬️held-ancestor.ts` is the TS contract test.

### Fixes to other agents' half-migrated edits (completed at the root)
- host-capacity decision: extracted `physical_grant`, restored `EvaluationContext{now,cancelled,charges}` use in `🎫️queue`, and `sampling::SwapBaseline::from_record` at the gate status call site.
- `🔬️test-file` (Go manifest observation migration, left unfinished in the shared tree): added `workspace::manifest_path_limit`, `Evidence::manifest_observation` + `ManifestObservation` (parsed document plus proof that package name and the single `[[test]]` name/path are plain double-quoted text; each manifest read once and shared with the existing document cache, bounded by `EvidenceBounds.manifests`), `go_manifest_present` in the command (presence by bounded no-op byte observation, no buffering), and switched `🏃️run/🐹️go` to `GoManifestObservations::select`. Tests: runner `go_manifest_observations_are_shared_across_files_and_bounded` (reuses the shared Go fixture through the new API), workspace `manifest_observations_prove_plain_quoting_and_read_each_manifest_once`; the cargo fixture rows now go through `Evidence`.

## E1/E2 investigation (third pass)
Root causes first; the implementation of both follows in "E2 and E1 implementation (fourth pass)".

E2 root cause: the collector is not the deleter. `collectIdleLanesV1` already skips live, restart-held (`holdUntilMs`), claimed, compiler-active and custody-unresolved lanes and re-checks under the lane claim (`removeLaneV1`). The lanes that vanish are removed by the admission-time space eviction (`evictIdleLanesForSpaceV1` / `shedIdleLanesForHeadroomV1` in `🧵️lane/🏊️pool`), which takes any lane without a live marker, claim or hold, oldest first, as soon as host free space is below the gate. A lane whose build completed is exactly that: `withAgentLaneV1` (`🧵️lane/🧱️component`) calls `holdLaneV1` only when the body did not complete, so a finished build's lane is immediately evictable while a later consumer (receipt read, test executable copy, another agent) still needs its exact executable. The collector reporting "zero deletions" in the logs is consistent: eviction had already removed the lane.

E1 root cause: eviction is the only relief, and it only runs inside admission. The compiler-state child cannot be enlarged because the storage journal's `regrown` event is limited to `artifact-publication` allocations and funding custody binds the exact geometry (see `compiler-image-live-pressure-2026-12-21.md`); growth needs a new cross-language funding and child-receipt transition.

Why not a hold: a completion hold (reusing `holdLaneV1`) would protect executables but removes completed lanes from eviction, which directly worsens E1 (held lanes are never evictable). The clean design is executable custody instead of lane custody: retention (`retainRemovedLaneV1`, which already publishes owned receipts before any removal) also hard-links the executables named by the lane's receipts into the shared retained ledger on the same image, so removal frees every other byte of the lane while the exact executable survives with its SHA-256, and no hold is needed. That change touches the retention schema, the receipts and the image budget accounting, so it needs its own schema-first ticket and compile slots; E1 growth needs the funding transition above.

## E2 and E1 implementation (fourth pass)
Base `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/📤️retention/` (E2) and `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/` (E1).

### E2: executable custody (TS only; retention has no Rust twin)
- Schema first: `🔗️executables/🧬️schema/🔣️.json` (policy `semio-cargo-executables`, bounds, corpus schema).
- `🔗️executables/🟦️.ts`: pure `receiptExecutablesV1` (executables named by receipt units, inside the lane, sorted, bounded) and `planExecutablePruneV1` (age, then newest-first count and byte bounds); IO `retainLaneExecutablesV1` links each receipt-named executable into `<shared>/semio-cargo-executables/<sha256>` (link under a temporary name, hash there, rename to the digest it has; same device+inode is not hashed again; verified copy where links fail; recency is the change time, renewed by link+unlink so Cargo's mtime freshness is untouched) and prunes; `retainedExecutableV1(shared, sha256)` looks one up.
- Wiring: `withLaneRetentionV1` calls it before the receipts leave the lane, so eviction, the collector and the pool trim all free the lane while each exact executable survives; failures are reported (new EN/DE message `executableCustody`) and never fail the build.
- Tests `🧪️tests/🔗️executables/`: corpus `🔣️.json`, independent Python oracle `🐍️.py`, TS test (schema closure, production vs oracle, bound, real hard-link round trip: nlink 2, lane removal leaves nlink 1 with the same SHA-256 checked by Python hashlib, second pass is `same`, expiry prunes, symlinks and outside paths skipped).

### E1: compiler-state regrow transition (TS, Rust, schema, vectors)
- Journal `regrown` now optionally carries `child` (`ChildGeometry`: filesystemBytes, maximumPhysicalBytes, policySha256 = the child receipt binding the exact grown geometry). With `child` it applies only to an exact committed, unfunded `compiler-state` allocation whose child equals the predecessor's, strictly larger geometry, new digest, child growth within the parent growth, child below the grown parent charge, delta within the capacity left; the result enlarges parent and child together. Without `child` the artifact-publication rule is unchanged, and a compiler-state regrow without geometry is still refused.
- Files: `🧬️schema/🔣️.json` (`ChildGeometry`, optional `child` on the event), `📜️journal/🟦️.ts`, `📜️journal/🦀️.rs` (`Geometry`, `Regrown.child`), vectors `🧪️tests/📈️regrow/compiler-child.json` shared by TS (`compiler-child.test.ts`, SQLite oracle) and Rust (`📜️journal/🧪️tests/🦀️.rs`).
- Not done: the physical caller. Nothing yet resizes the mounted compiler image and appends this event; `nativeStorageRegrowV1` (artifact-publication only) is untouched. That wiring needs the generic Darwin backing resizer plus recovery, and cannot be exercised without resizing a live image.

## test-file regression and the stale generated form (fifth pass)
- Symptom: `nested_suite_scripts_keep_member_counts_and_canonical_routes` reported "deferred" (the planner returned `None`).
- Root cause (instrumented trace, not the Go manifest migration): `tools::current` compared the live tool registry with the generated compact form `🧰️tools/🗜️runtime/🔣️.json` (bytes 95958) embedded with `include_str!`; the registry had grown to 96957 bytes, so every suite plan that needed the python inference deferred.
- Fix at the root: the compact form is removed with its generator and test. `tools::current` now reads the live registry (`🧰️tools/🔣️.json`, within the 256 KiB metadata bound) and returns `Currency::Current{python_registered}`, so nothing generated can go stale. Only the embedded test tool protocol can differ from the checkout (a stale binary): that case is the distinct `Currency::StaleProtocol` and the command answers with the bilingual refusal `tools.protocol-stale` (EN/DE, names the `repo cargo ... build -p semio-framework-repo-test-file-plan` command) instead of a silent deferral.
- Files: `🔬️test-file/⌨️command/🗂️suites/🧰️tools/🦀️.rs`, `⌨️command/🗂️suites/🦀️.rs`, `⌨️command/🦀️.rs`, `📖️texts/🔣️.json`; deleted `🧰️tools/🗜️runtime/` and `🧰️tools/🧪️tests/🗜️runtime/`.
- Test: `the_tool_registry_is_read_live_and_a_stale_protocol_is_refused_in_both_languages` (temp checkout: python registered / not registered follows the live registry at once; a differing protocol is `StaleProtocol`; both texts exist, differ and name the rebuild command).
- Other fixes: `🪴️compiler-child/🧪️tests/growth.test.ts` import depth, duplicate `merge` in `compiler-child.test.ts`.

## Sixth pass: idle grow refused, hub loss (22 December)

- Real image resize: the bounded runner in `💾️storage/🍎️image/♻️reclaim/🧰️support/🟦️.ts` dropped the accepted exit statuses, so `lsof` exit 1 (no holders) made every idle mounted image refuse to grow as busy. Fixed; 16 tests pass (`20261222T014431060Z-9156-l6x2wd`).
- `🌎️hub` was deleted from the live tree at 02:06:47 and 03:08:35 CET. The cause was not found: the store holds no hub delete events, and no transcript shows a delete at those seconds. 2,482 files (identical to HEAD) were restored at 03:11 by exclusive create.
- Of the nine held-back hub edits, seven are restored with the exact sha256 (transcript replay and build cache `~/.l/3f08/c/e69db4356961`). The latest `hub/Cargo.lock` and `sourcing/Cargo.lock` were not found.
- Bulk-delete guard, by reading: about 2,480 own deletions in one window are held (over 1,000 per 60 s, and over 30% of a directory). Deletions spread thinly over several windows can pass in part; the latch of own deletions is in memory only, a restarted daemon judges afresh.
- E5: the native daemon (pid 92367, binary of 21 December 08:55) predates the E5 sources and is the only replica publisher running here; no `held-ancestor` row exists in this machine's conflict log. Other machines were not inspected. E5 is not the cause of the deliberate-undo failure: with and without it the edit is declared stale by the unproven-revert branch of the TS publisher (`unprovenRevertIsStaleV1` with `replacedByHeadV1`), so E5 stays. Open: that failure, the `held-ancestor` republish test, and the uncompiled test-file and engine-refresh changes.
- Copies and watcher: `~/semio-rescue/hub-20261222/`, `~/semio-rescue/watch-hub.sh` (24 h).

## Proposal: a change that goes out half (g1-m03, dashboard, 21 December)

- Today the publisher sends each file about a second after it is written. Receivers apply declared change sets atomically, and the module hold keeps back TypeScript and JavaScript whose imports do not resolve, for a bounded time. Neither covers Rust, and no publisher can see that a sibling file has not been written yet.
- Proposal: an agent that edits several dependent files opens a change set (`repo` command and MCP tool) and closes it; the publisher holds the members and sends them as one set on close. A close runs the crate check for Rust members and records the result on the set. An abandoned set is released after a bound with a finding that names it, never silently.
- Without a declaration, a cheaper net is detection only: after a publish of Rust files, a background check of the touched crates on the publishing machine raises a finding when the published content does not compile.
- Not established: whether g1-m03 never wrote the siblings or holds them unpublished.

## Seventh pass, 22 December: why nothing is published, and what a lift would do

- The daemon on g1-m08 has published nothing since 20 December 09:31. Since 20 December 16:32 it is in receive-only rebaseline mode; the lift needs an empty queue, and a held conflict was re-queued every round without settling (343,000 conflict rows for 274 paths). Why nothing went out between 09:31 and 16:32 is not established.
- Dry run: `replica-rebaseline-dry-run-2026-12-22.txt`, path list `replica-rebaseline-paths-2026-12-22.tsv`. Fleet heads of the disputed files and the table: `~/semio-rescue/fleet-heads-20261222/`.
- The "older known content" norm files were written on 21 December by agents on this machine (fixture re-serialisation, field backfill scripts, a rewrite test, twin generation), not by the replica.
- Base rule (live, TypeScript and Rust): a claimed base no longer vouches for bytes nobody published.
- Loop fix: TypeScript, vectors and Python live (`keptConflicts`, `🤫️kept-conflict.ts` passes); a held conflict is logged once, does not queue its path again and is not restored over by a rebaseline. Rust: `replica-kept-conflict-rust.patch` (applies, never compiled).
- Still failing, as before these changes: two tests in `🧬️held-ancestor.ts` and one in `🪞️echo-revert.ts`.
- Neither change is in a running daemon. No restart, handover, publication or conflict resolution was done.

## Eighth pass: newer heads outside the norms, deletions, writer mark

- 181 files outside the norms have a newer head (`replica-head-newer-2026-12-22.tsv`): 146 hold no line the head lacks, 1 only lines an earlier version had, 34 hold lines no known version has. "No extra line" is a line-set test, not a proof: a local deletion or reordering would not show.
- Would-be deletions: the three files under `process/🧰️tools/🗜️runtime` were removed in this session (stale tool registry, nothing imports them); `offload-reachable.json` is a machine-local memo that must not live in a checkout (vectors of `🚀️offload/🧪️tests/🧷️memo-root`). Nothing restored.

### Writer mark (design; rule and vectors in TypeScript and Python, Rust in the ticket patch; not wired)

- A content-based rule cannot tell a deliberate edit that equals an older version from a restored old copy: on 21 December 2,042 norm files were such edits.
- Mark: `{path, sha256, over}`: a writer on this machine wrote exactly `sha256` to `path` while it saw the head `over`. `writerMarkVerdictV1` answers `publish` only when all three match the present state, else `undecided` (the existing rules decide). It never weakens the claimed-base rule and never replaces a head that moved since the write.
- Open before wiring: who records marks. A file watcher cannot (a restore looks the same). The candidates are the declared change sets (a command names the paths it changed) or an agent-harness post-edit hook; scripts run through a shell need the declaration.

## Ninth pass: the head edit rule replaces the writer mark; second binary

The writer mark and its post-edit hook variant are dropped. `headEditVerdictV1` / `head_edit_verdict` (vectors `headEdits`): a local write is published as an edit on the head when the applied row was matched against the disk, is the present head, and the file is newer than both the applied file and its observation. It then skips the known-older-content rules (replay, blind stale, unproven revert, base ancestry, stale base). Echo window, stale-writer grace and the git jump guard still apply. A newer head is left to the existing rules, where a declared revert intent decides.

- All 2,042 files: the present head is the applied row, verified, and the edit is newer; they publish.
- "Verified" is required: 149 older copies under a newer head have an unverified row that already names that head. Without the condition the rule would overwrite the newer version.
- Known limit (vector): an old checkout written over the applied head with fresh time stamps reads as an edit. The git jump guard covers a `git checkout`; `cp -r` or an archive extracted with fresh times is not covered. There is no content bulk guard: the delete breaker covers deletions, the storm guard unknown files.
- TypeScript: wired; 814 pass, the same 3 tests fail as before. Python: 339 vectors, 0 mismatches. Rust: not compiled.

### Patch set of the second binary

1. Live tree, `🤝️shared-worktree` Rust: base rule (`🎣️tiers/🦀️.rs`, `🛬️engine-follow/🦀️.rs`, `🛬️engine-follow/🧳️sets/🦀️.rs`, tiers test). The same files carry the earlier uncommitted ancestry guard; it goes in with them.
2. `replica-second-binary-rust.patch` (loop fix and head edit rule; `git apply`/`patch -p1`, six files): tiers and its test, `⚙️engine`, `engine-follow/🔒️holds`, `engine-refresh/📮️publish`, `engine-refresh/🔬️compare`.

### Rust tests to run with it

| Package | Tests |
| --- | --- |
| `semio-framework-replica-tiers` | all; new vectors `headEdits`, `keptConflicts`, changed `baseGuards` in `rings_and_jumps_follow_the_shared_vectors`; `committed_ancestors_and_git_blobs_follow_the_shared_vectors` |
| `semio-framework-replica-engine-follow` | all; `committed_bytes_over_uncommitted_work_are_held_and_audited`, `a_revert_between_committed_versions_and_unknown_content_apply` |
| `semio-framework-replica-engine` | all (`🧪️.rs` scenarios, `every_scenario_reaches_the_expected_trees`, `the_python_reference_model_agrees`) |
| `semio-framework-replica-engine-refresh` | build and whatever it declares; no own test covers the loop fix or the head edit rule in Rust yet |

## Tenth pass (22 December): bulk guard, three failing tests, ancestry guard, acceptance plan

### Content bulk guard
- Numbers are schema-owned: `ContentBulkPolicy` = 50 distinct paths in 60 s. Verdict and declaration match are pure (`contentBulkVerdictV1`, `declaredContentV1`), vectors `contentBulks` / `declaredContents`, TS + Python + Rust (patch).
- A batch is the puts of a content the head of the path already replaced that neither a declaration nor a declared revert names. Over the maximum the whole batch is held: files untouched, one copy each under `.cache/f/lost/`, the list in `.cache/f/content-bulk.json` (declaration format), one `blocked` event `content-bulk` (EN/DE). Moving the list to `.cache/f/declarations/` releases it.
- Limits: up to 50 such files per minute still go out one by one by design. While a batch of more than 50 waits, single earlier contents wait with it. The window is per process (TS) / per memo (Rust), so a restart starts empty, and a mass restore is held again in the first slice (256 paths).
- Declaration for the known files: `replica-content-declaration-2026-12-22.json`, 2,041 rows (one of the 2,042 equals its head by now). Not submitted.

### The three failing tests
- Both `held-ancestor` tests: the code was wrong, the expectation right. The guard kept the local file, then the publish round of the same follow turn judged that file a stale write and wrote the held head back over it (loss of uncommitted work). New input `heldOver` of the head-edit rule: a file kept over a held roll-back is published on top of it; the record is the state memo `over` (file stamp + held put). Expectations unchanged.
- `echo-revert`: the test was wrong. It advanced the injected clock but left the file with a real mtime, so the file looked older than the observation of the head. The fixture now stamps the file with the injected clock. Assertion unchanged.

### Ancestry guard that ships along
- Who: the TS guard is in HEAD since 53df9fd9c7c0 (15 December, an earlier session). The uncommitted part is this agent's (21 December, E5).
- What: an incoming put that brings back a committed older content while the local head is uncommitted work is held and audited instead of applied; the uncommitted part adds "hold even when the base matches" and the Rust port (`rolls_back_uncommitted`, `content_run_start`).
- Tests: TS `held-ancestor` passes with the fix above. The Rust port has two engine-follow tests and has never been compiled or run. It counts as unfinished until they pass: build the second binary only if they do, otherwise revert its hunks in engine-follow and tiers before building (the `over` record then stays unused and harmless).

### Rust patch (`replica-second-binary-rust.patch`, 9 files, dry-run applies, never compiled)
Added: `head_edit_verdict(.., held_over)`, content bulk functions and their vector loops, `held_over` record, bulk hold in `publish_pass`, and three tests in the engine `scenarios` target that drive engine-refresh: the head-edit vectors through `publish_paths` (incl. the unverified 149 case), a held conflict logged once over 8 rounds with the rebaseline marker lifted, and the 60-file batch held then released. They live there because engine-refresh is only usable on the engine's `Replica`.

### Acceptance plan for the second binary
Never against the fleet store: an isolated copy of the sources in its own build folder, two replicas A and B with worktrees and one store on fresh temporary directories, both running the candidate binary. The running daemon is not touched.

0. Gate: `repo cargo test` for tiers, engine (`scenarios`) and engine-follow is green, including the new tests; TS suite and Python oracle green. Any failure stops here.
1. Edit on top of head: A publishes `one`, B applies; B writes `two`. Expect: A gets `two`, no conflict, no copy under `lost/`.
2. Stale copy under newer head: A publishes `one`, `two`; restore `one` into B with its old mtime. Expect: head stays `two`, B gets `two` back, `one` is under `lost/`.
3. Bulk rollback: 60 files through `one`, `two` on both; rewrite all to `one` on B with a new mtime. Expect: A keeps `two`, B keeps its files, one `content-bulk` report, 60 rows listed, 60 copies; after moving the list to `declarations/`, A gets `one`. Control with 3 files: they flow.
4. Deletion: delete one file on B: it disappears on A. Delete 40 of 60 at once: the delete breaker holds them until confirmed.
5. Held conflict: `conflicts/hold` on B, both edit the same file, set the rebaseline marker, run 8 rounds. Expect: B keeps its bytes, exactly one `conflict-detected`, marker lifted.
6. Restart A and B and repeat 2 and 3: same results.

Pass means every expectation above, plus equal trees after each scenario except where a hold is expected.

### Test state at stop (22 December 05:18 CET)
The full replica and tiers suite (76 files, live tree, 05:05–05:16) gave 1157 pass, 21 fail in git, race, recency, killpoints, store, event-kinds, apply-guard, boot, resilience, replica, agree and loose-equal. They have not been compared with HEAD or rerun alone, so it is open which come from the replica changes (the revert-intent case in the replica suite and loose-equal are candidates). The Python oracle had 0 mismatches. No further replica test runs until the coordinator allows them; the second binary is not ready before these 21 are explained.

## Daemon restart of 22 December 05:37 and its memory (agent a78abc0ec974c6bad, read-only)

### Why pid 92367 ended
My 12-file test run did it. `fleet/entry/service-definition/reload.sh` (05:36:50) booted the replica job out to install a new definition; the new one did not reach running and the previous plist was restored (`result.json` 05:37:32, `restored`), which started pid 6773. `state.json.appliedDigest` 1f10911d… equals the definition rendered from the live tree (dry run with stubbed writes): it starts the daemon through `fleet/host/SemioFleetHost.app`, which does not exist on this machine, in `Aqua` and `Background` sessions.
- Path: a test daemon whose `codeRoot` lies inside its temporary worktree and has no `entryDirectory` runs `keepEntry` and `keepService` against the real entry folder and the real LaunchAgents (`boot.ts` 'publishCodeMilliseconds:300' case, `resilience.ts` self-check case, three cases of `canary.ts`). The first such run records `pendingDigest`; one at least 300 s later reloads. My full run (05:05–05:16) and the 12-file run fit this; the 12-file run was the only recorded test run at 05:36:50.
- Entry program, native binary, plist content: unchanged after the restore. The difference between installed and rendered definition persists, so the next such pair of runs restarts the daemon again.
- Fix held as `replica-tests-entry-directory.patch` (test options only, dry-run applies, not run). Still to add with a test: `keepService` acts only for the worktree named in `entry/worktree`.

### Is it still receive-only
The restart removed nothing: `boot/rebaseline.json` is there. But the lift is automatic. `content-compare.json` already says `done:true` for this marker, so the marker is removed as soon as `open_queue()` is 0 and every publish retry is unappliable (engine-refresh publish, lines 36–41 and 206). Only a non-empty queue holds it; it is not a guaranteed hold.

### Memory
- RSS 1.6 to 2.3 GB, footprint 3.2 GB (peak the same), 9 minutes after start: not only the initial walk, and little comes back.
- Base: the register, `state.ckp`, is 253 MB on disk and is held in memory as maps over about 516,000 paths.
- Churn on top: the publish loop asks `holds::conflicted` for every path it is about to publish, and each call reads and parses the whole `conflicts/events.jsonl` (173 MB, 365,579 rows, all `conflict-detected`, only 362 distinct paths, one path 7,234 times). The allocator keeps freed large regions. The log grows because the running binary logs a held conflict again every round.
- Safe reduction without touching the daemon or a setting: compact the log to the newest open row per path (362 rows, well under 1 MB), written to a temporary file and renamed, with the original kept beside it. Readers keep only the last row per path, so holds are unchanged; a row appended during the swap is a repeat that the next round writes again. Leave `conflicts/hold`. It does not reduce the base of roughly 1.5 GB, and the log grows again until the binary with the dedup runs. Nothing changed.

### 12-file rerun (stopped as asked)
Live side, 277 tests: 18 fail (race 5, recency 2, event-kinds 1, apply-guard 2, boot 1, resilience 3, replica suite 1, agree 2, loose-equal 1). `git.ts`, `killpoints` and `store` passed this time, so their failures in the full run were load-dependent. The HEAD side did not run: old against mine is still open. It must not run before the entry-directory patch is applied, to HEAD copies too.

## Lift safety and test isolation (22 December, agent a78abc0ec974c6bad; patches only, nothing applied, run or compiled)

### What a lift does with the running binary (by reading; the binary is older than the source)
- A lift after a receive-only rebaseline reverts unpublished edits in the working tree (copy under `.cache/f/lost/`). Of the 2,042 older-known files 2,037 predate the 05:37 restart and would be reverted; 147 older copies too; the 34 local works are held conflicts and stay. Other machines that ever rebaselined with unpublished work are exposed the same way (g1-m05 is in the heal log with `rebaseline`).
- What holds the lift now: every round the head comparison queues the held conflicts again, so the queue is never empty at that moment.

### From outside this machine
- A directed restart with mode `rebaseline` or `adopt-store` (another machine's healer) makes the boot stage overwrite `boot/rebaseline.json` with a new `atMs`. The new marker starts a new compare and every differing file older than it is replaced at once, without any lift. No local opt-out found.
- A daemon restart neither lifts nor resolves; it does count all earlier edits as written before the daemon watched, so they lose after a lift.
- Held conflicts are resolved by local commands only; a newer head that equals or merges with the local file can dissolve one. The mesh gate's `rebaseline cancel` removes the marker without a compare.

### `replica-second-binary-safe.patch` (replaces `replica-second-binary-rust.patch`; dry run applies to the live tree of 22 December)
- Unedited means: the file holds the content of the applied row. Stamps and the marker time no longer decide, so a newer marker cannot turn an edit into a stale copy (compare, apply, sweep, publish).
- Receive-only pass, per file that is not the head: applied and untouched bytes follow the head; an edit on the verified head publishes (the 2,041 case); a file the fleet never had publishes; everything else is held: file untouched, copy under `lost/`, held conflict (147 and 34 cases).
- Lift condition: every head compared (compare done and head comparison done), no queued row, **no open held conflict**, and one pass over every file in which nothing but unappliable paths was left. An empty queue with held conflicts does not lift. The lifting pass is retried at most once a minute.
- A held conflict is resolved with keep-local (publishes over the head, also over a head delete) or take-theirs.
- A kept-edit burst no longer replaces files during a receive-only pass or an edit on the head.
- Vectors: `rebaselineEdits` (new meaning), `rebaselineFiles`, `rebaselineLifts` with Rust, TypeScript and Python tests.
- Open: `🧭️rebaseline.ts` and engine scenarios that expect a stale copy to be set back by its stamp now expect the wrong thing and must be rewritten with the first run. The Rust code is not compiled; the TypeScript files only pass a syntax build. A locally deleted file is still restored during a rebaseline.
- Do not ship it before those runs.

### `replica-test-isolation.patch` (apply first)
- `entryClaimV1`: only the worktree named in `entry/worktree` runs service upkeep, agent migration, consent and the native upgrade; a foreign worktree does not even run the boot program upkeep.
- The five test daemons get their own `entryDirectory`; with one set, neither LaunchAgents nor `launchctl` is reached, so no extra stub was added.
- Test `🏠️entry-claim.ts`.

## 2026-12-22: proposals for the tooling slot (promotion and install)

- Sticky verdict: `sealed-verdict-judges.patch` (not live). A blocked verdict also stamps the files whose code judged it (`verdictJudges` in the sealed policy); a change of any of them, and every record written without them, is judged again. Red before, green after: `sealed/🧪️tests/⚖️judged-verdict`. Records with no tree keep the timed retry.
- Failed install must not repeat on unchanged input: a `stage-failed` with a source cause keeps `stageDigest` over the stage's inputs and is not attempted again while that digest is unchanged (no timed `nextAttemptMs`). Today `readyStageRetryV1` takes `min(nextAttemptMs, ...)`, so it repeats every 20 minutes.
- Stale generated catalogue: `⚙️operations/🧪️tests/🗜️runtime` exists but nothing runs it when the fleet changes the catalogue. Run the generated-equals-authored check at publication of `🔣️catalog.json` (hold the pair together) and in prelaunch, or generate the runtime file at build time instead of replicating it.
