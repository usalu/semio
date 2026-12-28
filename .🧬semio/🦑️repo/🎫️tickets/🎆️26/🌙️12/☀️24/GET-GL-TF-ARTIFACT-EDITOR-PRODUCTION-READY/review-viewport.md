# Bug review: 3D viewport of the glTF editor (read-only, nothing run)

Path roots
- H = `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost`
- G = `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any`
- W = `🧰️framework/🔨️modules/♾️infinite/🌍️world/🎨️r3f` (tree-1 snapshot only)
- Files not in the backup were read in `/Users/ueli/semio-g1-m10-integration-2026-12-27/tree-1`.
- CONFIRMED = both sides of the path read in code. It does not mean seen in a browser.

## High

### 1. Selection and outliner hover never highlight in the viewport — CONFIRMED
- `G/👁️viewer/🧩️surface/🪟️viewport/🦀️.rs:123-125` publishes selected and hovered ids as `node-{n}`; instances are `id: node-{n}-{p}`, `interactionId: node-{n}` (`:74-76`).
- `H/🧱️instance-layers/🟦️.tsx:241` copies the ids as they are; `H/🧱️instance-layers/🪟️instance-chrome-store/🟦️.ts:103` (tree-1) tests `selectedIds.has(instance.id)`; same for hover. `H/🧱️instance-layers/🧩️instance-batch-layer/🟦️.tsx` (`slotById`, `paintRef`) also uses `instance.id`.
- Scenario: click a mesh or an outliner row. Result: no tint in 3D (only the local pointer hover works). `H/🔍️view-fit/🟦️.ts` already matches `interactionId`, so fit works while the highlight does not.
- Fix: in the chrome store snapshot, expand selected/hovered/preview ids to every instance whose `id` or `interactionId` matches (one map built per instances change); use the same for `dragged`/`activeId` in the partition and the batch slot map.

### 2. Small models open blank (near plane 0.2) — CONFIRMED
- `W/📐️projection/🎬️projection-rig/🟦️.tsx:22,24` fixes `near={0.2}`. `G/.../📷️camera/🦀️.rs` `framing` puts the eye at `2.87 × radius`, no lower bound except radius ≤ 1e-9.
- Scenario: a 6 cm model (Khronos Avocado, radius ≈ 0.04): eye at ≈ 0.11, everything is nearer than 0.2. Result: empty viewport. Clipped from radius ≈ 0.1 downwards, and on zooming in on any small part.
- Fix: derive `near` from the orbit distance next to the adaptive `far` (e.g. distance/1000), in `W/🧮️chunking-lod`; keep the CAD default when not needed.

### 3. No move/rotate/scale gizmo for glTF nodes — CONFIRMED
- `G/.../🪟️viewport/🦀️.rs:125` sends `world3d_selection_json("rectangle", ids, hovered)`: no `gumballActive`, `gumballTarget`, `transformMode`. No `gumball` string anywhere in the glTF plugin's Rust. The contract and acceptance row 6 require the gizmo.
- Second half, which will bite once Rust sends it: `H/🧱️instance-layers/🟦️.tsx:463` looks up `instanceRootsRef.get(selectedId)`; roots are keyed `node-{n}-{p}`, ids are `node-{n}`. Result: no live preview during the drag.
- Fix: publish the gumball members from the editor viewport; expand ids as in 1.

### 4. Normal maps are inverted in Y on meshes without TANGENT — CONFIRMED
- `H/🎨️mesh-render/🧶️surface-material/🟦️.ts:80-85` sets `normalScale (s, s)` regardless of tangents. three.js r182 `GLTFLoader.assignFinalMaterial` negates `normalScale.y` and `clearcoatNormalScale.y` when the geometry has no tangent attribute (checked in the r182 source).
- Scenario: most glTF files with a normal map and no tangents. Result: bumps lit as dents along V.
- Fix: in `buildWorldMeshAppearance`, negate both y scales when `!geometry.hasAttribute("tangent")`; add this case to the GLTFLoader comparison test.

### 5. Meshes without NORMAL are smooth shaded — CONFIRMED
- `G/.../🧵️body/🦀️.rs` omits `normals`; `H/🎨️mesh-render/🔺️mesh-geometry-and-appearance/🟦️.ts:95` calls `computeVertexNormals()` on the indexed geometry. glTF requires flat normals; GLTFLoader sets `flatShading`.
- Scenario: a box with 8 shared vertices and no normals. Result: a blob-shaded cube.
- Fix: mark the geometry and set `material.flatShading = true` when the body had no normals (also morphed).

### 6. A legal or slightly-off material value makes the whole primitive disappear — CONFIRMED
- `G/.../🎨️material/🦀️.rs` `extensions` passes coefficients unclamped; `H/.../🧶️surface-material/🟦️.ts:43-46,101` throws outside the range; `H/🧱️instance-layers/🟦️.tsx` then draws `emptyMeshVisuals` (nothing).
- Scenario: `KHR_materials_ior {ior: 0}` (a value the extension defines) or `specularFactor: 1.2`. Result: the mesh is invisible; three.js shows it.
- Fix: clamp on the host or in Rust with a finding; treat ior 0 explicitly; never drop geometry for a material fault.

