# Cargo wrapper memory growth (bun-eval killed at 2.8 GB)

## Cause
`AbortSignal.any([...])` in the pinned Bun (1.4.2) keeps every dependent signal alive while any source signal lives, even after GC. Measured with a never-aborted parent: about 1.1 KB retained per call (200k calls: 235 MB, 1.4 GB after 1.2M), and `Bun.gc(true)` frees nothing.

The cargo wrapper creates a control per resource operation, and every one calls `AbortSignal.any([invocation signal, deadline controller signal])` against the invocation signal, which lives the whole build. Hot callers during a build:
- `controlFor` in `routing/invocation/process/🟦️.ts`: telemetry samples, source-admission reads and publishes, every issued control.
- `boundedSignalV1` in `host-capacity/sampling`: two optional probes (`sysctl`, `hdiutil`) per host sample.
- `acquireAvailable` in `native-build/jobserver`: one per token opportunity.
- `gate` (`ask.signal` growth): rare, not changed.

Output retention was ruled out: `runOwnedCommand` keeps an 8 KB stderr tail, a bounded line reader, no concatenation of whole output (the 97k-line log is 8.7 MB). Broker, witness and timing structures are bounded by policy constants.

## Fix
New `linkSignalsV1` (`routing/invocation/process/🪠️linked-signal`): manual link with explicit `release` that removes the listeners from the sources. Used in `controlFor` (released through the scope's `retirements` on settle), the sampling probes (released in `finally`) and the jobserver opportunity (released in `finally`).

## Proof
`🪠️linked-signal/🧪️tests/🟦️.ts`: counts add/remove listeners on a long-lived parent over 50,000 links, asserts zero live listeners after release, and checks abort reason propagation. Bounded-structure assertion, no RSS. Passes under the pinned Bun (2 pass).

## Existing tests
Routing tests: all pass except `📊️profile` (unrelated import error in build graph) and `📤️settlement` (needs a parent invocation envelope; environment). Jobserver tests: 10 pass, 3 fail because they need a repo invocation (same envelope error, before my code). `cargo-grant` 2 failures are Python model errors.

## Activation
The build tool runs a sealed snapshot (`.🧬semio/🦑️repo/⚡️cache/implementation/<entry>/`) under promotion policy `explicit`. The fix is live only after `SEMIO_REPO_SEAL=promote bun repo` (promotion from live code under a per-entry lock; boots a candidate in a loader child, and running builds keep their already loaded snapshot, so they are not disturbed; new commands pick the new pointer). `SEMIO_REPO_SEAL=live` runs the live tree for one command.

## Follow-up (coordinator doubts)
1. The signal leak alone does not explain a 2.8 GB spike (not proven as the only cause). Baseline measured: `readUnitHistoryV1` on `.cache/b/r/m/components/build-telemetry/units-darwin-arm64.jsonl` (30 MB, 113k rows) holds +215 MB after gc (61 -> 276 MB), and the wrapper reads two such stores, which fits the 240-590 MB live range. Other reads: `cargo-digest-memo.json` 16 MB, plan/units captures capped at 128 MB output (parsed copies), run-scoped analysis memo capped at 64M characters. No unbounded burst found in the launcher; unit store/restore and remote-cache puts run in the rustc scheduler processes, not the `bun --eval` wrapper. `🗑️generated/rss/` is empty (no spike sample yet). Next step: wait for a sample with vmmap; no further fix made without evidence.
2. The 7 failing tests fail before any signal code runs:
- routing `📤️settlement`, jobserver x3: "Original parent Script process invocation required" thrown at `receiveScriptProcessInvocation` (wire env `SEMIO_SCRIPT_PROCESS_INVOCATION` absent outside the repo harness).
- routing `📊️profile`: a corpus consumer path `🕸️graph/🟦️.ts` is absent (ENOENT in readFileSync).
- `cargo-grant` x2: "ModuleNotFoundError: No module named 'tomllib'" (Python oracle, system Python < 3.11).

## Follow-up 2: allocation churn (rss/76939: 1.3 to 2.2 GB, JS heap)
Re-read audit: the unit-history file is read once per launch (`readUnitHistoryV1` x2 in the launcher, once in component-pass, plus one compaction read at start and one record at end). No per-sample, per-heartbeat or per-unit file re-read exists; the open sqlite files are tiny (lease claims). The periodic churn is CPU-side:
- `admissionSiblingHistoryV1` scanned and `split("|")`-ed all ~87k history keys (twice, with the local store) for every admitted unit without an exact history, including each cold `check` unit: 25 ms and ~40 MB of garbage per call; many parallel requests outpace GC.
- `compactUnitHistoryV1` copied each key's row array per row (`[...rows, row].slice`), and `readUnitHistoryV1` built four intermediate arrays of 113k rows.

Fixes (`native-build/🎟️admission/🟦️.ts`): sibling lookup through a per-history-map index built once (WeakMap; 60 scans 1519 ms -> 48 ms), in-place compaction, single-pass line parsing (behaviour with blank, torn and unterminated lines verified by hand).
Test `🧪️tests/📇️sibling-index`: 200 lookups over an unchanged history build the index exactly once and agree with a linear scan; compaction keeps the newest window. Sibling, history-profile and new tests pass; the store/broker tests of `🧪️tests/🟦️.ts` need the repo invocation envelope and fail the same way as before.
Not changed: the +215 MB resident cost of holding the parsed history itself.

## Follow-up 3: unit-cache misses "differs in env:SDKROOT"
Cause: the macOS xcrun shim (`/usr/bin/python3`) exports `SDKROOT=/Library/Developer/CommandLineTools/SDKs/MacOSX.sdk`, `CPATH=/usr/local/include`, `LIBRARY_PATH=/usr/local/lib` and a `MANPATH` of developer-dir paths; a shell has none, so the unit key differs.
Fix at the one launch point, `launchRepositoryCargoV1` (`environment` copy, before the unit key and before Cargo): `normalizeCargoLaunchEnvironmentV1` in `🏃️process/🦀️cargo/🚪️launcher/🍎️sdk-environment/`, policy-first (`🔣️.json` + `🧬️schema/🔣️.json`). When `SDKROOT` matches the versionless default SDK path (Command Line Tools or Xcode `MacOSX.sdk`), it drops `SDKROOT` and those injected values (only when they match the shim patterns). A versioned or custom `SDKROOT` and a user `CPATH` stay. Pure string rules, no process per call.
Test + language-agnostic fixture (`🧪️tests/`): python-shim environment normalizes equal to the shell one; 6 cases; policy checked against its schema. 2 pass. Active only after seal promotion (not done).

## Follow-up 4: graph service planner cancelled as "unadmitted"
Mechanism found in `warden/🟦️.ts` `unadmittedWardenRootsV1` (not confirmed against the live ledger, which I could not locate): a heavy process counted as unadmitted unless it or an ANCESTOR held a live grant file whose pid was alive. The resident planner is a service host (`repo service host run` wrapper, daemonized to ppid 1, then `bun --eval`); the slice-pool takes the `graph-plan` reservation and claims it on the slice WORKER, a descendant. So the host itself, a grant file rewritten/vanished for one tick, or a grant on a descendant or a re-parented child all produced "runs without a capacity grant" while grants existed.
Fix: admitted when a grant is on the process, an ancestor, any DESCENDANT, when it carries a sheltering `grantMegabytes`, or when it was once seen under a grant (loop keeps `covered` ids by pid+start, pruned when the process ends): the grant covers the planner's life. Tests: 2 new fixture cases (oracle `🐍️.py` extended for the descendant rule; fixture re-written by `--write`, only `unadmitted` gained cases) and `🧪️tests/🛡️grant-covers-life`. Warden suite: 72 pass; the MOUNTED tests (real disk image/processes) fail here for environment reasons, not touched.
Memory of the planner (3.6 GB): no clear single cause found; not changed.
Activation: the fleet status says the implementation is live, i.e. `repo` runs it from the live tree (`SEMIO_REPO_SEAL=live`/unpromoted), so my earlier edits (signal linking, sibling index, SDK normalization) are likely already active for new commands; processes already running keep their loaded code. The warden loop itself is a running process and picks this fix only after it restarts.

## Follow-up 4b (correction on coordinator's order)
Removed the "once granted, remembered for life" rule, its loop memory and its test line: a process that released its grant is unadmitted again. Kept: grant on the process, an ancestor, a descendant, or a sheltering grant; plus one tick of grace (the loop adds the previous tick's grant pids that are still alive). Fixture restored to 2-space JSON (unchanged sections byte-equal to HEAD); only the two descendant cases are mine. Warden suite: 74 pass, 3 MOUNTED fail (environment).
