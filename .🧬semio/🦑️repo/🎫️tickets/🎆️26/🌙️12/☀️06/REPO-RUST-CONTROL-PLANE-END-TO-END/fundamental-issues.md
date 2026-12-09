# Fundamental issues: vague cargo refusal, install window, install single-flight

## 1. `UNADMITTED` removed; every refusal names its path and value
- Table (schema first): `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/⌨️command/🏃️run/📖️texts/refusals.json`. Every reason now carries `{path}` and `{value}` in English and German, plus the new reasons `workspaceNotPrepared` (a `prepare_workspace` that answers `None`) and `unrecorded`.
- `deny(reason, path, value)` (`🏃️run/🦀️.rs`, re-exported as `capacity_observation::refuse`) records the triple; all 23 capacity sites and all 27 preparation sites (`🧰️tools/🚀️exec/🦀️.rs`) pass their offending path and value (registry file, launcher registry, working directory, tool, runtime, grant id, ledger directory, ...). `take_refusal()` renders it.
- `UNADMITTED` in `⌨️command/🦀️cargo/🦀️.rs` is gone. `unadmitted(site)` prints the recorded refusal; when none was recorded it prints the `unrecorded` message ("please report", naming the call site: `cargo.try_light_exec`, `cargo.hooks.ensure_registry`, `cargo.test.step_code`) and PANICS under `cfg(test)` so a missing record fails the suite.
- Tests (vectors `🏃️run/🧪️tests/prepare-refusals.json`, one row per reason, 37 reasons + 2 new): every reason renders path and value in both languages; the source scan asserts every `deny("<reason>",` is authored and every authored reason is used (exec + run sources); `an_unrecorded_refusal_fails_the_suite_and_names_its_call_site`.
- Compiled (`check -p semio-framework-repo-cli`, exit 0) and installed as generation a080359a. The remedy sentence of every reason (en+de) was restored on top of the peer's table ("Remedy ... Path: {path}; value: {value}."); vectors regenerated from the table (44 rows).

## 2. Install window
Findings:
- `repo tools exec cargo -- --version` and `-- metadata` pass admission while pid 87782 (`repo run repo-mcp:install`) runs, so registry, launcher, tool and working-directory checks are not the cause. `repo cargo` stops before `[repo cargo] building in lane`, so the refusal is on the `repo cargo`-only path; the new `workspaceNotPrepared` / per-step records will name it at the first failure. Suspect: `prepare_workspace` answering `None` for a detached or drifted dependency namespace (it needs `allow_detached=false` for cargo). Not proven.
- The switch is already atomic (verified in `💻️client/🔌️mcp/📥️installation/🧬️generation/🦀️.rs`): `Store::publish` takes the publication lock, stages the generation into `g/<hash>-stage-*` and renames it into `g/<hash>` (`rename::publish`, no replace), then writes the activation record to a stage file and replaces `pointer` by an atomic exchange/rename after a compare-and-replace check of the prior pointer. Readers (`dispatch_installed`) therefore see the old consistent generation until the pointer rename. No change needed there.
- What is not atomic is the compile output written into the checkout (`.🧬semio/🦑️repo/⚡️cache/🗃️bin/prototype/repo/repo`, the `source` of the active pointer): it is rewritten in place while the install runs (13:48) and the pointer's `source` names it. 
- Fixed (correction 2). The cause was the artifact publisher (`🔨️modules/🏃️process/📦️artifacts/📤️publication/🟦️.ts`, `executeArtifactPublicationV1`): it replaced an existing artifact directory by two renames (`repo/` to `repo.previous`, then the temporary directory to `repo/`), so for an instant the path `bin/<mode>/repo/repo` did not exist and a `repo` exec failed (exit 127). Now, when the destination is an owned artifact directory, `replaceArtifactFilesInPlaceV1` renames every captured file over its destination (the temporary file is a sibling on the same volume), the manifest last, then removes files that dropped out; the directory never disappears and a reader sees the complete old or complete new bytes. `commitArtifactCaptureInPlaceV1` (capture module) seals the capture without the directory-inode identity. A first publication still uses the directory rename (nothing to replace).
- Test `📤️publication/🧪️tests/⚛️atomic-replace/🟦️.ts`: a shell loop executes the published binary continuously while 60 republications rewrite a 200 KB script. Before the change it failed (1 of 2 runs); after it passed 4 of 4 runs. `🔐️commit-guard` was adapted: the late-drift guard now fires once before any file moves (nothing to roll back), and still asserts the published bytes stay the original.
- Windows (`📤️publication/⚛️replace/🟦️.ts`, vectors `🔣️.json`, tests `🧪️tests/🟦️.ts`, 2 pass): `replaceStrategyV1(platform)` chooses `rename-over` (POSIX) or `move-aside` (win32). `replaceFileV1` on Windows sweeps `<name>.<pid>.old` leftovers whose pid is dead, moves the running file aside to `<name>.<pid>.old`, renames the new file in (restoring the old one if that fails) and deletes the aside file when it can, else leaves it for the next sweep. The publisher uses it for every file and the manifest. The unit tests run the Windows branch on a fake filesystem that refuses to delete locked files; not run on real Windows.

