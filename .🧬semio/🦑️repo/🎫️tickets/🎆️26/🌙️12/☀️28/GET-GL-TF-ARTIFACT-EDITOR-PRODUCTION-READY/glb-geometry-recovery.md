# GLB geometry recovery audit

The production cloneWorldGlbSurface keeps the loader geometry shared when the required UV attributes already exist. It creates and owns a separate geometry only when a texture coordinate needs remapping. retireWorldGlbSurfaceGpu and disposeWorldGlbSurface dispose only that owned set; the GlbInstanceMesh cleanup invokes those helpers, and React Three Fiber does not automatically dispose a primitive object. Loader cache eviction calls useLoader.clear, whose suspend-react implementation removes the cache entry without disposing its response. No editor path disposing the shared loader geometry was found in the inspected GLB instance or cache paths.

Chromium WebGL2 rendered a decoded GLB in two viewports. For the ordinary shared geometry, production clone loss and release caused no source geometry disposal; an additional deliberate source.geometry.dispose() after restoration returned [1282, 0] from the affected and unaffected renderer contexts. This explicit disposal is an experimental control, not an observed editor action.

For a clearcoat TEXCOORD_4 GLB, each clone owned the remapped geometry. When its textures alone were retired during loss, releasing the clone after restoration produced [1282, 0]. The production retireWorldGlbSurfaceGpu retires both texture and owned geometry during loss, and clone release then returned [0, 0]. Both viewports rendered correctly throughout.

Run repo tools exec --light bun -- <ticket>/glb-geometry-recovery-browser-check.ts from the workspace root.
