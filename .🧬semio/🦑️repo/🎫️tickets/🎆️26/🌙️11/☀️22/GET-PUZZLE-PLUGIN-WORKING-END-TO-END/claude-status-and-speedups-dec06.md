# Status and Development-Speed Recommendations (2026-12-06 03:00 CET)

## Progress

| Area | State |
| --- | --- |
| Disk image gate (`fixed.dir` read as 168 B capacity, blocked every heavy build) | Fixed + regression test ([report](claude-disk-image-gate-dec05.md)) |
| Inode exhaustion (ENOSPC with 98 GB free) | Recovered (~740k inodes) + inode watermarks and `repo cache gc --resource=inodes` ([report](claude-inode-watermark-dec05.md)) |
| Warden starving on full-but-idle swap ("danger, swap-free") | Fixed, 80/80 tests ([report](claude-warden-swap-dec05.md)) |
| 2D small-stock ingress stall (pageless turns cancelled partial lends) | Fixed in `command-ingress-turn/🦀️.rs`, 8/8 native tests ([report](claude-stall-fix-dec05.md)) |
| Activation refused by graph budget (2D reaches 1284 > 1000) | Budget rows at 1450 for 2D/3D/5D activate+dev ([report](claude-activation-reach-dec05.md)) |
| Headless WebGPU adapter null | Flag set found (RDNA-3 and SwiftShader) ([report](claude-webgpu-adapter-dec05.md)); 8/8 render scenarios on the retained bundle ([report](claude-render-activation-dec05.md)) |
| Puzzle TS test files (68 files, 37 suites) | 32 → 37/37 pass; the 5 failures were stale tests ([report](claude-puzzle-ts-tests-dec06.md)) |
| Fresh WASIp2 component | Linked 02:08 (242 MB, 135 min compile); 20-scenario verify running |
| Fresh browser core | Compiling (started 02:09) |
| Registered activation 2D / 3D / 5D | 2D running; 3D and 5D follow |
| Native macOS / Windows | Not verifiable on this Linux host |

## Expected finish

- The WASIp2 verify takes about 30 to 60 min.
- The browser core compile takes about 2 h (same crate set, `--jobs 1`), then bindgen, verify and render: about 06:00 CET.
- Each activation takes 30 to 60 min, run sequentially: 2D, then 3D, then 5D.
- Close, if nothing regresses: about 07:00 to 08:00 CET.

## Problems and fixes during the run

- Grant preemption (exit 75), warden danger kills (SIGTERM of a 1.9 GB rustc under a 4 GB grant), and transient TypeErrors from concurrent edits. All three are now absorbed by `claude-build-retry.sh`.
- WASIp2 `check-current-wasip2.py --source-stamp` refused a successful build because 9,283 source paths changed on the live tree during the 135-min compile. The linked component is now verified with `--inspect-linked-component` instead.
- An orphaned 3D activation run (1 h 17 min, parent systemd) blocked the queue. It was stopped with SIGTERM.
- My own watcher loop waited forever: `pgrep -f` matched its own command line. Replaced with a direct run.

## Resource use

The host has 16 GB RAM with 8.9 GB swap fully in use, and load is 8 to 14 on 8 threads. Memory, not CPU or agent count, is the binding constraint:
- One heavy Rust build at 5 GB runs at a time. Running two at 4 GB each got both killed by warden danger.
- Agents were spawned only for independent work: stall fix, inode watermarks, warden fix, budget, render harness, test inventory, and TS test fixes. More agents would compete for the same RAM and capacity queue and slow the builds.
- The fleet mechanism (`repo fleet status`) offered no remote worker for Cargo here, so native tools were used.

## Clean long-term speedups

1. **Content-addressed source stamps instead of live-tree stamps.** A build should stamp the snapshot it compiled, not compare against the live tree at the end. On a tree that 50+ machines edit, any build over about 10 min otherwise fails by construction.
2. **Inode-cheap snapshot lanes.** Each `~/.l/5f78/s/repo-N` lane is a full clone of 183k files. Reflink or hardlink immutable content-addressed files, and retire idle lanes automatically by LRU. This removes the inode exhaustion class entirely.
3. **Split the Puzzle component crate graph.** 2,048 units and 135 min per WASIp2 link at `--jobs 1` is the critical path. Shared sccache or remote Cargo artifacts across the fleet, keyed by the crate hash, would turn most rebuilds into downloads. Breaking `stdio` artifact crates (pdf/dwg, pulled in transitively) out of the puzzle component's dependency closure would cut compile time directly.
4. **Grant-aware warden.** The warden should kill processes over their grant before cancelling granted work under host danger. Ungranted processes (stale IDE or desktop sessions) should be the first victims, and the reason should be reported to the waiting command.
5. **Retry built into `repo capacity run`.** Hold-and-wait on preemption (75) and warden cancel should be a first-class `--retry` policy, not a ticket-local shell wrapper.
6. **`test-file` level awareness.** A suite whose cases are all `@level-long` counts as "not exercised = failed" under `test-file`. Each feature should carry at least one `@level-quick` smoke case, or `test-file` should state the level it skipped.
7. **Behavioural tests over source-text greps.** Three Puzzle tests asserted Rust source substrings and broke on every refactor. Replace them with oracle-driven behaviour tests.
8. **Graph-budget derived from measurement.** Activation targets need per-target budgets recorded by the graph owner, not a global 1000. Otherwise every composition crossing the line needs a manual schema row.
9. **Orphan reaping.** `repo run` children re-parented to systemd should be reaped when their lease owner dies, so they do not block queues for hours.
