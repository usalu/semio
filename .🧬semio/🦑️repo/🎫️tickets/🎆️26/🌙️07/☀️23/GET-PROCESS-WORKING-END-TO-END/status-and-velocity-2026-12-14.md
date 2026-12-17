# Status and Velocity Report (2026-12-14, 16:56)

## Progress

| Area | State |
|---|---|
| Process3D workspace compile (`check --workspace --tests`) | GREEN |
| Source-admission splits: play crate plus 4 pre-emptive splits | done, compiling |
| Extension catalogs (metal, wood, robotic, concrete) and their descriptors | fixed and regenerated; gate reruns pending |
| Catalog-json oracle | real bug fixed (the tilt rules apply only where a capability has `toolTilt`) |
| Hub plus four extensions | rebuilt and republished several times; latest includes the setContributions fix |
| `history_archive_door` | 8/8 (archive-load stall fixed) |
| `process3d_tutorial`, `process3d_presence` | 7/7 and 20/20 |
| `process3d_interaction_behavior` | 39/40. The routed-pass root cause is fixed: a routed pass consumes the original stock. The fix is not compiled yet. |
| Editor unit tests | 25/25 (from an earlier run) |
| Browser e2e (Chrome serial, 42 scenarios) | blocked. Every scenario failed at boot on a `setContributions` refusal. Root cause is fixed and republished (below). Waiting for the dev server to restart onto the new wasm. |
| Firefox BiDi (O4) | not started (comes after Chrome) |
| Native gates: bridge, hub, freshness, TS typecheck | queued behind the extension chain |
| Rust tests for contribution units, cad/sourcing check | queued (drivers paused) |

## Expected finish
Critical path: dev server restart (queued for 4 GB) → machines-all → the full 42-scenario serial run (about 2–3 h at roughly 3–5 min per scenario) → fixing failing scenarios → Firefox BiDi (about 1 h). Native gates run in the gaps. Realistic estimate: late tonight, about 23:00–01:00, if no new product-level failures show up. Every new failing scenario adds about 30–60 min.

## Problems faced and fixed (root causes)
Most of the day went into infrastructure, not the process plugin:

1. **Dependency image detached.** The doctor compared symlinked paths. Fixed, and 326 links were repointed.
2. **Image ancestry and receipts after the storage relocation.** Re-receipted; a doctor rebind repair was added.
3. **Warden SIGTERMs unadmitted cargo.** All builds now go through `repo cargo` / `repo capacity run`.
4. **macOS memory sampler undercounted reclaimable memory.** Now uses `kern.memorystatus_level`.
5. **Repo install failed on sealed drift and `node_modules` paths.** Both fixed.
6. **Contribution cap of 512 KiB silently dropped robotic.** Replaced by per-extension delivery units.
7. **Source admission refused the editor crate (266 KB > 256 KB).** Fixed with the play-crate split plus 4 pre-emptive splits.
8. **Rust cache image full, repeatedly.** gc reporting fixed; grow blocked by nested images and the uploader (fixed); grow target ignored the measured need (fixed: one shared `need_target`); manual grow to 40 GiB.
9. **Stale native storage journal** (`namespace-created` events removed from the schema). Doctor probe plus repair; the stale healer path was fixed.
10. **Repo install cached a truncated binary after ENOSPC** (rustc exited 0 with only a warning). The unit cache now treats out-of-space output as failure.
11. **Persistent-state binding stored absolute paths, which broke on relocation.** Paths are now relative, and remount-unstable device checks were dropped.
12. **`repo cargo` grant was a flat 2048 MiB**, so a 2.8 GB unit starved forever. The grant is now sized from peak hints over the dependency closure.
13. **Warden hard-level gc evicted in-use lanes** inside the image, which frees no host bytes. A busy guard was added, and host scope now counts only host-resident areas.
14. **setContributions refused in the browser.**
    - Cause: `setContributions` was declared twice; the second declaration dropped `unit`/`unitCount`.
    - Pack refusals now name their variant.
    - The dev server serves the wasm copied at boot, so it needs a restart after a republish.
15. **Product fixes:** catalog float literals, units, step grid and rules; DSL shape parser; archive-load stall; camera FOV default; routed-pass input; descriptor recipes in camelCase.

## Anticipated
- More scenario failures once the browser boots for real; this is the first time the whole stack gets this far.
- The 40 GiB rust image exceeds the 32 GiB macOS unmap limit, so idle compaction can't return host blocks. The host sits near the hard watermark (18 GiB free). A doctor probe and repair are being added; the image will be recreated at the cap when idle.
- `repo cache gc` exits 1 (`cargo/home/.semio-ready` missing). An agent is fixing it.

