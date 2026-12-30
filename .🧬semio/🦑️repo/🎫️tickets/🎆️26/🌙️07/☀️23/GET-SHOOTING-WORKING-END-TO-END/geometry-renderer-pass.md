# Shooting geometry renderer pass

Shooting sends a material override on every shot. The browser renderer previously used one new opaque material for each mesh. This discarded glTF alpha, other material slots and textures. It now applies the authored finish to per-source clones while preserving the original material classes and material grouping. The render releases temporary material instances on completion and cancellation. The PNG surface pass carries alpha map and depth flags forward.

A hidden source layer previously left geometry in the model used for section tolerances, contact detection, texture analysis and auto-fit. The drawing now filters these primitives before baking or cutting, and includes the exclusion set in its geometry cache key. With an exclusion active, parallel and perspective camera fits derive their bounds from the visible drawing layers. The bounds cache retains only the latest framing per source. The regression fixture moves the excluded object 1,000,000 units from the section so it reproduces the lost cap and the bad fit. Both outputs now match a scene with that object physically removed.

Section hatch selection uses stable local-coordinate width estimates. See `📝️section-width-precision.md` for the precision vectors and the independent area oracle. The separate attachment admission work is recorded in `📝️shooting-brep-admission.md`.

## Verification

- 93 React host-port Bun tests passed, including authored glTF `BLEND` through the Three.js decoder, exact SVG opacity, hidden-layer cap and both camera fits, section accuracy against Manifold and Three.js, and bounded 100,000-triangle work. Repo run `20261230T035709237Z-30174-ixswd5`.
- 98 renderer clean-drawing, section drawing, and line-visibility cases passed. Tests include rasterized SVG checked with Sharp, ray-based visibility with Three.js, perspective and orthographic projection, and a certified edge hidden-interval case.
- 4 Chromium raster agreement cases passed, checking near-coplanar depth, section faces, SVG and PNG agreement, responsive previews and full export dimensions. Sharp read the expected alpha byte from the WebGL export with a finish override.
- Renderer Vitest passed the native B-rep attachment admission case with malformed and valid attachment vectors and the Three.js oracle. Rust admission verification is separate.

## Remaining release scope

The currently installed local Pages checkout is the previously accepted renderer and core. Staging and exact receipt browser acceptance are required for these edits. The renderer test suite covers certified rational edge projection against tessellated occluders. Native CAD file import and exact curved-face occlusion require source surfaces and trim loops that the current GLB attachment does not contain. Existing controls can exclude named source layers inside one active GLB. The live render request still selects a single active document asset, so multi-asset assembly composition, per-object opacity controls, and solid cutter subtraction remain open. The existing arbitrary section plane has editable world-space origin, normal, hatch and fill.

## Current staging state

The installed receipt remains `a463829170d3f5abfbf79b988a19f95ba59782db5b606796949e0a9d6114a673`. Its optimized core remains `826cf9f5ca744bf6164ac88f5f6826efad189d5682fe3d2ae27fd697e6dea23b`. The baseline browser diagnostic imported the layered GLB and exposed both source layers. Its SVG rendered the authored translucent layer without the expected `fill-opacity`. The new Chromium raster case reads the correct encoded alpha through Sharp, while the React SVG regression confirms exact retained alpha.

The first staging attempt was stopped before the bundler started because a candidate path would exceed 256 UTF-16 units. The short-path replacement `20261230T040510412Z-53828-lw1gwc` completed checkout and core preflight and waits for repository memory admission. It uses the previously verified renderer cut, pins the handover correction and the four renderer runtime edits, and excludes the separate unbuilt Rust B-rep change. See `renderer-stage-preflight.md` for the overlay and proof. The physical Pages checkout has the earlier accepted build. No new package, commit or push was produced in this pass at the time of this update.

## Supervised continuation

The red end-to-end baseline is run `20261230T040840323Z-64896-opkcvr`: the fixture imported, the named layers and section controls worked and all four exports completed, then the check rejected the missing authored alpha. Geometry acceptance now waits for the actual decoded drawing and uses the existing interceptable HTML file chooser path in Chromium. It retains the transform, section, and archive reopen assertions.

The stage's fingerprint reservation completed. Its bundling reservation is still waiting for managed memory with no eligible fleet worker. Session `89053` watches the exact stage and will run the receipt-bound feature and full browser suites, followed by the normal Pages installer only if all gates pass. An independent backup matches the current physical receipt. The supervised transition tests reject installation on either feature or general acceptance failure.

The subsequent React large-model fitted frustum fix passed four Three.js-oracle cases and is documented in `📝️fitted-camera-frustum.md`. Like the B-rep admission work, it belongs to a later build and is outside the pinned current cohort. Native frustum parity and user-set per-layer opacity are being developed separately.
