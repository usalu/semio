# Requester green build and probe (2026-11-28)

## Build

- `semio-hub-procedural-component:component -c prototype --exclude-dependencies` is green (`🗑️generated/requester-build-9.log`, exit 0, 751 units compiled, 433 reused). The installed core wasm is 222,351,213 B (09:57), `install-local-procedural.ts react` printed "Verified local procedural module d59dff28...".
- No source change was needed. The three overnight errors were already fixed on disk by other agents: `E0596` (`mut file` in `🏗️instance/▶️invocation/📞️host/🦀️.rs`) and `E0004` (FuncRef/ExternRef arms in `▶️invocation/🦀️.rs`). Host `cargo check` of `semio-s-artifact-stdio-binary-mutations` also passes.
- Build 7 (`requester-build-7.log`) failed on `binary-mutations`, `generation3d-viewer-app` and `-editor-app` with no rustc diagnostics and "the memory broker did not admit the unit within 60 s", i.e. compiler killed under memory pressure (peak swap 1.6 GiB, another agent compiling laws). Its `repo run` wrapper then hung 6600 s holding a 6.3 GB capacity grant (pid 55101); killing it freed capacity. Build 8 exited 1 with no error while that grant was held; build 9 passed.

## Probe (`activate-and-probe.sh fix2 1,4`, plus dump1, dump2, prof1)

- Stale 6018 host: a 36-hour-old vite process (pid 15727) was not in `screen g3d`, so the script's restart failed with "Port 6018 is already in use" and the first probe ran against the old server. Killed it and restarted; later runs use the fresh server.
- No `EXT_FAULT`, no requester panic, no "surface capture holds the registry mutation lease" in any run. The Math/BRep extensions answer and are delivered. The lease fix works.
- Row 1 `1-boot`: fail at ~120 s, meshes 0, no faults, flowNodes 7, generate mode mounted, viewer not mounted. Row 4 (long baseline wait): `computing`, units 4/7, inFlight 2, meshes 0 for the whole 1200 s window. Node states: height, radius, sides, column-preview ok; extrusion-axis computing; profile and extrude queued. Results: `🗑️generated/journey/fix2/results.json`, `journey-fix2.log`.
- Rows 1 and 4 are not green, so the full 19-row run was not started.

## Diagnosis of the new stall: slow, not faulted

- Extension answers are resumable phase steps (`input-retire`, `dependency-parse`, `input-bind`, ... with `done`/`unitsDone`), requested with `resume:true`. Each step alternates math (extrusion-axis) and brep (profile). Extension compute is about 1 s; requester processing of each delivery takes 13-14 s, plus about 85 s until the next invoke. About 20 steps ran in 20 minutes and no node completed.
- Worker CPU profile (requester worker 98 % busy, 90 s sample): 25 % inclusive in the clock imports `operationClockUs` and `wasi:clocks/monotonic-clock#now` (jco async task per call: `AsyncTask`, `createSubtask`, `_lowerImportBackwardsCompat`), the rest in pure wasm under one deep export chain. Other workers (math, brep, shards) are idle. Same signature as `📓️guest-turns-2026-11-25.md`: long non-preemptible guest turns.
- Cannot name the hot wasm functions: the shipped core wasm has no name section (custom section `producers` only). Building a names-bearing requester is the next step (strip off for the prototype component), then map the indices.
- Candidate fixes already proposed in the guest-turns note: stride-gated clock in `StepContext::should_yield` (`🧵️job/🕰️clock-identity-and-budget/🪜️stride`), and avoiding one jco async task per sync clock import.

## Tooling added

- `react-journey-probe.mjs`: `SEMIO_PROBE_EXT_DUMP=1` adds the request body to `EXT_INVOKE` and the answer head to `EXT_ANSWER`.
- `profile-now.mjs PORT OUTDIR MS`: samples every worker of a running probe started with `SEMIO_PROBE_CPU_PORT`.
- `activate-and-probe.sh` should kill whatever listens on 6018 before starting the host.
