# Rust status of the CAD plugin (interim, chain still running)

Runner: `📜️run-cad-rust-chain.sh 20 bridge world artifact structure building spatial energy` (retries exit 3/137/143 and "source identity changed", up to 30 times per step). Logs: `🗑️generated/<step>-20.log`; the line `exit N` is appended when a step finishes.

| Workspace / crate | Command | Result |
|---|---|---|
| `semio-cad-mutation-bridge` | `repo cargo --store=shared --configuration=prototype -- test --no-fail-fast -p semio-cad-mutation-bridge` | pass, 3 of 3 (`bridge-20.log`, exit 0). The new unit tests compile |
| `semio-os-infinite-world-model`, `-bridge` | same, `-p` both | `world-14.log` (last finished): compiles, 20 pass, 1 fail. Rerun `world-20.log` with the fix: in flight, repeatedly warden-killed (SIGKILL) and re-admitted |
| artifact workspace (`cad`, `-interaction`, `-inferences`, `-transformation`, `-interaction-spec`) | `test --no-fail-fast -p ...` | pending in the chain (the earlier `check --tests` run `artifact-check-15` was cancelled by SIGTERM from another run) |
| structure, building, spatial, energy extensions | `test --no-fail-fast -p ...` | pending in the chain (no result yet; `*-10.log` were killed) |
| dev cad guest wasm `semio-s-dev-cad` | `check --target wasm32-unknown-unknown --lib` | last green: `guest-10.log` exit 0; not rerun |

## Fixes

- `🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/🗃️model/🧪️tests/🔬️unit/🦀️.rs`, test `renderer_world_consumers_use_only_fixed_intent_ingress`.
  - Root cause: the source scan asserted that `pub fn handle_world3d_pointer_button` appears nowhere in the world sources. That function is the host's test-only entry (`world/🎛️host/📥️snapshot-and-input/🦀️.rs`, gated by `#[cfg(any(test, feature = "testkit"))]`) and many host tests use it.
  - Fix: the assertion now requires every `pub fn handle_world3d_pointer_button` to be preceded by the testkit gate. A production export is still refused. The other four handlers remain asserted absent.
- Earlier agent fixes (7 world compile errors from framework API drift) are in the tree; `world-14.log` shows the model compiling.

## Blocked / open

The host stays at warden level danger, so every run recompiles under repeated SIGKILL and capacity waits. Each step takes hours. Not yet verified green: the world rerun, the artifact workspace, the four extension workspaces. Check `🗑️generated/*-20.log` for `exit` lines.
