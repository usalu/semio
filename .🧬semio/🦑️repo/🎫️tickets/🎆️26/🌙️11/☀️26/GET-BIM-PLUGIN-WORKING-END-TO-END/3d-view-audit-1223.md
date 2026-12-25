# 3D view audit (React shell), 2026-12-23

Read-only code audit. Nothing was run: no browser, build, test or GPU measurement. Every statement about what appears on screen follows from the code and three.js / r3f behaviour. Frame rates are estimates.

## Path abbreviations

| Key | Path |
| --- | --- |
| `H/` | `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/` |
| `R3F/` | `🧰️framework/🔨️modules/♾️infinite/🌍️world/🎨️r3f/` |
| `B/` | `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/` |
| `W` | `B/✏️editor/🎭️modes/✏️edit/🪟️windows/🧊️world/🦀️.rs` |
| `host` | `H/🟦️.tsx` |
| `node` | `H/🧱️instance-layers/🧊️instance-node/🟦️.tsx` |
| `batch` | `H/🧱️instance-layers/🧩️instance-batch-layer/🟦️.tsx` |
| `mesh` | `H/🎨️mesh-render/🟦️.tsx` |
| `geom` | `H/🎨️mesh-render/🔺️mesh-geometry-and-appearance/🟦️.ts` |
| `modelling` | `H/📏️modelling/🟦️.tsx` |

Layers: **shell** (TS), **schema** (scene contract), **framework Rust**, **BIM** (plugin).

## Findings in one paragraph

The pipeline is demand-rendered and has good foundations (PBR material support, stencil section cap, view cube, instancing, sub-element highlight). What an architect sees is weak for five concrete reasons: every outline is drawn through walls; glass is opaque; there is no sun, shadow or occlusion, only flat fill lights; section caps disappear above 512 elements; and batching never merges BIM geometry because every element has its own mesh.

## Items

### 1. Material colours and textures
Exists:
- BIM sends linear RGBA per vertex from the material library, else a per-family colour (`B/🖌️render/🧊️world/🦀️.rs:36-71`). `Rgb` is declared linear (`B/🧬️schema/📸️snapshot/📐️geometry-values/🦀️.rs:265`), which matches three.js vertex colours.
- The shell and schema already take per-face `materials` and `textures` (base colour, metallic/roughness, normal, occlusion, emissive, alpha mode): `geom:87-160`; `MeshData.materials/textures` in `🧰️framework/🔨️modules/🏗️mesh-engine/📋️model/🦀️.rs:225-262`.

Missing:
- **BIM**: `mesh_data` leaves `materials`, `textures`, `uvs`, `attributes` empty (`…render/🧊️world/🦀️.rs:64-71`), so everything is `metalness 0, roughness 1` (`mesh:284-298`). The glTF export already has a PBR mapping per material category (`B/🚪️io/📤️export/🧊️gltf/🎨️materials/🦀️.rs:62-69`) that the world window does not use.
- **BIM**: `Material` has no texture or surface-pattern field (`B/🧬️schema/📸️snapshot/🧱️entities/🏗️construction/🦀️.rs:27-34`).
- **Shell**: tone mapping is not set, so r3f's default filmic curve applies to authored colours (`R3F/🎬️canvas/🟦️.tsx:730-750`).

### 2. Visible edges
Exists:
- Crease edges via `EdgesGeometry` per mesh (`geom:166`), on by default (`selection.showEdges ?? true`), in both paths (`node:255-259`, `batch:70-85`).
- Schema has `edgePositions/edgeIds` for authored edges.

Missing / wrong:
- **Shell (largest visual defect)**: outlines use `depthTest={false}` (`node:257`, `batch:78`). Back and interior edges show through walls, so a house reads as a wireframe over flat colour.
- **Shell**: WebGL ignores `linewidth`; all lines are 1 px, including the "2 px" preview and selection lines.
- **Shell**: `scale={1.001}` is about the mesh's local origin (`node:256`), so on a long wall the outline drifts by centimetres at the far end. The batch path does not scale.
- **BIM**: sends no `edgePositions`; edges are the triangulation creases only (no layer joints as distinct lines).
- No window setting toggles edges in BIM (`B/✏️editor/🎛️chrome/🦀️.rs:258-272`).