## 3. Single-flight install
- `repo run <target>` already runs through the host scheduler (`runScheduledInvocationV1`) with a key; callers with the same key join the leader, replay its log and reuse its exit. The key included the input fingerprint, so an install started after a peer edit got a different key and ran in parallel.
- Change: scheduler policy field `machineWideTargets: ["repo-mcp:install"]` (`🗓️scheduler/🧬️schema/🔣️.json`); `scheduledKeyV1` keys such a target by its command line alone, so one run holds the machine-wide lease for the whole flow (compile plus publish) and every other caller waits on it and coalesces.
- Correction 1 (waiters must not reuse a stale install): the leader records the input digest it installed (`<task log>.installed`). When the holder finishes, each waiter calls `machineWideFollowV1(installed, current)` (`🧭️invocation/🗓️schedule/🟦️.ts`): equal digest means reuse the result; different or unrecorded means rerun. The rerun is `runScheduledInvocationV1` under the same key: the scheduler admits exactly one such run, the other waiters join that run, and each compares again when it finishes. The waiter announces it in en/de (`inputsChanged`).
- Tests: vectors `follows` (`inputs-equal`, `inputs-changed-during-wait`, `holder-recorded-nothing`) in `🗓️scheduler/🧪️tests/🛫️single-flight/🔣️.json` checked against the Python oracle (`🐍️.py`, `follow`); runtime test "a waiter reuses the machine-wide run only when the inputs it installed equal the current ones ...": a holder installs d1, two waiters join, the inputs become d2, the work runs exactly twice (d1, then d2) and both waiters finish ok. Key vectors `m-install-1`, `n-install-changed-inputs`, `o-other-run-changed-inputs` still pass. The whole file passes (one other test, "two launchers ... different tree revisions", failed once on timing and passed on the next two runs).
- Gap: no test with two real installs; the flow is tested with a fake work function on the real file scheduler store.

## Recurring lock-order violations (2026-12-08)

`repo leases status` reports repeated rank violations:
- `javascript-dependency-bindings` (namespace, rank 5) is requested while `native-fixed-image:.cache/b/d` (image, rank 7) is held exclusive;
- `native-storage-mapping` (rank 7) is requested while `cargo:registry-fetch` (rank 8) is held;
- a process holds `repository-graph-optional-collector` exclusive while it waits on the `.cache/b/g` image.

Each one is a latent deadlock, and each is refused at run time only by the order checker.

Fix: run lease acquisition through one typed acquisition plan per operation, computed up front and sorted by rank, so that nested ad-hoc acquisitions cannot happen. Turn the order checker into a test-time assertion as well, with one vector per call path.

## Whole-file stale overwrites between concurrent editors (2026-12-08)

Three times today, a peer's whole-file write rolled back another agent's fresh edits:
- `current_plan.rs` lost its tests at 12:42;
- `tools/🚀️exec/🦀️.rs` went back to one-argument `deny()`, which broke the install with E0061;
- `refusals.json` lost its placeholders and remedies.

Last-writer-wins on whole files turns any stale buffer into a silent revert.

Fix: edits go through a compare-and-swap write. The writer states the content digest it read, and the replica and the local edit tools refuse a write whose base digest is stale. That forces a re-read and re-apply, for example through `repo claim` paired with a digest check in the write path. Add a fleet test that issues two concurrent edits with stale bases, where neither edit may be lost.

## Install made `repo cargo` unusable (2026-12-08)

The artifact publisher swaps the checkout's `repo/` directory with two renames, so for a moment the binary does not exist. Every `repo cargo` call that starts in that window, and every call made during a long install, was refused with a generic message.

Fixes:
- per-file atomic rename;
- a single-flight install that re-checks its inputs;
- refusals that name the failing check (43 reasons, with `{path}` and `{value}`).

Owner: the raw-cargo agent.

## Readers of a sealed generation queue behind storage writers (found 2026-12-08)
A sealed generation never changes, yet `show project` takes three queued shared leases (fixed image, storage mapping, journal) and waits in a strict FIFO behind any earlier exclusive ticket (`fairness::may_proceed`; `native-fixed-image:` has an unbounded writer preference, `native-storage-mapping:` a 4 s stand-aside / 1 s block cycle). A gc or seal that is queued or holding on the image blocks every read, up to the 8 s query deadline.

