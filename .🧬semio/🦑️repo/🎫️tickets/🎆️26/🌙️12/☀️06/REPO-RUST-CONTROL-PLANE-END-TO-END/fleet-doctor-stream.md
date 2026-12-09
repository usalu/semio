# 🚢️ Stream B: fleet status and doctor

## Root causes (measured, load average 10 to 14)
- Doctor: the tools probe ran one `spawnSync --version` per registered tool (2.9 s). It blocked the event loop, so every other probe looked 3 to 6 s slow (tools, storage, graph, dependencies, capacity all ended together). The replica probe had a 120 s budget and read the NFS store without asking the gate. The ~15 s outside the probes was the blocked loop plus the same sync work; doctor is TypeScript (Rust only prints catalogue queries), so there is no bun fallback to port. The slow part was the sync spawn, now async.
- Fleet: store readers each waited the full 5 s; the sealed tree drift reader stats the live tree synchronously unless the native reader is used. With the native readers the NFS reads still exceed 0.4 s on this machine.

## Changes
- Store gate: verdicts are shared between processes of one machine (ephemeral, local-only files under the temp directory, `SEMIO_STORE_VERDICT_DIRECTORY` overrides), adopted for `sharedVerdictMilliseconds` (5000). TS: `🗝️shared-verdict/🟦️.ts`, used by `storeGateV1`. Rust: `🗝️shared-verdict/🦀️.rs`, used by `probe_observed`. One neutral fixture drives TS, Rust and a Python oracle.
- Doctor: `probeToolAsyncV1` (new, tools module); the tools probe asks all tools at once (`probe.toolParallelism` 8); probe parallelism 4 to 8; replica override of 120 s removed (default 8 s); replica probe asks the gate through the new `ports.store` and reports an unanswered or missing store as unavailable in both languages instead of waiting.
- Fleet: `readers.interactiveMilliseconds` 400 and `readers.storeReaders`; the default summary (no `--detail`, `--origin`, `--section`) gives store readers only that budget and reports misses with the new text `error.budget` (en and de), `--detail`/`--section` keep 5 s.

## Measurements (built-in bun, live tree, native reader env as `repo` sets it)
- `fleet status` before: 6 to 12 s; now 0.6 to 0.95 s (including bun boot), 9 sources report the store as too slow.
- doctor before: 9 to 22 s (probes 3 to 6 s); now 0.45 to 0.9 s for the command body (one 1.7 s outlier under load 14); `repo doctor` adds about 0.4 s runner boot.
- `repo fleet status` and `repo doctor` themselves run the sealed snapshot, which does not contain these edits until promotion, so end to end numbers need a promotion (SEMIO_REPO_SEAL=promote) and are not yet measured.

## Tests
- bun: store-gate (21 pass), shared verdict, fleet-status (46 pass, new interactive budget test), tools run (19 pass, new async probe test), doctor probes (replica gate cases; 4 failures in leases, caches, capacity and --fix end to end are in untouched probes and predate this work).
- Rust: store-gate crate compiled and tested in a scratch cargo project (7 pass, incl. 2 new shared verdict tests) because repo cargo is broken and plain cargo is refused.
- Scripts: `doctor-probe-timing.ts`, `doctor-run.ts`, `fleet-run.ts` in this folder.
