# Composed scene exports

The browser export API encodes an already composed and tessellated playground scene in a dedicated worker as animated GLB, binary FBX, or neutral JSON. The GLB and FBX select the active scene and bake its active material variant; JSON preserves the neutral document. The worker reports encoder progress and is terminated on cancellation. It reuses the scene's master animation, including route motion and clip phases.

The language-agnostic feature and focused Vitest suite exercise signatures, neutral JSON, cancellation, and independent Three.js GLTFLoader and FBXLoader reads of the timeline and selected material. Two tests pass. A TypeScript check found no errors in the new module or tests; the project still reports unrelated existing framework UI and ModelViewer errors.