Proposed protocol, not yet implemented (it changes the shared lease and storage lifecycle, so it needs a decision):
1. Readers register a pid-stamped pin (a small file or shared flock that never waits) instead of a queued ticket; stale pins of dead pids are dropped by the next writer.
2. Writers (gc, seal, resize) keep the fair queue among themselves and, before detaching or resizing the image, wait only for live pins of that image, never for a queued reader. A writer that cannot detach with pins held keeps the image attached and collects only generations nobody pinned.
3. The read charge and image attachment must stay valid for a pinned reader: either the pin carries the read charge, or the reader's charge is re-taken after attach and the read retried on `Changed` (content is hash-verified, so a detached read fails closed).
4. Tests: a writer holds or waits and a `show project` read finishes within its budget; gc never removes a pinned generation or detaches a pinned image; a pin of a dead pid is dropped.
Interim measure in place: the `graph.custody.lease-wait` profile span shows how long a read waited.

### Revised protocol: attachment lease and content-mutation lease (design, not landed, 2026-12-08)
Supersedes the pin proposal above, as decided by the coordinator. Evidence from the code (no lease change made):
- A read takes three queued shared leases in this order: image `native-fixed-image:<dir>`, mapping `native-storage-mapping:<sha256 of root>`, journal `native-storage:[...]` (`custody/request.rs`, `read_charge`).
- The Rust seal writer (`generation_writer.rs`) already holds all three shared and takes only extra exclusive leases. The exclusive takers of the three are TypeScript: the image guard in `native-build/storage/fixed` (open of an unmounted image, retirement/detach), and the journal `native-storage:` exclusive in `native-build/storage` for every charge writer (compile, gc, retire). So the three roles are already distinct, but all three are one FIFO to a reader.
- Not yet measured: which of the three the 8 s wait was on. The `lease-wait` span names no resource; step 0 below fixes that.

Protocol:
1. Attachment lease = image + mapping. Everyone holds it shared. Exclusive only to attach, detach, remount or resize; an exclusive request waits for the readers to drain (a read is bounded by its 8 s deadline), and readers arriving after it queue behind it. gc and seal never take it exclusively just to collect or write.
2. Content-mutation lease = the journal resource. Only writers take it, exclusive, FIFO among themselves. Fixed order: attachment (shared or exclusive) before content-mutation, never the reverse; a holder of content-mutation never requests attachment exclusive (detach is requested before any journal hold).
3. A reader of a sealed generation takes only the shared attachment lease. Its charge check reads the append-only journal as a lease-free snapshot of the committed prefix (complete lines only; an incomplete tail is ignored), and `recheck` re-reads it. Open point to prove before landing: `read_reservation` must give the same answer from a prefix snapshot; otherwise the reader takes the journal shared without queuing behind a waiting writer (it still waits for the current holder).
4. `native-fixed-image:` keeps its writer preference, now only for rare attach/detach/resize; the journal gets no reader tickets, so it needs no preference entry.

Tests:
- A: a writer holds content-mutation (and another waits) and a `show project` read finishes within its budget.
- B: a detach request waits until a running read releases the attachment, then proceeds; a read that arrives after the detach request does not starve it.
- C: lock order: a vector over the acquisition sequences of reader, gc, seal, compile and detach shows no cycle (attachment before content-mutation only), plus a runtime assertion in the writer helpers.
- D: gc and seal complete a collection and a write without ever taking the attachment exclusively (counted in the test double).

Step 0 (before any protocol change, small): name the waited resource in the `lease-wait` profile span and rerun the gc-held read to confirm which resource blocks.

## Typecheck loans expire while regenerating stale outputs (2026-12-08)

`repo typecheck` runs failed with "loan deadline exhausted". Stale generated outputs are regenerated inside the typecheck's capacity loan. Together with 10–25 minute capacity waits and constant `Cargo.lock` churn, that uses up the loan before the compiler starts.

Fix: do generated-source preparation as its own admitted step before the typecheck loan starts, with its own grant and its own progress reporting. That matches the native generated-sources path already used by `repo cargo`. The typecheck loan then covers only the compiler.

## Fresh edits silently reverted by the replica apply, and publishing stalled for 20 to 30 minutes (found 2026-12-08)

The reverts of `current_plan.rs`, `tools/exec`, `refusals.json` and the generated-sources test on g1-m01 were not the editors' fault. They were the replica's own apply.

Cause 1, the writer. The old rule `conflictWinnerV1` let a local edit survive only when its mtime was newer than the remote event's HLC and at most 30 s later. The HLC is the time the other machine published, not the time it edited. Any local edit that was older than a remote publication, or whose daemon lagged by more than 30 s, lost: the fleet bytes replaced the file and the local bytes went to `lost/`. The loss was real but quiet, because nobody reads `lost/`.

Cause 2, the stall. The publish fence (`catchUpV1`) blocked every edit of an already published path while the replica was behind any origin by more than 30 s ("store-ahead"). Under a backlog the replica never caught up, so edits waited 20 to 30 minutes, then lost to cause 1 once published.