### 3. Soft shadows and ambient occlusion
Exists: `shadow {enabled, opacity, softness}` in the TS record (`H/🔭️scene-schema/🟦️.ts:538-543`); Canvas `shadows` and sun `castShadow` follow `enabled` (`host:292`, `host:417`).

Missing:
- **Shell**: no `castShadow`/`receiveShadow` on element meshes (only the GLB clone path sets flags), no shadow camera frustum fitted to the model, `opacity`/`softness` are read nowhere. Enabling the flag today would give nothing useful.
- **Shell**: no ambient occlusion of any kind (no SSAO, contact or accumulative shadows).
- **BIM / framework Rust**: `WorldSunConfig` carries no shadow field (`🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪟️window-kits/🌍️world3d/☀️sun/🦀️.rs`).

### 4. Sun light and environment light
Exists: directional sun with azimuth, elevation, intensity, colour (`host:411-419`; Rust `WorldSunConfig`). Fallback: ambient 1.15, hemisphere 1.35, three directional lights 2.4 / 1.2 / 0.75 (`host:411-424`).

Missing:
- **BIM**: always `WorldSunConfig::default()` (disabled): `W:283`, `B/🖌️render/🧊️world/🦀️.rs:283`. BIM has a solar position and sun-path inference (`B/🧬️schema/💡️inferences/☀️sun/🦀️.rs`) that the 3D window does not use.
- **BIM**: no sun / time-of-day window measure.
- **Shell**: no environment map or sky; the many fill lights flatten the difference between facades.
- **Schema**: `environment_json` is an untyped string (`🧰️framework/🔨️modules/🖱️ui/🎬️scene/🎬️scenes/🌍️world3d/🦀️.rs:112`); Rust can only express `sun`, the TS record also has ambient, shadow, background, material. This violates schema-first.

### 5. Ground plane and grid
Exists: infinite fading LOD grid, on by default, depth-tested (`R3F/🧮️chunking-lod/🟦️.tsx:399-450`, `host:396`).

Missing:
- **Shell**: grid is fixed at z = 0 (`host:400`, `gridDatum={[0, 0, 0]}`), one line level only (`sectionThickness 0`), no solid ground or shadow catcher.
- **BIM**: no terrain/site surface and no storey datum for the grid; no `lod_json`.

### 6. Glass transparency
**Glass renders opaque.**
- **BIM**: library materials are forced to alpha 1.0 (`B/🖌️render/🧊️world/🦀️.rs:56`). The 0.35 `GLASS_COLOR` (`:16`, `:57`) applies only when the group names no known material.
- **Shell**: even that alpha is ignored: `transparent={style.opacity < 1}` with neutral opacity 1 (`mesh:296-297`), same in the batch material (`batch:58-60`). An opaque three.js material writes alpha 1.
- The authored-material path does honour `alphaMode: BLEND` (`geom:97`). So emitting `materials` from BIM (as the glTF export does) fixes glass with no new shell contract. A shell-side alternative: split alpha < 1 vertex groups into a blended draw group.

### 7. Filled section cuts
Exists:
- Clip plane on all instance materials plus stencil cap in one neutral tone (`modelling:522-633`, `W:152-162`), stencil buffer on (`R3F/🎬️canvas/🟦️.tsx:673`).
- X/Y/Z axis, offset and toggle in chrome (`B/✏️editor/🎛️chrome/🦀️.rs:264-266`).

Missing:
- **Shell**: **no cap above 512 elements.** Only meshes flagged `world3dSolid` are capped (`modelling:543-550`); batched `InstancedMesh`es are not flagged (`batch:61-65`, and the comment there says so).
- **Shell/schema**: one cap colour for everything: no per-material cut fill, hatching or heavy cut outline.
- **Shell**: one plane only, no flip, no section box clipping, no drag handle. BIM's section box only drops whole elements (`W:72-79`).
- **Shell**: no code filters pick hits on the clipped side; three's raycaster ignores clipping planes, so cut-away elements stay pickable and hoverable.

### 8. Hover and selection highlight
Exists: instance and face/edge/vertex hover and selection, theme tokens, local hover without a guest round trip (`node`, `batch:129-150`, `H/🎨️mesh-render/🖌️mesh-style-palette/🟦️.ts`). BIM sends selected and hovered ids (`W:283`).

