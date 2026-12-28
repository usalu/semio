# 🔭️ View features: what exists and the phase B edit plans (7 modules)

2026-12-22, agent `view-modules`. Companion: `🔄️unrotated-camera-sites.md` (every place that assumes an unturned camera).

**2026-12-23:** `🧾️edits/view-features.json` is what gets applied and replaces the prose of sections 1–6 where they differ: the turn travels as meta `viewRotation` (no scene wire field), and the draw window keeps it as `view_rotation`. Its `open` list holds what is not done.

## ❌️ Failures, gaps, unverified

- **No Rust was compiled. No `repo` or `bun` test ran.** The TypeScript tests were run only through my own `node` shim that imitates `bun:test` (`bun` is not on PATH). That is a hand check, not a passed test.
- Nothing is mounted: no crate, package or host imports the new files. **No feature is usable.**
- Two-finger hook: `applyGesture` takes `PinchViewMove {matrix, from, to}` as it is (TS, checked live against `👆️gesture/🤏️motion`). Rust takes the three fields separately (`apply_gesture(camera, size, step.matrix, step.from, step.to)`), so the camera crate needs no dependency. **Mismatch to note:** plan-tools 8.2/8.4 `applyViewMove` / wgpu block ignore the turn; with rotation they must be replaced (section 1).
- Unit parsing exists **twice** until step 5 deletes the copy in `🎚️transform-panel`.
- Rust/TS equality of turned cameras relies on `sin`/`cos` agreeing to about 1e-12; fixtures use a relative tolerance of 1e-6. Upright cameras and quarter turns are exact.
- Fit law: follows `fitCanvasFrame`/`Canvas2dFraming::fit_inset` (what the hosts use). `camera::fit_camera` may differ in the last bit.
- Contrast, hue/saturation and warmth pixels are compared with tolerance 1 (integer against floating oracle). `sharp.modulate` is **not** used: it works in LCh, ours in HSL.
- `OutlinePick` walks `OutlineNode`s that own their segments; build them once per scene revision, not per click. Rectangle and lasso selection in outline view are **not** designed.
- `pixel_grid_lines` (existing) silently truncates at 2048 lines; the plan below keeps the request inside that, the module should still refuse instead.
- Pixel preview (raster toggle), native wgpu interface scale and the image-adjust model wiring are only outlined: their base does not exist yet or was not read.
- Plan anchors below were copied from files read today; anchors in shared files must be re-read before editing.

## 🎥️ The one view matrix (use these, nothing else)

| | TypeScript `🧰️framework/🔨️modules/🖼️canvas/📷️camera/🔄️rotation/🟦️.ts` | Rust `…/🔄️rotation/🦀️.rs` (`semio-framework-canvas-camera`, `rotation::`) |
|---|---|---|
| world → screen | `viewMatrix(camera: RotatedCamera, size: ViewPoint): ViewMatrix` | `view_matrix(&RotatedCamera, [f64;2]) -> [f64;6]` |
| screen → world | `inverseViewMatrix(camera, size): ViewMatrix` | `inverse_view_matrix(&RotatedCamera, [f64;2]) -> [f64;6]` |
| points | `rotatedWorldToScreen`, `rotatedScreenToWorld` | `world_to_screen`, `screen_to_world` |
| gesture | `applyGesture(camera, size, {matrix, from, to}): RotatedCamera \| null` | `apply_gesture(&camera, size, matrix, from, to) -> Option<RotatedCamera>` |

`RotatedCamera = {x, y, zoom, rotation}`, rotation in **degrees**, clockwise on screen, `(-180, 180]`; `size` = logical canvas size; screen = canvas pixels from the top left. Temporary `viewMatrix()` of plan-tools 8.2 in `📐️Canvas2dHost/🗂️layers-session/🟦️.ts`: its body becomes
```ts
  private viewMatrix(): PinchMatrix {
    return viewMatrix(turnedCamera(this.camera), [this.logicalWidth, this.logicalHeight]);
  }
```
(`turnedCamera` below); wgpu `canvas_view` likewise returns `view_matrix(&viewport.turned(), [inner.w, inner.h])`.

## 📦️ What was written (new files only)

