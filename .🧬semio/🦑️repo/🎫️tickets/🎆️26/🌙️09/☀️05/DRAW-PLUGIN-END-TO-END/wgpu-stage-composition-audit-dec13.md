# WGPU Stage Composition Audit

All nine archives were inspected read-only. Digests below are the first 12 hexadecimal characters of each staged file, not its base. Every overlapping candidate differs; no candidate is selected by file order alone.

Stages:
1. `wgpu-group-renderer-composed-dec13`
2. `wgpu-retained-primitive-backing-dec13`
3. `wgpu-retained-scene-frame-dec13`
4. `wgpu-present-commit-authority-dec13`
5. `wgpu-final-present-input-commit-dec13`
6. `wgpu-mounted-scene-transport-dec13`
7. `wgpu-canvas-final-frame-commit-dec13`
8. `wgpu-canvas-staged-hit-custody-dec13`
9. `wgpu-canvas-mounted-painter-payload-dec13-coordinator`

## All Overlapping Paths

- `🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/🖍️draw/🎮️execution/🎚️present-cursor-and-helpers/🦀️.rs` — 1: `da18a17d7064`, 4: `7e89b35ba8c5`
- `🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/🖍️draw/🎮️execution/🦀️.rs` — 1: `4bb0335d3229`, 4: `2a21d54ee065`
- `🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/🖍️draw/🎮️execution/🧷️prepared-upload-and-present-steps/🦀️.rs` — 1: `1b6d4b616617`, 4: `37b39343fa57`
- `🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/🖍️draw/🏷️types/📋️draw-list-and-retained-output/🦀️.rs` — 1: `a924a7514804`, 2: `871559e4684b`
- `🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/🖍️draw/🏷️types/📥️retained-append/🦀️.rs` — 1: `08f65de06401`, 3: `719fb1791e31`
- `🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/🖍️draw/🏷️types/🖊️draw-list-queries-and-push/🦀️.rs` — 1: `94ada69a86bf`, 2: `2479f25a3c6b`
- `🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/🖍️draw/🏷️types/🦀️.rs` — 1: `c2fb12d8a8c7`, 2: `21512fc33f0e`
- `🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/🖍️draw/🏷️types/🫥️group-alpha/🦀️.rs` — 1: `ea9f6302fd78`, 2: `c0303476d95c`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🧊️renderer/🧾️frame-build/🦀️.rs` — 1: `d4a0f9fbf29a`, 6: `4a9fadcfd00d`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🔬️wgpu-frame-job-unit/🦀️.rs` — 1: `0ea37e42ce3c`, 6: `f10454d9741c`
  - Base divergence: 1: `6c1b25666fcecaaf5f8f0d14f40c1deac9aa972e2de7465c2d22fcb0df9c75ce`, 6: `9b52a6fd1317da7b0a13e90d3e97c5c5b285c6cc666f4ed350b6095bedd072b6`
- `🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/⚙️engine/🏁️ui-state-and-presented-input/🦀️.rs` — 3: `56a0921c950b`, 5: `6cc643955c10`
- `🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/⚙️engine/🖥️frame-into-step-and-frame/🦀️.rs` — 3: `245d1c383a40`, 6: `d35a7666e94e`
- `🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/📨️scene_slots/🎁️frame-output/🦀️.rs` — 3: `2e030df69975`, 6: `bfd2ab059b80`, 7: `d2355b0a227d`, 8: `3d0b93eeb2f1`
  - New staged file; all declared bases are absent.
- `🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/📨️scene_slots/🦀️.rs` — 3: `1dfdb6e0780d`, 6: `39866b8ed799`
- `🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/🎟️prepared/🛡️presentation-gate/🦀️.rs` — 4: `3b97e842607e`, 5: `86eb276b28a6`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🧊️renderer/🖥️frame-presentation/🎬️present-step-inner/🦀️.rs` — 4: `3e36565d25c3`, 5: `7ebd404c3bea`, 6: `76c1576cd0ed`, 7: `5d2ea357a4c1`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🧊️renderer/🧠️app-runtime/🦀️.rs` — 6: `3f37b97f5cd3`, 8: `7387a1a6a038`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🎯️targets/🧊️wgpu/🖱️scene-interaction/🦀️.rs` — 6: `2affbf06ed77`, 7: `fea9c53d9425`, 8: `309ab0503c10`, 9: `76d9aad19854`

## Reconciliation

The frame-job unit test is the only overlap with differing declared bases: stages 1 and 6 bind distinct peer revisions. Capture and reconcile the authoritative current peer before combining. All other overlapping paths share a declared base or are newly staged; matching bases do not make competing edits composable by overwrite.

The three draw execution files combine group-compositor work from stage 1 with platform present reservations/receipt semantics from stage 4. The four draw type files combine group rendering with stage 2 primitive backing grants. Retained append combines stage 1 group/scissor changes with stage 3 retained scene changes. The frame-build owner combines stage 1 group cut and stage 6 scene-effect ownership and retirement. The UI state file combines stage 3 scene lifecycle with stage 5 input acceptance.

The frame-output module has four new-file variants: stage 3 defines the owner, stage 6 adds document batching, stage 7 adds checked canvas acceptance, and stage 8 makes prepared_mut available for staged hit custody. Stage 8 differs from stage 7 by that visibility change in the inspected candidate; preserve all preceding contracts. Scene slots and frame-into variants in stage 6 derive from stage 3 but still require source-matched validation.

The presenter has four variants: stages 4 and 5 stage platform/input acceptance; stage 6 carries frame effects but intentionally faults nonempty effects at BeginGpu; stage 7 removes that guard and nests canvas acceptance into the checked final surface callback. Preserve stage 7 behavior only with all of its required effect, witness, raster and close dependencies. The Interpreter source is four-way: stage 6 transport, stage 7 acceptance, stage 8 staged hit activation/rejection, and stage 9 payload/slot identity/raster handling. Stage 9 includes stage 8 additions in the inspected diff; reconcile rather than overwrite if any ancestor or peer has moved. The app-runtime overlap requires both stage 6 frame-effect transport and stage 8 hit-custody processing.

Ownership is not proved by matching text: preserve failed and uncommitted scene output until funded retirement, input candidate hit reservations through final acceptance, accepted dispatch and controller retirement, rejected producer ownership, and GPU attachment lifetime. The concrete painter payload, parser and final dispatch paths still require source-matched linking and lifecycle tests. No product file was edited and no build ran.
