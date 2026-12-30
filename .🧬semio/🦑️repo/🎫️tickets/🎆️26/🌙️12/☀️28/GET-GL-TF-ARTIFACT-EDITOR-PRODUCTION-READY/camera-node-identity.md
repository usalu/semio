# Stable camera mounts in the editor viewport

The mounted glTF editor now publishes each camera's existing document node identity as its navigation ID. The camera's positional node index remains available to the renderer for animation and pose lookup. Reordering two camera mounts with identical names, lenses and transforms keeps the selected mount. Deleting the selected mount restores the free-view camera even when another mount has the same appearance.

The viewport lane cache now includes the compact node lineage for scenes with cameras. A reorder of identical mounts can produce the same glTF content revision, so the lineage is required to distinguish their projected navigation IDs. Cache hits reuse the prepared lane. Initial cameras use their original node identities. Rigs that supply only positional IDs still use the name, projection and transform matching checked by the previous tests.

Both authoritative-ID viewport regressions failed before the renderer change. All 28 mounted transport and viewport tests passed after it. The two new cases compare the selected GLTF camera and the actual Three.js camera transform and projection. The compiled Rust leaf harness exercised the exact production lineage, camera ID and cache functions in four fixture states, with an independent Python oracle and two invalid lineage length cases. The cache reused repeated keys and resolved different lineages at the same revision. The four affected Rust sources passed syntax parsing.

The full native camera assembly law has been authored and remains unrun. The source-matched native jobs and the guarded Pages build are still waiting for admissible capacity. The Pages checkout holds only its setup files.