| Module | Folder | Oracle |
|---|---|---|
| rotated camera (131) | `🧰️framework/🔨️modules/🖼️canvas/📷️camera/🔄️rotation` | Three.js (cameras, matrices); live: plain camera-math, `fitCanvasFrame`, pinch-motion module |
| navigator (130) | `…/📷️camera/🗺️navigator` | d3-scale, d3-polygon, Three.js |
| presentation (133) | `S/🧬️schema/🧮️geometry/🎞️presentation` | lodash, `fitCanvasFrame`; step/key tables by hand |
| outline view (132) | `S/…/🧮️geometry/🩻️outline-view` | Three.js curve sampling |
| units (177) | `🧰️framework/🔨️modules/◻️2d/📏️units` | mathjs, `Intl.NumberFormat` |
| interface scale (173) | `🧰️framework/🔨️modules/🖱️ui/🎨️styling/🔎️interface-scale` | lodash; hand table |
| image adjustments (96) | `🧰️framework/🔨️modules/🔲️pixels/🎛️adjust/🎚️image-adjustments` | sharp `negate`, `linear`; Three.js HSL; colour-balance formula by hand |

Each has `🦀️.rs`, `🟦️.ts`, `🧪️tests/{🔬️unit,🧫️fixtures}`. **Why the camera modules sit beside the camera:** no draw type appears in them, web host, wgpu canvas and navigator share them, and they join an existing crate with `serde_json` already a dev dependency. Units sit in `◻️2d` because draw geometry already depends on that crate; adjustments inside the adjust crate because they produce its `Effect` and need no new dependency.

Hand check (what really ran): `node --experimental-transform-types <scratch>/view-modules/run.mjs <7 test files>` — rotation 7/7, navigator 3/3, units 4/4, interface scale 2/2, adjustments 3/3, presentation 3/3, outline 2/2. Scratch: `/private/tmp/claude-501/s/648553828642/scratchpad/view-modules/` (`gen.mjs` regenerates fixtures from the oracles).

## 🔌️ Step 0: mounts

1. `🧰️framework/🔨️modules/🖼️canvas/📷️camera/🦀️.rs`, before `// #region 🔖️Lod`:
```rust
#[path = "🔄️rotation/🦀️.rs"]
pub mod rotation;
#[path = "🗺️navigator/🦀️.rs"]
pub mod navigator;

```
2. `🧰️framework/🔨️modules/◻️2d/🦀️.rs`, before `#[cfg(test)]` + `#[path = "🧪️tests/📤️exports/🦀️.rs"]`: `#[path = "📏️units/🦀️.rs"]` / `pub mod units;`. The export contract test there may need the name (not read).
3. `🧰️framework/🔨️modules/🖱️ui/🎨️styling/🦀️.rs`, after `#[path = "🌓️theme/🦀️.rs"]` / `pub mod appearance;`: `#[path = "🔎️interface-scale/🦀️.rs"]` / `pub mod interface_scale;`. Its `📦️packages/🦀️rust/Cargo.toml` has no dev dependencies: add `[dev-dependencies]` / `serde_json = { workspace = true }`.
4. `🧰️framework/🔨️modules/🔲️pixels/🎛️adjust/🦀️.rs`, after `#[path = "🖌️retouch/🦀️.rs"]` / `mod retouch;`: `#[path = "🎚️image-adjustments/🦀️.rs"]` / `mod image_adjustments;`, and beside `pub use schema::*;`: `pub use image_adjustments::*;`.
5. `S/🧬️schema/🧮️geometry/🦀️.rs`, after `#[path = "💠️symbols/🦀️.rs"]` / `pub mod symbols;`: `#[path = "🎞️presentation/🦀️.rs"]` / `pub mod presentation;` and `#[path = "🩻️outline-view/🦀️.rs"]` / `pub mod outline_view;`.
6. TS exports, `🧰️framework/📦️packages/🟦️typescript/package.json`, after `"./canvas/react-renderer": …,`: `"./canvas/camera-rotation"`, `"./canvas/camera-navigator"` (paths of the two `🟦️.ts`), `"./2d/units"`, `"./ui/interface-scale"`. Pixels package: `"./adjust/image-adjustments": "./🎛️adjust/🎚️image-adjustments/🟦️.ts"`. Export ownership registries, if any check refuses, were not examined.

## 1️⃣ Canvas rotation (131)

