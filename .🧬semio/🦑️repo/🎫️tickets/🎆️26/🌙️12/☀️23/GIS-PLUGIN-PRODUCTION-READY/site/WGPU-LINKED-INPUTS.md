# WGPU linked inputs audit

At 18:56 UTC both `🎞️frame-worker/🔗️linked-artifacts/🟦️.ts` and `🐚️plugin-bridge/🔗️linked-read/🟦️.ts` under `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu` were absent. Seven importing files initially named four functions: `installWgpuLinkedArtifacts`, `retireWgpuLinkedArtifacts`, `createWgpuLinkedReads`, and `offerWgpuLinkedRead`. A scoped scan of framework modules and the renderer for these exact names found only those imports and uses, no implementations or generator references. The 23–26 December ticket markdown scan found no linked-input ownership record. This does not establish that no body exists outside the scanned sources or in another worker’s in-flight change.

The frame worker calls installation at boot and retirement at close. The plugin bridge routes effects through `offerWgpuLinkedRead` before other effect handling. The loader initially constructed linked reads with completion capture, publication, and error reporting; the plugin handle admits and retires instances. These are lifecycle and effect-routing contracts, so substituting empty modules would not recover the feature.

The tree changed during this audit: between 18:56:04 and 18:57:22 UTC the loader’s linked-read import and construction disappeared, while both target directories remained absent and the other import sites remained. The seven importers initially observed therefore became six, with `linkedReads` references still in the plugin handle. This is evidence of active shared WIP, not proof of a particular author or intended design.

Canonical recovery cannot be determined from the current tree. Coordinate with the owner of the linked-input work and let that work settle, then restore its actual owned implementations and verify the entire lifecycle and effect route against its intended contracts. Reinspect imports before any change. No source files were edited and no tests or builds were run in this audit.


The 19:28 UTC reload found the newly authored linked-read port and lifecycle tests. Both frame-worker setup and shutdown still import the absent linked-artifacts implementation. The release work left those owner-controlled edits untouched. Pages uses the React renderer for both applications.
