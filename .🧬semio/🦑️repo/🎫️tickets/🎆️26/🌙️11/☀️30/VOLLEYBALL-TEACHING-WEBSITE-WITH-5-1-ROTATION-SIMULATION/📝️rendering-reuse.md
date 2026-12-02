# Rendering and Reuse Findings for the Volleyball Teaching Website

Read-only research. Paths are relative to `/Users/ueli/Documents/semio`. Staffage is `🎓️teaching/🏛️architecture/🧍️staffage`, framework is `🧰️framework`.

## 1. Staffage: how the 3D model view is rendered today

**Two renderers exist.** The 2D figure is inline SVG. The 3D view is the framework's own WebGL2 viewer.

- 2D figure: `🎯️targets/⚛️react/🔨️modules/🧍️figure/🟦️.tsx` (`StaffageFigure`) draws evaluated geometry as inline SVG via `🧮️pipeline` (`inlineSvg`, `frameOf`). Not GPU.
- 3D view: `🎯️targets/⚛️react/🔨️modules/🧊️spatial/🖥️stage/🟦️.ts` (`ModelStage`) creates a framework `ModelViewer` (`new ModelViewer({ canvas, strings, backend, fallback: true, preset, ... })`, around line 474). It uses `createWebGl2Backend` by default, with a software rasteriser fallback (`🧰️framework/.../🖥️viewer/🖼️software`).
- 3D projection helpers: `🧊️spatial/🌊️projection/🟦️.ts` (`viewerProjection`).
- Playground: `🧪️playground/🧊️model/🟦️.tsx` also mounts `ModelViewer`.

**Evaluation API** (`🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/`):

- `🧮️evaluation/🟦️.ts:1239`: `export function evaluate(asset: Asset, query: EvaluationQuery, selector?: RepresentationSelector, styling?: Styling): EvaluatedState`
- `🧮️evaluation/🟦️.ts:1217`: `export function sampleOf(asset: Asset, query: EvaluationQuery): Sample`
- `🔗️contracts/🟦️.ts:16`: `export type EvaluationQuery = { kind: "pose"; pose: Slug; timeS?: number } | { kind: "clip"; clip: Slug; timeS: number } | { kind: "transition"; from: Slug; to: Slug; durationS: number; timeS: number }`
- `🎞️animation/🟦️.ts`: `sampleClip(asset, clip, timeS): Sample` (line 521), `samplePose(asset, pose): Sample` (535), `transition(asset, from, to, durationS): Clip` (543), `sampleTrack` (154), `locate` (102), `hermite` (144), `PLANT_HZ = 240` (18), `frameAt` (62), `playbackFrame` (70).
- `🦴️rig/🟦️.ts`: `solveChain(rig, offsets, root): Record<Slug, SolvedFrame>` (243), `solveFrames` (237), `restFrames` (248), `solveRig` (120). This is a 3D bone chain; the 2D views are projections of it.

**3D model construction** (`🧊️volume/🟦️.ts`):

- `modelOf(asset, options: ModelOptions, operation?): Promise<ModelDocument>` (line 401), where `ModelOptions = SharedModelOptions & StyleOptions & { scale: number; view: View }`.
- `modelOfAsset(asset, options: AssetModelOptions, operation?)` (431).
- `🧊️volume/🥽️posed/🟦️.ts`: `copyMesh(solid, quality)` (18) and `posedFrames(asset, bones)` (74). Tessellation is cached per geometry (`MESHES` map).
- Tessellation comes from the framework kernel: `tessellateSolid`, `tessellate`, `revolveOutline`, `loftFrames`.

**Per-frame cost (what I could establish):**

- `evaluate` is a full deterministic evaluation, not a cheap sample. It flattens every shape to world rings (curves to 0.5 mm), unions polygons (`🔺️polygon`), solves the rig, places anchors, and derives accelerations and COM velocity by central differences with h = 1/240 s, so it samples the clip several times per call. It is designed for analysis and export, not for 60 fps.
- The 3D path does not call `evaluate` per frame. `ModelViewer` consumes a prepared `Scene` plus `frameOf` (framework), so the per-frame work is pose + palette upload. The kernel allocates inside `poseModel` / `sampleMaterials`; the rest writes into preallocated arrays.
- I found no recorded timing or benchmark for `evaluate` or `frameOf` in the repo. Real-time for 12 figures at 60 fps is unproven. A benchmark is needed before committing to it.