**State decision:** do **not** add rotation to `Viewport2d` (about 157 struct literals, persisted by many apps). Only draw turns: add it to the scene and to the draw window config.

1. `🖱️ui/🎬️scene/🎬️scenes/🖼️plane/🔲️canvas2d-scene/🦀️.rs`: after `pub zoom: f64,` add `#[serde(default, skip_serializing_if = "Option::is_none")]` / `pub rotation: Option<f64>,`; in `base` replace `framing: None,` with `rotation: None, framing: None,`. Then follow the compiler and the wire mirrors: `📄️documents/🟦️.ts` (`readonly cameraX: number;` → add `readonly rotation?: number;`), the typed scene `📇️catalog.json`, the generated manifest (regenerate, do not hand edit).
2. `📐️Canvas2dHost/📷️camera-math/🟦️.ts`:
```ts
export type CanvasCamera = {
  x: number;
  y: number;
  zoom: number;
  rotation?: number;
};
/** 🎥️ The camera in the shape the turned view law reads. */
export function turnedCamera(camera: CanvasCamera): RotatedCamera {
  return { x: camera.x, y: camera.y, zoom: camera.zoom || 1, rotation: camera.rotation ?? 0 };
}
```
`worldToScreenLogical` body → `const [x, y] = rotatedWorldToScreen(turnedCamera(camera), [viewportWidth, viewportHeight], [worldX, worldY]); return { x, y };`; `screenToWorldLogical` likewise with `rotatedScreenToWorld`; `zoomCameraAtScreen` → `return rotatedZoomAt(turnedCamera(camera), [viewportWidth, viewportHeight], [screenX, screenY], (camera.zoom || 1) * zoomFactor);`; `sameCanvasCamera` adds `&& (left.rotation ?? 0) === (right.rotation ?? 0)`. Upright results stay bit-identical (fixture test).
3. `📐️Canvas2dHost/🔶️scene/🟦️.tsx`: replace `zoom: scene?.zoom ?? 1 }), [scene?.cameraX, scene?.cameraY, scene?.zoom]);` with `zoom: scene?.zoom ?? 1, rotation: scene?.rotation ?? 0 }), [scene?.cameraX, scene?.cameraY, scene?.zoom, scene?.rotation]);`.
4. `📐️Canvas2dHost/🗂️layers-session/🟦️.ts`:
 - replace the two lines `ctx.translate(logicalWidth * 0.5 - this.camera.x * zoom, …);` + `ctx.scale(zoom, zoom);` with `ctx.transform(...viewMatrix(turnedCamera(this.camera), [logicalWidth, logicalHeight]));`
 - drag pan: replace the object literal `x: this.panCameraStart.x - (x - this.panStart.x) / zoom, y: …` by
```ts
      const start = { ...this.camera, x: this.panCameraStart.x, y: this.panCameraStart.y };
      const held = screenToWorldLogical(this.panStart.x, this.panStart.y, start, this.logicalWidth, this.logicalHeight);
      const now = screenToWorldLogical(x, y, start, this.logicalWidth, this.logicalHeight);
      const next = { ...this.camera, x: start.x - (now.x - held.x), y: start.y - (now.y - held.y) };
```
 - scroll pan (`intent.kind === "pan"`): the new centre is `screenToWorldLogical(this.logicalWidth / 2 + intent.dx, this.logicalHeight / 2 + intent.dy, this.camera, this.logicalWidth, this.logicalHeight)`.
 - `applyViewMove` (from plan-tools 8.2), whole body:
```ts
  applyViewMove(step: PinchViewMove): void {
    const next = applyGesture(turnedCamera(this.camera), [this.logicalWidth, this.logicalHeight], step);
    if (!next) return;
    this.camera = next;
    this.onCameraChange(next, "gesture");
  }
```
 - the two `fitCanvasFrame(` calls: when `this.camera.rotation`, use `fitRotated(bounds, size, padding, [insets.top, insets.right, insets.bottom, insets.left], this.camera.rotation)`.
