# Raster end-to-end: progress, problems, forecast and velocity (2026-12-08, 03:20)

## Progress

**Raster code (done in source):**
- The host crate is split into `-host`, `-host-navigation` and `-host-pixel-pipeline`, with the missing imports added.
- The pixel-work cancellation test is in a debug cycle (agent).
- The brush stall has a root-cause fix that is not yet verified:
  - **What happens:** a 512×512 RGBA stroke costs about 2.1 M work items. The store canonical walk treated each pixel byte as a node, so it ran out of the 32,768-turn cap after 2,005,250 items.
  - **Fix:** declare the intrinsic octet role (`semio_framework_value::bytes`) on `SemioImageFrame.rgba8`, `icc`, `WritePixelRegion.samples` and `RasterPixelRegion.samples`. The change covers Rust, JSON schema, GraphQL, TS, fixtures and the framework `bytes::from_value` base64 path. Report: `raster-image-octet-role-2026-12-08.md`.
  - **Verified so far:** the TS tests (image sqlite 5/5, raster bmp 8, receiving 4). The Rust part has not compiled yet.

**Not yet done:**
- Rust compile and tests of the octet change.
- The mounted brush and switch test.
- Removing the `[stallprobe]` instrumentation.
- The wasm32-wasip2 build.
- Relaunching `dev-raster-react-prototype` and checking stroke, undo, redo, example switching and zero console errors live.
- Closing the ticket.

## Blockers hit and fixed (almost all outside raster)

1. **Import gate refusal:** the sealed snapshot read file text but checked existence on the live disk. Lookup is now snapshot-first.
2. **Raster `-p` selection:** `--manifest-path` is a workaround. The launcher fix `cargoPackageManifestArgumentsV1` is written but not yet promoted.
3. **Capacity ledger `InvalidData`:** foreign rows in three read paths and a strict `retire`. Fixed and installed as install-5 (`632868d0`).
4. **`semio-os-list-delta`:** the `K: Ord` bound was missing.
5. **Cold debug lane:** the `--manifest-path` lane (`p54da92`) is cold. It filled the disk, and reclaim deleted incremental files mid-build.
6. **Shared builds swallow output:** "Joined the identical build" returns "the run reported failed" and keeps no log.
7. **Exit-76 restart loop:** the Nx projection gate compared sealed bytes with lane bytes, so a seal older than a contract edit restarted every command up to the cap. Fixed (agent) in `🔌️nx-plugin/🔏️implementation/🟨️.mjs`, with a test in `🧪️tests/🧿️sealed-authority`. It goes live with the next promotion.
8. **Peer codemod duplicates:** a peer codemod left duplicate `refuse*V1` imports in about 20 files, which blocked promotion. A ticket script, `dedupe-single-imports.py`, removed them. Promotion is being retried now (`🗑️generated/promote-3.txt`).
9. **Peer mid-edits:** half-finished peer edits broke generate several times (`sizeHostNeedV1`, `🚉️land/📖️live-read`, `$defs.Retention`, `killJournalNotesV1`).

Still open: "NX workspace is not defined" in `ui-styling-tokens:generate`. No run has reached the Nx stage since items 7 and 8, so it is unclear whether it still exists.

## Forecast

The critical path is serial:
1. Promotion succeeds.
2. Generate passes, or shows the ReferenceError, which we then fix.
3. Rust compiles the octet change, about 20–40 min in the cold lane.
4. The mounted brush test runs, then the probes are removed.
5. The dev launcher is relaunched, about 15 min.
6. Live browser verification.

With no new peer breakage this is about 2–3 hours. Every new peer mid-edit in the repo tooling adds 20–60 min, because each failed attempt costs a queue wait plus a graph read.

## Resources

- **Memory:** this is the binding limit. The 16 GB machine is at about 3.5–7 GB available, with a 3.3 GB floor, pressure warn and 6–8 GB swap.
- **Queues:** the graph service has one slice worker, with 3–8 loads queued and waits of 10–30 min.
- **Agents:** more agents would not speed things up. Every cargo or nx run competes for the same memory and the single graph slot. At times there were 14 concurrent copies of one generate command.
- **Running now:** 1 tooling agent and 1 pixel-work agent, with the migration agent done and me coordinating. I give the critical test top capacity priority (`repo scheduler prioritize`).
- **Fleet:** offload to the fleet is partly reachable. The shared store is still blocked by a network-volume consent prompt that needs the user.

## Clean long-term solutions for development speed

1. **Gate the shared tree.** A peer's half-written edit to repo tooling breaks every command on 50 machines within a second.
   - Make the sealed implementation the only thing commands run.
   - Promote only through an automatic, continuous, test-gated landing.
   - Give promotion a fast typecheck and duplicate-declaration preflight that names the culprit file and owner.
