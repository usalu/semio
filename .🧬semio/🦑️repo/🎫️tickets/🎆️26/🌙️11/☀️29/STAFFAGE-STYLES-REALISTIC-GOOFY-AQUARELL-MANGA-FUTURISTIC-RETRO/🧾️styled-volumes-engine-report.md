# 🧾️ Styled volumes: engine report

S = `🎓️teaching/🏛️architecture/🧍️staffage`, T = this ticket folder. Contract: `📐️style-volumes-contract.md`.

## What changed

**Schema (schema-first) and twin**
- `S/🧬️schema/🔣️.json`: every `VolumeSolid` kind gets an optional `swatch` (forbidden in assets: `style-swatch-forbidden`, as for shapes). `S/🧬️schema/🟦️.ts`: `VolumeSolidBase.swatch?`.
- `S/🧬️schema/🎭️style/🔣️.json` + `🟦️.ts`: `StyleVolumeSolid` (= `VolumeSolid` + required `swatch`), `StyleVolume` (`status`, `denominator`, `body`, `decisions`; no thermal/structure), `Rendition.volumes` (required, keyed like `representations`), `StyleLook` (`shading` lit|unlit, `roughness`, `metallic`, optional `outline.widthMm`), `FileStyle.look` (required), `Swatch.emissive?`.
- Registry looks added: goofy unlit, rough 1, outline 0.5 mm; aquarell lit, rough 0.95, outline 0.1; manga unlit, outline 0.25; futuristic lit, rough 0.3, metallic 0.85, outline 0.18, `cyan`/`magenta`/`glow` emissive; retro unlit, no outline.
- Fixtures: `🧫️fixtures/🎭️styles/{style,rendition}` (look; styled body of the sample figure), `🧫️fixtures/🎭️style-schema` (+22 vectors).

**Validators** (`🔨️modules/🗂️catalog/🎭️styles`): `style-volumes-mismatch`, `style-material-unknown`, `style-volume-empty` (new), `style-bone-unknown`, `style-swatch-unknown`, `style-envelope` (3D: new module `🔨️modules/🧊️volume/📦️bounds`, axis-aligned box at rest per axis ahead/up/left against the realistic body, within `envelope.tolerance`), plus the kernel `volumeIssues(asset, styled)` and `volumeTrapIssues` of the body. No connectivity rule (floating futuristic parts are fine).

**Engine** (`🔨️modules/🧊️volume`): `styledAt`/`styledAssetOf` (`🧊️solids`), `swatchPaint`, `styleSolidLook`, `styleLineLook`, `styleBaseMaterial`, `styleEdgeVisible` (`🎨️looks`), `Surface.swatch`, `Paint` with roughness/metallic/emissive. Refusals `model-style-scale-unavailable`, `model-style-missing`, `model-style-mismatch`. Glazing is painted opaque in the swatch colour (model and axonometric; in the axonometric depiction styled glazing also hides what is behind it).

**Axonometric** (`🔨️modules/🎨️depiction/🧊️axonometric`): draws `state.styled` volumes: swatch fills, bands only for lit styles, outline at `look.outline.widthMm` in the style ink (none without outline), style paper/ink. `style-axonometric-view` removed everywhere (error module, depict, preview, CLI, test). Pen floor: the axonometric path never validates style pens against the print profile (the profile check runs on the realistic asset, as for the 2D styled drawings), and the preview tool no longer overwrites the clone's pens with style pens.

**Export**: `--style` required for glb/fbx/model/model-zip (an FBX of a measured view in a style is refused), batch `--style` (output `<out>/<style>/`, `unstyled` list, generator `staffage-models/3`), `plannedFiles`, `writeModelBundle`, `writeModel`, `writeGlb`, `writeFbx` take it. `📦️packages/🟦️typescript/📋️project.json` export-models passes `--style realistic`. README "## Styles" has a 3D section.

**Callers**: all library and test callers got `style`. React target not touched (viewer agent).

## API for the viewer agent

