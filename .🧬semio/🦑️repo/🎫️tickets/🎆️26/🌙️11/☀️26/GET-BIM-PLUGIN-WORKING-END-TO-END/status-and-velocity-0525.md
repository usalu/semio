# 📊️ Status and Velocity (2026-12-15 05:25 PST)

## Progress

| Area | State |
|---|---|
| Browser end to end (playground acceptance: house-viewer, house, office, demo-edited, all formats) | ✅ passed earlier on component `a3430619…`. The evidence folder was deleted at the first close, so it has to be re-recorded. |
| Native drop-panic regression (`surface_context`) | ✅ passes |
| `cargo test -p semio-s-artifact-bim-model` | ❌ not green yet. Compilation never fails on a code error, only on space: the cache image fills up (ENOSPC). |
| Playground restart for new evidence | ⏸️ stopped. Its release lane waits on the host-free gate. |

Run 4 (`repo cargo … test -p semio-s-artifact-bim-model`, debug info and incremental off) is compiling in warm lane `p2b7a7`. The rust image has only 253 MiB left, so it will most likely fail on space again.

## Problems faced and fixes

1. Peer compile breaks (11 retries, a different crate each time). They resolved themselves; the remaining failures are space only.
2. **ENOSPC in the 16 GiB rust image:**
   - The test closure needs a lane of about 29 GiB.
   - Run 1: full DWARF/line tables (ENOSPC after 1,412 crates).
   - Run 2: `debug=0`, incremental off (ENOSPC at `window-schedule`).
   - Run 3: trimmed dev-deps (ENOSPC at the window crates).
   - Run 4: freed the non-lane parts of the image (`b/p/prototype/build`, `components/runs`, `published`, `nx`, transpile stages, orphaned `z/*.rcgu.o`). Peer edits keep recompiling stdio crates, which eats the margin.
3. **Root cause in the manifest:** `semio-s-artifact-bim-model` `[dev-dependencies]` listed all ~250 BIM crates with `testkit`, although its tests import 4. **Fixed:** trimmed from 260 lines to 14.
4. **Host disk (228 GB):**
   - Freed: app caches, temp files older than a day, remote-execution blobs older than 2 days, and 4 stale `d/m/j` installs. Host free went from 25 to 32 GiB; it is now about 19 GiB again because the rust image grows on the host.
   - `repo cache gc` could not compact the dependencies image (lease held by the waiting playground; the "macOS only unmaps containers ≤32 GiB" probe failed). `cache cas gc --unreferenced` and `cache dedupe` freed 0 B.
5. **Deadlock:** the waiting playground held the dependencies-image lease, so gc could not compact the image that would have given the playground its room. Broken by stopping the playground.
6. **Orphaned rustc temps:** every ENOSPC leaves 2–3 GiB of `*.rcgu.o` in the lane's `z/`, and nothing collects them. Deleted by hand each time.
7. **Fleet:** `fleet run test-file` answers `worker-checkout-unavailable` for g1-m20 and for `any`, so the work fell back to native.

## Anticipation and ETA

- Run 4 will probably hit ENOSPC within minutes; 253 MiB is left.
- **Next step: grow the rust image.** The policy declares `minimumBytes` 24 GiB and `maximumBytes` 32 GiB, but this machine's image is 16 GiB. Growth needs host free space of at least `growHostFreeFloorBytes` (24 GiB) plus the growth itself, so about 41 GiB free on the host to reach 32 GiB. The host has about 19 GiB.
- That means reclaiming about 22 GiB on the host. The candidates are the dependencies image, which holds 7.4 GiB but takes 19 GiB on the host (recreate or compact it while idle), the `~/.cache/semio/cas` store (10 GiB), and `.🧬semio/🦑️repo/⚡️cache/implementation` (5 GiB). Each needs care because live processes hold them.
- **ETA:**
  - If the image can grow, about 2–3 h: the lane rebuild takes about 1.5 h at 10 jobs.
  - If it cannot, the crate cannot be tested on this machine until the host gets more disk or a fleet worker with a 30+ GiB image becomes ready.
  - Re-recording the browser evidence takes about 1–2 h after the tests, because the playground needs a release lane too.

## Resource use

- **CPU:** 10 cores. cargo grew to 10 job tokens, so compiling saturates the CPU.
- **Memory:** 16 GiB, with the broker at 3.5 GiB for compiler units. The memory gate is not the bottleneck now.
- **Disk:** this is the hard limit. Everything is serialized on a single 16 GiB rust image.
- **Agents:** none are running in parallel right now. The remaining work is one disk-bound build; parallel agents would compete for the same image and the same host disk and make it worse. Earlier phases did use Sonnet and Haiku agents for compile-break fixes and audits.