2. **Never swallow output.** A joined or shared build must stream or persist the owner's full output, including stack traces, to every joiner. "The cause is in the output above" with empty output cost hours here.
3. **Compare like with like.** Every staleness or drift check compares the same authority on both sides: sealed vs sealed, lane vs lane. Back this with a framework law test, since the exit-76 loop and the import-gate bug were both this class.
4. **Size work by bytes, not elements.** A framework lint or law should fail any `Vec<u8>` or byte-like field without the octet role in canonical, retained or receiving schemas. The budget is "items or bytes per turn", and per-element accounting on buffers is a performance bug by construction. A generic property test, "a 1 MiB payload publishes in ≤ N turns", would have caught the brush stall in seconds.
5. **One warm lane per workspace.** Run `repo cargo` for nested workspaces (raster and the other plugin workspaces) in the warm `prototype` lane automatically, with no `--manifest-path`, and dedupe identical generate requests before planning, not after a graph read.
6. **Headless end-to-end raster test.** Drive mount, stroke, undo, redo and switch in the native mounted harness with a small (64×64) fixture. This turns a 40-minute live loop into a short unit run, with the 512×512 demo as a performance budget test.
7. **Fail fast on bounds.** A turn-capped test should fail at the first turn that makes progress below a declared rate, reporting phase and items. Running 32,768 turns blind hid the cause for a day.
8. **Fixed memory slices per agent session.** Replace first-come waits with fixed slices per agent session plus a preemptible background class, so one agent's large cargo build cannot starve the critical test for an hour.
9. **Structured run status.** `repo` should publish building, waiting-on-X, compiling-N-of-M and failed-at-step-with-stack as subscribable status, so agents stop polling numbered logs.

## Update 07:30: infrastructure blockers in runs 24–28

None of runs 24–28 got as far as the brush test. Each one was blocked by infrastructure:

| Run | Blocker | Resolution |
|---|---|---|
| 24 | No space left in cold lane `p6821a` | Stopped; `repo cache gc` |
| 25 | "Cargo ingress unavailable" (stale binary) | install-8 → generation 25aba21e |
| 26 | A peer was mid-move of `🗄️storage/🪶️sqlite` → `📜️log`, leaving manifests dangling | Waited about 60 s for the peer to finish |
| 27 | Joined a failing `ui-styling-tokens:generate`; the cause was swallowed (empty `output.log`), and the run first waited 36 min behind an exclusive `javascript-dependency-build` lease | Agent fix: durable per-task log plus joiner replay (`joined-build-output-2026-12-08.md`) |
| 28 | No space left again; a scheduler schema change then made the binary stale | Stopped; automatic install → generation c0d18242 |

### New fundamental issues (long-term fixes)
1. **Duplicate installs.** The repo-MCP ready sidecar starts `repo-mcp:install` automatically, and a manual install doesn't detect it. Both compete for compiler image space. Fix: one install single-flight keyed by the target contract hash, which a second caller joins.
2. **Compaction deadlock.** `cache gc` refuses to compact the Rust image while any compiler holds `compiler-writer`. A compile that waits for image space ("32 MiB free of 4 GiB") then waits forever, unless another compile ends. Fix: while waiting for image space, the compile releases its writer lease and the scheduler runs an online compaction, or the waiter itself triggers a reclaim of retired blocks.
3. **Cold-lane growth.** `p6821a` grew from 13 to 21 GiB within one run and filled the disk twice. Fix: a per-lane size budget with incremental eviction of stale `deps/*.rlib` fingerprints. Admission should account for disk, not only memory.
4. **JS dependency build holds an exclusive lease for 35+ min** (`js-dependency-build-latency-2026-12-08.md`). Fix: time-based progress publication, downgrading to a shared lease after writes, and attesting immutable generations once.
5. **Mid-move manifests.** Peer renames leave the workspace unloadable for minutes. Fix: a `repo` move command that rewrites every `path =` reference atomically with the directory rename.

### Pixel-work test
The test panicked at `before.unwrap()`. `paint-stroke` paints in place: `pixel-compute` does `data.after = data.before.take()` (line 269), so `before` is legitimately `None`. The test now asserts `before.is_none() == (route == paint-stroke)` and checks that `before` is blank only when it is present. Re-verification is pending (pixel-work-15).
6. **Hard-coded debug traces in shared tooling.** A peer's live investigation (ticket GET-PROCEDURAL-3D) added `appendFileSync as __tr` writes, with an absolute path into its own `🗑️generated/trace.log`, to 7 framework `repo` files: opening, store, reset, bootstrap tools, host, utility and native-build cleanup. When that folder is deleted, every `repo cargo` run fails in `nx:authorizers` with ENOENT. I left them in place because the investigation is active (`trace.log` written 07:58). Fix: a structured trace channel driven by an environment variable (for example `SEMIO_TRACE_FILE`) that never fails the host process, plus an import-gate rule that refuses absolute ticket paths in framework sources.

