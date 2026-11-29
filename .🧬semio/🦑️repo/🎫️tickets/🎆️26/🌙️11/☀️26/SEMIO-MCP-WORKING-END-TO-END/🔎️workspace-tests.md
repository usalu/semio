# Workspace crate tests (semio-os-mcp-workspace)

Status: BLOCKED, no quick test could be run.

## Changed
- `🌉️mcp/🪟️workspace-host/📦️packages/🦀️rust/Cargo.toml`: added dev-dependency `semio-os-store-test-support` (path `../../../../🏪️store/🧰️test-support/📦️packages/🦀️rust`; it provides `tempdir()`), fixing the missing `semio_os_store_test_support` in `🏠️workspace/🧪️tests/🔬️long/🦀️.rs`.

## Not done
- `exchange_blocking(&mut channel, ..)`: current signature is `exchange_blocking<C: ArtifactChannel>(channel: &mut C, instance: u32, commands)` in `🔀️dispatch/🔌️channel-port/🦀️.rs:362`, and `open_artifact_channel` returns a concrete `PluginArtifactChannel`, so the call shape looks right; the real error needs the compiler output.
- `DslValue == &str`: not examined (no compiler output).

## Blockers (not caused by this ticket)
Three build attempts:
1. Failed in other agents' in-flight edits: `semio-plugin-instance-stores` (unresolved `semio_plugin_retained_command_operation`, suggests `semio_plugin_retained_command`) and `semio-plugin-instance-app` (unresolved `semio_framework_trace`, suggests `semio_framework_value`).
2. Host memory watchdog killed the build (critically low memory).
3. Source boundary gate: `semio-framework-job-context exceeds its source boundary before the compiler: 17 of 32 files, 262309 of 262144 bytes`.

## Test results
None. Rerun once the above are fixed:
`repo cargo --store=shared --configuration=prototype --parallelism=1 -- test -p semio-os-mcp-workspace`

## 2026-11-28 build attempts (still BLOCKED, no workspace-crate error reached)

Command: `repo cargo --store=shared --configuration=prototype --parallelism=1 -- test -p semio-os-mcp-workspace --no-run`.
- Attempts 1 and 2: killed by the host memory warden (the cargo orchestrator was the victim).
- Attempt 3: retry loop stopped on the coordinator's request (other heavy builds were competing).
- Attempt 4: ran about 6500 s (queued behind capacity, restarted once because the root `Cargo.toml` changed under it). It built 164 of 446 units and failed in other agents' in-flight crates. No error was reported in `semio-os-mcp-workspace` or its tests, because they are never reached:
  1. `semio-plugin-interpreter-runtime`: `📥️snapshot-operation-and-input-records/🦀️.rs:118` uses `semio_plugin_interpreter_instance::INSTANCE_SOURCE`; the crate is not linked (dependency missing or renamed).
  2. `semio-plugin-host-poll-session`: `🖥️host/🔁️poll/🎛️session/⚠️failure.rs:248-250` uses `owned_result::decode` and `OwnedReturn`; missing import `semio_plugin_guest_contract::operation_authority::owned_result`.
  3. `semio-plugin-interaction`: `🕹️interaction/📡️live/🦀️.rs:8` imports `protocol::LocalInteractionQueryReplyRef`, which does not exist in the root (compiler: a similar name exists in the module).
  All three still reproduce in the current sources. They belong to the plugin/guest-wire work of other agents and were not touched here.
- `DslValue == &str`: no `DslValue` use exists in the long tests; it must come from a dependency or from the quick tests and could not be located without compiler output.

Next: once those three crates compile, rerun the command above, then `repo cargo ... -- test -p semio-os-mcp-workspace` (quick, then long).