```ts
type StyleOptions = { readonly style: StyleId; readonly styling?: Styling };      // Styling = { style: FileStyle; rendition: Rendition }
type ModelOptions = SharedModelOptions & StyleOptions & { scale: number; view: View };
type AssetModelOptions = SharedModelOptions & StyleOptions & { scales?: readonly number[] };
modelOf(asset, options: ModelOptions, operation?)        modelOfAsset(asset, options: AssetModelOptions, operation?)   // options no longer optional
// 🔨️modules/📤️export/🗿️model/🏷️names (re-exported by 🗿️model)
glbName(asset: Slug, pose: Slug, style: StyleId): string                 // a.stand.glb | a.stand.goofy.glb
modelName(asset: Slug, kind: "pose"|"clip", id: Slug, style: StyleId)    // a.stand.pose.json | a.walk.clip.goofy.json
fbxName(asset: Slug, clip: Slug, scale: number, view: View, style: StyleId) // a.walk.s50.light-solid.goofy.fbx
zipName(asset: Slug, style: StyleId)                                     // a.zip | a.goofy.zip
```
Realistic names are unchanged (no style word), a style other than realistic is the last word before the extension. `ModelFileOptions`, `FbxFileOptions`, `GlbFileOptions`, `ModelBundleOptions` all include `StyleOptions`. `plannedFiles(asset, { style, styling?, scales?, views? })`. Passing `style: "realistic"` with a `styling` is `model-style-mismatch`; non-realistic without `styling` is `model-style-missing`. Default scales of `modelOfAsset` for a style = scales the rendition models and the asset authors (50 today). Depiction: `evaluate(asset, query, selector, styling)` + `depict(state, defaultDepictionOptions(styleId, view, lang, 50, "axonometric"))` works for styled states.

## Verification (final)

- `🧰️check-volumes.ts` over all 30 renditions with the real validators: all valid, 0 volume issues and 0 other issues (`volumes: all valid`).
- Tests, via `repo capacity run`, in small batches, all green: `🎭️style-schema` + `🎭️style-volumes` (21 tests, incl. sheet test and the new GLB outline test) + `scoped-ids` 111/111; `🧊️model-exports` 18/18; `🧊️model-looks` 14/14; `🧊️model-scales` 39/39; `🧊️axonometric-depiction` + `🎭️style-paint` 93/93; `🧊️model-batch` 11/11 (its malformed-command-line test lacked `--style`; fixed, and a missing-`--style` assertion added). Typecheck of S: 0 errors. Failures that styles caused were only test fixtures lacking `--style`; no engine failure.
- Contact sheets through the real engine (`🧰️render-model-3d.ts`; swatch fills, look bands, outline, opaque glazing): `🖼️approval/model-3d.png` (6 assets x 6 styles, one camera) and `🖼️approval/model-3d-clip.png` (adult and car, mid-instant of the default clip). I looked at both: all five styles are clearly distinct and match their 2D renditions in character (goofy blobs with thick ink, aquarell washes, manga black and white, futuristic blue plates with cyan/magenta accents, retro flat spot colours); the car canopy is opaque in retro.
- Pen floor: the styled axonometric path does not check style pens against the print profile; all five styles of cafe-chair, incl. manga and futuristic, draw through the real engine.

## Outline shell (inverted hull), built

- **Kernel** (`🧰️framework/🔨️modules/🧊️3d/🗿️model`, schema-first): `Solid.shell = { material, offsetM }` (`$defs/Shell` in `🧬️schema/🔣️.json`, twin `Shell`), validated (`unknown-material`, `invalid-dimension`); `Primitive.shell?: boolean`. `tessellate` emits for every solid with a shell a second primitive in the shell material (marked `shell`, range id `<solid>-hull`) on the same mesh or the same skin with the same joints and weights: every vertex `p + n * offsetM`, normals reversed, triangles wound the other way, so the plain back-face rule of glTF, FBX and three.js draws only the rim behind the solid. No custom shader, no cull-front state. `shellOf` is exported. Feature edges and bounds skip shell primitives.
- **Staffage**: for a style whose `look.outline` exists the body solids get `shell: { material: "hull", offsetM: widthMm * scale / 1000 }` (paper millimetres to model metres); the base `hull` material is rebound per graphic view to `<view>-hull`, unlit, opaque, in the style ink of the theme (the glow colour for futuristic, whose ink is its glow). Goofy 0.5 mm (2.5 cm at 1:50), manga 0.25, futuristic 0.18, aquarell 0.1; retro and realistic have none (verified: no shell, no hull material). Applies to GLB, FBX, model JSON, ZIP, batch and the stage, since all are made from `modelOf`/`modelOfAsset`.
- **Known limit**: tessellation keeps hard normals at creases above 35 degrees, so boxy solids get small gaps in the shell at their edges (the feature edges cover those); smooth bodies are closed.
  (superseded: see "Hull crease fix")
