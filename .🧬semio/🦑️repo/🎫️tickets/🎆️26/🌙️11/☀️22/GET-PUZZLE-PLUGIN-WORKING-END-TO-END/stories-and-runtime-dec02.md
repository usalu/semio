# Puzzle story builds and runtime recovery

The [delivery probe](probe-puzzle-wasm-delivery.ts) built the authored 2D fixtures, 3D world, and 5D timeline stories together with the production Board factory. It uses the managed Vite resolver and the retained ticket-local engine. The production Storybook configuration removes in-source Vitest branches and bundles workers as ES modules. With those settings applied to the probe, Vite emitted all four entries and one 137,973,819-byte Puzzle engine asset. The Board probe then opened all four registered sessions from that same multi-entry bundle, with one Wasm load and all seven renderer assets. Playwright and registered Storybook serving remain open.

The 3D and 5D geometry checks used the production JCO bridge with the retained December 1 component. They loaded genesis archives, ran real `addObjectKind` and `addPartKind` commands, and each produced four result pages and undoable history. The tests independently decoded the persisted operations, retired the instances, and closed the Original sources. The retained component predates the final 3D alias and current runtime edits. [Component hashes and checks](guest-geometry-recheck-2026-12-02.md)

The registered wasm-bindgen tool selected the rebuilt exact-version CLI through the authored `SEMIO_TOOL_WASM_BINDGEN` override. The fixture's producer revision confirms selection. Running the same registered executable with its normal web flags and a 5,700 MB admission on the retained debug-stripped core received SIGTERM before producing a package. Repo doctor reported approximately 8,947 MB of used swap and active swap-out. The previously generated library-driver package remains the successful browser-engine input.

## Construction deadline change

The StepContext readiness predicate now carries per-invocation provenance into construction. When readiness recorded a deadline, the producer never entered, and the Source receipt contains only an empty borrowed cancellation, the admission can settle and retry it under its original custody. A real sampled cancellation takes precedence. Candidate, child and independent refusal cases retain their existing handling. The focused runtime laws cover both deadline resume and genuine cancellation. Re-entry after a candidate is born remains open.

The earlier focused Repo requests were stopped because they captured older source. The runtime agent is monitoring a fresh request under handle `g23:87`. The native 2D workspace run in session `19169` began before the job changes and advanced through at least 636 crate compilation starts. It still has no test verdict and cannot certify later library-source edits. [Runtime investigation](runtime-followup-2026-12-02.md)

## Remaining acceptance

Current-source component and browser WASM builds, managed publication, registered activation, live Playwright and localized editor lifecycles, and the full native and source-gate matrix remain open. The graph service reported one additional completed plan, but no sealed query result for Puzzle. A host warden cancellation interrupted the scoped query, so no activation was restarted.
