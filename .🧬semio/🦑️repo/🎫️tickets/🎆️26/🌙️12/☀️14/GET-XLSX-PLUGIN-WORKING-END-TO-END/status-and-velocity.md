# 🧭️ Status and Development Velocity Report (2026-12-14 18:50)

## Progress

| Area | State |
| --- | --- |
| TypeScript xlsx suites, io-matrix, oracles, tsc | Done, all green |
| Live pane journey (en, de, openpyxl oracle) | Done: 8/8 steps in both languages. Fixed the missing Source window. The add-worksheet stall did not reproduce. |
| Native xlsx Rust workspace | Done: editor_laws 59, Strict 29, Transitional 43, edit_rules 13, mounted_store 35, clipboard 50, base model 33 |
| Framework equality crate | Done: stale tests rewritten; exponential traversal made linear (records at depth 4 now take 164 turns instead of 94189); dependents green |
| Build admission starvation | Done: a growth timeout now holds the door and runs alone instead of a terminal refusal; forecasts are no longer written as measured peaks |
| Hub `editor_catalog` and `editor_catalog_stdio_office` | Running (Terminal tab, `-j 2`) |
| Live journey rerun on the post-fix code | Pending: needs the stdio and office wasm rebuild, about 80 min |
| Codex array-close patch (149 files) | Deferred: evaluate in isolation after the above |

## Expected finish

- Hub catalog tests: about 40–60 min of compile, then any fixes.
- Wasm rebuild, journey rerun and ticket close: about 2 h after that.
- Estimated total: about 3 h, if no new defects appear.

## Problems faced, and what was fixed

1. **`repo` CLI dead since 2026-12-11.** It imported a module that did not exist. Fix: created `🔩️native/🚮️unlink` with a fixture and tests.
2. **Disk down to 0.8 GB, then 1 GB, then 10 GB, three times.**
   - Stale snapshot stages (about 50 GB) were never collected. Fix: per-stage gc in `cache-gc`.
   - Agents' private cargo targets were 38 GB and 7 GB. Fix: deleted them once finished.
3. **Hub builds killed with SIGTERM four times, 15–21 min in.**
   - They ran under agent background shells that the harness reaps.
   - Fix: run long builds in the Terminal panel. This was already noted in memory, but agents did not follow it.
4. **Capacity broker starvation.**
   - A cold 5.9 GB forecast for the pdf crate (measured peak 1.6–3.5 GB) could never be admitted.
   - The refusal also persisted the forecast as a "peak".
   - Fixed in `🎟️admission` and `🦀️cargo-grant`.
5. **Agents bypassed the rustc ingress** with `CARGO_BUILD_RUSTC=rustc`, so builds skipped admission. That was intentional on their part, because admission waits were 10–15 min.
6. **Stale tests across crates.** The equality crate's lib tests did not compile. Also stale: a value-persistent retirement test, an xml fixture path, 3 xlsx editor tests, and the hub xlsx-dependency lock fixture.
7. **xlsx size budget overflow.** A 4240-byte quote against a 4096-byte body. Fixed by merging two mutually exclusive reply slots.
8. **Missing Source window** in the xlsx editor layout.

## Resource use

- **Host:** 10 CPUs and 16 GB RAM, the binding constraint. Load average is about 14, so the host is saturated, partly by other sessions' and the fleet's work.
- **Parallelism:** up to 4 agents ran at a time (Sonnet for execution, Haiku for audits).
- **Heavy jobs:** capped at 2 concurrent by the memory rule (a kernel panic on 2026-11-25).
- **Fleet:** the shared-work fleet was not usable for cargo (no sealed graph generation), so native tools were used, as allowed.
- **Idle time:** mostly waiting on single long compiles (stdio component 47 min, office 13–34 min, hub about 1400 units) and on capacity waits.

## Clean long-term velocity improvements

1. **Remote or fleet compile cache as the default.** A crate compiled once anywhere should never be compiled again. Seal the graph generation continuously, so `repo cargo` and fleet runs work without a manual `repo graph --graph-policy fresh`.
2. **One shared target store per configuration, with gc by budget.** Stop per-agent private `CARGO_TARGET_DIR`s. They duplicated tens of GB and caused all the disk crises.
3. **Admission that converges.** Store measured peaks only, treat forecasts as priors, and run oversized units alone (done today). Also add an explicit "build service" daemon: agents submit jobs and never spawn cargo, so nothing is reaped and nobody needs a bypass.
4. **Long jobs owned by a supervisor, not by agent shells.** `repo run` should detach jobs into the repo daemon and return a handle, with a log, progress and cancellation. This removes the SIGTERM class of failure entirely.
5. **Split the giant hub crates.** About 1400 units for one hub test target is too much. Per-plugin test crates, plus `cargo test -p` on only the affected plugin (`repo affected`), would make xlsx tests minutes instead of an hour.
6. **Wasm components per plugin.** Rebuilding the whole `stdio-office` component (13–34 min) for one xlsx change is the slowest loop. Per-plugin components or incremental linking would let the live journey rerun in minutes.
7. **Stale-test detection in CI-equivalent sweeps.** A nightly `repo test affected --since=last-green` on the archivist host would catch drifted tests (like the equality, persistent and xml ones) at the day of the API change, not weeks later.
8. **Disk and memory watchdog in the repo daemon.** Proactively gc caches and stages at a threshold, instead of agents discovering 1 GB free mid-build.
9. **Agent playbooks as skills.** A `repo` skill for "run a heavy Rust test" and "run a live journey" that encodes the Terminal-panel rule, the store, the admission path and cleanup. That would stop each agent re-learning the same pitfalls.
