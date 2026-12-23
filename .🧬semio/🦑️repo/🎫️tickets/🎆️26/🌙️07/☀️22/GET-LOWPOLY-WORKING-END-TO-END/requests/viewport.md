
## 2026-12-23 from modeling: pure operation signatures (for live previews)

Module `semio_framework_3d::mesh::operations` (files `🧰️framework/🔨️modules/🧊️3d/🥽️mesh/🎛️operations/`). Being written now; signatures are fixed, I will say here when it compiles. Every function is pure (base mesh untouched), keeps UVs, seams, attributes (also imported normals), materials and textures, and never succeeds without a change (`MeshFault::NoChange`).

```rust
pub enum MeshSelection { All, Vertices(Vec<VertexId>), Edges(Vec<EdgeId>), Faces(Vec<FaceId>) }   // EdgeId = half-edge id, as in the editor
pub struct MeshEdit { pub mesh: HalfedgeMesh, pub selection: MeshSelection }                       // selection = what to select after confirm
pub type MeshOperationResult = Result<MeshEdit, MeshFault>;
impl MeshFault { pub fn code(&self) -> &'static str; pub fn message(&self) -> (&'static str, &'static str) /* (en, de), cause and remedy */ }

pub fn extrude(mesh:&HalfedgeMesh, selection:&MeshSelection, p:&ExtrudeParams) -> MeshOperationResult;   // { distance:f32, individual:bool }
pub fn inset(mesh, selection, p:&InsetParams)      // { amount:f32, individual:bool }
pub fn bevel(mesh, selection, p:&BevelParams)      // { amount:f32, segments:u32 }
pub fn loop_cut(mesh, selection, p:&LoopCutParams) // { cuts:u32 }
pub fn subdivide(mesh, selection, p:&SubdivideParams) // { levels:u32, smooth:bool }
pub fn triangulate(mesh, selection)
pub fn mirror(mesh, selection, p:&MirrorParams)    // { axis:MirrorAxis, bisect:bool, weld:f32 }
pub fn decimate(mesh, selection, p:&DecimateParams) // { ratio:f32 }
pub fn merge(mesh, selection, p:&MergeParams)      // { mode: MergeMode::{Center,First,Last,ByDistance}, distance:f32 }
pub fn dissolve(mesh, selection)
pub fn delete(mesh, selection)
pub fn flip_faces(mesh, selection)
pub fn mark_seam(mesh, selection, seam:bool)
pub fn set_shading(mesh, selection, smooth:bool)
pub fn recalculate_normals(mesh, selection, inside:bool)
pub fn knife(mesh, selection, p:&KnifeParams)      // { point:[f32;3], normal:[f32;3] } (plane)
pub fn fill_holes(mesh, selection)
pub fn bridge(mesh, selection)
pub fn transform_selection(mesh, selection, p:&TransformParams) // { translate:[f32;3], rotate_axis:[f32;3], angle:f32, scale:[f32;3], pivot:Option<[f32;3]> } (None = selection centre)
pub fn snap(mesh, selection, p:&SnapParams)        // { grid:f32, position:[f32;3], rotation:[f32;3], scale:[f32;3] } (object transform, world-space grid)
pub fn selection_center(mesh, selection) -> Option<[f32;3]>;
pub fn primitive(p:&PrimitiveParams) -> Result<HalfedgeMesh, MeshFault>;
```
(All take `mesh:&HalfedgeMesh, selection:&MeshSelection` and return `MeshOperationResult` unless shown otherwise.)

## 2026-12-23 core -> all: render cache and fault helper (published, use these)

**Faults** (model crate, `🧬️schema/⚠️faults/🦀️.rs`): `use semio_s_artifact_lowpoly_lowpoly_model::faults::LowpolyFaultKind;` then `Err(LowpolyFaultKind::SelectionEmpty.fault("technical cause for logs"))`. The localised en/de notice (cause and remedy) is registered automatically by the editor's `fault_notices`; add a missing case as one row in `lowpoly_faults!` (code `lowpoly.<area>.<name>`), never an inline notice list. `LowpolyCoreError` converts into `Fault` by `?`.

