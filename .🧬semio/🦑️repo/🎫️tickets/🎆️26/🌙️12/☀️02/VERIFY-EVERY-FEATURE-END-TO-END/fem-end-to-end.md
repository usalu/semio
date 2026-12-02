# FEM End-to-End Verification

The locked prototype component built successfully and ran through the repository's browser bridge in local Chromium previews. The final archive component was `bf2c2e002b2a29403e3a7d06c8665499d8103d90e4462dbccf09a9cdec39d939`. The updated authored descriptor pair passed the repository's canonical semantic Pack and JSON verification.

## Edited archive import

The 2D and 3D editors exported an edited model, accepted a second edit, then imported the archive through the file chooser. The successor restored the exact archived X coordinate, the original entity counts, and a settled solve. In 2D the coordinate returned from 4.25 to 4.125 and converged at 23 of 512 iterations. In 3D it returned from 10.25 to 10.125 and settled at `Case: dead`.

Both outgoing actors had active local interaction query history. In the successful traces, successor actor 2 remained readable and predecessor actor 1 was no longer traceable. Both passive tests exited zero with local interaction reads enabled and no fatal browser errors. The 3D replay also passed while selecting the node during the import. The earlier red replays restored the same data but retained the predecessor with a zero-progress close fault. [Archive investigation](fem-edited-archive-cleanup.md)

## Modeling and analysis

- **2D recovery.** On diagnostic-free component `0e3c3c0d…`, removing all four supports ended in a terminal analysis failure. Four separate Undos restored the exact restraints and selected result source and converged in 15.34 seconds. The roster and eight actions passed independent Ajv validation. The batch removal and single-Undo control also passed on `d82865dd…`. [2D recovery report](fem-2d-io-recovery.md)
- **2D region authoring.** Leaving Mesh Size empty created a 4×4 region with a saved mesh size of 1.429. Explicit size 1 preserved the original region and showed the localized instruction to use 1.422 or larger. [Region metadata and verification](fem2d-region-default.md)
- **3D results.** Increasing deformation scale from 300 to 500 moved the measured Results node by the expected ratio, left the Model node fixed, and started zero solver jobs. The geometry check passed again on the final staged component in full Chromium with Vulkan enabled. Modal Count 3→4 started a new job and settled. Removing all eight supports produced a terminal failure, and Undo restored all eight and returned to solved Dead Load. [Deformation geometry](fem-3d-deformation-geometry.md) [Analysis failure and recovery](fem-3d-queued-analysis-trace.md)

## Editor and viewer interaction

The staged 2D editor passed all ten transform checks, including interaction cancellation and Focus with preserved wheel zoom. Both editors passed Copy → Paste and Cut → Paste. The 2D replay kept Lasso Select armed. The complete standalone viewer matrices passed nine 2D and ten 3D checks. The recorded browser runs also cover edits, command authoring, Results sources and modes, playback, history, and example switching. [Expanded browser evidence](fem-expanded-workflows.md)

## Verification scope

Verification used local Chromium previews on Windows. After the loopback proxy repair, the 2D and 3D editors received FEM snapshots and heartbeats over WebSockets and reached settled solutions with zero socket errors. The WGPU action changes type-checked, and an independent SQLite evaluator passed all six checkpoint ordering cases. Managed browser publication, an actual Windows native window, and runs on other operating systems remain pending. [Preview transport follow-up](repository-resume-verification.md#fem-preview-transport) [Browser WGPU readiness](fem-browser-wgpu-readiness.md) [Native WGPU build](fem-native-wgpu-route.md)

After separating the WGPU and React startup imports, a fresh React Vite host and real FEM component passed the full Chromium geometry replay. Results deformation responded to scale 300→500 within `1.0681e-15` scene units, the Model node stayed at `[8, 10, 5.6]`, and the final settle assertion passed. [Geometry replay](fem-deformation-geometry.mjs)

The locally built Rust WGPU browser renderer reached readiness with an older, repository-issued FEM package in both dimensions. The snapshot repair passed all 52 native WGPU laws. The subsequent roster handback correction passed two native laws and eight reference tests. Chromium then acquired the canvas and published an accepted chrome generation for both variants. The 2D frame submitted 1,060 vector triangles, and the 3D frame drew the two World3d grids with zero model mesh draws. The corrected physical editor replays and 3D geometry investigation are in progress. [Browser WGPU verification](fem-browser-wgpu-readiness.md) [Native snapshot regression](fem-wgpu-snapshot-authority.md) [Roster handback and GPU trace](fem-wgpu-roster-handback.md)

The current native WGPU law binary passed all 53 tests with a larger test-thread stack. The merged Worker passed 19 driver tests and the package integration suite passed all 31 tests with its extended diagnostic timeout. Chromium confirmed that both 2D analysis jobs reached done and four UI refresh requests entered Rust. The accepted UI remained on generation 1 in the older renderer. The Rust frame now keeps its supersession outcome while the interaction state is checked out. The 3D bridge now adopts its own sealed geometry lease. Both repairs still require the newly linked browser replay. [Frame supersession](fem-wgpu-frame-supersession.md) [World3D geometry](fem-wgpu-3d-primitive-ingress.md) [Compiler verification](detached-compiler-verification.md)