Fix (TS landed, Rust engine follows the same rules):
- The apply is base-aware and has no time window: an echo (same hash as known state) keeps local; a clean three-way line merge with the known state as base is installed; an unmergeable put keeps the local file, copies the remote bytes to `lost/<hlc>/<path>`, writes a `conflicts.json` record (base, local, remote hash, en/de text) and the local edit publishes on top; a delete or link against a local edit keeps local.
- The fence is a path-scoped probe. Only a path that an unread event touches waits, and the wait is bounded by one 1 s catch-up turn. If the probe is cut off (`catchUpProbeEvents`, default 5000 events per lagging origin) the fence fails open: the edit publishes and one `fence-open` warning is recorded. It never blocks.
- A due full walk yields at most three daemon turns to edits the watcher already reported (`walkYieldV1`, same vectors in Rust).

Residual risks: a probe cut off at 5000 events cannot see a conflicting event deeper in the backlog, so that case is resolved by the base-aware apply when the event arrives (local kept, remote in lost, ledger record), not by the fence. The Rust `hold_back` writes only the local ledger; the TS daemon publishes it to the store. A machine that still runs the old daemon code keeps the old behaviour until it restarts.

Tests: TS replica 79, clash 23, conflicts 5. Rust engine scenarios: unmergeable edit kept and published on top, clean merge, backlog does not stop a local edit, walk yield vectors shared with TS (`walkYield` in `🧪️tests/🧫️fixtures/🔣️.json`).

## Final verification round (2026-12-08, generation 35c899ae)
- Passed: `repo cargo ... test -p semio-framework-repo-cli --lib refusal`, 9 of 9 (innermost-refusal, refusal vectors, unrecorded panic, both-language texts); `compiler_ingress` 6 of 6; atomic-replace exec loop; Windows replace fake-filesystem tests (2); single-flight waiter re-check; raw-cargo bun file 7 of 8.
- Blocked by the host, not by the code: the piped streaming test (cargo output reached the pipe; cargo then failed with `Permission denied` creating `.cache/b/r/m/cargo/home/registry`) and `test-artifact-publication` (exit 1) both fail because the cache image `.cache/b/r/fixed.dmg` is attached at `-` instead of its canonical mount `.cache/b/r/m`, busy, so `m` is an empty read-only mount point. Remedy named by the tool: close what uses it, `hdiutil detach /dev/disk16`, rerun. Not done by me: it is a busy disk other agents may be using.
- Remedy texts in `refusals.json` were overwritten by a peer twice; a vector test (`native_tool_preparation_refusals_name_their_reason_in_both_languages`) now catches that.

## Update: why `repo run` restarted on churn, and what fixes it
- Source: the resident slice read (`host-slice-owners-round`, "a new pass over the owners starts: N path(s) changed under the read") restarts its owner pass whenever peers edit files. The TS door is the only planner of plain `repo run` because the native plan gate also required `--tool=semio` (default tool is `nx`).
- Fix in progress: native planning from the sealed generation under every tool (`plan_words`), golden-equal on 7 real targets. Execution under `nx`/`bazel` still re-plans in TS until the task-plan handoff writer is wired (schema, TS reader, Bazel consumer and shared vectors are done and tested; see `run-native-plan.md`).
- Cargo itself was blocked repeatedly by shared-state problems (disk gate at 8 GiB, installs replacing the binary, lanes removed mid-build, a Cargo.lock refresh wait of more than 1600 s, the wedged rust cache image).

Status 2026-12-08: step 0, the journal snapshot (step 2) and the audit (step 3) are in source, tested at the reservation level and measured end to end in `show-native-regression.md` Phase 5; the lease-wait span names its resource.

