# Native law route

`repo test-file --dry-run --json` identifies the three Hub tests and the Generation2D mounted-viewer/example-export and Generation3D example-geometry tests as registered Cargo integration targets. Its Cargo selection delegates to `repo cargo`; the native phase worker invokes the registered repo executable too, so this is not established as a route around the installed binary with the stale embedded schema. Top-level `repo ⚡️caching/🦀️cargo/📜️script.ts --help` instead refuses immediately because it lacks an Original parent Script process invocation.

The ticket input `native-laws/📜️script.ts` uses the repository test owner pattern: `runRepoScriptMain` and the real `createNativeBuildCallerCapabilitiesV1` issue the build-orchestration principal; `withBuildCapacityV1` admits the fixed Cargo request, and the authored `CargoRelayScript` owns the shared compiler lane, Cargo inputs, storage and streaming execution. It accepts only the closed `run hub` and `run composition` selections, requires workspace cwd, sets prototype mode and fixes `--locked`, `--no-fail-fast`, `-j 1`. Hub selects boot_deadline, close_ladder and idle_turns under `🌎️hub/Cargo.toml`; composition selects generation2d-mounted-viewer, generation2d-example-export and generation3d-example-geometry under `✏️s/🧑‍💻dev/🧩️composition/Cargo.toml`.

From workspace root the candidate commands are:

```text
SEMIO_REPO_SELF_REINSTALL=off repo .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/GET-PROCEDURAL-WORKING-END-TO-END/native-laws/📜️script.ts run hub
SEMIO_REPO_SELF_REINSTALL=off repo .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/GET-PROCEDURAL-WORKING-END-TO-END/native-laws/📜️script.ts run composition
```

The runner `plan` command succeeded and verified its actual build-orchestration caller authority; the six-file test-file dry run independently resolved each exact test. Neither operation ran compilation, capacity admission, the relay, or the test harness. The actual run remains subject to real admission, storage custody and backend checks and is not yet demonstrated as successful. No fleet command, binary promotion or heavy build was run.