## Resource use: honest assessment
Not saturated. The binding constraint is a 16 GB / 228 GB host:
- **Memory:** a 3.3 GB floor plus about 3–8 GB held outside the managed budget (Claude app, git fsmonitor, warden gc) leaves room for roughly one 4 GB grant and one 2–3 GB cargo at a time. Agents (up to 6 Sonnet in parallel) spend most of their time waiting in the capacity queue. I have had to serialize by hand, using SIGSTOP on drivers so the critical path gets memory, which leaves CPU often below 50%.
- **Disk:** the 40 GiB rust image plus about 17 GiB of other images on a host with about 60 GiB free for semio. Each distinct crate set builds its own 7–20 GiB lane, so concurrent lanes overflow it.
- **Fleet:** the shared-work fleet was not usable for offload today (one install waited on another machine's upload). Everything ran locally.
- **Agents:** Sonnet agents did the root-cause fixes, about 15 over the day. Few Haiku audits were used, because the bottleneck was machine capacity, not reasoning throughput.

## Long-term speed-ups for future agents (clean solutions)
1. **Build offload by default.** Route `repo cargo` and native builds to fleet workers whenever the local host is below a capacity threshold. This 16 GB machine is the wrong place for 5 concurrent Rust lanes. Make the offload transparent and cancellable, with progress.
2. **One shared lane per workspace.** Different crate selections of the same workspace currently create separate 7–20 GiB lanes. Share target units across selections, so that a per-`-p` lane holds only its final artifacts.
3. **A critical-path priority class in the capacity queue.** Let an agent mark one job, such as the dev server, as interactive, so it preempts batch gates. Today it waited 40+ min behind batch work, and the only remedy was a manual SIGSTOP.
4. **Release grants while idle.** A dev server that only serves should release its 4 GB build grant after the build, and reacquire it on rebuild.
5. **Dev server hot-swaps published modules.** After a republish, serve the new wasm without a restart; today it serves the boot-time copy, which caused a long misdiagnosis.
6. **Image sizing as one policy.** Grow target, host watermark, the macOS unmap cap (32 GiB) and lane eviction should all derive from one model, and image-internal free space should count as available.
7. **Fail loudly, never cache partial output.** Any exit 0 with ENOSPC in its output is a failure (now done for the unit cache). Apply this to every cache writer.
8. **Diagnosable refusals everywhere.** The refusal names the variant and the expected versus actual value, as done for command-pack. Generic "refusal" strings cost hours.
9. **Relocation-safe persisted state.** No absolute paths or device numbers in any receipt or binding (done for journal and persistent state). Add a lint or test that forbids absolute paths in persisted receipts.
10. **A single "e2e up" command.** `repo e2e process` should republish, (re)start the dev server, check served hashes and run the scenarios, reporting the result. That would replace about 10 ticket scripts that every agent rewrites.
11. **Source-size headroom alarms.** Raise CI warnings at 85% of the crate source limit, so splits happen before the limit blocks the dev server.
12. **A smaller compile-memory footprint.** Split derive-heavy record crates such as `document_records` (2.8 GB rustc) and huge test binaries such as `interaction_behavior` (7 GB estimate), so units fit common grants.

## Update 17:55 — half-applied tree, rust image rebuilt
- **Symptom:** the dev server and every repo test failed with "Export … not found" (`cargoSelectionPeakHintV1`, `rootDevPlaygroundPreparedChildV1`, `imageGrowCapBytesV1`).
- **Root cause:** `repo replica status` reported "APPLY BLOCKED: only 16.4 GiB free … 273175 incoming files wait". Edits to existing files arrived while queued files did not, which left the tree half-applied.
- **Fix:** rebuilt the rust image with `recreate-rust-image.sh`. It is now a 32 GiB filesystem; 8 GiB is on the host and 5.5 GiB is used. The host went from 17 to 50 GiB free, `repo doctor --only=storage` reports healthy, and the replica apply is draining.
- **hdiutil facts learned:**
  - `create` preallocates and caps growth at about 17.6 GiB;
  - `resize` stays sparse;
  - the limit grows by about 1.4× per step, so grow in steps.
- **Temporary restorations:** I restored HEAD's `rootDevPlaygroundPreparedChildV1` and `preparedPlaygroundChildArgumentsV1` and added `cargoSelectionPeakHintV1` (max of the hint and the measured peak). The replica will reconcile all three with fleet state.

## Update 18:35: replica convergence clobbers unpublished work
- **Situation:** the fleet server retired this machine's origin g1-m13 ("stale-base-write"), so none of today's local edits were published.
- **Since the 17:05 handover:** a new replica daemon applies the fleet backlog of about 256k events at about 700/min. Every file both sides changed resolves fleet-wins, and our bytes go to `.cache/f/lost`: 210 buckets since 17:00. Among them are the process3d editor's `setContributions` unit args and the kernel's `appCommandTakesUnitRun`.
- **State choice flip at 16:21:** a single exec-probe hang wrote `state-choice/3f08bbea.json` (choice "default"). That moved all machine state to the empty `~/Library/Caches/semio/state/3f08bbea`. Stopgap: marker removed and `SEMIO_CACHE_PLACEMENT=checkout` pinned in the ticket scripts. An agent is fixing the root cause (provisioned = images exist).
- **Re-port:** an agent runs a lost-bucket three-way re-port (base HEAD, ours lost, theirs current) and resolves conflicts by hand, process paths first.
- **Dev server:** now reaches the playground `generated` stage. It's blocked by the clobbered `appCommandTakesUnitRun` until the re-port lands.

## Update 21:45: waiting on fleet convergence
- **Rust image:** rebuilt three more times to match the publication and silence checks. The final recipe: seeded (`.fseventsd/no_log`), `-layout GPTSPUD` at 2 GiB, stepwise growth to 32 GiB before the copy. The file is fs + 40960 and holds 7 GiB on the host; 49 GiB is free.
- **Re-port loop:** merged about 33 clobbered local edits, among them `setContributions` unit args, `appCommandTakesUnitRun`, the lane `laneOwnsImageV1` guard and `playground-request`. Where the fleet already carried the intent, it kept the fleet version. It now runs every 10 minutes until 23:40.
- **Dev server:** each attempt gets further. The remaining failures are fleet half-applies:
  - **Bridged by hand:** missing `wfc` workspace deps (later superseded), the operation-wire dependency, and the `widened_demand` trait method.
  - **Waiting on the queue:** `prelaunch` crate, `🧗️ladder`, `formatHostWardenHoldersV1`, the admission protocol digest.
- **Memory:** the replica daemon holds about 2.2 to 2.6 GB. A stuck 18-hour git (865 MB) was killed, and the dev grant lowered to 2560 MB.
- **Replica queue:** 116k incoming. The rate varies between 200 and 1400 per minute.