- **Tests** (`🎭️style-volumes`, 23 of 23 plus `🧊️model-exports` 18 of 18, Khronos validator, three loader): shell on every solid; hull vertices equal base vertex + n * w within 1e-9 (`shellOf` and the resolved primitive); inward winding; same mesh and the same joints and weights as the skinned base (`neck`); ink colour per view; GLB with hull primitives valid for three and the Khronos validator, hull has JOINTS_0; none for a style without outline. Kernel `✅️validation`, `📏️feature-edges`, `🦴️skinning`, `🧬️provenance` (63 tests) pass via `repo test-file`.
- **Live in the stage** (`#/humans/standing-adult?view=light-solid&scale=50&st=goofy&vp=model`): the goofy adult now shows a continuous black silhouette outline around hat, head, body, gloves and shoes (before: none). The manga car already showed its crease edges.
- `🖼️approval/model-3d.png` and `model-3d-clip.png` were regenerated; they are axonometric drawings, which draw the silhouette themselves at `look.outline.widthMm`, so they look the same as before; the shell is visible in the stage and GLB.

## Tools

`T/🧰️styled-model-preview.ts` (see `🧾️styled-preview-ready.md`): fixed the pen floor, now also prints `validateRendition` volume issues.

## Hull crease fix

**Change** (`🧰️framework/🔨️modules/🧊️3d/🗿️model/🔺️tessellation/🟦️.ts`): `shellOf` no longer pushes each vertex along its own normal. New exported `smoothedNormals(g)` gives every vertex the normalised sum of the unit face normals of all triangles that share its position (welded by position within 1e-7 m), each weighted by its corner angle, so a quad split along either diagonal counts the same and a box corner gets exactly (1,1,1)/sqrt(3). Hull vertex = base position + smoothedNormal * offset; positions shared across a crease stay shared, so the hull is watertight wherever the solid is. Reversed winding, reversed normals, same joints and weights, same `<solid>-hull` ranges. The corner angle comes from a plain-double polynomial (error below 1e-5 rad) and `Math.sqrt` only, so the bits are identical on every engine (the kernel's engine-independence test bans `Math.atan2`/`Math.hypot`) and a shell costs about 0.45 microseconds per vertex (the portable double-double `atan2` was 12 times slower). The same suite also flagged `Math.atan2` in `🌓️outline/🟦️.ts` (not from the shell), replaced by the portable one. The "known limit" above is gone.

**Tests**
- New kernel suite `🧪️tests/🫧️shell/🟦️.ts` (+ oracle `🐍️.py`, fixture `🧫️fixtures/🫧️shell/🔣️.json`: box, L-extrude, extrude with hole, frustum, revolved cylinder, ellipsoid, capsule), 28 tests: hull vertex = base + smoothedNormal * w to 1e-12 and equal to trimesh's angle-weighted vertex normal of the welded base (position error below 1e-4 of the offset); hull closed, manifold, oriented, negative signed volume, every edge in exactly two triangles, with trimesh `is_watertight`, `is_winding_consistent` and `volume` as the third-party cross-check (through the locked uv `geometry` group via `pythonOracle`); reversed triangles and negated normals; regression guard that the old per-normal hull is open (not watertight, kernel and trimesh) for every creased solid and closed for ellipsoid and capsule.
- `🎭️style-volumes` updated to the smoothed direction (`smoothedNormals`).

**Runs** (all through `repo test-file`; the default per-file budget is 15 s, so `SEMIO_TEST_LEVEL=long` is set, and `SEMIO_TEST_FILE_OFFLOAD=never` because offloaded runs drop the environment and fall back to 15 s):
- Kernel: shell 28/28, scenes 30/30 (was failing on `Math.atan2`, fixed), box, integrity, capsule 24/24, ellipsoid, outline, validation, feature-edges, skinning, provenance, traps, glb scenes: all pass.
- Staffage: model-looks, model-scales 39/39, axonometric-depiction 65/65, style-paint 28/28, style-volumes 23/23, model-exports 18/18 pass. **model-batch did not finish**: run alone three times (also with `SEMIO_TEST_LEVEL=long` and no offload) it is stopped with `node cancelled` at exactly 420.3 s while its worker burns 100 percent CPU, before the 15 minute limit; it exports all views x scales x FBX of a figure in the `realistic` style, which has no outline, so no shell is involved. It is a slow-test/runner-cap problem, not a shell regression; not fixed here.
- React: 🎭️style-model 15/15, 🧊️model-view 26/26.
- Typecheck (`repo typecheck`): kernel tessellation, outline, index and the shell test, staffage volume, export model, model-looks, style-volumes, React style-model and model-view: pass (`--local`; the fleet worker reports a spurious duplicate `StaffageClock` type in model-view, unrelated to the shell).

**Live check** (dev server :6072, `vp=model`, 1:50, light solid / light line, no console errors): manga city-car, futuristic standing-adult and goofy standing-adult show closed, continuous outlines at every box edge (windows, bonnet, bumpers, futuristic plates), no gaps, and no hull poking through while scrubbing the default clip (drive-by 0 to 4.7 s; idle breathing at 1.8, 3.3 and 3.6 s). Screenshots in `🖼️hull-crease/`.

## model-batch

**Result**: `🧊️model-batch` passes (11 of 11, 264 s with `SEMIO_TEST_LEVEL=long SEMIO_TEST_FILE_OFFLOAD=never`); before it was cancelled at 420 s. Kernel `🫧️shell`, kernel `✅️validation` and `🪨️polyhedron`, staffage `🎭️style-volumes` (23) and `🧊️model-exports` pass.

**Why** (profile with the provisioned bun 1.4.2, `--cpu-prof`, tool `T/🧰️model-batch-profile.ts`: one asset, scale 1:100, `light-solid`, 15 files, 54 s before): the shell and the smoothed normals are not involved (realistic has no outline, and no hull is built). Two repeated costs carried the time:
- 47 percent: `polyhedronFault` (O(n^2) face crossing test, 23 s of 54 s). The flow puffs of the thermal scenes are `polyhedron` icospheres, every puff of one sphere has the very same `vertices` and `triangles` arrays, and every file validates every scene of the document again, so one sphere was proven non-self-intersecting hundreds of times.
- 40 percent: `developTransport` (22 s): the air flow of the static instant is developed again for the GLB and the JSON of the same pose, although the field is a pure function of asset, instant and environment.
Neither is a regression of the style change; the batch now writes more files per asset (the styled run adds model files per style), so the old cost passed the cap. It is not host load: user time equals wall time at 99 percent of one CPU.

**Fix** (root cause, no budget change):
- `🧰️framework/🔨️modules/🧊️3d/🗿️model/✅️validation/🪨️polyhedron/🟦️.ts`: the verdict of `polyhedronFault` is remembered per pair of array instances (`WeakMap`), so a shape that is shared by instances or by scenes is checked once.
- `🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧊️volume/🟦️.ts`: `developedFlow` memoises the developed flow per asset instance (`WeakMap`) and key `[instant, environment]`; a failed or cancelled development is dropped and recomputed.
Measured on the same single-scale run: 54 s, then 26 s with the validation fix, then 18 s with the flow cache. What remains is the transport solve of two distinct instants (portable `sin`/`cos` of the Gaussian noise are the bit-identical double-double ones on purpose) and is not touched.
