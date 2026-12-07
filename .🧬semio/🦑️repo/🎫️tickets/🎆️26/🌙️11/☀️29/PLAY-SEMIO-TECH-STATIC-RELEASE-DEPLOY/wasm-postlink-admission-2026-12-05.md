# Post-link wasm tools under host capacity admission (2026-12-05)

## Failure

`puzzle-wasm` finished its Rust compile; `wasm-bindgen` (spawned by `wasm-pack`, or directly in the threaded path of `buildWasmWebV1`) was SIGKILLed under host memory pressure. Rustc units run behind the scheduler wrapper and its broker (grant, queue, refusal, peak, history). A post-link tool was never a unit, so nothing reserved, queued or recorded its memory.

## Design

A post-link tool is admitted as an ordinary broker unit, not through a second mechanism.

| Aspect | Value |
| --- | --- |
| Unit identity | `<tool>@<crate>|post-link|<profile>|bin` (`wasm-bindgen@wasm_bindgen`, `wasm-opt@wasm_opt`, `wasm-tools@wasm_tools`) |
| Size ("lines") | input wasm bytes in 1 KiB steps, so recorded peaks compare per input size with the existing size tolerance |
| Grant with history | `max(headroom 1.15 x p95 of comparable peaks, 256 MiB floor, tool base)`, never capped (a tool that needs more is queued/refused like a unit) |
| Cold grant | `min(postLinkMegabytes, base + perInputMegabyte x input MiB)` from `Policy.postLink` |
| Observation | the scheduler streams RSS every second; the broker records `done` through the normal unit ledger (`components/build-telemetry/units.jsonl`) |
| Budget | `unitCeiling.classes.16g.postLinkMegabytes = 2048`, kind `postLink` in `unitBudgetKindV1` |
| Class fit | reserve 6144 + final 4096 + graph plan 2048 + one library 1536 + one post-link 2048 = 15872 of 16384 MB (the second library slot of the old formula is replaced; a tool runs after its package link) |

Schema-declared defaults (`Policy.postLink.tools`): wasm-bindgen 512 MB + 24 MB/MiB, wasm-opt 768 MB + 32 MB/MiB, wasm-tools 384 MB + 12 MB/MiB. These are estimates until the first measured rows exist; every run records its real peak and replaces them for comparable inputs.

## Wiring

- `🎟️admission/🧬️schema/🔣️.json`: `Policy.postLink`, `postLinkMegabytes`, messages kind `postLink` (en/de), reasoning of the 16g class.
- `🎟️admission/🏔️ceiling/🟦️.ts`: kind `postLink`, class field, demand/fit formula.
- `🎟️admission/🛠️post-link/🟦️.ts`: tool lookup, input lines, cold grant, scheduler-copy shims (`postLinkShimEnvironmentV1`).
- `🎟️admission/🟦️.ts`: `predictPostLinkBytesV1`; broker `predict` branch for the post-link target (stat of the input wasm, no source-line walk, warden-cancel memory honoured).
- `🎟️admission/🦀️.rs` (scheduler): runs as `<scheduler> <tool> args` or as a copy named like the tool (`SEMIO_POST_LINK_<TOOL>` = real executable); probes (`--version`, `--help`) and runs without an input `.wasm` pass through; without broker env it passes through unchanged.
- `🏗️artifact/🟦️.ts`: `withArtifactCompilerAdmissionV1` takes an explicit `historyRoot`.
- `🕸️wasm-build/🟦️.ts`: new `postLink` option; the wasm-pack run and the threaded `wasm-bindgen` run execute inside `withArtifactCompilerAdmissionV1` (broker, growth port, waits, history) with the shim directory first on `PATH`, so `wasm-pack`'s own `wasm-bindgen` and `wasm-opt` calls are admitted.
- `🕸️wasm/🔣️policy/🟦️.ts` (repo product): builds the scheduler of the store and passes `postLink` (history root `<store>/components`, shim directory under the compiler build directory, real tools from the policy search path).

## Tests (fixture + oracle)

`🎟️admission/🛠️post-link/🧪️tests/`: `🔣️.json` fixture (closed by `🧬️schema/🔣️.json`), independent Python oracle `🐍️.py`, `🟦️.ts` (grant law equals fixture equals oracle; kind and budget; 16g fit; shims; real broker admitting a cold and a learned tool unit; scheduler constants equal the schema). Rust test `post_link_units_follow_the_schema` in the scheduler.

## Not verified here

No Rust build ran (Play release holds the machine): the scheduler change and its Rust test are unbuilt. The end-to-end wasm-pack path (shims, nested broker next to the repo cargo launcher's own broker) is typechecked only; run a `puzzle-wasm` release build and check that `repo capacity status` shows a `wasm_bindgen` unit.