## 2. Neutral 3D kernel and viewer (framework)

**Package:** `🧰️framework/🔨️modules/🧊️3d/📦️packages/🟦️typescript/package.json`

- `"name": "@semio-tech/framework-3d-js"`, `"version": "0.1.0"`, `"license": "LGPL-3.0-or-later"`.
- Exports: `"."` → `🟦️.ts`; `"./model"` → `🗿️model/🟦️.ts`; `"./model/viewer"` → `🗿️model/🖥️viewer/🟦️.ts`; `"./testing/fixtures"`.
- **No `dependencies` block.** Dev only: vitest, typescript, `@semio-tech/process`, `@semio-tech/framework`.

**Kernel:** `🧰️framework/🔨️modules/🧊️3d/🗿️model/🟦️.ts`. Public, dependency-free, includes `semio.model/v1` schema, validation, tessellation, `poseModel`, `encodeGlb`, `encodeFbx`, and `compose`, `multiply4`, `invert4`, `qSlerp`, `transformPoint`.

**Viewer:** `🗿️model/🖥️viewer/🟦️.ts` exports:

- Scene: `sceneOf(document, op)`, `sceneOfAsync`, `buildScene` (in `🧱️scene`).
- Frame: `createFrame(scene)`, `frameOf(scene, input: FrameInput, into?)`, `posedPositions`, `boundsOf` (in `🎞️frame`).
- Camera: `PRESETS` (`elevation`, `front`, `plan`, `axonometric`, `perspective`), `cameraOf(preset)`, `withPreset`, `basisOf`, `fitCamera`, `orbit(camera, dYaw, dPitch)`, `pan`, `zoom`, `viewMatrix`, `projectionMatrix`, `rayOf` (in `📷️camera`).
- Picking: `pick`, `pickAt`, `solidOf` (in `🎯️picking`).
- Follow (for first person / third person): `createFollowState()`, `followPoint(scene, frame, follow, out, positions)`, `smoothFollow(state, point, dtS, smoothingS)`, `rootIndexOf`, `removeRootTravel` (in `🎥️follow`).
- Backends: `WebGl2Backend`, `createWebGl2Backend(canvas, onStatus?)` (`🔶️webgl2/🟦️.ts`, 237 lines); `SoftwareBackend` (`🖼️software`).
- Controller: `class ModelViewer` (`🕹️controller/🟦️.ts:93`), options `ModelViewerOptions` (canvas, strings, backend, fallback, background, autoplay, preset, fitMargin, reducedMotion, controls), events via `viewer.on("camera", ...)`. `defineModelViewerElement` (`🧩️element`).
- Contract (`🧬️contract/🟦️.ts`): `RenderBackend { kind; load(scene); resize(w,h,pixelRatio); render(frame, style, op?); readPixels(); dispose() }`, `Frame`, `Draw`, `Scene`, `ScenePrimitive`, `VERTEX_STRIDE = 10`, `SKIN_STRIDE = 8`, `MATERIAL_STRIDE = 12`.

**WebGL2 backend** (`🔶️webgl2/🟦️.ts`): `canvas.getContext("webgl2", { antialias: true, alpha: true, premultipliedAlpha: true, preserveDrawingBuffer: true, powerPreference: "high-performance" })`. One interleaved vertex buffer, one skin buffer, one global index buffer, one VAO for the whole scene. Per draw it sets uniforms (`model` matrix from `frame.matrices` by offset, palette offset, base colour, emissive, surface) and calls `drawElements`. It handles context `lost` / `restored` via `BackendStatus`. Passes: 0 opaque, 1 blended, 2 lines.

**Multi-figure capability (key gap):** `load(scene)` takes one `Scene`, which is built from one `ModelDocument`. `ModelViewer` is one canvas, one scene. The viewer does render many primitives and skinned draws per frame, since each primitive is a draw entry with its own matrix offset and palette offset. So 12 posed figures are feasible by composing their meshes into one document or one `Scene` (one draw per primitive, skinning via `frame.palette`). I found no existing helper that composes several assets into one scene; `frameOf` in the staffage pipeline does accept several 2D scenes, not 3D ones. Expect to write that composition.

**Shader sources:** `🔶️webgl2/🎨️shaders/` contains only `🟦️.ts`. Not inspected in depth.

