# Lane VRF result (12/11 ~15:35)

Command: `SEMIO_LANGUAGE=en repo cargo --store=shared --configuration=prototype -- check --keep-going --tests -p <crates>` (root workspace). Logs: `🗑️generated/vrf/{root1,root2,routers}.log`. Green = crate finished `lib test`/`test` with warnings only. No source edit was needed in this lane.

| crate | result |
|---|---|
| semio-os-kernel-neural-engine | green |
| semio-os-semio | green |
| semio-os-store-read | green |
| semio-os-store-sync-native | green |
| semio-os-store-backbone | green |
| semio-framework-artifact-flow-flow-snapshot-laws | green |
| semio-framework-artifact-flow-flow-mutation-laws | green |
| semio-framework-artifact-flow-flow-document | green |
| semio-os-host-workflow | green |
| semio-renderer-wgpu-host-plumbing | green (lib + original_native_frame_caller test) |
| semio-plugin-child-group-authored-laws / -source-retention-laws | green |
| semio-plugin-testing-fixtures | green |
| semio-plugin-host-routers | green (--tests, exit 0) |
| semio-plugin-instance-docs-envelope | green (LIB) |
| semio-renderer-wgpu-frame-job, semio-plugin-tests-05-3 / -19 / -17, semio-os-run | still red (not reached): upstream libs below fail |
| plugin-family crates (flow retirement-tests, generation3d geometry-inputs/io-binary/transforms, mathematical-equation, wfc 2d/3d/bitmap, shooting-*, gis inferences, writer-v1, animate tile-grid, flow unit-tests, spatial-kernel-semio-session, mcp-tools-gateway) | not run: same two upstream libs + `InputProps.presentation` (IDL) block them; run after those land |

## Upstream blockers (not VRF code; peer FEM/bounded-one-shot work in flight, `admission/🦀️.rs` edited 15:13)
1. `semio-plugin-instance-dispatch` (lib), 3 errors: `ToolExecutionShape::BoundedOneShot` missing (enum in `🧰️framework/🔨️modules/🎯️action-bus/🦀️.rs` has only Resumable, BoundedFirstStep), `semio_plugin_decl_app::tool_contract::ArtifactBoundedOneShotInputs` missing, `ArtifactApp::bounded_one_shot_reduce` missing; callers: `🧵️instance/📨️dispatch/📥️staging/⌨️typed-command/🦀️.rs:159,450`; FEM plugins already implement it.
2. `semio-plugin-runtime-ops` (lib), 5 errors: `semio_framework_hash` not a dependency (`🛂️manifest/metadata.rs:41`), `SurfaceContexts::{put_view_cache,take_view_cache}` missing, `ViewModel::is_bound_to` missing (`window-view.rs:28`).
Nobody in coordination.md owns these; need an owner (API half of the bounded-one-shot tool shape and the view cache).
