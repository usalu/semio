# Native `show projects` / `show project` regression

## Symptom
`repo show projects --graph-policy=current --language=en` and `repo show project <name> ...` ran through `door.runtime build` (Bun, 8 s for `show project`) instead of `graph.native-current-*`.

## Findings (three independent causes, bisected with temporary eprintln gates, all removed again)

1. Stale binary versus the `--lang` to `--language` rename (another agent, landed around 06:44).
   The binary embeds `worker/🔣️.json` (`CONTRACT`) and `current` compares it byte for byte with the live file, so a binary built before the rename (Ingress option `--lang`) declines every native current request silently (no profile mark) and `Query::parse` rejects `--language=en` in such a binary. A rebuild from current sources accepts `--language=en` (verified: both commands reached `graph.native-current-*.ingress`).

2. Canonical test aggregate stale (declines in `AggregateAuthority::capture`, profile shows only `graph.custody.aggregate-capture` then `graph.native-current.declined Unsupported`).
   Another agent removed the `cargo-launcher` suite and its tests from `⚡️caching/🗂️suites/🔣️.json` but left the target `test-cargo-launcher` and its entry in `test.dependsOn` in `⚡️caching/📋️project.json` (route-undeclared). The existing test `canonical_aggregate::tests::actual_checkout_matches_and_rejects_stale_aggregate` already failed and caught it; after the fix it passes. Note: the TypeScript fallback runs the promoted sealed snapshot (still listing `cargo-launcher`), so until the next promotion it refuses with `route-targets:cargo-launcher:0`; that resolves with the landing.

3. Sealed generations carry no assembly, so `show project` can never be served natively (`current_assembly::read` declines `no assembly`, then falls to TS; catalogue is unaffected).
   The native producer (and the JS publisher) omit `manifest.assembly` when the assembly stream exceeds `maximumAssemblyBytes` = 64 MiB. Measured on the current checkout: 95,077,925 bytes (5401 projects, about 17.6 KB each; last readable `.graph` of Dec 6 was 33 MB). Fix: raise the declared bound to 128 MiB (equal to `maximumManifestBytes`) in the full schema and regenerate both runtime subsets with their generators.

## Changed files
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📋️project.json`: removed orphan target `test-cargo-launcher` and its `test.dependsOn` entry.
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/🕰️generations/🧬️schema/🔣️.json`: `maximumAssemblyBytes` 67108864 to 134217728.
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/🕰️generations/🧬️schema/🗜️runtime/🔣️.json`: regenerated with `bun 🟦️.ts` (new value and sha256).
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/🏭️native-producer/🧬️schema/🗜️runtime/🔣️.json`: regenerated with `bun 🟦️.ts`.
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/🏭️native-producer/assembly.rs`: new test `assembles_a_checkout_larger_than_the_former_sixty_four_mebibyte_bound` (96 MiB assembly must be produced).
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🩺️doctor/🔎️probes/🦀️.rs`: unrelated compile error from another agent (`?` inside a closure in `file_stamp`) blocked every build for 30 minutes; fixed minimally.
- Temporary instrumentation in `script-runtime/🦀️.rs`, `public_catalogue.rs`, `current_assembly.rs`, `project_scope.rs`, `project_frame.rs`, `current.rs`, `seal.rs`, `assembly.rs` was reverted (grep for `DBG` is empty).

## Verification status
- Verified: with a rebuilt binary `show projects --language=en` reaches `graph.native-current-catalogue.*` and no `door.runtime` (warm 0.77 s on a machine at load 12 with a debug build; the 0.5 s target was not reproducible under that load). The aggregate test passes.
- NOT verified: `show project` natively and the new assembly test. Re-sealing (`repo graph --graph-policy=fresh`, about 6 min) is required after the bound change so the generation carries an assembly; afterwards `cargo test -p semio-framework-repo-graph-producer --lib assembles_a_checkout` and `repo show project @semio-tech/repo-cli-command-tree-rs --graph-policy=current --language=en` must be run. At the end of the session another agent was restructuring the repo root (`Cargo.toml`, `package.json`, `rust-toolchain.toml` deleted in the worktree), so cargo could not run.