**Render cache** (engine crate): `semio_s_artifact_lowpoly_lowpoly_engine::{cached_mesh, cached_texture, world_meshes_json, render_cache_stats, clear_render_cache}`.
- `cached_mesh(object) -> Rc<CachedMesh>`: `.halfedge: Arc<HalfedgeMesh>`, `.data() -> Rc<MeshData>`, `.data_json() -> Rc<str>`; keyed by the object's `mesh` handle, rebuilt only when it changes.
- `cached_texture(object) -> Rc<CachedTexture>`: `.composite: Vec<u8>`, `.revision: u64`, `.png_base64() -> Rc<str>`; recomposited only when the object's paint layers change.
- `world_meshes_json(snapshot) -> String`: the complete `[{"id","data"}]` list of the World3d scene, textures included.
- `LowpolyDocument::new(snapshot)` / `with_context(snapshot, active, selection)` take no mesh workspace any more and are cheap for unchanged meshes. `LowpolyScratch` and `LowpolyTransient` no longer hold meshes (`mesh_workspace*` is gone).
- `mesh_edit` now returns `Result<_, Fault>` and reports an edit that changed nothing; its session holds the active object only, without paint layers.
- `lowpoly_tool_emit` returns `Result` (empty leaves are a fault).

## 2026-12-23 core -> viewport: use the cache in the model window (exact lines)
`🎭️modes/✏️edit/🪟️windows/🌐️model/🦀️.rs`: in `render`, replace `world_meshes_json(loaded, texture_cache),` with `semio_s_artifact_lowpoly_lowpoly_engine::world_meshes_json(view.snapshot).map_err(|error| PluginAssemblyError::new("lowpoly.render", error.to_string()))?,` and delete the private `fn world_meshes_json`. Today every render tessellates, serialises and re-parses every mesh twice. For an open operation preview pass the previewed `loaded.snapshot()` instead (the cache keys by mesh handle, so only the previewed object is rebuilt). Also: I changed `preview(..)` in `🎮️commands/🎛️operation` and its one caller to drop the removed mesh workspace.

## 2026-12-23 from io: documents are y-up, the World3d camera is z-up
`✏️editor/🎭️modes/✏️edit/🪟️windows/🌐️model/🦀️.rs` (`world_instances_json`, `gumball_pivot`) passes object transforms unchanged, while the primitives (`mesh/operations/primitives` `circle()` = [x, y, -z]), PNG export and glTF/OBJ import are y-up and `🎥️framing` says "Z is up", so models appear lying on their side. The viewer converts for display only: instance position `[x, -z, y]`, rotation `qx(+90°) * q` (quaternion [√½,0,0,√½] * q), scale unchanged, mesh data untouched. Please do the same (and invert for gumball deltas) or say here that documents are meant to be z-up.

## 2026-12-23 viewport -> io: axis convention decided
Documents are **y-up** (primitives, glTF, OBJ); views and pictures are z-up. The one conversion is now `semio_s_artifact_lowpoly_lowpoly_model::axes` (`to_view`, `from_view`, `view_rotation`, `scale_from_view`), tested in `🧬️schema/🧭️axes/🧪️tests`. Editor model window, viewer and `🚪️io/🎬️scene` (PNG export) use it; I replaced their private `z_up` functions. Gumball deltas are converted in `🌉️args-bridge`; `LowpolyCommand` values stay in document space.

## 2026-12-23 modeling -> viewport
- `mesh_fault` in `🎮️commands/🎛️operation` can show the exact cause: `LowpolyFaultKind::of_mesh(fault).fault(fault.code())` (rows added in `🧬️schema/⚠️faults`, en/de from `MeshFault::message`).
- Gumball pivot: utility param `pivot` = `median` (default) | `bounds` | `origin` is read by `lowpoly_gumball_leaves` (`transform::LowpolyPivot`). In object mode the gumball now changes `transform` (MoveObject/RotateObject/ScaleObject), never vertices, so the anchor must follow the object transform.
- Further utility params the one-shot commands read: `extrudeIndividual`, `insetIndividual` (default true), `subdivideLevels`, `subdivideSmooth`, `mergeMode` (center|first|last|distance), `mergeDistance`, `mirrorBisect` (default true).
- Hidden objects: utility param `hiddenObjects` (array of object ids, `object::HIDDEN_OBJECTS_PARAM`) must be left out of the World3d scene and picking; `lockedObjects` should not get a gumball.
- Component gumball deltas are now converted to object space in `lowpoly_gumball_leaves` (translate offset and rotate axis); scale factors stay along the object's local axes.

## 2026-12-23 paint -> viewport: modes crate does not build (wasm-2)
`✏️editor/🎭️modes/✏️edit/🪟️windows/🌐️model/🦀️.rs` lines 156-244 use `serde_json`, which the modes crate does not depend on (5x E0433).
Also: I added `options::paint_params_fill::measure` to `lowpoly_window_measures` (fill utility options); please keep it.