## Why a `ui-rs:generate` run held `native-storage-mapping:<id>` for 40+ minutes (read-only investigation, 2026-12-08)
Not proven; no code changed. Pid 6651 had exited by the time I looked, so the live holder could not be inspected (`repo leases status` now lists other holders, e.g. process 48027 `[image-mapping 7]`, and 10 ORDER lines).
- Where the lease lives: `🏃️process/📦️artifacts/🏗️native-build/💾️storage/🔒️mapping/🟦️.ts`. The resource is `native-storage-mapping:<sha256(root)>`; `withNativeStorageMappingReadV1` takes it SHARED for the whole `body` it is given, `acquireNativeStorageMappingWriterV1` takes it EXCLUSIVE until `releaseNativeStorageMappingWriterV1`. There is no time bound: the scope is released only when its body promise settles.
- Who passes a body: the storage port's `withJournal(control, run)` (`🍎️image/🟦️.ts:71`, `🧱️fixed/🟦️.ts:107`), which wraps `withNativeImageBodyOperationV1`. Its callers in `💾️storage/🟦️.ts` are `withNativeStorageReadCustodyV1` (line 93; the body is a consumer such as the retention snapshot, batches of 32 files, bounded) and the journal `read`/`transaction` (line 118), whose `run` is caller code. So the hold lasts as long as the longest `run`; any caller that keeps `run` open across generate or compile keeps the mapping SHARED for that long, and a queued EXCLUSIVE writer behind it makes every later reader wait in arrival order (FIFO), which is how unrelated work stalls.
- Evidence of a second problem on the same path: `repo leases status` reports "Lock order violated: native-storage-mapping (image-mapping, rank 7) is requested while cargo:registry-fetch (registry-fetch, rank 8) is held exclusive". A cargo registry fetch holder asking for the mapping lease is the inverse of the declared order and can deadlock or serialise a generate behind a fetch.
- Why no fix yet: the long hold needs a live trace of which `withJournal` caller of `ui-rs:generate` keeps `run` open (candidate: image body operation scoped around the whole generate). Narrowing must split journal custody (short, per read or transaction) from the image body (long) in `🍎️image/🟦️.ts`/`🧱️fixed/🟦️.ts`, which the show agent's lease-split work owns (`JournalCustody`/attachment leases). Next step: reproduce with `repo leases status` while a `ui-rs:generate` runs and read the holder phase.

