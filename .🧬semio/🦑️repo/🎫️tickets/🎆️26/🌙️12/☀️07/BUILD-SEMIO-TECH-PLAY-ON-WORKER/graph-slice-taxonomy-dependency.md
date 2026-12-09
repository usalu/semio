# Graph slice misses taxonomy generator owners of the release pipeline

## Symptom

`repo run @semio-tech/semio-tech-play:build` planned ("graph: plan answered and verified", "tasks: 1 stale"), then failed in the execution phase with
`Unknown build task dependency: @semio-tech/semio-tech-play:build:prototype depends on @semio-tech/draw-drawing-rs:graph-generate, but project @semio-tech/draw-drawing-rs is not in the build graph`.

## Where it is thrown

`🧮️task-model/🟦️.ts` (`planBuildTasksV1`, `add`) throws it when a `dependsOn` entry names a project that is not in the (sliced) graph.
The same check exists in `task-model/dry-run/🦀️.rs` and the bazel script.

## Where the dependency comes from

1. `play:build` is a release orchestrator (`metadata.semio.release`, `orchestrator: true`). Its authored `dependsOn` is empty.
2. During graph assembly (`📦️project-nodes/🟨️.mjs`, `inferProjectBodyTrackedV1`) `withReleasePipelinePreparation`
   (`🧩️component-targets/🟨️.mjs`) adds to `build.dependsOn` the release prerequisites plus the generator target of every
   taxonomy contract (`🔣️taxonomy.json` `generatorContracts`, selected by `nativeConsumers`) that a component crate or job root of the pipeline
   compiles with Cargo. `draw-drawing-graph` (`@semio-tech/draw-drawing-rs:graph-generate`) is one of nine.
3. `build:prototype` is only the default mode id of a target without configurations (`modeOnly`); it is not part of the bug.

## Root cause

The graph slice for a single task is not computed by `sliceClosureV1` alone. Before any fragment is read, the owner admission closure
(`🚪️admission/🟦️.ts`, `closeBuildOwnerAdmissionV1`) decides which owners are inferred at all. It follows `value.project.targets[t].dependsOn`
of the observation made by `discoverBuildOwnerAdmissionFactsV1` (`📥️inference/🔎️owner-discovery/🟨️.mjs`).

That discovery applied `withNativePreparation` to the selected native targets but never `withReleasePipelinePreparation`. So the admission saw
`play:build` with the authored (empty) `dependsOn`, never admitted `draw-drawing-rs` and the other generator owners, while assembly and
execution (which read the assembled `build` target) derived the dependency. The slice and the execution-time derivation disagreed.

## Fix

`🔎️owner-discovery/🟨️.mjs`: after native preparation, the selected targets that declare `metadata.semio.release` are passed through
`withReleasePipelinePreparation`, with the component crate roots derived from the registry (`registryComponentRootsV1`: Cargo manifests of
the registered owners and their native roots, the same set the assembly derives from the discovered manifests). The admission closure
then follows the generator targets and admits their owners, so slice and execution agree. No special case for the draw project.

## Test

`🧪️tests/🕸️graph/🌱️native-scope/🟦️.ts`: new test "actual owner discovery gives a release pipeline the generator prerequisites of its component
crates so the owner closure admits their producers". It runs the real discovery function and the real `closeBuildOwnerAdmissionV1` over a
registry with a release orchestrator, a Cargo component crate, a generator owner and an unrelated owner; it expects the generator owner
and the prerequisite owner to be admitted and the unrelated one not. Before the fix the generator owner was missing.

## Verification

- `repo test-file` on `build/🧪️tests/🕸️graph/🌱️native-scope/🟦️.ts`: 5 pass, 0 fail (includes the new test).
- `build/🕸️graph/🚪️admission/🧪️tests/🟦️.ts`, owner-discovery `🔁️observation` and `🔁️authority-round`: pass.
- `build/🧪️tests/🕸️graph/🎯️source-demand/🟦️.ts`: 11 of 34 fail with `authored is not defined`, `targetWorkClassV1 is not a function`,
  `implementationFiles` undefined and similar. These harnesses extract the source of `discoverBuildOwnerAdmissionFactsV1` or other functions into a
  `new Function` with hand-listed ports and do not match the code already in HEAD (`authored`, `nativeAuthoredDiscoveryV1`); none of the errors
  touches the added lines. Not caused by this change, not fixed here.
- Not run: the full play build and a plan-only `repo inputs` (the graph read of the snapshot is the expensive part). Next step for the coordinator:
  rerun `repo run @semio-tech/semio-tech-play:build`; the slice should now contain the nine `graph-generate` owners.
- Residual risk: `registryComponentRootsV1` derives the component crates from registry owner manifests and native roots; if a component crate
  exists without a registry owner or native root, assembly and admission would again differ for that crate.