5. `🖍️layer-paint/🟦️.ts` `drawInfiniteCanvasGrid`: replace the six lines `const halfW …` to `const maxY …` with `const [minX, minY, maxX, maxY] = rotatedVisibleBounds(turnedCamera(camera), [logicalWidth, logicalHeight]);`.
6. `⏯️tool-run-trace/🟦️.tsx`: replace the long `ctx.setTransform(ratio * zoom * m[o]!, …);` with `ctx.setTransform(ratio, 0, 0, ratio, 0, 0); ctx.transform(...viewMatrix(turnedCamera(camera), [viewport.width, viewport.height])); ctx.transform(m[o]!, m[o + 1]!, m[o + 4]!, m[o + 5]!, m[o + 12]!, m[o + 13]!);`, add `camera.rotation` to the effect's dependency list.
7. `🧭️gumball/🟦️.tsx`: private `worldToScreen`/`screenToWorld` bodies → the camera-math functions; `bodyScreen` returns four converted corners (hit test point-in-quadrilateral, SVG `polygon`); knob offsets for move/scale axes are multiplied by `rotationBasis(camera.rotation)`.
8. `🔤️text-edit/🟦️.tsx`: in the `element.style.transform` template add ` rotate(${camera.current.rotation ?? 0}deg)` before `scale(${scale})`.
9. `🖱️ui/🎬️scene/🔤️text-overlay/🟦️.ts` `textOverlayPlacement` (camera gains `rotation?`):
```ts
  const [m, n, o, p, q, r] = viewMatrix({ x, y, zoom, rotation: camera.rotation ?? 0 }, [viewport.width, viewport.height]);
  return [m * a + o * b, n * a + p * b, m * c + o * d, n * c + p * d, m * e + o * f + q, n * e + p * f + r];
```
Rust `placement`: `camera: [f64; 4]` and the same product with `view_matrix`; callers `canvas_text_sync` and `sync_text_overlay` pass the fourth number. The text-overlay crate then needs the camera crate.
10. Effects cache (`🎨️paint/🟦️.ts`, `cached=…camera.b===0…`): no change needed for correctness. Cost while turned: every filtered scope is filtered every frame; follow-up only if it shows.
11. wgpu: add `pub rotation: f32` to `Viewport` (`📐️viewport-drag-and-accessibility-controls`, 13 literals in the wgpu scene folder), plus
```rust
    pub fn turned(&self) -> semio_framework_canvas_camera::rotation::RotatedCamera {
        semio_framework_canvas_camera::rotation::RotatedCamera { x: self.x.into(), y: self.y.into(), zoom: self.zoom.into(), rotation: self.rotation.into() }
    }
```
and make `screen_to_world`/`world_to_screen` call `rotation::{screen_to_world, world_to_screen}` with size `[origin.w, origin.h]` and the origin added. `🎨️paint/🦀️.rs` `Affine::camera` takes `rotation` and returns `view_matrix` shifted by `(left, top)`. Then per site list: pan deltas and wheel/pinch anchors (`zoom_at`, `wheel_at`, `apply_gesture`), `clipRect` → polygon clip, legacy rect/packet records → `push` as turned quads, checkerboard and grid extent → `visible_bounds`, shadow offset turned by `rotation_basis`, scope `revision` returns 0 (no caching) while turned, `canvas_zoom_settling` keyed on `(zoom, rotation)`, gumball view and body hit, scene camera dispatch adds `"rotation"`.
12. Presence: `PresenceViewKind::Canvas { x, y, zoom }` gets `rotation` (codec, `📥️peer-wire-decode`, tests); `canvas_point_to_screen`/`canvasPointToScreen` use the local rotation; the peer frame becomes the four corners `view_quad` of the peer camera mapped into the local view.
13. Draw plugin: config field `view_rotation: f64` (default 0; same six places as `keep_tool_active` in `🎚️config/🦀️.rs`, plus `🧬️schema/{🔣️.json,🟦️.ts,🛰️.proto,🔗️.graphql}`); `W` sets `scene.rotation` after `Canvas2dScene::base(...)`; `setCamera` accepts `rotation`; `canvas_point_to_world` gains `rotation: f64` and calls `rotation::screen_to_world` (callers: canvas-pointer-down/-move/-up, drawing-session; the editor tool crate needs `semio-framework-canvas-camera`); `snap_region` uses `visible_bounds`; `new_marquee` sites use `new_lasso` with the four turned corners when rotation ≠ 0.
14. Commands `rotateViewLeft`, `rotateViewRight`, `resetViewRotation`: exactly the `view_command!` pattern of `E/🎮️commands/🔭️view-window/🦀️.rs`; in `apply`:
```rust
        "rotateViewLeft" => config.view_rotation = normalise_rotation(config.view_rotation - ROTATION_SNAP_DEGREES),
        "rotateViewRight" => config.view_rotation = normalise_rotation(config.view_rotation + ROTATION_SNAP_DEGREES),
        "resetViewRotation" => config.view_rotation = 0.0,
```
No touch handler (the two-finger hook covers it).