### Mapping lease hold: reproduction and fixes (2026-12-08, second round)
- Reproduction: started `repo run @semio-tech/ui-rs:generate` and sampled `repo leases status --json` every 5 s (`🗑️generated/leases/samples.txt`, sampler `sample.sh`). The generate itself never reached its work: it sat in "Reading the project graph slice (expected 600 s): checking the file inventory of the tree". The one long mapping holder was pid 26813 (the artifact-publication `repo run` of this session): `native-storage-mapping:9d349bf4...` EXCLUSIVE, class image-mapping rank 7, `standing.phase = nx:graph-inventory`, state `silent`/`progressing`, held 154 s and growing, parent pid 42233. So the hold is not generate-specific: it is the Nx graph cache inventory that every `repo run` does before its own work.
- Mechanism (code): `🔌️nx/📦️graph/🟦️.ts` `poolWithRoom` takes the exclusive `nx:graph-evict` gate, then `roster()` runs `pool(store,()=>inventory(store))`; `inventory` walks every toolkit/namespace directory (`bytes()` up to `maximumEntriesPerNamespace`, publishing `nx:graph-inventory` progress every 16 entries) INSIDE the exclusive pool, i.e. while the storage mapping is held EXCLUSIVE. A read-only directory walk of a large cache therefore blocks every shared mapping reader (every other `repo run`, the artifact tests, generate) for minutes.
- Narrowing not done in this round: the walk must move out of the exclusive pool into a shared (lease-free snapshot) read and only the eviction/publication effects stay exclusive, with a recheck of the observed stamps (`NamespaceRow.stamp`) under the pool before acting. That changes the roster/evict protocol of a guarded module (the show agent's lease-split owns the journal side), and I could not verify it here (the storage and nx tests need the recovered image and were not runnable). Proposed change and test: split `roster()` into `observe` (shared, walks, returns rows with stamps) and `confirm` (exclusive, re-stats only the namespaces it will touch and retries when a stamp moved); test with a fake store whose inventory blocks and a concurrent shared reader that must be admitted.
- Lock order fixed: `cargo/📥️dependencies/🟢️ready/💾️storage/🟦️.ts` took the exclusive `cargo:registry-fetch:` lease (rank 8) and then called into storage reads that request the mapping (rank 7), the inverse recorded by `repo leases status` (a stale record: pid 51352, atMs 1795046316401, enforced false). The fetch section now runs inside `withNativeStorageReadCustodyV1(storage,control,1,...)`, so the mapping is taken first and the fetch lease second; the nested reads reuse the held scope. Test: `🔒️leases/🧭️order/🧪️tests/🧭️sites/🟦️.ts` "the Cargo registry fetch (rank 8) is taken after the storage mapping (rank 7)" (the checker refuses fetch-then-mapping, admits mapping-then-fetch, and the source holds the fetch acquisition inside the custody). `🔒️fetch-order` tests: 9 of 9 pass. Two census tests in the same file (site counts 196 vs 199) fail from peer edits, not from this change.

### Mapping hold narrowed: observe outside the exclusive pool, confirm inside (2026-12-08, third round)
- Change (`🔌️nx/📦️graph/🟦️.ts`): `poolWithRoom` and the eviction roster no longer walk the namespaces inside the exclusive `nx:graph-pool`. They first call `inventory(store,{readonly:true})` with no exclusive custody (no toolkit repair either), then enter the pool and call `inventory(store,{reuse:observed,touched})`, which re-lists and re-stamps every namespace cheaply, reuses the walked byte counts of those whose receipt stamp and identity are unchanged (`reusableInventoryRowV1`) and walks again only the touched ones and any that changed or are new. Callers pass the namespace they act on (`confirm([directory])`, `confirm([base])`, roster `[need.current]`). `observeThenConfirmV1` is the one place that encodes the order.
- Tests (`🧪️tests/🔭️observe-confirm/🟦️.ts`, 3 pass): (a) the walk runs with no exclusive custody and a concurrent reader is admitted while the walk is blocked; (b) a namespace whose stamp changed between walk and exclusive step is walked again there while unchanged ones keep their walk, and a changed identity is never reused. `🔓️pool-order` 7 pass. Not run: the real-store fixture suite (`🧪️tests/📥️store`) needs the runner; no end-to-end re-measure of a `repo run` under load yet.
- Census (199 vs 196): the three added sites are working-tree edits since HEAD: `🗂️workspaces/🦀️cargo/🛠️preparation/🟦️.ts` 2 to 5 acquisition sites (batch custody: a shared repository lease, a non-waiting take-all with `timeoutMs:0`, then a queued wait on the blocked resource while holding nothing) and `🏗️build/🧹️cache-gc/⌨️command/🟦️.ts` 5 to 6 (the `acquire` callback handed to `withSingleCacheGcV1`). Both follow the accepted pattern (non-waiting acquisition, wait while holding nothing); the order checker's tests pass with them. `🧫️fixtures/🧭️sites.json` now says sites 199, cache-gc 5 and preparation 5 dynamic names.

## A local delete came back through replication (reported 2026-12-08 18:40, `🧹️cache-gc/.../🗑️temporaries/`)

Cause: the apply only looked at a local file that exists. When the file was gone, any inbound put, including a replay of exactly the content the replica had applied and the user then deleted, installed the file again, and the delete never published.

Rule now (TS `🛬️materialise` and Rust `🛬️follow`, same vectors):
- known state equals the inbound put (stale replay or republication): the delete stays, the inbound event becomes the known state and the next publish round publishes the delete;
- inbound put differs from the known state (a genuinely newer edit): the edit wins and the file comes back, the delete is recorded as the loser in `conflicts.json` (`loserOrigin` = this machine, `loserSha256` and `baseSha256` = the deleted content, `winnerSha256` = the edit), nothing is lost because the content is the fleet's newest;
- a replica without known state (state lost, repair) installs as before.
Tests: TS "a local delete beats a stale replay...", "a local delete meets a concurrent remote edit..."; Rust scenarios with the same names in `⚙️engine/🧪️tests/🧫️fixtures/🌐️scenarios.json` (new expectation key `ledger`).

## The unit-cache watcher cannot move to native before the image measure does (2026-12-08)

The reclaim flow, the fill telemetry and the in-place kick of the Rust image are native now (`cache-unit-gc.md`, Round 6). The watcher loop (`watchUnitCachePressureV1`) is the one gc owner left in TypeScript, and the reason is one layer below it: every decision of the loop and of the flow rests on the honest available space of the image, which is TS only (shard ledger and layouts, host cap under a sparse backing, effective correction, ballast, image pressure, shrink port). Until that measure is native, the native flow asks the TS side for it over a pipe (`?measure`) and the watcher stays where its measure lives. Order that closes it without a second bridge: native honest measure, then ballast and pressure, then the watcher loop on top, then delete the TS `fill` module (kept only for the watcher samples) and the TS `kick` module (kept for `🧩️shard` and the offline `maintenance`).

## The physical cleanup body timer ignored admission-wait credit (2026-12-08)

`ResourceLoanDeadlineExhausted: Original physical body cutoff reached` (rust-image test, cache-gc). In `🧭️routing/📥️invocation/🏃️process/🟦️.ts`, `remaining()` credits the time a process spends waiting for machine admission (`admissionWaitedMillisecondsV1`, `creditedDeadlineRemainingV1`), but the two timers armed by `withAcceptedPhysicalCleanupV1` (body cutoff and whole cleanup deadline) used a fixed epoch deadline and so counted capacity-queue waits as run time. The two clocks disagreed: `remaining()` said time was left while the timer had already aborted the body.

Fix (source edited, test added in `⏲️expiry/🧪️tests/⏱️timers/🟦️.ts`): both timers add the wait credit gained since acceptance. NOT yet verified: the timers test and the rust-image test were cancelled while queued for capacity (load 8 to 10, memory short), and the last runs read a sealed snapshot that did not contain the edit ("live tree has N changes not promoted ... reach no command until a landing"). Open doubt: the rust-image test's own envelope is 45 s (`maximumElapsedMilliseconds:45000`) and it failed at about 35 s of test time after a 12 s to 325 s capacity wait; if the first `cache gc` call inside it is plainly slow on a loaded host, the envelope must grow regardless of the credit. Needs a run on a promoted tree without a short outer timeout.

### Update (2026-12-08, later): shared clock, rust-image, feature contract

- All three fixed-deadline clocks of the invocation module (process envelope timer and its `remainingMilliseconds`, physical body cutoff, whole cleanup deadline) now read one helper, `creditedFixedDeadlineClockV1`, so a queue wait can no longer count as run time in one place and not in another. Test: `🧪️tests/⏳️admission/credited-clock.ts` (passes). Two fixed-deadline timers outside the module (graph startup service parent check, Bazel birth handshake) have other shapes and were left alone.
- rust-image test: after the credit fix the `ResourceLoanDeadlineExhausted` at about 35 s is gone; the test now fails at bun's 150 s per-test timeout. The run log shows six `build:source-admission` stages for each of its two private-repository owners (gc and retirement); the time most likely goes into admitting source snapshots of the private repository, not into the native gc. Not yet measured.
- `⏲️expiry/🧪️tests/⏱️timers`: the feature failed the testing contract on every scenario (no `@id/@level/@mode`, no feature tags, no adapter, a stray fixture file in the case directory). Rewritten as a no-oracle adapter case; the fixture moved to `🧫️fixtures/`; the no-oracle decision `fixed-wall-and-monotonic-clock-law` is registered in `🏃️process/🔮️oracles/🔣️.json`. Live discovery finds it, but `repo test-file` still reports it unknown: the contract phase appears to read the promoted (sealed) tree, so the new untracked contribution file only counts after a promotion.

## diskarbitrationd wedged on g1-m03 (2026-12-08 ~22:00)

- `diskutil list`, `diskutil mount` and every `diskutil image attach` hang with no CPU or IO; `diskutil info` still answers.
- Not caused by repo code: a flat 100 MB scratch sparse image also never attaches.
- Seven or more `_diskimagesiod` processes are alive for hours; they belong to a system user, so they cannot be reaped without root.
- Effect:
  - the graph image `.cache/b/g` was detached by the disk-pressure reclaim and cannot be re-attached;
  - nx, image and E2E suites time out at their attach bounds;
  - the root disk is at the hard watermark (15.8 GiB free), and host-level compaction of the rust image (11 GiB reclaimable) is blocked.
- Recovery needs root: `sudo killall diskarbitrationd` (launchd restarts it), or a reboot. Pending with the user.
- Follow-ups already in flight:
  - every attach holds the lease for at most 90 s (bounded attach hold);
  - attaches no longer go through nested images (sibling images);
  - `hdiutil info` reads are retried within a bound;
  - the native host measure gives every `diskutil` call a bounded deadline.
- Still to add: a `repo doctor` check that detects a wedged diskarbitrationd by a bounded `diskutil list` probe and reports the exact recovery command.

### Update (2026-12-08, evening): adapter nesting, owner-root contributions, typecheck starvation

- A test-platform adapter scenario runs inside the harness's own process envelope; `withScriptProcessEnvelope` refuses a different nested envelope ("must preserve its actual parent"). Scenarios that need their own envelope or deadline cannot be adapter scenarios; they stay plain `bun:test` files in a case directory without a feature (`⏲️expiry/🧪️tests/⏱️envelope-timers`, passes 3 of 3 including the 300 ms admission-wait credit test).
- A `repo test-file` case runs against its owner root (`--owner-root`, the directory above `🧪️tests`); its oracle registry only sees contributions inside that subtree. A no-oracle decision must therefore sit in the owner's own `🔮️oracles/🔣️.json` (`⏲️expiry/🔮️oracles`), not in a parent module.
- The unit-cache typecheck never reaches the compiler on this host: its slice-graph read queued 533 s for 2048 MB at load 8 to 11 and was then terminated (SIGTERM from outside this task), after which the compiler step reports `Original resource loan deadline exhausted` as a consequence of the cancellation, not as a cause. It needs a quieter host or a smaller memory request for the graph slice read.
- Native measure (crate unit-hashes): shard fold, aggregate, volume facts, host facts (`df`, bounded `diskutil`) and the partition measure are native and tested (38 tests). Every system command runs under `kick::bounded_runner`, so a wedged diskarbitrationd costs one 10 s deadline per command and falls back to `df` figures.

## The replica daemon could not start while a cache image would not mount (found 2026-12-08 22:49, reported by the coordinator)

Cause: `runBootV1` in the boot program (`🥾️entry/🟨️.mjs`) did `await attachFixedImagesV1(...)` before it started any daemon. That function runs `diskutil image attach` for the fixed cache images synchronously. With the host's `diskarbitrationd` wedged every attach hangs, so every restart of the shim left g1-m03 without a publisher for 3 to 5 minutes (observed at 22:44 and 22:49), and so would any maintenance gone wrong on any machine.

Fix: the attach runs in a detached process of its own (`attachFixedImagesInBackgroundV1`) that nobody waits for; the daemon starts first. The shim (`🐚️.sh`) already needs no image: it starts the cached bun below `~/Library/Caches/semio/runtimes`. Test: entry test "the boot path needs no image mount: a hanging image attach never delays the daemon..." puts a fixed-images module in the sandbox worktree whose attach blocks for 25 s and requires the daemon `running` within 8 s. Rule going forward: nothing on the replica start path may wait for an image, a graph read or the sealed loader.

## Control-plane port, round 8: ledger, lease, relief, watch

- Native `relief` (clamp, right-size, shrink, pressure, backoff, ballast) is vectored by the TS owner's corpus and its Python oracle; ballast chunk is 1 MiB as in the TS reserve policy.
- Native `ledger` ports the headroom record files, liveness (pid plus start time with the lanes crate tolerance), history, the claim (lanes `try_claim` with ballast give-back) and the whole admission loop with progress, reclaim and cancellation. It reuses `headroom::decide` unchanged.
- Native `watch` ports `gcCollectBelowFreeBytes`, `gcNeedBytes`, `gcPressure`, `hostReliefNeedBytes`, `laneReliefOrder`, `planGc` and the watcher loop; the loop takes the collection, sample and shrink as ports. Vectors are the TS corpora (pressure, host need, relief order, lane plan) plus a seeded 400-state oracle comparison.
- Remaining TS-only collection stages that the TS watcher still reaches through `collectGarbageSingleFlightV1`: `applyGc` over the lane store (`listLanesV1`, `removeLaneV1`, `pruneEntries`, `recordEviction`), `retireLocalStaleUnits`, `pruneSpillObjects`, `pruneAdmissions`, `retireIdleLaneImages`. The native `collect` already covers temporaries, hashes, budget, runs and targets, and the incremental session planner. Until the lane store applier is native the watcher port is a decision core with the collection as a port, not a switch of the caller.
- Mid-way blocker for the caller switch: the TS lease is in-process (heartbeat timer, admission-wait credit hooks, abort signals, `RustImageReclaimRequestV1` bridge). A native lease needs a process boundary (CLI subcommand with a JSON line protocol) before `admitImageHeadroomV1` can delegate; the credit hooks then have to wrap the child wait.

## Control-plane port, round 9: lease subcommand, TS client, lane stages

- `repo cache gc --area=cargo-unit-hashes --lease --store=<u root>` serves one headroom lease over JSON lines (schema definitions `LeaseRequest`, `LeaseCommand`, `LeaseEvent` in the unit-hashes schema). The native side measures with `df` only (bounded), reclaims with the native collection, runs the soft reclaim through `reclaim::serve` and holds the ledger row with a heartbeat thread; a closed input ends the lease without a record.
- TS side: `🧹️gc/🏦️headroom/🎟️lease/🟦️.ts` is the thin client. The whole wait for admission is an admission wait (`beginAdmissionWaitV1` plus `enterScriptProcessWaitV1`), so the deadline credit of the invocation wraps the child wait. `imageWriteUncontended` and `release` are asynchronous now; the one caller (`🧱️component`) awaits them.
- Deleted from TS: `admitImageHeadroomV1`, the ledger/history/claim code, `decideHeadroomV1`, estimate/quantile/outstanding/prior, the sample recording and their tests and fixtures (the vectors live in the native `headroom.json` with `🐍️headroom.py`). Kept in TS because other callers use them: floor/reserve bytes, sample bytes, writable bytes and the effective and honest measures.
- Known gap of the native lease: its measure is the cheap `df` measure without the container-free correction and the sparse-backing cap of `createHonestMeasureV1`, and its soft rule is computed by the caller for the declared capacity, not for the measured volume. The honest measure is the next thing to port natively; only then can `?measure` and `createHonestMeasureV1` go.
- Native lane stages added: `apply` (`list_lanes`, `remove_lane` under the lane claim with liveness and hold rechecked, `apply`, eviction log with rotation, event log bound, `prune_admissions`) on top of `watch::plan`.
- Not ported yet, each a store subsystem of its own: `pruneEntries` and `pruneSpillObjects` (entries and objects of the unit store, `lostObjectV1`, spill index), `retireLocalStaleUnits` (supersession of local units by the synchronized tree) and `retireIdleLaneImages` (hdiutil image retirement with a bounded deadline). The TS single-flight collection and the TS watcher therefore stay until those four move; `collectGarbageSingleFlightV1` is not deleted.

## The crate-size gate blocked every cli build (2026-12-09)

`semio-framework-repo-cli-replica-verbs` grew to 273835 of 262144 bytes by my verbs and blocked every cli build and install. The gate is right: the crate carried five unrelated families. Split by verb family (see the rollout plan) with a shared core and a conformance crate for the fixture. Lesson kept: run `repo cargo check -p <crate>` after every edit that touches a crate others build, and watch the size of a crate while adding verbs.