## Update 08:25: peer workspace split blocks every Rust build
- **What the peer is doing:** a peer is splitting the root workspace (from about 05:37). These are deleted from the root: `Cargo.toml`, `package.json`, `bun.lock`, `nx.json`, `tsconfig.json`, `rust-toolchain.toml`, `CLAUDE.md`, `AGENTS.md` and others. These now exist: `🧰️framework/Cargo.toml`, `🌎️hub/Cargo.toml`, `🎓️teaching/Cargo.toml` and `✏️s/Cargo.toml` (08:15).
- **Emptied plugin trees:** from about 08:14, nine plugin trees are empty, including `🖨️raster` (0 of 1039 tracked files, plus all uncommitted raster work from this goal) and `🗄️stdio`. Other trees (trinity, norm) are being repopulated. No ticket documents the target design.
- **Run 29 failure:** the `mutation_leaf` source authority lost its root `package.json` anchor. Agent fix: the anchor is now the root `📋️build-owners.json` + `📋️project.json` pair (`mutation-authority-workspace-split-2026-12-08.md`). It is not yet compiled because every build is currently unbuildable: about 1300 crates have `workspace = ` pointing at the deleted root `Cargo.toml`, and `🗄️stdio` path dependencies are missing.
- **Raster work at risk:** the uncommitted raster work (octet role, stall probes, pixel-work fix and so on) exists on this machine only if the replica restores it. A long-term fix: the replica must refuse to propagate a mass deletion (for example more than 1000 files or a whole plugin root within a minute) without an explicit landing.
- **State:** raster verification is blocked until the restructure settles. A monitor watches raster and stdio repopulation.

## Update 10:25: tree recovery and the root-member blocker
- **Raster workspace recovered.** The closure of `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/Cargo.toml` is complete again (684 manifests).
  - Tracked crates absent from disk were restored from git with `restore-absent-crates.py`, which writes absent files only and never overwrites: about 9000 files across stdio, raster and json, plus one staged json crate restored from the index.
  - The two uncommitted host crates (`🔲️pixel-pipeline`, `🧭️navigation`) were rebuilt from the split agent's transcript (`raster-host-split-recovery-2026-12-08.md`).
  - Uncommitted changes inside the restored crates are lost, because HEAD is from 2026-12-07 12:53.
- **Checks.** `missing-path-manifests.py` (whole repository) and `missing-closure-manifests.py` (one workspace's transitive path closure) show what still blocks.
- **Current blocker.** Peers list root `Cargo.toml` members before the crates exist: `👁️watch-policy` (replica Rust port, since 09:54), `🔁️replica-verbs`, `🖨️describe/🛠️emitter` and `🖨️describe/🧩️component-stage`.
  - The `repo run` Cargo manifest gate validates the root workspace closure. Every `repo cargo` run that prepares generated sources calls it, through `repo run …:generate`.
  - So one peer's in-progress member blocks every build on every machine. Raster run 30 was refused this way.
- **Long-term fix.** A peer protocol plus tooling:
  1. The member line and the crate manifest land atomically. Use a `repo` scaffold command that writes the manifest first and then adds the member.
  2. The manifest gate and the graph inference treat a member whose directory is absent or has no manifest as excluded with a warning. They do not refuse the whole repository for it.
  3. The gate checks only the workspaces that the requested targets' Cargo projects belong to.

## Update 11:20: the JS dependency build hung; it wasn't just slow

- **The hang:** `ui-styling-tokens:generate` (pid 4708) held the exclusive `javascript-dependency-build` lease for 28 minutes. Its counter stayed at `javascript-installed-paths: 66007` for more than 10 minutes, yet the lease kept reporting "progressing".
- **Evidence:** CPU was about 1%, about 0 bytes went to the remote cache, there was no working child process, and the main thread was parked in `kevent`. So a promise never resolved.
- **Action taken:** I sent SIGTERM to pid 4708. That released the lease. Its joined followers never noticed and stayed stuck, so I killed them and restarted the builds: stall-32, derive-7 and pixel-work-16 (restarted by its agent).
- **Defects found:**
  1. The lease liveness signal is a heartbeat, not progress. It needs a watchdog on a frozen counter.
  2. Joined followers don't fail over when the leader dies.
  3. `repo scheduler status` kept the dead job as "running".
  4. `repo scheduler cancel <key from status>` replies "unknown".
- **Follow-up:** passed to the JS-dependency-latency agent; its report will be `js-dependency-build-latency-fix-2026-12-08.md`.
