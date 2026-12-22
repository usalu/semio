# Ready role: event loop stalls of 2-26 s (2026-12-22, read-only investigation)

`R` = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready`

## Verdict

The main cause (strong, measured on the hub; not profiled inside a live ready process) is the synchronous native input listing inside `ports.digests()`.

| Where | What is synchronous |
| --- | --- |
| `R/🟦️.ts:2289-2298` (`measure`) | calls `readyNativeInputsV1(root)` when the listing is older than 30 s (`listingMilliseconds`) |
| `R/🦀️native-source/🟦️.ts`, `readyNativeTreeFilesV1` | recursive `readdirSync` over `🧰️framework/🔨️modules` and `🧰️framework/🛍️products/🦑️repo` (42,783 files, about 28,000 directories) |
| same file, `readyNativeInputsFromV1` -> `readyNativeEmbeddedV1` | without `native-inputs.json`: `readFileSync` of 7,885 files, a JS Rust lexer over macro files, the module walk of every build script, and `tree.files.filter` per directory (`below`) |
| `R/🟦️.ts:2262-2281` (`hashOf`) | `statSync` of all 10,895 native inputs on every `digests()` call; `readFileSync` and hash of the changed ones |

`digests` is `async()=>measure(plan)`: the promise hides a fully blocking body.

## Measured cost (hub, bun, warm cache, load average about 50, so wall times are inflated)

| Step | Wall | CPU |
| --- | --- | --- |
| walk | 5.2-10.4 s | 2.1-2.3 s |
| `readyNativeInputsV1` (walk and scan), state `unknown` | 11.1-14.2 s | 4.9 s |
| scan alone (7,885 reads, 2.4 s in reads) | 5.7 s | 2.4 s |
| stat of 10,895 inputs | 1.0-2.7 s | 0.3 s |
| `javascriptPublishedLockInputsV1` (ruled out) | 15-18 ms | 12 ms |

Scripts: `/private/tmp/claude-501/s/894398857286/scratchpad/stall/t.ts` and `u.ts`.

## How often

1. Readiness loop, `R/🟦️.ts:991`, every iteration (poll 30-120 s), so each iteration pays a new listing.
2. Green heal watcher: `R/🩹️green-heal/🟦️.ts:291` calls `ports.tree()` -> `ports.digests()` (`R/🟦️.ts:2515`) every `tickMilliseconds` = 30 s, equal to the listing cache age. It runs whenever the checkout fits no verified green receipt, and BEFORE `ports.eligible()` (line 293). So every worker pays it although a worker never heals. It ends when a fitting receipt appears. This explains "fleet-wide, after a change of the live tree, 5-15 minutes".
3. Stage start and end (`launchProof`, `R/🟦️.ts:2327-2338`).

## Evidence

- Gate logs `scratchpad/cli-fix/{m08,g1-m17,g1-m21}-log.json`, `sidecars/build-agent.log`: stalls of 1.5-17.5 s every 10-40 s, during stages and between them. No phase correlates.
- g1-m21 07:39-07:53Z: 23-28 of about 203-222 ticks late per 300 s, worst 15.7 s. g1-m17 07:10-07:15Z: 25 of 106 ticks late in 309 s (most of the period blocked).
- Hub store `fleet/green-heal/darwin-arm64/7220892929862be66b7769db/`: a heal flight of g1-m13 from 07:42:29Z until "a compatible green generation appeared". This overlaps the m21 stalls. It does not prove that m17 (07:12Z) or m08 (12:45Z) watched an incompatible set.
- The hub has no `.🧬semio/🦑️repo/⚡️cache/🗃️bin/release/repo/native-inputs.json`, so it takes the `unknown` path. Only the release build writes that record. That workers also lack it is an inference; check for the `native inputs` line in their full logs.

## Also seen

- g1-m17 has TWO concurrent ready processes: two interleaved 300 s summary series (07:15:21/07:20:22 and 07:16:31) and multi-second stall lines 72 ms apart. Each pays the walk, and they contend. Follow up in the agent's child supervision and hand-over.
- The replica daemon (`service` log, m08) has slow turns at the same time (`follow` 7-24 s). That is another process; host I/O, CPU and memory contention very likely amplifies both. Hub swap is 3.6 of 5 GB used.
- The watchdog (`../🧰️shared/🟦️.ts`, `createLoopLagWatchV1`) measures only the lateness of a 1 s timer. No phase marker exists. Stack frames need `SEMIO_STALL_PROFILE=1`, which is off.
- Ruled out as main cause in this process: sealed snapshot promotion and cas-adopt (they run in stage child processes), `readyModuleCodeNowV1` (only the module folder), ticket sweep and partition census (they yield, though the census still lists and stats synchronously between yields).

## Proposal for install B

1. Cheap and first: in `look()` test `ports.eligible()` (at least the static origin rule) before `ports.tree()`, and let `tree()` digest only the heal stage, not the whole plan.
2. Move digest measurement into one long-lived worker thread that owns the hash and listing caches. `digests()` sends the plan and awaits it: single-flight, abortable, with progress (`files seen`, `files read`).
3. Make the listing incremental: keep per file (size, mtime) the lexed result; re-read only changed files. Feed changed paths from the replica's applied events (the journal) and do a full walk only at start, on a gap, and at a long interval, asynchronously, yielding every 512 entries.
4. Publish `native-inputs.json` with each release so a worker gets state `known` and never scans.
5. Replace `below(directory)` by a prefix range over the sorted file list.
6. Give the lag watch an activity label (`digests:listing`, `digests:scan`, `digests:hash`) so the next stall names its phase without a profiler.

## Test

- Language-agnostic vector `ready-native-incremental.json`: an initial tree (path -> text: a Cargo package, `include_str!`, a build script with `rerun-if-changed`), a list of events (write, delete, rename), and after each event the expected input list, digest, and the set of files that may be read.
- Oracle: the independent reader `R/🦀️native-source/🐍️.py` performs a full scan after every event; the incremental TypeScript result must equal it, and the reads must be a subset of the allowed set.
- Loop test: a generated tree of N = 20,000 files; while `digests()` runs, a 50 ms timer must never be late by more than 250 ms (deterministic form: count yields, at least floor(N/512)).
- Heal test vector: origin not eligible and set incompatible -> zero `tree()` calls.