**Guides owner (names only):** `📏️guides/🟦️.ts` (grid extent; rulers cannot label a turned axis: hide them while turned or give view rulers), `📏️guides/✋️drag/{🟦️.ts,🦀️.rs}` (screen → world must use the turned law).

## 2️⃣ Navigator (130)

Host overlay, not a plugin window: only the host knows the canvas size and live camera.
1. Draw config `navigator_visible: bool`; `W`, after `if config.rulers_visible { meta.push(…) }`: `if config.navigator_visible { meta.push(("navigator".to_string(), DslValue::Bool(true))); }`; command `setNavigatorVisible` (pattern `setRulersVisible`); toggle in `☑️options/📏️guides` or a new `☑️options/👁️view` measure.
2. New `📐️Canvas2dHost/🗺️navigator/🟦️.tsx`: 200×150 SVG, bottom right; `navigatorLayout(canvasContentBoundsV1(layers), camera, size, [200,150], 8)`, content as a rect, view as `navigatorView` polygon; `pointerdown` → `navigatorPress`, moves → `navigatorDrag`, both through the session's `moveCamera`; focusable with `aria-label` (EN "Navigator: arrow keys move the view, Home centres the drawing" / DE "Navigator: Pfeiltasten verschieben die Ansicht, Pos1 zentriert die Zeichnung"), keys → `navigatorKey`, `stopPropagation` so arrows do not nudge. Mount it in `📐️Canvas2dHost/🟦️.tsx` beside `<Canvas2dTextOverlay` using `observedCameraRefV1`'s `subscribe`.
3. wgpu: paint and hit test beside the gumball in `🔄️canvas2d-host`, calling `navigator::*`. `🖱️ui/🎯️targets/🧊️wgpu/🗺️minimap` is a board-only, upright predecessor; leave it.

## 3️⃣ Presentation mode (133)