Missing / weak:
- **Shell**: hover replaces the material colour by a flat grey token (palette `:32`; the comment at `semanticColorsFromPalette` notes it is hard to tell from a grey mesh).
- **Shell**: in the batch path the selection colour is *multiplied* with the vertex colours (`batch:116-117`), so selection is muddy and differs from the unbatched look. No emissive per instance.
- **Shell**: no outline or see-through halo for a selected element hidden behind others (today the x-ray edges accidentally do part of this; fixing item 2 makes it necessary).

### 9. Tool previews in 3D
Exists: `engagement_preview_json` segments, points, box wireframe, linear handle (`H/🎯️marquee-and-bridges/🟦️.tsx:188-246`); BIM turns plan marks into segments and points (`W:177-196`).

Missing:
- **BIM**: no solid ghost of the wall, slab or window being drawn; labels and dimensions are dropped (`W:193`), although the annotation layer exists.
- **Schema**: preview items have no mesh/prism/extrusion kind.
- **Shell**: points are lit spheres of fixed 8 cm world radius (`:196-199`); segments are 1 px and depth-tested; a new `BufferGeometry` is built on every render and passed as a prop without disposal (`:204-207`), which risks a GPU memory leak during long drags.

### 10. Smooth camera moves and camera fit
Exists: view-cube snaps animate (`R3F/🧭️gizmo-viewport/🟦️.tsx`, `WorldProjectionSnapDriver`); Shift+1 / Shift+2 fly 200 ms, reduced motion respected (`H/🔍️view-fit/`); auto-fit until the user moves; keyboard orbit.

Missing (**shell**): auto-fit and projection content framing jump (`mesh:58-120`); no orbit damping (`R3F/🎬️canvas/🟦️.tsx:375`); no zoom-to-cursor; no orbit pivot under the cursor; no fit button or double-click focus (fit is a key chord only).

### 11. View cube
Exists: faces, corners, centre, hover states (`R3F/🧭️gizmo-viewport/🟦️.tsx:231-345`, `host:384`).
Missing: it is an axis-ball gizmo without face names (Top, Front, …) in any language, and has no accessible DOM equivalent inside the gizmo itself. The projection pane offers named views separately.

### 12. Render on demand
Exists: `frameloop="demand"` (`R3F/🎬️canvas/🟦️.tsx:700`), explicit `invalidate()` on changes, short mount kicks (`:202-240`). With a still picture and no running effect, nothing should be redrawn.
Exception: a "celebrated" instance invalidates every frame while it lasts (`mesh`, `CelebratingConicMaterial`). Not verified at runtime.

### 13. Quality settings for the user
None. `dpr` is fixed `[1, 2]`, antialias on (`R3F/🎬️canvas/🟦️.tsx:671-673`); the host passes no `dpr`. No shadows/AO/edges/shading/resolution choice in BIM chrome. The `shading` word (wireframe, xray, orientation) exists in the shell but BIM never sets it. CLAUDE.md requires customizable UIs.

### 14. Adaptation to frame rate
None: no frame-time monitor, no resolution drop while orbiting, no edge hiding while moving. The only time slicing is the 6 ms batch buffer fill (`H/🧱️instance-layers/🧩️instance-batches/🟦️.ts:12`).

### 15. Likely frame rate (estimate, unmeasured)

BIM uses `meshId == element id` (one mesh per element). `partitionWorldInstances` groups by `meshId` (`…instance-batches/🟦️.ts:51`), so instancing merges nothing.

| Case | Path | Draw calls during orbit | Estimate (desktop) |
| --- | --- | --- | --- |
| House, ~100 elements | per node (≤ 512) | ~200 (mesh + edges); ~400 with section cap | 60 fps |
| Office, ~2000 | "batched": 2000 `InstancedMesh` of count 1 (capacity 64 each), 2000 `LineSegments`, 2000 materials, `frustumCulled = false` (`batch:60-64,79`) | ~4000 | roughly 15-40 fps on a fast desktop, worse on integrated GPUs or phones; no cap |

With authored multi-materials (item 1) each material group adds a draw call, so item 1 should ship together with merging.

