# MCP guest fixes: procedural 3D headless (validate, export, setActiveExample, geometry:<fmt>)

Long-form root causes: `📓️mcp-guest-failures.md`. This file lists changes, files and test results.

## Changes (framework paths under `🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/`)
1. Validate: `🏠️workspace/🗂️guest-document-codec/codec-budget-classes.json` (schema), `🦀️.rs` (`headless_codec_budget`, `print_mirror_verdict` with cancellation), `🏠️workspace/🛂️gateway-backend/🧩️artifact-creation-and-routing/🦀️.rs`.
2. Roster closure: `📡️stdio/📦️component-models/🧩️closure/` (+ `🧪️tests/🔣️.json`, `🟦️.ts`), `🟦️.ts` launcher.
3. Neutral extension routing: `🧰️framework/🔨️modules/🎠️kernel/🔀️extension-routing/🦀️.rs`; re-exported by `🧰️framework/📦️packages/🦀️rust/🦀️.rs` and by the wgpu bridge `📺️renderer/.../🌉️ProgramBridge/🎯️targets/🧊️wgpu/🔀️extension-invoke/🦀️.rs`.
4. Gateway router: `🏠️workspace/📨️plugin-artifact-channel/🔀️extension-router/🦀️.rs` (`ExtensionActors`, `settle_extension_effects`, `settle_invocations`, headless driver `drive_headless_evaluation`), schema `🔀️extension-router/🧬️schema/headless-evaluation.json`, fixture `🔀️extension-router/🧪️tests/🧫️fixtures/🔣️.json`; hooks in `🔁️exchange-turns/🦀️.rs`, `🧱️channel-record/🦀️.rs`, `📂️documents-and-backbone/🦀️.rs`, `🧩️artifact-app-frames/🦀️.rs` (`drive_export_media` runs the evaluation before `MediaOut`); `🏠️workspace/🔀️routing-and-shell-routed/🦀️.rs` (`LazyExtensionActors`).
5. Ports: `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/.../🚪️io/🦀️.rs` (`geometry_port_rows`, ids from `EXPORT_FORMATS`), `✏️editor/🦀️.rs` (ports declared), `✏️editor/🪟️artifact-editor-impl/🦀️.rs` (`geometry:<id>` export).
6. Tests: `🚪️io/🧪️tests/🗿️artifact-surface/🦀️.rs`, `✏️s/🧑‍💻dev/🧩️composition/🧪️tests/🧩️generation3d-example-geometry/📤️geometry-export/🦀️.rs` (OBJ oracle with parry3d), `🏠️workspace/🧪️tests/🔬️long/🦀️.rs` (gateway replay of `rectangle-extrude-volume` through `geometry:obj` against the example fixture, independent OBJ reader and divergence volume).

## The headless chain
The guest raises `InvokeExtension` and `DispatchAction` (the `flowEvalTick`/`flowEvalResolve`/`flowTessellateResolve` hops). `drive_headless_evaluation` dispatches the table's kick command, answers each invoke through the lazily opened extension channel (math/brep models come from the closure), redispatches each hop as a declared command, and stops at an idle turn with nothing pending, under the caller's cancel/progress and the table's wall budget.

## Results
- Compile (`check-fw5`: kernel + framework; `check-mcp5`: plugin-runtime + workspace): finished, 0 errors, warnings only (dead code from the first driver draft removed since).
- Closure test: see below.
- Pending in `run-tests.sh` / `run-tests2.sh`: router laws, io tests (incl. `geometry_ports_are_generated_from_the_export_table`), example-geometry lane (incl. OBJ export), gateway replay (skips until a procedural component model is published).
- Procedural component rebuild: owned by another agent (1097-project budget).
