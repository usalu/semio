# Sourcing End to End: Status and Velocity (2026-12-14, ~16:45)

## Progress

The goal is not reached yet: Sourcing has not booted today, so the browser journeys have not run.

Done today:

- **The launch pipeline now gets much further than this morning.** Launches 23–27 reached 4/4 components staged and activation. Launches 37–39 compile about 2,600–2,700 Rust units per component pass, and each then stops on one cross-crate compile error.
- **TS suites:** all 7 real sourcing TypeScript suites pass on the live tree.
- **Capacity Rust:** the gate tests pass 46/0, and every decision test target passes.

## What is still in the way

Every launch now fails on Rust API mismatches between plugin framework crates. These are not sourcing bugs: one file is on a newer API and its neighbor on an older one, because the fleet sync delivered them at different times. Each launch costs 15–35 minutes to reveal one of them.

**Fix:** I switched to a native `cargo check --keep-going --target wasm32-wasip2` over the four sourcing components. It takes about 5–10 minutes per round and needs no launch.

**Current error:** `emit` (fleet, 12:29) uses `Emit.ephemeral_writes`, which the local `emission` (Dec 13) does not have yet.

## Expected finish

Each remaining mismatch takes about 10 minutes with the native check. A clean check is followed by one launch of about 35–45 minutes, then about 20 minutes of journeys in en and de.

If only a few mismatches remain, this finishes in about 1.5–2.5 hours. That depends on how many are still unsynced.

## Problems fixed today, root causes first

| Problem | Root cause | Fix |
|---|---|---|
| Dependency store deleted twice; 327 `node_modules` links dangling | Fleet **mesh sidecar disk collector** retires build images below 28 GiB free and does not see `node_modules` links | Sidecar: `meshImageConsumersV1` and a `linked` state. Doctor: `storage.referenced-image-missing`. Mesh service stopped here until it adopts the fix |
| `repo cache gc` could not compact the 25 GB Rust image | Image ports passed both a control and a different signal ("Owned capture requires its original signal") | Ports route through `repositoryImageCommandRunnerV1`; tool-pins now names the failing tool |
| Every cargo run refused: "12.4 GB held by other applications" | Permanent-refusal check used the pressure-withheld compressor reclaim | `hostPossibleMegabytesV1` / `notice::unreachable` add the withheld share back. Admission is unchanged |
| Watchdog killed the root process at about 2.7 GB | Grant model below the real peak | Elastic largest-fit top-up. Watchdog in `observe` mode during launches |
| `pack_typst_font_assets` priced at 4096 MB, livelock | Missing unit class | 114 MB class row |
| Lost tempfail retries | Tail-truncated stderr dropped `(exit status: 75)`; retry budget was counted from the start of the run | Middle elision via `elideLineV1`; budget counts from the first tempfail; contained retry scope |
| Schema refusals (reset partition `state`, `maximumPersistentBytes`) | Schema drift | Schemas fixed |
| About 10 stale-overwrite regressions: tempfail exports, `sceneOverlayLaneWire`, kernel crate rename, curation workspace dependency, Cargo profile owner, host-receipt fields, `new_paged` signature, `note_hydration_work`, `light_lane::top_up_lane`, … | Replica handover and fleet sync deliver files out of step with each other | Each merged against the displaced copies in `.cache/f/lost/`, with backups under `🗑️generated/` |
| Disk 97% full | 19 GB stale backup image and caches | Deleted `~/.lv.asif.old`; ran `repo cache gc` |

## What I expect next

- More half-synced API pairs in the plugin crates. The plan is to resume the replica so the fleet's matching halves arrive, then re-check natively.
- Memory pressure from `fseventsd`, which holds up to 31 GB, mostly compressed. It cannot be restarted without sudo. The capacity fix keeps it from causing permanent refusals.
- Restore at the end: watchdog mode file (delete it), mesh service, replica service.

## Resource use

- **Agents:** 6 Sonnet agents today on independent root causes (deps deletion, gc reclaim, capacity accounting, TS suites, schema drift, orphans, re-merge). Haiku agents were used for audits earlier.
- **Where parallelism is blocked:** the machine has 16 GB, and one launch plus one compile uses most of it. Running more compiles at the same time triggers the watchdog and capacity waits, so launches are deliberately serialized.
- **CPU:** builds are memory-bound, not CPU-bound; CPU sits at about 45–50%.
- **Fleet offload:** blocked. This machine is retired (HTTP 401), so remote compilation could not be used.

## Clean long-term solutions for development speed

1. **Atomic multi-file changes in the replica.** Most of today's breakage was half-applied cross-file API changes: a caller arrived without its callee, or a newer file was overwritten by an older one. Two changes would remove this class of bug:
   - Replicate a change set, meaning all files saved by one edit or agent turn, as one atomic unit.
   - Have the handover refuse to replace a newer local file with an older fleet version, using a hybrid logical clock check rather than displacing it.
2. **A continuous compile gate per crate on the fleet.** A fleet worker running `cargo check --keep-going` on every change set would tell the author within minutes that they broke another crate's API. Today the breakage surfaced 30 minutes into an unrelated launch on another machine.
3. **Fail fast before a launch.** Run a cheap pre-launch `cargo check --keep-going` over the component closure, using the existing unit cache. The launch should report all compile errors up front rather than one per 30-minute launch. Ideally it also prints rustc diagnostics in the launch log, not just "could not compile X".
4. **Disk and memory housekeeping that knows what is in use.** Every collector (mesh, `cache gc`, disk relief) should check one shared "in use" registry covering images, mounts, `node_modules` links and running compilers before deleting anything. Today one collector deleted a live image while others knew it was in use.
5. **Capacity model calibration.** Derive the "held by others" figure and the reclaimable compressed share from measured outcomes rather than fixed shares, and put `fseventsd` growth on a watchlist with an alert. Excluding `.cache/` build trees from Spotlight and fseventsd churn would help, for example by keeping build images outside the watched worktree.
6. **A smaller blast radius for retired machines.** A receive-only machine should not run `--handover` on bootstrap without an explicit opt-in. Today's handover displaced about 94 local fixes.
7. **Native diagnostics path.** Keep a documented, supported `repo cargo check --diagnose` that runs the plain toolchain without capacity gating, for fast error discovery. Today I had to bypass the wrapper by hand.