## Environment damage to know about
The shared build volume `.cache/b/r/m` filled up several times (other agents). To continue building I deleted regenerable cargo artifacts there (stale `build/*` directories older than 10 h, `incremental/*` sessions, the `semio-framework-repo-cli`, `process-lease-status`, `ui-tui-frame`, `repo-dashboard-repo-domain`, `rust-syntax` build dirs). Other agents may see one-time rebuilds or ICEs from truncated incremental caches (fix: delete that crate's `incremental/<crate>-*` directory).

# Follow-up: `show project` on generation 15 and `repo run`

## Root cause of "holds no sealed generation" (generation 15 had its assembly)
Generation 15's manifest had `assembly` (95,224,890 bytes), but three things still made the native project read fail:
1. `AssemblyReceipt.bytes`, `ProjectFrame.offset` and `ProjectFrame.length` in the generation schema were still capped at 67108864. The reader's manifest validation failed, `read_head` maps a corrupt manifest to `NoLocalGeneration`, and that is the misleading "holds no sealed generation" text (and the 6 s: decoding the 6.9 MB manifest, captures and store open in a debug build before failing). Raised the three caps to 134217728, regenerated the runtime subset.
2. The native producer left `{"env":"SEMIO_CARGO_LOCK_<digest>"}` tokens in the assembly project documents. Readers refuse them (`portable`, Corrupt) because the TypeScript publisher expands them to `{workspaceRoot}/Cargo.lock` plus the manifest of the lock contract. Added `assembly::expand_locks` and call it in the producer (`🦀️.rs`) right after `project_document`.
3. Project documents carry compact `{closureOf, tests}` inputs; the project-scoped read never saw the end row's `nativeClosures` table. `current_assembly::read` now keeps the last line (end row) while streaming for a project scope and appends it to the member row; `project_frame::render` splits it, reads `nativeClosures` and expands with `expand_closures`; added `projection::write_project_text`.

## Changed files in this follow-up (all under `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/`)
- `🕰️generations/🧬️schema/🔣️.json` (3 caps), `🕰️generations/🧬️schema/🗜️runtime/🔣️.json` (regenerated)
- `🏭️native-producer/assembly.rs` (`expand_locks`, 2 tests, cap test restored), `🏭️native-producer/🦀️.rs` (call)
- `🕰️generations/📖️documents/current_assembly.rs` (end row capture), `🔍️projection/🧩️assembly/🦀️.rs` (`Tail`, `closure_table`), `🔍️projection/🧩️assembly/project_frame.rs`, `🔍️projection/🦀️.rs` (`write_project_text`)

## Commands and exit codes
- `cargo build -j2 -p semio-framework-repo-cli --bin repo` : 0 (several earlier retries failed with exit 101/143 from other agents' edits, ICEs after the disk filled, truncated rlibs)
- `cargo test -j2 -p semio-framework-repo-graph-producer --lib assembl` : 0, 5 passed, including `assembles_a_checkout_larger_than_the_former_sixty_four_mebibyte_bound` and `lock_tokens_expand_to_the_lock_and_manifest_files_in_place`
- `cargo test -j2 -p semio-framework-repo-library-build-graph --lib` : 0, 16 passed
- `cargo test -j2 -p semio-framework-repo-graph-generation-reader --lib actual_checkout` : 0 (after the aggregate fix)
- `bun 🟦️.ts` via `repo tools exec --light bun --` in both `🗜️runtime` directories : 0
- `repo graph --graph-policy=fresh --language=en --file=...` : 0, "Sealed generation 16: 5415 projects ... 283161 ms" (an earlier attempt exited 1 with "custody store refused the publication: Unavailable", a lease held by another agent)
- `.cache/b/r/m/u/l/d/t/debug/repo show project @semio-tech/repo-cli-command-tree-rs --graph-policy=current --language=en` : 0 three times, JSON printed, `graph.native-current-project.*` phases, no `door.runtime`.

## Timing (honest)
`show project` is native but takes 1.4 to 2.4 s with the debug binary at machine load average 12 to 14: `generation-read` about 0.9 s (SHA-256 over the 95 MB assembly, unoptimised in a debug build), `implementation-capture` 0.2 to 1 s, registry capture about 0.2 s. The under-0.5 s target is NOT met and was not measurable without a release build; the whole-file hash is the remaining structural cost (the receipt has no hash of the project frame alone, so a project read still hashes everything).

## `repo run`
Not fixed. `repo run <project>:<target>` (also with `--graph-policy=current`) is not served from the sealed generation: `native-graph-requests.json` declares only `pinned-task-plan` for `run`, so it goes to the TypeScript door, which prints "Reading the project graph slice (expected 600 s)" and restarts its owner pass because paths change under the read (other agents edit the tree continuously; observed "1 path(s) changed under the read"). Starting within 1 s from a sealed generation needs a new native `current-task-plan` request kind (task plan from the sealed generation like `pinned-task-plan`), which is a separate feature, not the cause above. Dry run attempts timed out at 30 to 40 s (exit 124).

# Phase 4: per-frame digests, refusal semantics, and what is still open

## Per-project-frame digests (done, tested)
- Schema first: `ProjectFrame.sha256` and `AssemblyReceipt.end {offset,length,sha256}` in the generation schema; both runtime subsets regenerated with `bun 🟦️.ts`.
- Writers: Rust native producer (`🏭️native-producer/assembly.rs`) and the JS publisher (`🧩️assembly/💾️publication/🟨️.mjs`, `project-frames.mjs`); JS reader validation and `.d.mts` types.
- Reader: `Workspace::observe_owned_file_ranges` (ascending ranges, descriptor and pathname checks around the reads) and `GraphGenerationFiles::visit_ranges`; `current_assembly::read` for a project scope reads only its frame and the end row and verifies both digests. Whole-graph reads still hash the whole file. A generation without the digests is declined with the reason `frame-digest-absent`.
- Tests: `project-scope.rs` (digests, end row, absent digest), native-producer frame and end digest assertions, fixture `assembly-receipt-capacity` moved to the 128 MiB bound.
- `repo cargo --store=shared --configuration=prototype -- test -j2 -p semio-framework-repo-graph-generation-reader -p semio-framework-repo-graph-producer -p semio-framework-repo-library-build-graph --lib` : exit 0 (24 passed 1 ignored, 22 passed, 18 passed).
- `repo graph --graph-policy=fresh --language=en` : exit 0, generation 17 (5431 projects, 488 s).

## Release timing: NOT measured
Debug binary, load 12 to 16, generation 17: `show project` 1.6 to 2.4 s, native; `generation-read` 0.47 to 1.55 s. No optimized binary exists yet: `--configuration=release` does not select the Cargo profile (the native gate only sets `SEMIO_BUILD_MODE`, no `--profile`, and the workspace defines no `[profile.release]`), which is why the first "release" build printed `dev profile`. Decision from the coordinator: `--configuration` must select the profile, via the shared crate `semio-repo-build-profile`; not implemented here. Two `--release` builds failed for capacity (a parent grant of 2048 MiB against a 4096 MiB cold forecast; exit 3) and for my own compile slip (exit 101, fixed).

## Root cause of the capacity refusal (fixed)
A cold final link was forecast at the generic 4096 MiB final-link budget although `unitPeakClasses` records the `repo` binary at 1450 MiB. `recordedUnitPeakBytesV1` (`🎟️admission/🟦️.ts`) now bounds the cold forecast by the recorded peak. Vector test in `🧪️tests/🧊️cold-class/🟦️.ts` (8 pass). The growth-timeout refusal stays by design.

## The "Cancelled" decline
It was the 8 s query deadline, reported as `Cancelled`. Now reported as `DeadlineExceeded`. Native declines of `show project`, `show projects` and whole-graph stdout reads no longer fall back to TypeScript: they print the new bilingual `nativeRefused` message and exit 1. `Unsupported` declines name their exact reason (18 coded reasons in `Messages.unsupported`, en and de; store and implementation errors are named by their variant).
- Still falling back (no native reader yet): whole-graph reads written to a file (`--file`) from a stale generation, and `inputs` task reads for which the native read declines.
- The TS slice reader cannot be deleted: `run`, `affected` and other queries still read slices through it.

## Why a read waited up to 8 s: protocol finding
Readers take three queued shared leases (image, mapping, journal) through `QueueRegistration::try_publish_reader` and poll `try_grant` every 10 ms. `fairness::may_proceed` orders them behind every earlier exclusive ticket; the authored policy (`🧭️order/🔣️policy.json`) gives `native-fixed-image:` an unbounded writer preference (strict FIFO) and `native-storage-mapping:` a 4 s stand-aside / 1 s block cycle. A gc or seal writer that is queued or holding on the image therefore blocks every reader. Measured: with a `cache gc --dry-run` running, the `store` phase self time rose from 0.15 s to 0.77 s; the 8 s case coincided with a real `gc --reclaim` but was not reproduced. A `graph.custody.lease-wait` span (only when `SEMIO_REPO_PROFILE` is set) now exposes the wait.

## Pin-and-snapshot: NOT implemented
Generation retention already needs no lock (`retire` keeps the current and the last N generations and deletes only files past a grace period), so a generation-level pin would not remove the wait. The wait is on the storage leases that keep the image attached and its read charge held. Dropping them changes the storage lifecycle and the budget accounting, and the writers (gc, seal, resize) must then tolerate readers they cannot see. I stopped before changing that shared protocol and report the proposal in `fundamental-issues.md` for a decision.

## Phase 5: profile mapping, journal snapshot, release timing (2026-12-08)

### Profile mapping
`--configuration` now selects the cargo profile for compiling commands: `prototype` builds cargo's implicit dev profile, `release` builds `--profile release`; a conflicting `--release` or `--profile` (or two profiles) is refused in en and de (`profileConflict`). Contract: `Configuration.profiles` in the cargo request schema; code: `profiled()` in the request crate over `exact_profile_arguments` in `semio-repo-build-profile`; applied in the cargo command's `run` before the capacity hooks. Tests: 13 vectors (`profiles` in the request corpus) plus a message test; request crate 8 passed, profile crate 11 passed (a regression in the error order of `profile_arguments` was found by the TypeScript vector and fixed). Evidence: `repo cargo --configuration=release -- build ...` printed "Finished `release` profile [optimized]".

### Lease evidence (step 0)
The installed pre-split binary refused `show projects` in 0.36 s with the loud message "held by another process": a graph seal held `build-graph-state` exclusive and the fairness policy logged "Refusing to wait: native-fixed-image .cache/b/g (shared) unavailable for 15 s". The `lease-wait` span is now named by resource class (`graph.custody.lease-wait.image|mapping|journal`).

### Journal snapshot (readers take no journal lease)
Readers of a sealed generation no longer queue on the journal resource. `observe_append_only_lines` (workspace crate) reads exactly the bytes the open descriptor reported, cut after the last newline; `read_reservation_snapshot` projects the charge from that prefix; `recheck` replays only when the journal stamp changed and fails with `Changed` if the target allocation is no longer committed. Writers keep `JournalCustody::Held`. Prefix property: not "same answer from every prefix" (a later `retiring` line legitimately changes it) but "accept at snapshot and at recheck": proven with an independent phase-model oracle over 300 seeded journals and every complete-line prefix, a test cutting a journal at every byte (snapshot equals the complete-line prefix), and a growth-during-read test (an unrelated append keeps the snapshot at every step; a target `retiring` append fails closed). Store crate 17 passed, custody lib 5 passed.

### Attachment lease audit
Exclusive image or mapping is taken in TypeScript only to open an unmounted image, create or retire a child image, or apply mapping effects (fixed, cleanup, image, whole, mapping modules). gc and seal take none exclusively for content; their exclusive lease is the journal (content-mutation). No change was needed.

### Release timing, `show project @semio-tech/repo-cli-command-tree-rs --graph-policy=current --language=en`
Optimized binary `.cache/b/r/m/u/l/d/t/release/repo` (built through `repo cargo --configuration=release`, 25 m 52 s after one transient SIGBUS in rustc on the first attempt). Cold (first run after the build) 1.45 s; warm 0.26 to 0.49 s over eight runs (0.5 s target met, narrowly). Dominant spans warm: generation-read 178 ms, store 67 ms self, implementation-capture 75 ms. With a concurrent `repo cache gc --dry-run`: 0.66 to 3.07 s and no lease-wait span and no refusal (the cost is CPU and IO contention, not lease waits).

### Tests A and C (automated, custody crate)
`🧪️tests/🦀️.rs` module `journal_custody` builds a temp-dir directory-image fixture (anchor, receipt, graph charge, journal) and a seeded lease namespace (rusqlite as a dev dependency only). Test A: a reader in `JournalCustody::Snapshot` finishes in under 2 s while a writer holds the journal exclusively, a `Held` reader is `Cancelled` at its 1.5 s budget, and succeeds once the writer is released. A retired allocation refuses the snapshot reader. Test C: the acquisition order (read from the progress callback) is image, mapping, journal for `Held` and image, mapping for `Snapshot`, with ranks non-decreasing under the authored lock-order policy. Result: custody lib 8 passed, store lib 17 passed. Fixture gotchas found: lease paths must stay short (ticket path limit 256 UTF-16 units) and the charge must be corpus-sized (1 MiB is refused by the journal bounds).

### Not done
Test B (detach waits for readers) relies on the existing lease queue tests. The profile crate currently has one failing test (`the_selectors_follow_the_typescript_policy_for_every_request_and_workspace`) caused by another agent's in-flight edits to its schema, fixtures and TypeScript test; it passed (11 of 11) before those edits. The custody example still hits the cold-forecast refusal (owned by the examples agent).

## Phase 6: profile of the installed read and the capture memo (2026-12-08)
Installed generation f0356726 is a debug build (242 MB executable; earlier release-class generations were 29 to 36 MB), published by `repo-mcp:install` in the prototype configuration. `show project @semio-tech/repo-cli-command-tree-rs --graph-policy=current` answered in 1.1 to 3.5 s, `show projects` in 1.1 s, and `show project` with a concurrent `repo cache gc --dry-run` in 1.6 to 3.4 s with no refusal (load 8, a cargo build running).

Debug profile (`SEMIO_REPO_PROFILE=1`, 1640 ms total, no TypeScript fallback): aggregate-capture 118, registry-capture 260, implementation-capture 302, store 80 self, generation-read 871 (about 560 before the `graph-assembly` mark, 315 after), source-recheck 2.

Change: `RegistryAuthority::capture_remembered` keeps the validated identity and source digest of the registry under the stat fingerprint of the registry file (device, inode, size, mtime, ctime, mode, links) and the existing 2 s settle guard, in `registry-observations` next to the existing `source-observations` memo. An unchanged settled registry is neither read, decoded nor schema-validated again. Test: `a_settled_unchanged_registry_is_remembered_and_a_changed_one_is_read_again` (registry crate, 10 passed). New profile marks in the whole-graph reader: `graph-head`, `graph-inventories`, `graph-scope`, `graph-fragments`, `graph-render`.

Release build (`repo cargo --configuration=release -- build -p semio-framework-repo-cli --bin repo`, 37 m 41 s), spans of one warm run: aggregate-capture 9.9 ms, registry-capture 0.6 ms (was 260 ms debug), implementation-capture 55 ms, store 31 ms up to the lease acquisitions, 99 ms to the end of the run.

NOT measured: the generation-read span of the release build. The graph image `.cache/b/g` is currently not mounted (empty mount point, `fixed.dmg` rewritten 22:17) while a `repo graph --graph-policy fresh` seal started by another agent has run for 30 minutes, so both this binary and the installed one decline with `store-Unavailable` ("the graph store is held by another process") within 25 ms of the last lease. The 0.12 to 0.17 s wall times of that binary are those refusals, not answers.

## Phase 7: serving guard, serving copy and tree-change epoch (2026-12-08)

### Design flaw
A read of the sealed graph depends on the graph image being mounted. Maintenance (reclaim via `hdiutil compact`, regrow via detach/resize/attach, image-slack retirement) detaches the image, and any reader running then gets `store-Unavailable`. A read-only query therefore fails because of unrelated housekeeping. The same happens when the host's mount service is wedged.

### Fix 1: serving guard
Reclaim, regrow and the image-slack collector skip the graph partition (`ImageReclaimSkipReason` `serving-store`, `ImageSlack.servingProfiles = ["graph"]`, verdict reason `serving`). Reclaim of an already unmounted graph image is a no-op; a pending retirement is still allowed. Tests are in the image-slack reclaim test file (routine and recovery reclaim, collector, regrow, Writers registration). Custody tests (test B plus the TS fairness test) prove a detach cannot take the mapping while a reader runs, and a queued detach is neither overtaken by later readers nor starves them.

### Fix 2: mount-free serving copy
`ServingCopy` (`.cache/b/g/serving`, custody crate `serving.rs`) holds the files of the current sealed generation only: pointer, manifest, fragments, fact index, assembly, inventories (`seal::serving_files`). It is published at seal time as the last step (`Store::retain`), under the seal's own capacity grant, via staging directory, rename and a `current` pointer file; the previous copy is retained (KEPT=2) so a running reader never loses its files. Never refreshed on the read path. Bounded at 512 MiB (`maximum_bytes`) and registered as the Writer `graph-serving-copy` so the disk warden counts it, including the retained previous copy. `read_graph_generations` reads the mounted store and falls back to the copy only when the mount is `Unavailable` before the body runs; the result is reported as `GraphServed`. A failed publish emits the `servingFailed` message and never invalidates the seal. Unit tests: named files only, atomic replacement keeping two copies, cancelled/missing/escaping/oversized never current, symlinks refused, byte bound constant.

### Fix 3: capture cost
Registry capture is memoized under a stat fingerprint (0.6 ms warm, was 260 ms debug). The stat recheck of remembered sources runs on up to 4 threads (`parallel::unchanged`, 256-entry minimum, cancellation relays to all threads); tests cover a changed entry found on any thread and cancellation. The implementation capture (about 55 ms release) cannot be remembered without a change-notification source. Proposal: the replica daemon writes a tree-change epoch file; when the epoch is unchanged and the daemon is live, the implementation capture reuses its memoized digest, otherwise it falls back to the stat walk. The reader side waits on the schema from replica agent a6fbbc7faabed1612 (asked again).

### Test status of this phase
Registry crate 12 passed (parallel, remembered registry and memo tests included), producer 22 passed, generation reader 24 passed, custody serving unit tests 5 passed. Custody `journal_custody`, `original_image_and_mapping_resources` and the alias test fail because the storage contract lost `Allocation.namespace` (sibling agent abef22bc2bbf99072, being fixed in `reservation/🦀️.rs`); rerun after that. The CLI check builds.

### Epoch contract received (replica agent a6fbbc7faabed1612)
File `<checkout>/.cache/f/tree-epoch.json`, one JSON object replaced atomically: `{version:1, origin, pid, startMs, epoch, state:"running"|"stopped", wallMs}`. Schema and vectors live under `🤝️shared-worktree/🔁️replica/🏃️daemon/🔢️epoch/`; Rust helpers `semio_framework_replica_daemon::epoch::{path, read, trusted}`. The epoch is monotonic across restarts, rises once per daemon turn after the change is on disk, and `wallMs` is rewritten at least every 5 s (heartbeat). Trust rule: state running, pid alive with start time equal to `startMs`, and `now - wallMs <= 15000` ms and not in the future; otherwise walk. Reader rule: cache `(pid, startMs, epoch)` with the walk result and reuse it only when the record is still trusted and the triple is identical. Known gap: a write the watcher has not reported yet (tens of ms, up to the 2 s sweep) is not in the epoch, so the epoch is a "no change since" signal only. The daemon side is not in the live daemon until the next staged build. The reader side (implementation-capture reuse keyed by this triple, with `parallel::unchanged` as fallback) is the next step; not yet implemented.