State is ephemeral (the canvas window's `🫧️transient`): `page: Option<usize>`, `restore: Option<(Viewport2d, f64)>` (camera and rotation).
1. Commands `startPresentation`, `exitPresentation`, `presentationNext`, `presentationPrevious`, and gesture-only `presentationInput {key?, shift?, x?, width?, button?}` → `presentation_key` / `presentation_pointer` → `presentation_step(page, pages.len(), event)`. Pages: `presentation_pages(artboard frames, drawing bounds)`; start at `artboard_at(frames, view centre)`.
2. `W` while presenting: `scene.framing = Some(Canvas2dFraming { revision, bounds: page, padding: PRESENTATION_PADDING_PX })` with a new revision per step (the existing `scene.framing=Some(…padding:48.0})` line is the model), rotation 0, opaque veil records around the page (`DRAWING_VEIL_EXTENT`), no grid, rulers, guides, selection or other overlays; meta `keyCapture: true`.
3. The framing fit publishes `setCamera`, which would overwrite the stored camera: restore `restore` on exit.
4. Host (domain neutral), `🗂️layers-session`: with `keyCapture`, send key downs (`preventDefault`) and pointer releases as `presentationInput` instead of tools; announce "Page 3 of 7" / "Seite 3 von 7" through `📢️announce`. Full screen: the shell's existing toggle (`🎛️command-registry`, `ui.fullscreen.toggle`).

## 4️⃣ Outline view (132)

1. Config `outline_view: bool`, command `setOutlineView`, toggle beside the grid toggle.
2. `🗺️window-picture/🦀️.rs` `root_group`: add `outline: bool`; replace `group.records.push_str(&semio_framework_pack_json::to_json_string(&canvas_record(&node)));` with a branch that builds `outline_node(&OutlineSource { id: node.id, transform: node.transform, segments: &node.segments, image: node.image.map(|(_, w, h)| [w, h]), visible: node.visible })` and serialises `{id, transform, segments, stroke: {ink: {role: "foreground"}, width: OUTLINE_WIDTH_PX, screenSpace: true}, opacity: 1, blendMode: "normal", visible: true}` — no `groups`, so effects, masks and opacity cannot apply. Hidden layers yield nothing. Text arrives as glyph segments.
3. `WindowPicture` caches records per root: store the flag and rebuild all roots when it changes (`changed` returns `None`).
4. Picking: in `🧵️trace-pointer-job`, `TracePointerWork::Pick`, for a point query with the outline flag run `OutlinePick::new(world, tolerance, nodes.len())` with `advance(&nodes, 1)` per turn instead of `PreparedScenePickJob`. No host local hit preview exists for draw (`localSelect` unset).

## 5️⃣ Unit preference (177) — the code belongs to the transform panel's concept

1. `🎚️transform-panel/🦀️.rs`: delete `UNITS` (with its docstring), `unit_factor`, `struct Expression`, `impl Expression`, `evaluate`, and add `pub use semio_framework_2d::units::{evaluate, unit_factor, UNITS};` (same names and signatures). TS twin: delete `UNITS` and `evaluate`, `import { evaluate, UNITS } from "@semio-tech/framework/2d/units"; export { evaluate, UNITS };`. The panel's unit list is `UNITS.iter()`, so cm, in, pc appear; its fixture rows do not name them and stay valid. Add the three rows to its option fixtures if they list all ids.
2. Preference `lengthUnit: "px"|"mm"|"cm"|"in"|"pt"|"pc"|null`: mirror **every** place of `operationRevealDelay`:
 - `🔨️modules/🎚️config/🧬️schema/🟦️.ts` (field, `required` list, validator), `…/🧬️mutations/🎨️ui-preferences/🟦️.ts` (interface, union, constructor, apply, inverse)
 - `🛍️products/💻️os/🎚️config/🧬️schema/`: new mutation folder `set-length-unit` like `⏳️set-operation-reveal-delay`; `🧬️mutations/🦀️.rs` (`SetOperationRevealDelay(SetOperationRevealDelay),` → add variant), `🎨️ui-preferences/🦀️.rs` (`pub mod` / `pub use`), `🦀️.rs` (field, diff field, merge, apply, inverse), `🟦️.ts`, JSON schemas, `🔗️.graphql`, `🛰️.proto`, oracles, data-class fixture (persisted local only)
 - `🎚️UiPreferences/🟦️.ts` (`emptyUiPreferences`), wgpu `🎛️shell-prefs`, `🔑️storage-prefs-and-i18n`, shell action `🎛️settings`
 - all preference fixtures that list every key (the grep for `operationRevealDelay` gives them).
3. The plugin needs the value: add `length_unit: Option<String>` to `ViewModel` (`🛂️manifest/🖼️view-model/🦀️.rs`) with the same serde/value attributes as `active_tool_id`, filled by both hosts like `terminology`. Draw uses it as the default of `PanelOptions.unit` and for measure, artboard and ruler labels via `format_length(pixels, unit, locale)`; fields commit via `commit_length`.

## 6️⃣ Interface scale (173)

1. Preference `interfaceScale: number|null` (percent), same mirror list as 5.2, mutation `set-interface-scale`, validator: a member of `INTERFACE_SCALE_STEPS`.
2. Web: in `🏛️ShellHost/🎨️theme-driver-settings/🎨️theme-and-driver-state/🟦️.tsx` (`useThemeAndDriverState`), one effect: `document.documentElement.style.fontSize = percent === 100 ? "" : `${rootFontSize(percent)}px``. In an embedded shell this would resize the host page: apply only when the shell owns the document.
3. Settings: `📌️ChromePanels/⚙️settings-general/🟦️.tsx`, before `...(host.locks.locale`, a `Select` item `framework.settings.interfaceScale` over `INTERFACE_SCALE_STEPS` (labels `${step} %`), host fields `interfaceScale`, `setInterfaceScale` in `SettingsHostApi`.
4. Must **not** scale: canvas content, camera zoom, ruler size, pick tolerances (all in canvas px already). Check by test: `screenToWorld` and canvas backing size unchanged at 200 %. Elements sized in `px` will not follow; audit not done.
5. wgpu: no `rem`; chrome metrics need a factor that leaves canvas surfaces alone. Not examined beyond that.

## 7️⃣ Image adjustments (96)

Depends on schema batch 6 (`adjust?` on `DrawingImageBody`, beside `pub height: f64,` / `crop`).
1. Model `DrawingImageAdjust` = the six fields; convert to `ImageAdjustments` field by field; validator calls `check_adjustments`.
2. Command `adjustImage {layerId, brightness, contrast, saturation, hue, warmth, invert}`, one undoable `adjust-image` event, locked layers refused; inspector: five sliders plus a switch, "Reset" sends neutral.
3. Derived pixels: one resumable job per (asset, crop, `adjustment_cache_key`): copy the crop, then one `EffectJob` per entry of `adjustment_effects` in order, tile windows, progress `completed/total` over all effects, cancel by drop. Empty key = use the asset itself. Canvas, PNG, PDF, SVG read the same result (design). The raster lane it plugs into (`🎬️scene/🖼️asset`, `📷️raster`) was not read.

## 🔲️ Window options and the finished pixel grid

Config `pixel_grid: bool`, command `setPixelGrid`, toggle in `☑️options/📏️guides` after the rulers toggle. `W`, when `pixel_grid` and `zoom >= PIXEL_GRID_ZOOM`: for each artboard (else content bounds) clipped to `viewport ± 1024` units, `pixel_grid_lines` per axis → one `overlay_record("overlay:pixel-grid", …)` with `screenSpace` hairline. World records, so both hosts and rotation work unchanged. Pixel preview (`pixel_preview_frame`) needs the raster plan: separate package.

## ⌨️ Commands, chords, labels

Chords checked against `⌨️shortcuts/🔣️shell.json`, framework history keys and the draw manifest by text search (not by a conflict test). The design's `mod+y` for outline view **conflicts**: it is Redo.

| Command | Chord | EN | DE |
|---|---|---|---|
| `rotateViewLeft` | `mod+alt+shift+arrowleft` | Rotate View Left | Ansicht nach links drehen |
| `rotateViewRight` | `mod+alt+shift+arrowright` | Rotate View Right | Ansicht nach rechts drehen |
| `resetViewRotation` | `mod+alt+shift+arrowup` | Reset View Rotation | Ansichtsdrehung zurücksetzen |
| `setOutlineView` | `mod+alt+y` | Outline View | Konturansicht |
| `startPresentation` | `mod+alt+enter` | Present | Präsentieren |
| `exitPresentation` | `escape` (captured) | Exit Presentation | Präsentation beenden |
| `setNavigatorVisible` | none | Show Navigator | Navigator anzeigen |
| `setPixelGrid` | none | Pixel Grid | Pixelraster |
| `adjustImage` | none | Adjust Image | Bild anpassen |
| settings | none | Interface Size / Length Unit | Oberflächengröße / Längeneinheit |
| sliders | none | Brightness, Contrast, Saturation, Hue, Warmth, Invert | Helligkeit, Kontrast, Sättigung, Farbton, Wärme, Umkehren |

Every draw command: brief's seven places (`E/🦀️.rs` table and `use`, `🛂️manifest` with `describe`, `use_when`, `action_interactive_job` next to `setRulersVisible`, `🧾️bounded-commands` id list, publication contract `WindowConfig` and match arm, `🔏️proof-catalogs`, `🌉️args-bridge` for defaulted args, `🗣️terminology` beside `show_rulers:`, closed command-law lists).

## 🧪️ Tests to run in phase B

- The 7 new pairs: `repo test-file` on each `🧪️tests/🔬️unit/🟦️.ts`; `cargo test` for `semio-framework-canvas-camera`, `semio-framework-2d`, `semio-ui-styling`, `semio-framework-pixels-adjust`, draw geometry.
- Regression: camera-math and framing tests, `📐️Canvas2dHost/🧪️tests` (touch mock uses `pinch`), gumball and text-overlay tests, transform-panel pair, canvas-window config pair, command-laws, args-bridge, UI preference fixtures, presence codec.
- New with the wiring: a turned-camera pointer round trip through `canvas_point_to_world`; host overlay positions at 30°; presentation restores the camera; outline view picks a stroke and not a fill; preference survives reload.