### 7. "Opaque" PNG export is transparent — CONFIRMED
- The glTF environment has no `background`, so the canvas is `alpha: true` with no scene background (`H/🟦️.tsx` `background=`/`gl=`; page colour shows through CSS). `H/🖼️picture/🟦️.ts:72-75` only changes anything when `transparent` is true.
- Scenario: export with "Transparent background" off, or in dark mode. Result: identical transparent PNG; acceptance row 14 fails.
- Fix: for `!transparent` and no scene background, set a clear colour (resolved theme background) with alpha 1 for that frame and restore it.

### 8. Looking through a glTF camera renders continuously — CONFIRMED
- `H/🎞️rig/🎭️stage/🟦️.ts:381-390` sets `camera.near/far` to the file's values at each draw. `W/🧮️chunking-lod/🟦️.tsx:470-478` (tree-1) resets `far` to ≥ 524288 in `useFrame` whenever it differs, then `invalidate()`.
- Scenario: pick a camera in the bar, paused. Result: endless 60 fps redraw (with a skinned scene, full deform per frame); contract says nothing draws while paused.
- Fix: flag the camera as externally owned (`userData`) and skip the far adaptation; same flag for any other per-frame projection writer.

## Medium

### 9. Grid toggle does nothing — CONFIRMED
`G/.../🪟️viewport/🦀️.rs:93` writes `environmentJson.grid`; the host never reads it (`WorldEnvironmentRecord` has no `grid`; `H/🟦️.tsx:407` uses `lod.showLodGrid ?? true` and Rust sends no `lodJson`). Fix: read `environment.grid` into `showLodGrid`, or publish `lodJson`.

### 10. Textures can stay missing on documents with more than 512 instances — PLAUSIBLE (timing)
`H/🧱️instance-layers/🧩️instance-batch-layer/🟦️.tsx:63` draws `appearance.materials` but, unlike `PaintTexturedMesh`, never subscribes to `appearance.listeners`. With `frameloop="demand"`, a texture that decodes after the batch fill ends assigns the map and nothing redraws until the next interaction. The status pane subscription only re-renders DOM. Fix: subscribe and `invalidate()` in `WorldInstanceBatchDraw`.

### 11. Hidden light nodes keep shining; hidden cameras stay listed — CONFIRMED
`G/.../🪟️viewport/🦀️.rs:121` sends `rig_json(&assembly.rig)` unfiltered; `G/.../🦴️rig/🦀️.rs:148` collects all visible-scene nodes, ignoring view `hidden`. The stage adds every light (`🎭️stage/🟦️.ts:125`). Fix: filter lights and cameras by `hidden` when building the lane (lane cache already keys on `hidden`).

### 12. Framing ignores viewport aspect, and edits move an untouched camera — CONFIRMED (code)
`framing` uses the vertical fov only; the host has no `fitJson` to correct it. At 360 px portrait (aspect ≈ 0.45) the needed distance is ≈ 5.4 r, the given one 2.87 r: model cropped left and right. Also `🪟️viewport/🦀️.rs:124` recomputes the pose from current bounds while `config.camera` is empty, so editing a node before first orbiting changes `cameraJson` and the host reattaches the camera (view jumps). Fix: publish a fit record and let the host frame once per document.

### 13. Texture loading progress is negative — CONFIRMED
`H/🎯️marquee-and-bridges/🟦️.tsx:125ff`: `<progress value={textures.size - pending} max={textures.size}>`; `appearance.textures` is filled only by `legacyTexture`, shared image leases go to `leases`. glTF: `max=0`, `value=-n`. Fix: count `leases.length + textures.size`.

## Low

14. `overlay` shading draws no wire on batched instances (> 512): the batch layer has no `worldWireOverlayMaterial` pass (`instance-batch-layer/🟦️.tsx:62-63`). CONFIRMED.
15. Without WebGL 2, `WorldCanvas` is not mounted but `H/🎞️rig/🟦️.tsx:48` retries `requestAnimationFrame(attach)` forever for a rig that needs a stage. CONFIRMED.
16. Scrubber keyboard step is 1 ms (`🎛️transport-bar/🟦️.tsx:22`, `step={0.001}`), so arrows do not visibly move; its value text uses `toFixed`, so German hears "1.25" instead of "1,25". CONFIRMED (step), PLAUSIBLE (spoken text).

## Checked and matching
Rig lane, material, sampler, texture-transform, mesh-body and image-body member names; camelCase vs Rust derives; null vs absent for `range`, `aspectRatio`, `zfar`; Z-up `frame` and instance matrices; skin matrix chain; CUBICSPLINE layout; texture colour spaces and `flipY=false`; mirrored instances kept out of batches.

## Not checked
- Nothing run or seen; no type check.
- three.js, R3F and three-mesh-bvh are not installed in either copy: only GLTFLoader (r182) and the R3F v9.5 renderer were read from upstream.
- lowpoly/cad regression: no pre-change copy to diff. Shared-host changes worth a visual pass: `FrontSide` unless `doubleSided`, `metallic`/`roughness` default 1 for records with materials, no default edges for typed bodies, selection now tints authored materials instead of repainting, first-hit-only BVH raycast above 100k triangles.
- 1M triangles / 10,000 nodes timing, 360 px bar layout, screen reader, dark-mode contrast: need a browser. `.story.tsx` read only.