**Camera mapping:** presets are `elevation`, `front`, `plan`, `axonometric`, `perspective`. "Top" maps to `plan`, "side" to `front`. First person and third person are not presets; they are covered by `followPoint` / `smoothFollow` with `ViewerFollow = "off" | "bounds" | { node: Slug }`, but you would still have to drive the camera pose yourself. Orbit exists (`orbit`, `pan`, `zoom`, controller drag and wheel).

**Animation loop:** `ModelViewer` uses `requestAnimationFrame` (`tick` at controller lines 542-574) and suspends while the page is hidden or the canvas is off screen.

## 3. Runtime dependencies

- `@teaching/staffage` (`📦️packages/🟦️typescript/package.json`): **no `dependencies` block at all.** Only `exports` (`"."` → `🟦️.ts`), `semio.role = "framework"`.
- `@teaching/staffage-react` (`🎯️targets/⚛️react/📦️packages/🟦️typescript/package.json`): dependencies `@teaching/staffage` (workspace), `react ^19.2.3`, `react-dom ^19.2.3`. React is the only external runtime library. It is a framework-level dependency already in use. Exports `"."` → `🟦️.tsx` and `"./app"`.
- `@teaching/staffage-site` (`🌐️site/📦️packages/🟦️typescript/package.json`): dependencies `@teaching/staffage`, `@teaching/staffage-react`. Build tooling only otherwise (vite, tailwind, plugin-react).
- **No three.js inside the staffage packages.** Three.js is present elsewhere in the monorepo: root `package.json` has `"three": "^0.182.0"` and `"three-mesh-bvh": "^0.9.14"`, and `bun.lock` pins `three` 0.182.0. Consumers are `🧰️framework/🔨️modules/♾️infinite/🌍️world/🎨️r3f/...package.json` (`three`, `@types/three`), `🧰️framework/🔨️modules/🖱️ui/package.json` (`three`) and `🧰️framework/🛍️products/💻️os/.../📺️renderer/.../package.json`. Under the CLAUDE.md rule, do not use these for the volleyball site. Use the framework viewer above instead.

## 4. Physics, ballistics, sport code

Exact-term check across the repo:

- No `magnus` drag or projectile model for sport exists. `🎓️teaching/.../🌡️thermal/🔬️physics/🟦️.ts:41` contains "Magnus form of Buck (1996)" for saturation vapour pressure only. Not reusable for ball flight.
- `🧰️framework/🛍️products/📓️print/🧪️tests/🏹️physics-projectile-rk4/` (`🟦️.ts`, `🥒️.feature`, plus fixture `🧫️fixtures/🏹️physics-projectile-rk4/physics-projectile-rk4.tex`). This is a projectile test using RK4 integration, relevant as a reference for ball trajectory with drag, though the test is a print/LaTeX chart pipeline. Read before reuse.
- `🧰️framework/🛍️products/🐾️pets/🧪️tests/🦘️hop-ballistics/` (`🟦️.ts`, `🥒️.feature`, `🦀️.rs`): a hop ballistic test. Small reference for a parabolic model.
- `🎓️teaching/🏛️architecture/⚡️energy/🧲️physics/🎬️clip/🧲️fundamentals/🐍️.py`: a Python physics clip (fundamentals). Not read.
- The staffage `💨️transport` and `🌡️thermal` modules have air, flow and convection code, not ball dynamics.

No drag coefficient or Magnus lift for a ball exists in the repo. Ball physics would be new code, and RK4 from the print test is the closest pattern.

## Summary of decisions to take

1. Reuse `@semio-tech/framework-3d-js/model/viewer` (`ModelViewer` + `WebGl2Backend`, orbit/follow/camera presets) for the 3D scene. It is dependency-free and matches the no-three.js rule. Cost: you must compose 12 figures into one scene, which is new code.
2. Reuse `React` only as the existing framework-level dependency; the 2D top-down view can reuse the SVG pipeline (`inlineSvg`, `frameOf`) or be drawn on Canvas 2D.
3. Per-frame evaluation: do not call staffage `evaluate` at 60 fps. Precompute poses/clips, or write a lean sampler (`sampleClip`, `solveChain`) and benchmark first; no timing exists in the repo.
4. Ball flight: no existing model. Use the RK4 projectile test as a reference and write new code.
