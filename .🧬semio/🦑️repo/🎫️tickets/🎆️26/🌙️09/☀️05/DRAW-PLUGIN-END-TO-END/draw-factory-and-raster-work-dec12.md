# Draw Factory Admission and Mounted Raster Progress

## Factory admission

The action bus contract attaches to the factory. Each tool key retains its own publication lane. The captured coordinator slice `draw-factory-contract-current-dec12.zip` contains 37,335 journal events. The action bus source matched the local copy. The registry source differed, so the two-file stage uses the coordinator registry guard.

`stage-draw-factory-execution-contract-dec12.py` reproduces the guarded stage `draw-factory-execution-contract-dec12.zip`, SHA-256 `31d58d9c987724e342ab1a40956b961bb88ccedd11a159134196100896705e6f`. The registry validates its own keys before invoking the bus, and the bus requires already-registered keys to agree on the factory execution contract before extending the registration.

`draw-factory-execution-cases-dec12.json` supplies five language-independent cases. An independent Python mapping and a native Rust witness invoking the staged bus method agreed on same-contract registration, idempotence, rejection of a changed contract without partial registration, rejection of duplicate keys, and extension with an additional key. Native run `20261212T200344512Z-47253-3orto5` used a 1 GiB reservation. The fixture establishes admission semantics with a narrow registry and does not exercise job dispatch.

## Editor and archive declaration

The bounded native retained-editor ABI check rebuilt the action bus and advanced through app declaration and app builder. Its first failing boundary moved to the surface declaration, where the Viewer wrapper expected the archive hooks. The staged release App and Editor declarations predate the hook definitions available in the local archive implementation.

`stage-draw-archive-declaration-abi-dec12.py` composes those definitions and the Editor wrapper forwarding with the guarded retained declarations. The resulting three-file `draw-archive-declaration-abi-dec12.zip` has SHA-256 `92a7f2ceb632010ec5b45db8bf522cec1120383748f3fcbda01c18eadd588070`. The existing Viewer adapter and its separate archive behavior are outside this stage.

Run `20261212T200648431Z-49566-ksoaww` type-checked the updated surface and reached retained work, where the query method used `ArtifactToolCompletion` without importing it. `stage-draw-retained-work-import-dec12.py` stages the import from the same declaration used by the full-operation crate. Its one-file archive has SHA-256 `5d1640ab0b3afb1f3c71139414febd68b39b3b4a3e05a57316f4f9e778dc5763`.

The 2 GiB native run `20261212T200910977Z-52987-o73usp` type-checked the retained command across all 30 affected library units and emitted its metadata. Extending the same overlay to the full retained operation reaches the operation producer and fails on the missing `ArtifactReservedHostPort` declaration, run `20261212T201126551Z-55771-503mt6`. The full Draw editor plan requires 593 of 680 reachable units across 205 inputs, with one unit missing cached metadata. The fleet readback reported zero Ready workers, so the complete native product rebuild and browser verification remain open.

The [app exports stage](stage-draw-app-observer-exports-dec12.py) restores three existing local reexport lines and preserves the staged activation export. Its archive SHA-256 is `caa42c8dcc63aeeef244973070ed0527cda0862bcf2ab04a277ebba58df1e9aa`. It resolved the missing port in run `20261212T201623075Z-60890-ptmtvx`, exposing the older actor result lane and retained observer lifecycle. The [operation stage](stage-draw-operation-observer-life-dec12.py) brings across the observer field, retirement gating, retirement quote and cleanup, and converts the query invariant to the consuming API's error type. Its archive SHA-256 is `c6845e9788d468b9ad26ffc88bfbcfd8949c1c85a469317eef0356e124d4278a`. The bounded probe includes the release's actor wire source encoding `QueryResult` as tag 16. The resulting probe plan covers 42 affected library units.

Run `20261212T201902578Z-63057-cjchf6` type-checked the 42 affected units under a 2 GiB reservation and emitted native metadata for `semio_plugin_retained_command_operation`. This verifies the staged Rust source interface through the operation crate. It does not execute job publication or host page transport.

Run `20261212T202047877Z-64360-ca1wc0` extended the native check through `semio_plugin_runtime_ops` and emitted its metadata. It compiled the 56 affected units among the 424 reachable in that bounded runtime scope. This scope uses staged source and matching native dependencies. The full Draw editor, product component, and browser remain separate verification boundaries.

The [actor wire witness](draw-actor-wire-stage-dec12.test.ts) ran the existing seven protocol laws against the exact release TypeScript decoder and its neutral corpus. Independent byte framing and Ajv schema validation agreed, and every declared lane decoded and acknowledged. All seven passed in `20261212T202150023Z-65112-sre8nk`.

## Mounted raster and worker stack

The prior exact mounted stage reaches `ScopeCompiler::Walk` with a pending graph insertion and no reserved graph row. The real paged list quotes 108 work units to reserve the slot. Repeated 16-fuel turns therefore stall before the visible blob request. Splitting graph-row reservation moves the same stall to `ScopeCompiler::Roster`. Splitting both graph rows and roster nodes into header inspection, bound selection, and allocation lets the staged native tests complete acquisition, cancellation, and hidden-raster cache acceptance at 16 fuel. The draft archive has SHA-256 `323a30700481bc1549206bb67d600a15f8c6b90e3d5399bec63de0356d265509`.

A mounted Editor test with a visible inline image completed at 64 and 4,096 fuel, with a prepared scene containing the image, nonempty publication segments, and full retirement. At 16 and 63 fuel, the same test completes hydration and waits with artboard work present. The [artboard investigation](📓️mounted-artboard-fuel-boundary-2026-12-12.md) confirms the 64-fuel gate. The synchronous artboard step performs paged lookups and geometry operations without accepting a Work budget or returning a Work receipt. The [low-fuel reservation investigation](📓️mounted-raster-low-fuel-reservation-2026-12-12.md) records the separate open allocation-accounting review. External blob transport and pixel rendering remain unverified.

The corrected worker prototypes keep the vector job at its original address during funded close. The 2 MiB and 8 MiB same-thread probes passed cancellation at five phases, completed-plan transfer and close, and denial for short item, copy, or depth grants. The shared-close worker also returned the exact snapshot read and retired its store witness on a 2 MiB thread. The candidate recorded in the [stack ownership witness](draw-stack-ownership-witness-dec12.md) has SHA-256 `cb23135b860cac8ed6db56b4465a36c8623ddc7b11ef3952db7de6f656a8dd04`. Production integration still requires the raster and mounted owners to defer retirement until their own turns can fund it.

The [worker memory admission audit](worker-memory-admission-audit-dec12.md) found managed reservation and host enforcement already in place, with a historical graph-worker peak exceeding its admission forecast. The local memory sample during this work was normal. The Rust image had 0 B available and the host volume had 2.86 GiB available, so verification used the bounded native graph.

The [worker memory growth lifetime report](worker-growth-lifetime-dec12.md) records a reproduced stale-claim race and a staged fix with completion, cancellation, and normal-growth coverage.

No product source, local Git state, or replica publishing state changed. The staged files and probes are confined to this ticket.