## Clean long-term improvements

1. **Size images from the policy, not from the host at birth.** This machine's rust image was born at 16 GiB, below the policy's 24 GiB minimum, and can never grow because the growth floor (24 GiB) exceeds what the host can spare. `repo doctor` should report "image below partition minimum" as a blocking finding, with the exact host bytes needed.
2. **Fail early when a crate closure doesn't fit.** The lane records its peak (29 GiB). The next run of the same crate set should refuse before compiling, saying this closure needs X GiB and the image can give Y, instead of burning 1–2 h to reach ENOSPC. The same refusal should show up in `repo cargo` and `test-rust` planning.
3. **Collect orphaned `z/*.rcgu.o` on every rustc exit and every ENOSPC.** The lane's tmp directory should be emptied by the wrapper when a compiler dies; it leaked 2–3 GiB per failure.
4. **Lint the dev-dependency fan-out:** a manifest lint that rejects dev-dependencies the crate's `#[cfg(test)]` code never imports (an import scan like the one done here). This bloated a 2-file test into a 250-crate testkit closure.
5. **Keep evicted lanes' work.** gc evicted a lane after ENOSPC and threw away 1,412 compiled crates. Finished units should be sealed into the shared unit cache before eviction, so the next lane starts warm.
6. **Pin the source while a long build runs.** Peer edits in the shared worktree kept invalidating stdio crates mid-build. `repo cargo --source=snapshot` (which `repo run` already supports) would make long test builds converge.
7. **Avoid lease deadlocks:** a process waiting for room must not hold the lease of the image whose compaction would create that room. The waiting playground should drop its dependencies-image lease while it waits.
8. **Fleet readiness:** `worker-checkout-unavailable` on every worker means remote offload of disk-heavy builds isn't usable. A worker with a large disk (g1-m04 Linux has 148 GB free) should be kept ready for jobs that are too big for a 16 GiB lane.

## Update 10:06: resource saturation

- CPU 72% idle, load 2.6 of 10 cores. Not saturated, and more parallel compiles won't fix that.
- Memory is the binding constraint: 15 of 16 GiB in use, 0.8 GiB of swap free. The holders are outside the build: Claude app 3.7 GiB, replica daemon 2 GiB, git fsmonitor 1.4 GiB, git status scans 2.5 GiB. The memory gate refuses or throttles compile units (admission tempfail after 120 s, then capacity exit 3, then refusal exit 2). The remedy is to run cargo with `--parallelism=4` and retry after capacity refusals.
- Disk: 31 GiB free on the host. The release build fits the 16 GiB rust image (about 5 GiB used).
- Blocker since 08:19: the installed `repo` binary is older than the checkout's tool registry, so every `repo cargo` call is refused. The reinstall failed three times on compile errors in replica crates that peer overwrites left behind; all three are fixed:
  - `replica/🔄️native` `build.rs` was missing `[build-dependencies]` for hash and serde_json;
  - `replay_previous` was missing from the book load module;
  - `write_checkpoint_kept` was missing from the state checkpoint module.
- Agents: one Haiku read-only audit is scanning the BIM, framework and stdio trees for other definitions lost the same way (HEAD vs. live), so the build doesn't discover them one failed compile at a time.
- Long-term:
  - (a) a pre-build check that diffs exported Rust items against the last green seal and flags removals that are still referenced;
  - (b) `repo` should keep the previous binary usable for `cargo` when only the tool registry moved, instead of a hard refusal;
  - (c) cap the memory of the git status scans and file monitors the app spawns.

## Update 12:08: resource saturation

- Local machine is now saturated:
  - CPU is 78% busy (38% user, 40% sys; the high sys share is memory compression and swap).
  - 14 of 16 GiB of RAM in use, with 0.67 GiB of swap free.
  - The BIM test build (attempt 1 since the 10:57 reinstall) runs at `--parallelism=4`. It has compiled 803 crates; the memory gate retried 10 of them.
- Fleet: **0 of 20 workers ready**. 8 are working on their own bootstrap stages (dependencies or workspace), 8 are silent with faults, 3 are offline and 1 is absent. Remote offload is not possible.
  - Faults seen:
    - concrete captured workspace path required (m02, m13);
    - unowned Cargo compiler flag (m07);
    - EACCES on a Cargo.toml (m10);
    - repo-cli compile error (m19).
  - Several workers are at critical memory pressure and their wardens are cancelling playground or browser runs.
- Agents: none are running now. Subagents run in the Claude app process on this machine, so they would add memory pressure on the build; the read-only audit is done.
- Machines with 32+ GiB of RAM, or a fleet worker ready for `cargo test` offload, would cut the wall-clock time most.
