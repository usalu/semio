# Decoded GLB clone texture recovery

A binary GLB with embedded PNG was decoded by the real GLTFLoader and cloned by the production cloneWorldGlbSurface function into two independent Chromium WebGL2 viewports. Their cloned textures were distinct but shared the loader-owned source. Both rendered red before and after the first viewport lost its context; the second continued rendering during the loss and after the first clone was released. The loader texture received no dispose event and its decoded image remained available.

With no loss retirement, releasing the affected clone produced GL errors [1282, 0]. Calling the production retireWorldGlbSurfaceGpu on the affected clone in the loss event produced clone texture disposal counts [1, 0], and later releasing both clones produced [0, 0] in both renderers.

A second real GLB used KHR_materials_clearcoat and TEXCOORD_4. GLTFLoader exposed texcoord_4, the clone installed uv4, and its clearcoat texture had channel 4, linear color space, and clone ownership. The physical-material shader compiled and drew [245, 0, 0, 255] consistently through restoration; the same scoped release checks passed.

Run repo tools exec --light bun -- <ticket>/glb-texture-recovery-browser-check.ts from the workspace root. The harness imports the actual GLB module; it supplies a Bun browser-bundling compatibility shim for an unrelated URL worker and promise helper.


## Material fidelity and fallback lighting

The GLB preview now preserves authored physical materials even when their base shading uses glTF defaults. Core and extension maps each receive the proper colour space, and the same UV remapping covers clearcoat, transmission, sheen, specular, iridescence, and anisotropy maps. Extra UV channels are declared in the shader. Clones own their texture objects and any geometry added for an extra UV alias. The loader's source geometry and images remain available to other clones.

The two new Bun regressions initially failed because default base shading suppressed authored clearcoat and because channel four was missing from cloned geometry. Both passed after the change. The adjacent material and view tests passed 27 cases. In Chromium, the real decoded GLB used TEXCOORD_4 for clearcoat, drew through the physical shader, and recovered from context loss without a stale texture release. A second viewport and the loader-owned image remained usable.

The GLB fallback lighting now owns its prefiltered environment target per renderer and retires it during context loss. Chromium verified that a restored metallic surface received a fresh light, drew identical pixels, and produced zero WebGL errors. The test owns its geometry independently and retires that geometry during its synthetic loss event. See `glb-metal-recovery-browser-check.ts`.
