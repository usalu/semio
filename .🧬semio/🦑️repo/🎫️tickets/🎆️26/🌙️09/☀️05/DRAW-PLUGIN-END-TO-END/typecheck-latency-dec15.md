# Typecheck latency (2026-12-15)

Goal: `repo typecheck --local <one file>` advertises seconds; it took 2041.88 s for one test file with no importers (run `.cache/f/runs/20261215T184415777Z-94388-3dqrea`).

## Phase timeline of that run (seconds since the script started)

| Phase | From | To | Seconds | Share |
|---|---|---|---|---|
| Source snapshot capture (before the script) | | | 14.7 | 1 % |
| Import index (1 file) and plan | 0 | 1 | 1 | 0 % |
| Compiler capacity wait (`exec`, 2056 MB, admitted with 1699) | 1 | 39 | 38 | 2 % |
| Program listing compile and generated-output staleness scan | 39 | 56 | 17 | 1 % |
| Owner 1: `framework-actor-rs:typegen` (`repo run`) | 57 | 418 | 361 | 18 % |
| Owner 2: `framework-os-shell-rs:typegen` | 426 | 1254 | 828 | 41 % |
| Owner 3: `framework-rs:generate` | 1262 | 1789 | 527 | 26 % |
| Owner 4: `ui-contract-rs:generate` | 1794 | 2034 | 240 | 12 % |
| Final compile that answered the question | 2034 | 2042 | 8 | 0.4 % |

97 % of the time is the four sequential nested `repo run <owner>` calls that the staleness pass starts before the compiler is allowed to answer. Each of them pays, again: a source snapshot capture (9 to 15 s), a capacity wait to grow the reservation (6 to 79 s), a full project graph slice read (144 to 235 s, "0 memoized": the tree digest differs from run to run, so nothing is reused), an Nx project graph (about 90 s) and then the generator itself (5 s to 8 min, a cold cargo build for owner 2). The compile that answers the question takes 8 s.

The 8-file run (`20261215T172235645Z-2852-6jvohd`, 4877 s) and the 38 min run of Dec 14 (`typecheck-dec14.md`) have the same shape: 4 generated outputs "older than their inputs", owners asked one after the other. The repeat on the same file at 19:21 (`.cache/f/runs/20261215T192130365Z-78395-5v0q06`, stopped by me after 1182 s with owner 1 done and 3 to go) asked the same four owners again: the receipt of an asked owner holds the newest input mtime, and the inputs are the whole cargo path-dependency closure of each generator (1299 to 12661 files, e.g. `ui-contract-rs:generate`: 1450 files). Other agents edit that closure continuously (`retained-clone/**/*.rs` moved at 19:23 and 19:24), and the replica daemon touches mtimes. So a generator is "stale" again within minutes, for a file that does not even import most of them.

Other causes from the brief, checked and not dominant: the project graph is not read by the compile itself (the graph reads are inside the owner runs); generated inputs are already limited to the outputs the compiler lists for the program of the file (not the workspace); the tsc program is built over the file and its imports only (`files` of the generated configuration), incremental state is reused (warm compile 8 to 17 s on a loaded host); capture is 8 to 15 s.

## Root cause

`runTypecheckV1` and the native local host asked every stale generator owner before the first compile, whether or not the check had anything wrong. Staleness (an mtime comparison against a closure of thousands of files that others edit all day) is almost always true on this shared tree, and asking one owner costs a full `repo run` (snapshot, graph slice, Nx graph, generator), serially. A passing check read nothing from the owners; the land gate runs the same compile with no owner production at all.

Second, smaller cause: the compiler capacity class `gate-typecheck:<project>` mixed cold program builds (peak 3.3 to 6.5 GB) with warm incremental runs (peak 0.8 to 1.1 GB, measured in `host-capacity/estimates.json`). The class is sized by its peak, so warm checks asked for the cold peak (a one-file check asked 6554 MB on a 16 GB host and waited for minutes).

## Fix

1. Evidence first (`🔬️typecheck/🟦️.ts`, `🔬️typecheck/🏃️local/🟦️.ts`): the check compiles against the generated outputs that are present. Stale owners are refreshed only when the check has an error that fails the call (an error in a named file or importer; any with `--all-errors`), then the compile is repeated once, as before. Missing generated inputs (TS2307) and owners of outputs a failing file imports keep their existing evidence paths, now also limited to such errors (`typecheckFailsV1`, `typecheckConfiguredFilesV1`). In the native host the `prepare` answer carries no candidates for a clean check, so the Rust side scans and asks nothing, and the compile that already ran is reused (no second compile). No Rust or schema change: the existing frames are used with an empty candidate list.
2. Warm and cold compiler classes (`🛂️capacity/🟦️.ts`, `🔏️configuration/🟦️.ts`): `typecheckLineageV1(project, warm)` splits the learned peak into `gate-typecheck:cold:<project>` and `gate-typecheck:warm:<project>`; `typecheckWarmV1(configuration)` is true when the incremental state of the selection exists. A warm check is sized and learned by warm runs only.

Tests (all pass): `🔬️typecheck/🧪️tests/🟦️.ts` `LATENCY: a clean check reads the generated outputs that are present` (400 stale contracts, exactly one compile, no program listing, no owner asked, under 5 s), `LATENCY: only an error in a named file or importer is evidence for the owners`, `LATENCY: the evidence rule counts the files the configuration names`; the staleness, settlement and lane tests were changed to the new order (compile, ask, compile). `🛂️capacity/🧪️tests/🟦️.test.ts`: `a warm incremental run is sized and learned in its own class`.

Not done: removing the pre-compile scan code of the Rust twin (`generated::stale`) and the `produce-stale` frame, which are now only reached with a non-empty candidate list the host never sends; that needs a `repo` reinstall (about 1 h here) to verify. The live sealed implementation (`SEMIO_REPO_SEAL`) only runs these changes after its promotion, so `repo typecheck` keeps the old order until the tree is promoted.

## Measurements, same file, `--local`

Before (sealed implementation, native host): 2041.88 s (above). Repeat at 19:21: stopped after 1182 s while owner 1 of 4 finished.

After (live code in-process, `typecheck-latency-measure.ts`, host load average 6 to 9, 16 GB machine shared with other agents):

| Run | Wall | Of which compiler admission wait | Import index | Compile | Owners asked |
|---|---|---|---|---|---|
| Cold (empty cache, no incremental state) | 428.35 s | about 420 s (host starved, admitted at the 300 s limit with 1616 of 2056 MB) | 3 s | about 5 s | 0 |
| Warm 1 | 36.69 s | about 7 s | 6 s | about 20 s | 0 |
| Warm 2 | 34.85 s | about 28 s | 2 s | about 5 s | 0 |
| Warm 3 | 31.71 s | about 27 s | 2 s | about 3 s | 0 |
| Warm, capacity governor off (`SEMIO_HOST_CAPACITY=off`) | 25.67 s then 14.87 s | 0 | 8 s then 3 s | 12 to 17 s | 0 |

The remaining time is host contention (memory admission and a loaded CPU), not the tool: with the host idle the earlier warm runs were 9 to 12 s (`20261215T164258962Z-86242-c3nu6s`: 8.99 s, `20261215T014717968Z-88837-anefsn`: 12.1 s). The new warm class will ask about 1.5 GB instead of 2 to 6.5 GB once it has samples, which shortens the admission wait on a crowded host.

Files: see the report in chat. Reproduce: `bun typecheck-latency-measure.ts <file>` from the checkout root (set `SEMIO_TYPECHECK_CACHE` to a new directory for a cold run).