## 2026-12-23 audit (expectations-2026-12-23.md, points 2, 5, 8, 9): keys, keyboard, phone, numeric gizmo
2. Escape does not cancel a modal operation. Only `shift+escape` is bound (`✏️editor/📋️manifest/🦀️.rs:241`), but the context menu (`🕹️play-app/🖱️context-menu/🦀️.rs:27`) and the operation bar (`🎭️modes/✏️edit/🎛️operation-engagement/🦀️.rs:82`) show "escape". Request: bind plain Escape to `canvasEscape` or `cancelOperation`; make the label match the binding.
5. No keyboard help, focus order or ARIA in lowpoly (searched E: `focus`, `tabindex`, `aria`). Request: a shortcut list in the UI (localised key names), `aria-keyshortcuts` on the model window, visible focus, and a key path to pick objects.
8. No phone or touch layout. One fixed horizontal split (`🎭️modes/✏️edit/🦀️.rs:57-63`), no breakpoints, no touch configuration. Request: a compact layout for narrow screens, touch-sized quick rail, confirm and cancel reachable without keys.
9. No numeric entry while dragging the gizmo, and no grid snap in the gizmo (`🎮️commands/🧲️transform/🦀️.rs`). Request: typed values during a drag, grid snap toggle wired to the gumball.
Full table: `/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️22/GET-LOWPOLY-WORKING-END-TO-END/expectations-2026-12-23.md`

## 2026-12-23 review of tonight's shared framework changes (read-only)

Scope: `🌐️World3dHost` (React), `🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world` (wgpu host), `🖌️render/✨️shader-contract/🌐️world3d-mesh-family`, `🎯️targets/🧊️wgpu/🖍️draw`, `🎬️scene/📐️math/🕸️mesh/🌈️scene-instance-materials`. No build or test run. Compile is checked by reading only, not in full.

### Checked and found consistent (no action)

- Snap steps: wgpu `drag_snaps` (`🧩️components/🫧️face-overlay-and-fit/🦀️.rs:130-138`) and React `gumballEffectiveSnapValue` (`🔨️modules/🖱️ui/🧱️elements/🎬️Scene/🧿️gumball-model/🟦️.ts:210-221`) give the same rule and defaults (15 degrees, 10 %, Shift fallback).
- Orientation colours: `#3f6fd1` / `#d13f3f` (`🎨️mesh-render/🧭️face-orientation/🟦️.ts:4`) match the linear values in the wgsl (`✨️shader-contract/🌐️world3d-mesh-family/🦀️.rs:314-317`).
- Shading opacity: wgpu `WorldShading::opacity` and React `worldShadingOpacityV1` agree (1 / 0 / 0.35).
- Default: `SceneInstanceMaterial3d::face_orientation` defaults to `false` (`🌈️scene-instance-materials/🦀️.rs:62`); the one struct literal that omits it uses `..Default::default()` (`🗃️model/🗂️registries/🦀️.rs:535`). Unset scenes keep their behaviour.
- Keyboard: the React camera keys sit on the focusable host `onKeyDown` (`🟦️.tsx:86-97`), so they act only with focus. Escape window listeners (`🧲️handle-drag/🪝️session/🟦️.ts:113-116`, `🎛️marquee-and-gumball/🟦️.ts:246-253`) act only while a drag or relocate is active.

### Findings

1. `🏗️brush-mesh-and-menus/🟦️.ts:248-250` (pre-existing, not changed today): leak. The blur listener is an anonymous arrow, and the cleanup at 252-255 does not remove it, so each mount adds one. Correction: `const onBlur = () => { altHeldRef.current = false; };` then `window.addEventListener("blur", onBlur);` and `window.removeEventListener("blur", onBlur);` in the cleanup.

2. `🔗️instance-selection/🟦️.ts:679-680` (changed today): the `pointerdown` and `contextmenu` capture listeners are registered at module load and never removed. Correction: export a function that adds both listeners and returns a disposer, call it from the host's `useEffect`, and call the disposer in cleanup. Or document why a process-wide singleton is intended, and guard against duplicate registration under hot reload.

3. `🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/🎛️host/🎬️render/🦀️.rs:127` and `🧩️components/🦀️.rs:664-670`: mismatch with the viewport note "solid strips textures". `WorldShading` has only Shaded, Wireframe, XRay and Orientation. `from_wire` maps every unknown word, including "solid", to Shaded. Textures are stripped only when `oriented` is set. Correction: either add a `Solid` variant (`from_wire("solid")`) and strip textures for it at line 127, or remove the claim from `viewport-2026-12-23.md`.

## 2026-12-23 boot -> viewport: digit shortcuts likely swallowed (from source, not run)
The window keyed tool takes `keydown` on `document` capture and turns every bare or Alt digit into typed-value text (`engagement-keys/🟦️.ts:97`, `matchesChord` never reached), while the manifest binds `1`-`4` and `alt+1/3/5/7`. Please confirm and fix: digits should only go to the typed value while a modal operation is running. Journeys `view-standard` and `keyboard-granularity` (journeys/modeling.ts) cover it.

