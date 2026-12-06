# WGPU Transfer Draw Binding Gap

The transfer probe now requires a positive mesh draw trace after the observed imported graph transition and a positive frame census on the expected surface. It records this as `surfaceDrawn`, and records `importedMeshDrawn` as unknown. These aggregate observations reject empty scenes but can still reflect a different mesh or a stale frame.

The live World3d trace records aggregate scene-pass draws and instances for a surface; its `meshesHead` is a prefix of the producer payload, not the set of mesh IDs drawn. `dumpFrameStats` exposes aggregate per-window paint census, and `dumpMeshStats` exposes producer mesh and instance IDs without a shared frame revision or draw-to-mesh association. The existing pixel witness demonstrates a reversible hover response for the separate Box Shell interaction; it does not bind the transferred imported mesh and its reloaded revision.

An authentic fix needs an owner-issued frame observation tying the relevant surface, presented revision, actual drawn mesh ID and role together, or a reversible pixel witness driven by the imported mesh itself for both the import and reload. The ticket-only probe cannot create either authority. No acceptance result was weakened and no build or browser was started.

The probe also attempts clipped screenshots of the source, imported and reloaded preview rectangles for manual inspection. Each screenshot path or capture error is reported in the result; screenshots are not automatic pixel proof.

The existing reversible screenshot test targets a known `shell@solid` graph output and hover identity. The STL import creates an `imported-geometry` neuron with a `geometry` output, but there is no recorded evidence that the imported handle produces the same hover and pixel behavior, or that its image belongs to the imported or reloaded revision. Substituting guessed IDs would not establish that relationship.

The production trace seam is `world3d_surface_debug_log` in the WGPU Scenes scene-render entry: the current `ScenePass3d` already carries each draw's `mesh_key`, `mesh_version` and instances, but its diagnostic emits only aggregate counts. A bounded owner-issued observation should bind the surface and drawn mesh identity and role to the actual scene or presentation revision. If presented pixels are required, it must also bind the GPU presentation witness to that revision. Regression cases should reject zero draws, an unrelated gumball draw, a prior-revision draw and a stale post-publication frame, and accept the matching imported and reloaded revisions.
