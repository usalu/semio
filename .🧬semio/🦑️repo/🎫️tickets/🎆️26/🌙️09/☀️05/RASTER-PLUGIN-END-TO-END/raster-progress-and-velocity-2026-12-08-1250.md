# 📊 Raster Plugin — Progress, Problems and Velocity (2026-12-08, 12:50)

Earlier snapshots are in [raster-progress-and-velocity-2026-12-08.md](raster-progress-and-velocity-2026-12-08.md).

## Progress

| Area | State |
|---|---|
| **Raster source closure** | Complete: 684 manifests. Recovered after the peer workspace split, with about 9k files restored from git HEAD by `restore-absent-crates.py`. |
| **Host crates** (`pixel-pipeline`, `navigation`) | Rebuilt by an agent. Not yet compiled. |
| **Brush stall** (octet accounting fix plus `[stallprobe]`) | Code is in place. Run 34 is compiling the raster workspace now, with no result yet. |
| **pixel-work cancellation test** | The fixture and the paint-in-place assertion are fixed. Run 18 is queued, after run 17 hit the tooling error `Custody(WouldBlock)`. |
| **MutationLeaf authority** (derive) | The anchor is changed to the root `📋️build-owners.json` plus `📋️project.json`. derive-10 is queued, after runs 5–9 all died in tooling. |
| **Package-manifest binding** | The code is written. The crate `semio-framework-repo-cargo-request` is queued; it is run 10, and the earlier runs targeted the wrong crate or were cancelled. |
| **JS dependency build** | Fixed and tested: time-based progress, a hang watchdog (10 min), linear provider fingerprints, attest-once of export scans, leader-readmission follow, and scheduler stale-job and cancel fixes. Not done: narrowing the exclusive lease (goal 3). Report: [js-dependency-build-latency-fix-2026-12-08.md](js-dependency-build-latency-fix-2026-12-08.md). |
| **Joined-build output** | Fixed: the TypeScript tests pass, and the Rust side is uncompiled. |
| **Capacity head-of-line blocking** | An agent is working on it: bounded backfill plus reservation reconciliation. |
| **Live browser verification** | Not started. It needs the tests above to pass first. |

## ETA

There is no reliable ETA yet: all four verifying runs are still waiting on build infrastructure. My estimate, assuming nothing else breaks, is about 1–2 hours to green raster tests, then about 30 minutes for browser verification and close-out. That assumes no further tooling failure. Today **every** run was killed by tooling at least once, never by raster code.

## Problems and fixes (today)

| # | Problem | Fix |
|---|---|---|
| 1 | Peer workspace split emptied the raster/stdio trees | Restored about 9k tracked files with no overwrite (`restore-absent-crates.py`) and fixed the closure scripts. |
| 2 | Manifest gate refused builds on a missing root member | Resolved when the peer created the crates. Documented. |
| 3 | MutationLeaf authority broke after the split | The derive anchor moved to the root pair (agent). |
| 4 | JS dependency build hung for 28 minutes; the lease still said "progressing" | Diagnosed: no child process, no I/O, parked in `kevent`. Killed the leader and the stuck followers. A watchdog and real-progress liveness are now implemented. |
| 5 | Followers of a killed or readmitted leader stuck or failed with no cause | Followers now follow the readmission. |
| 6 | 32-minute rebuild thrown away by a `StaleImplementation` restart | The completed generation is reused, and the export scan is attested once. |
| 7 | `repo scheduler status` showed dead jobs, and `cancel` rejected the key that status shows | Fixed. |
| 8 | Memory queue starved: the head wanted 3.6 GB, smaller jobs that fit were blocked, and reservations were 4 GB against 0.5 GB used | Manual: prioritized the jobs that fit and quit a 4.8 GB Activity Monitor. A fix is in progress (agent). |
| 9 | Rust image (30 GiB) full mid-compile | `repo cache gc --reclaim`: 22 GiB free inside. Host-side compaction still fails (macOS limit at 32 GiB containers). |
| 10 | Capacity-policy contract changed in the live tree, so builds refuse to start natively | An install is in progress (generation `4a69bd08…`). |
| 11 | Crates listed in the `🧰️framework` workspace still declare the root workspace | Ran their tests via the root. Flagged as a peer split inconsistency. |
| 12 | About 12,800 compiler warnings per raster build (mostly unused imports) | Open. |

## Anticipated