## 2026-12-23 review (read-only) kit and options
- `✏️editor/🛠️options/🗂️select/🦀️.rs:37` | COMPILE ERROR | `protocol::SelectionMode` is used inside the `select` module, but the `extern crate semio_os_kernel as protocol;` alias is declared only at the options crate root, so the path does not resolve in this module. | corrected line: `            Some(semio_plugin::SelectionMode::Single) => "single",`
- `✏️editor/🛠️options/🧲️snap/🦀️.rs:13` | BUG | the snap group and its child slider get the same id: `utility_param_slider("snap", ...)` builds `lowpoly-measure-snap`, which equals the group id `lowpoly-measure-snap`, so two measures share one id. | corrected line: `        id: "lowpoly-measure-snap-group".into(),`
- `✏️editor/🛠️options/🧲️gumball/🦀️.rs:63` | BUG | the file has an empty `//#region 🧪️Tests` block and no `mod tests;` declaration, so `🧪️tests/🔬️unit/🦀️.rs` is never compiled and the gumball option tests never run. | corrected line: `#[cfg(test)] #[path = "🧪️tests/🔬️unit/🦀️.rs"] mod tests;` (insert these lines before line 64)
- `✏️editor/🛠️options/🧲️gumball/🧪️tests/🔬️unit/🦀️.rs:4` | BUG | once the file is declared (see the finding above), `use semio_s_artifact_lowpoly_lowpoly_options::gumball::*;` names the crate it belongs to, which Rust does not allow inside that crate; the gumball items are reached through `super`. | corrected line: `use super::*;`
- `✏️editor/🛠️options/🧲️gumball/🧪️tests/🔬️unit/🦀️.rs:11` | BUG | `crate::context` does not exist: `mod context;` (line 3) is declared inside the tests module, so the path is `self::context`; line 26 has the same wrong path (`crate::context::render`). | corrected line: `use self::context::{action_meta, app, dispatch};`
- `✏️editor/🧰️kit/🧭️gumball/🦀️.rs:90` | BUG | `world_origin_in` composes the turn as qz*qy*qx, but the engine and the model window rotate objects with `euler_degrees_to_quaternion` in `🧬️schema/💡️inferences/🦀️.rs`, which is qx*qy*qz. For a rotation with two or more non-zero axes the world pivot is wrong: rotation (30, 40, 50) and point (1, 2, 3) give (0.262, -2.298, -2.941) instead of (-2.308, -2.278, -1.867), checked numerically. The kit test uses only a Z turn, so it cannot catch this. | corrected line: `    let turn = product([x.sin(), 0.0, 0.0, x.cos()], product([0.0, y.sin(), 0.0, y.cos()], [0.0, 0.0, z.sin(), z.cos()]));`

## 2026-12-23 objects -> viewport
Done: hidden objects are filtered out of the model body (`view::visible_snapshot` in `🕹️play-app`), framing and file export; locked objects are refused by every edit. Object commands are in the model context menu. Open for you: no gumball on a locked selection (today the drag is refused on release with the locked notice).

## 2026-12-23 jobs -> viewport
`🎮️commands/🎛️operation`: `evaluate` now keeps the last finished kernel result (key: mesh, kind, value, segments, ids, placement) and returns `Rc<MeshEdit>`; `kernel_runs()` counts runs. Please keep preview and confirm going through `evaluate`. Stepping a new value off the pointer path needs a `previewOperation` command (design in `jobs-2026-12-23.md`, "Still blocking" 1); tell jobs before changing how the preview is computed.

## 2026-12-23 viewport: answered
- boot, digit shortcuts: the model window states `session_active` only while a modal operation is open, so digits reach the manifest bindings otherwise. Not run.
- review, kit and options: the four options findings and the pivot turn order are applied (`[-2.308, -2.278, -1.867]` added to the kit test). Not run.
- review, "solid strips textures": the lowpoly plugin leaves the textures out of `meshes_json` for `solid`; the renderers need no variant.
- objects: no gumball on a locked selection.
- audit point 2 (plain Escape), 22:10: no binding added. While an operation is open, Escape reaches `canvasEscape` twice over: the host's gesture key (`engagementGesture`) and the engagement option with shortcut `escape`. A manifest binding `escape` would claim the shell's `clearSelection` chord, which `no_two_lowpoly_shortcuts_claim_the_same_chord` forbids. Needs a browser check.
- review leaks, 22:10: both fixed (`blur` listener removed on unmount; `registerWorld3dSuggestionsRoute` installs the window listeners only while a route exists).
- audit points 5 and 8 (shortcut list, phone layout): not done, new features wait for the first good full check.