Load: `buildMeshVisuals` (geometry, normals, `EdgesGeometry`) runs for all meshes in one synchronous `useMemo` loop (`H/🧱️instance-layers/🟦️.tsx:37-60`): no progress, no cancel. For 2000 elements the first display can stall visibly. Pointer moves raycast all element meshes; there is no spatial index (BVH).

## Files listed in `live-overwritten-1223.md`

- **None** of the audited shell 3D files (`H/…`, `R3F/…`), the Rust scene schema, the sun window kit, the mesh model, `B/🖌️render/🧊️world/🦀️.rs` or `W` is listed.
- Listed and cited here: `B/✏️editor/🎛️chrome/🦀️.rs` (1 line lost).
- Listed and adjacent, not audited in depth: `🧰️framework/🔨️modules/🖱️ui/🎨️styling/🖌️ui/🎨️.css` (3 lines; theme tokens feed the mesh palette), `B/✏️editor/🖥️play-app/🦀️.rs` (3), `B/🚪️io/📤️export/🧊️gltf/🦀️.rs` (14; not the `🎨️materials` child cited above).

## Ranked gaps fixable in the shell

Sizes are changed or new TS lines, tests included. "No GPU" means unit-testable on three.js objects or pure functions; the picture itself still needs a visual check.

| # | Gap | Size | Test without GPU | How |
| --- | --- | --- | --- | --- |
| 1 | Edges show through walls | S, ~40 | Yes (material flags, polygon offset on surfaces) | depth-test outlines, `polygonOffset` on surfaces, drop the 1.001 scale |
| 2 | Glass opaque from vertex alpha | S, ~80 | Yes (group split, material flags) | blended draw group for alpha < 1, `depthWrite false` (BIM must still send alpha < 1 for library glass) |
| 3 | No section cap when batched; cut-away stays pickable | S, ~100 | Yes (userData flags, hit filter against plane) | flag batch solids and handle instance matrices in the stencil passes; filter intersections |
| 4 | Office draw calls / no merging | L, 400-600 | Yes (merge layout, face-to-element map, draw-call count) | merge unique meshes into chunked buffers or `BatchedMesh` with per-element ranges; one merged edge buffer per chunk |
| 5 | Flat light, no shadows | M, 200-300 | Partly (light rig, shadow frustum from bounds, mesh flags) | cast/receive flags, fitted shadow camera, soft shadow map, shadow-catcher ground, rebalanced fill lights, neutral tone mapping |
| 6 | No ambient occlusion | L, 300-500 (own screen-space pass; an external library would need an interface) | Only the settings and pass wiring | post pass, off while moving |
| 7 | No quality settings, no adaptation | M, ~200 | Yes (pure policy: frame time to dpr/edges/shadows; persisted setting) | quality levels in window options, EN/DE; drop dpr while navigating |
| 8 | Hover/selection look and selection halo | S-M, ~120 | Yes (colour mixing, style resolution) | tint over the material colour, same rule in both paths, selected outline on top |
| 9 | Preview lines/points and geometry leak | S, ~100 | Yes (dispose, item mapping) | memoised geometry, fat-line quads, screen-sized points; a ghost prism needs a schema kind first |
| 10 | Synchronous mesh build | M, ~150 | Yes (time-sliced builder with fake clock) | slice like the batch fill, progress line, cancel on replacement |
| 11 | Camera feel | S-M, ~120 | Yes (easing, pivot maths) | animate auto-fit, zoom-to-cursor, pivot under cursor, fit button, double-click focus |
| 12 | Grid height and view cube labels | S, ~80 | Yes | grid datum from scene bounds; localized face labels |

Not shell-only (do alongside):
- **BIM** (S-M, Rust tests, no GPU): emit `materials` with glass `BLEND` and metal roughness; drive `WorldSunConfig` from the sun inference with window measures; expose edges and shading toggles; ghost solids for tool previews.
- **Schema / framework Rust** (M): typed environment (sun, shadow, ambient, ground datum, quality) replacing the opaque `environment_json`; preview mesh kind; per-material cut fill. All of these stay domain-neutral.

Suggested order: 1, 2, 3 (small, immediately visible), then 5 and 7, then 4.
