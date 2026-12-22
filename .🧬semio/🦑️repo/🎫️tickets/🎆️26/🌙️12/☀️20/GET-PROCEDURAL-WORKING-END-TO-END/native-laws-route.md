# Native law route

`repo test-file --dry-run --json` identifies the three Hub tests and the Generation2D mounted-viewer/example-export and Generation3D example-geometry tests as registered Cargo integration targets. Its Cargo selection delegates to `repo cargo`; the native phase worker invokes the registered repo executable too, so this is not established as a route around the installed binary with the stale embedded schema. Top-level `repo ⚡️caching/🦀️cargo/📜️script.ts --help` instead refuses immediately because it lacks an Original parent Script process invocation.

The ticket input `native-laws/📜️script.ts` uses the repository test owner pattern: `runRepoScriptMain` and the real `createNativeBuildCallerCapabilitiesV1` issue the build-orchestration principal; `withBuildCapacityV1` admits the fixed Cargo request, and the authored `CargoRelayScript` owns the shared compiler lane, Cargo inputs, storage and streaming execution. It accepts only the closed `run hub` and `run composition` selections, requires workspace cwd, sets prototype mode and fixes `--locked`, `--no-fail-fast`, `-j 1`. Hub selects boot_deadline, close_ladder and idle_turns under `🌎️hub/Cargo.toml`; composition selects generation2d-mounted-viewer, generation2d-example-export and generation3d-example-geometry under `✏️s/🧑‍💻dev/🧩️composition/Cargo.toml`.

From workspace root the candidate commands are:

```text
SEMIO_REPO_SELF_REINSTALL=off repo .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/GET-PROCEDURAL-WORKING-END-TO-END/native-laws/📜️script.ts run hub
SEMIO_REPO_SELF_REINSTALL=off repo .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/GET-PROCEDURAL-WORKING-END-TO-END/native-laws/📜️script.ts run composition
```

The runner `plan` command succeeded and verified its actual build-orchestration caller authority; the six-file test-file dry run independently resolved each exact test. Neither operation ran compilation, capacity admission, the relay, or the test harness. The actual run remains subject to real admission, storage custody and backend checks and is not yet demonstrated as successful. No fleet command, binary promotion or heavy build was run.


## Actual relay birth failure

The Hub run admitted capacity but failed before Cargo with Original parent Script process invocation required. The ticket wrapper creates a legitimate in-process Original, but directly constructs CargoRelayScript. The relay passes raw process.env to the compiler store; withRepositoryCargoToolchainV1 (⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🟦️.ts:110–114) calls receiveScriptProcessInvocation(environment). A root opened by repo script path has no parent wire in process.env, so this check correctly refuses. Plan and test-file dry-run did not exercise this boundary.

The normal relay entry ⚡️caching/🦀️cargo/📜️script.ts receives a real process envelope. A narrow candidate repair is to replace the in-process relay call inside the existing capacity callback with runOwnedCommand(process.execPath, [CARGO_RELAY_SCRIPT, "relay", ...cargo], repoRoot, "native-laws:relay", 0, {control, signal: combined, env: scriptResourceProcessEnvironmentV1(control, process.env)}). CARGO_RELAY_SCRIPT is exported by 🏃️process/🟦️.ts. The parent control must remain live and the real signal and output handling retained; withBuildCapacityV1 temporarily projects the actual handle grant environment onto process.env for its callback (🌡️host-capacity/🟦️.ts:509–520). The resource projection function issues the parent envelope for a real child; do not forge a wire or weaken receipt checks. Check owned execution status and cancellation semantics before implementing.

Add a lightweight actual-child test using the real parent invocation, projected control, and a harmless test entry which calls receiveScriptProcessInvocation; verify actual birth, capability identity, grant inheritance, cancellation and nonzero propagation. Follow with an authorized real relay only after that law passes. The alternative repo test-file route remains supported, but its direct native Cargo path currently hits the separately documented unplaced compiler receipt gap. This audit did not edit source or start Cargo.

The later installed repo generation 7e617d90… takes its authored plain machine-state fallback when the native case-sensitive receipt is absent. A real locked, no-dependency Hub metadata query exited zero with target .cache/b/r/m/u/l/d/t and build directory .cache/b/r/m/u/l/d/b. Native fallback device 16777229 had about 22,732 MiB free, versus 16777247 for the managed Wasm compiler image. Volume separation leaves machine capacity admission in place. The exact stock native Hub command now runs in terminal 13108. Test verdicts are pending (`20261221T022955573Z-24853-og0wda`, `20261221T023012410Z-25354-w7iful`, `20261221T023050828Z-26190-9nzqwf`).

Hub physical run 20261221T023207053Z-26846-3skbm6 received 3,584 MB and one Cargo job. Cargo PID 30915 reached Rust compilation with the plain-volume unit wrapper. Exact selected integration tests are boot_deadline, close_ladder and idle_turns. Composition remains the next native command after Hub (or once a distinct safe admission becomes available).