- The install replacing the binary may again restart queued runs as stale.
- First real compile of the rebuilt host crates and the octet migration may surface type errors.
- The record spec and `schemaHash` must be regenerated after the octet change (`SEMIO_RECORD_SPEC_WRITE=1`).
- The `👓️reading` dependency suite stays red until the peer finishes the workspace-to-caller migration.
- If the brush stall persists, the next suspect is the publication pump turn budget. The `[stallprobe]` output will show it.

## Resource use: honest assessment

- **CPU and memory are not saturated, and that is the infrastructure, not a lack of work.** Today's limits were the exclusive JS dependency lease (one holder machine-wide), the memory queue's head-of-line blocking, and a full Rust image. At 12:48: 3 running, 5 waiting, 1.3 GB spare.
- **Agents:** up to 5 Sonnet agents ran in parallel on independent tooling fixes. More parallel *build* agents would not help, because all builds serialize on the same generated-source step and memory queue. More agents editing tooling also *hurt*: each live edit to repo tool code makes running builds stale and restarts them.
- The shared work fleet (`semio-g1-server`) was reachable but did not take load. Test runs report "remote run was not used: fleet-observation-time".

## Clean long-term solutions for development speed

1. **Liveness means progress, not a heartbeat.** Every lease and scheduled job needs a progress counter plus a watchdog, and should fail with a diagnosis instead of hanging silently. This is partly done for the JS dependency build; generalize it to all leases.
2. **Leader death is a first-class event in single-flight.** Followers must take over or retry automatically, never wait forever or fail without a cause. The readmission part is done; generalize it to a crash of any kind.
3. **Separate tool code from the code under development.** Live edits to `repo` tooling should never invalidate in-flight builds of unrelated crates. Pin each command to its sealed implementation for its whole lifetime, and promote only between commands.
4. **Keep exclusive sections minimal.** Hold the JS dependency build exclusively only for writes. Verification runs under a shared lease, and immutable generations are attested once (done). Goal 3 is still open.
5. **Fair memory admission.** Allow bounded backfill, reconcile reservations to observed use, and evict idle "quiet" reservations. In progress.
6. **Size the Rust image to fit the platform.** Keep each image at or below the 32 GiB macOS unmap limit, split it per lane, and evict least-recently-used target lanes before a compile starts, not after ENOSPC.
7. **One authoritative workspace map.** Membership in a workspace and the `workspace =` pointer must be generated from a single schema, so splits cannot leave crates in two workspaces at once.
8. **Zero-warning builds.** About 12,800 warnings hide real errors in logs and waste I/O. Make warnings errors in CI, with an automated unused-import cleanup.
9. **Fast inner loop for plugins.** A per-plugin target (for example `repo test raster`) that builds only that plugin's workspace with cached framework artifacts from the fleet, so a single test doesn't wait on machine-wide generated sources.
10. **Make the fleet actually take load.** Fix `fleet-observation-time`, so compile and test units offload instead of queuing on one Mac mini.

## Live browser verification, 2026-12-09

Dev server: `repo ./📜️script.ts dev playground raster react prototype`, served by Vite at `http://127.0.0.1:61202/`.

- **Component build and activation:** 1076 units, 3366 s. The first launch died after activation with `Persistent state immutable binding changed`. A restart went past it; see `persistent-state-binding-changed-2026-12-09.md`.
- **Brush on the Backdrop pixel layer:** the stroke renders in Composite and Navigator. With no layer selected, the brush only shows "Select a pixel layer to edit".
- **Undo and redo:** both work, from the History panel and from the keyboard.
- **Example switch after an edit:** Demo, then Emblem Study, then Demo works with no stall. The edited document is replaced.
- **Console:** no errors.
- **Speed (open gap):** 7.2 s from pointerup to the composite updating, and the "Rendering image" status only appears after 6.7 s. There is no live preview while dragging. Undo and redo take several seconds. This is being worked on; see `raster-stroke-latency-2026-12-09.md`.

## Suites, 2026-12-09

- **Raster mounted-tests, unfiltered:** 15 of 15 pass.
- **Raster host lib suite (pixel-work):** 27 of 27 pass.
- **Brush-stall test:** passes in 5.31 s.
- **Image suite:** 14 test targets pass, including `fixture_honesty_law` against a pack produced by the independent Python codec.
- **Raster, jpg, pdf, wfc and lowpoly workspaces:** running.
