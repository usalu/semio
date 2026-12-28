# 🔄️ Places that assume an unturned camera

Written 2026-12-22 by agent `view-modules`. **Read by searching; nothing was compiled or run.** The list is as complete as the searches below; re-run them before wiring.

One source after the change: `viewMatrix` / `inverseViewMatrix` in `🧰️framework/🔨️modules/🖼️canvas/📷️camera/🔄️rotation/🟦️.ts` and `view_matrix` / `inverse_view_matrix` in its `🦀️.rs`.

Path aliases: `R` = `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements`; `H` = `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost`; `W` = `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu`; `T` = `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu`; `F` = `🧰️framework/🔨️modules`; `S` = `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any`; `E` = `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor`; `CP` = `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/✏️editor/🪆️1-any/🎮️commands/🖱️canvas-pointer-down`

Kinds: **BREAKS** wrong picture or input once rotation is not 0; **follows** fixed by the camera type or function it calls; **SAFE** checked, rotation invariant; **COSMETIC** works, looks odd; **GUIDES OWNER** belongs to the main session's guides/rulers agents; **OWNED ELSEWHERE** the two-finger hook of 'Draw: paths and tools'.

## A. State, wire and publication (rotation must exist before anything else can use it)

- **BREAKS** `F/🖱️ui/🪟️viewport/◻️2d/🧬️schema/🦀️.rs`
  - anchor: `pub struct Viewport2d {`
  - converts: persisted camera `{x,y,zoom}`
  - under rotation: no rotation field; used by every window config
- **BREAKS** `F/🖱️ui/🎬️scene/🎬️scenes/🖼️plane/🔲️canvas2d-scene/🦀️.rs`
  - anchor: `pub camera_x: f64,`
  - converts: plugin to host camera
  - under rotation: no rotation on the wire
- **BREAKS** `F/🖱️ui/🎬️scene/📄️documents/🟦️.ts`
  - anchor: `readonly cameraX: number;`
  - converts: TS twin of the scene wire
  - under rotation: same
- **BREAKS** `H/🔶️scene/🟦️.tsx`
  - anchor: `const sceneCamera = useMemo(() => ({ x: scene?.cameraX ?? 0`
  - converts: scene to live camera
  - under rotation: rotation dropped
- **BREAKS** `H/🔶️scene/🟦️.tsx`
  - anchor: `kind: { kind: "canvas", x: camera.x, y: camera.y, zoom: camera.zoom },`
  - converts: own presence view
  - under rotation: peers draw this view upright
- **BREAKS** `H/📷️camera-math/🟦️.ts`
  - anchor: `return left.x === right.x && left.y === right.y && left.zoom === right.zoom;`
  - converts: camera equality for publication and acknowledgement
  - under rotation: a pure turn counts as unchanged and is never published
- **BREAKS** `T/🎭️scene-state/🦀️.rs`
  - anchor: `state.viewport = Viewport { x: canvas.camera_x as f32, y: canvas.camera_y as f32, zoom: canvas.zoom as f32 };`
  - converts: scene to wgpu camera
  - under rotation: rotation dropped
- **BREAKS** `W/🗃️scene-state/📐️viewport-drag-and-accessibility-controls/🦀️.rs`
  - anchor: `viewport.map(|viewport| Self { x: viewport.x as f32, y: viewport.y as f32, zoom: viewport.zoom as f32 })`
  - converts: typed and JSON camera into wgpu `Viewport`
  - under rotation: no rotation field
- **BREAKS** `W/📷️scene-camera-dispatch/🦀️.rs`
  - anchor: `args: crate::action_args_json!({ "surfaceId": surface_id, "camera": { "x": viewport.x, "y": viewport.y, "zoom": viewport.zoom } })`
  - converts: wgpu `setCamera` arguments
  - under rotation: rotation lost on every gesture
- **BREAKS** `E/🧾️bounded-commands/🦀️.rs`
  - anchor: `config.viewport.zoom = payload.value;`
  - converts: typed camera commands
  - under rotation: no rotation command or payload
- **BREAKS** `S/👁️viewer/🎭️modes/👁️view/🪟️windows/🖼️canvas/🦀️.rs`
  - anchor: `let mut scene = Canvas2dScene::base(camera.x, camera.y, camera.zoom, layers.json.clone());`
  - converts: viewer camera to scene
  - under rotation: no rotation
- **BREAKS** `E/🎭️modes/✏️edit/🪟️windows/🖼️canvas/🦀️.rs`
  - anchor: `let mut scene=Canvas2dScene::base(config.viewport.x,config.viewport.y,config.viewport.zoom,String::new());`
  - converts: editor camera to scene
  - under rotation: no rotation

## B. Web host: input to world, navigation, framing

- **BREAKS** `H/📷️camera-math/🟦️.ts`
  - anchor: `export function worldToScreenLogical(`
  - converts: world to screen
  - under rotation: scale and offset only
- **BREAKS** `H/📷️camera-math/🟦️.ts`
  - anchor: `export function screenToWorldLogical(`
  - converts: screen to world
  - under rotation: every pointer position is wrong
- **BREAKS** `H/📷️camera-math/🟦️.ts`
  - anchor: `export function zoomCameraAtScreen(`
  - converts: anchored zoom (wheel, trackpad)
  - under rotation: anchor drifts
- **OWNED ELSEWHERE** `H/📷️camera-math/🟦️.ts`
  - anchor: `export function canvasPinchCamera(`
  - converts: pinch camera
  - under rotation: replaced by the two-finger hook (plan-tools 8.2); do not change it
- **BREAKS** `H/🗂️layers-session/🟦️.ts`
  - anchor: `x: this.panCameraStart.x - (x - this.panStart.x) / zoom,`
  - converts: drag pan
  - under rotation: pan moves along document axes, not under the finger
- **BREAKS** `H/🗂️layers-session/🟦️.ts`
  - anchor: `this.moveCamera(intent.kind === "pan" ? { ...this.camera, x: this.camera.x + intent.dx / zoom`
  - converts: scroll pan
  - under rotation: same
- **BREAKS** `H/🗂️layers-session/🟦️.ts`
  - anchor: `const camera = request && fitCanvasFrame(request, this.logicalWidth, this.logicalHeight, this.readInsets?.());`
  - converts: initial and resize framing
  - under rotation: fits the unturned box; content is cut off
- **BREAKS** `H/🗂️layers-session/🟦️.ts`
  - anchor: `const camera = bounds && fitCanvasFrame({ revision: 0, bounds, padding: CANVAS_FIT_PADDING_PX }`
  - converts: fit all and fit selection
  - under rotation: same
- **BREAKS** `F/🖱️ui/🎬️scene/📷️framing/🟦️.ts`
  - anchor: `export function fitCanvasFrame(`
  - converts: framing law
  - under rotation: no rotation parameter (use `fitRotated`)
- **follows B** `H/🟦️.tsx`
  - anchor: `return screenToWorldLogical(clientX - box.left, clientY - box.top, cameraRef.current, box.width, box.height);`
  - converts: surface point registry
  - under rotation: follows camera-math
- **follows B** `H/🔸️publish-catalogue-drag/🟦️.tsx`
  - anchor: `const screen = worldToScreenLogical(wx, wy, cameraRef.current, rect.width, rect.height);`
  - converts: tutorial and catalogue drag geometry
  - under rotation: follows camera-math (points are mapped one by one; a two-corner box would not)
- **SAFE** `H/🗂️layers-session/🟦️.ts`
  - anchor: `this.showPendingSelection(layersInPolygon(this.parseLayers(), screen.map(([px, py]) => this.worldOf(px, py))`
  - converts: local marquee preview
  - under rotation: safe: all four screen corners are converted

## C. Web host: painting, overlays, caches, culling

- **BREAKS** `H/🗂️layers-session/🟦️.ts`
  - anchor: `ctx.translate(logicalWidth * 0.5 - this.camera.x * zoom, logicalHeight * 0.5 - this.camera.y * zoom);`
  - converts: main content transform
  - under rotation: must become `setTransform(dpr * viewMatrix)`
- **BREAKS** `H/🖍️layer-paint/🟦️.ts`
  - anchor: `const minX = camera.x - halfW;`
  - converts: background grid extent
  - under rotation: corners of a turned view stay empty (use `rotatedVisibleBounds`)
- **BREAKS** `H/🎨️paint/🟦️.ts`
  - anchor: `const cached=effects!==undefined&&camera.b===0&&camera.c===0&&camera.a>0&&camera.d>0;`
  - converts: effect cache use
  - under rotation: correct picture, but every scope is filtered again on every frame while turned
- **guarded** `H/🎨️paint/🟦️.ts`
  - anchor: `const shown=effects.cache.show(group.id,{sources,effect:group.effect,scaleX:camera.a,scaleY:camera.d,view:[-camera.e/camera.a,-camera.f/camera.d`
  - converts: cache view box and blit
  - under rotation: only reached when upright
- **SAFE** `H/🎨️paint/✨️effects/🟦️.ts`
  - anchor: `const scale = Math.sqrt(Math.abs(camera.a * camera.d - camera.b * camera.c)), shadow = effect.shadow;`
  - converts: effect lengths
  - under rotation: already uses the full matrix
- **BREAKS** `H/⏯️tool-run-trace/🟦️.tsx`
  - anchor: `ctx.setTransform(ratio * zoom * m[o]!, ratio * zoom * m[o + 1]!`
  - converts: tool run trace instances
  - under rotation: diagonal camera written by hand
- **BREAKS** `H/🧭️gumball/🟦️.tsx`
  - anchor: `return { x: (x - view.camera.x) * zoom + view.viewportWidth * 0.5, y: (y - view.camera.y) * zoom + view.viewportHeight * 0.5 };`
  - converts: gumball world to screen
  - under rotation: knobs sit at the wrong place
- **BREAKS** `H/🧭️gumball/🟦️.tsx`
  - anchor: `return { x: (x - view.viewportWidth * 0.5) / zoom + view.camera.x, y: (y - view.viewportHeight * 0.5) / zoom + view.camera.y };`
  - converts: gumball drag deltas
  - under rotation: drag moves in the wrong direction
- **BREAKS** `H/🧭️gumball/🟦️.tsx`
  - anchor: `return { x: from.x, y: from.y, width: body[2] * zoom, height: body[3] * zoom };`
  - converts: body hit rectangle
  - under rotation: must be a quadrilateral; axis knobs must also follow the turned axes
- **BREAKS** `H/🔤️text-edit/🟦️.tsx`
  - anchor: `const at = worldToScreenLogical(edit.x, edit.y, camera.current, view.current.width, view.current.height);`
  - converts: canvas text field placement
  - under rotation: field stays upright (needs a rotate in its transform)
- **BREAKS** `F/🖱️ui/🎬️scene/🔤️text-overlay/🟦️.ts`
  - anchor: `return [zoom * a, zoom * b, zoom * c, zoom * d, zoom * (e - x) + viewport.width / 2, zoom * (f - y) + viewport.height / 2];`
  - converts: text overlay matrix (caret, selection, hit)
  - under rotation: wrong place and angle
- **BREAKS** `R/👕️canvas-presence/🟦️.tsx`
  - anchor: `const screen = canvasPointToScreen(localCanvas, localSize, [peer.pointer[0], peer.pointer[1]]);`
  - converts: peer cursor
  - under rotation: drawn at the wrong place in a turned view
- **BREAKS** `F/📡️replication/👕️peer-overlay/🟦️.ts`
  - anchor: `export function canvasPeerViewportRect(`
  - converts: peer viewport frame
  - under rotation: upright rectangle; needs four corners and the peer rotation
- **GUIDES OWNER** `H/📏️guides/🟦️.ts`
  - anchor: `const left = camera.x - width / (2 * zoom), right = camera.x + width / (2 * zoom);`
  - converts: grid guide extent
  - under rotation: corners stay empty
- **GUIDES OWNER** `H/📏️guides/🟦️.ts`
  - anchor: `const at = Math.round((index * minor - origin) * zoom + centre) + 0.5;`
  - converts: ruler ticks
  - under rotation: a ruler cannot label a turned axis; hide rulers while turned or draw view rulers
- **GUIDES OWNER** `H/📏️guides/✋️drag/🟦️.ts`
  - anchor: `const zoom = scene.camera.zoom || 1, world = screenToWorldLogical(point.x, point.y, scene.camera, scene.width, scene.height);`
  - converts: guide hit and drag (TS)
  - under rotation: follows camera-math once it takes rotation
- **GUIDES OWNER** `H/📏️guides/✋️drag/🦀️.rs`
  - anchor: `[0, 1].map(|axis| scene.camera[axis] + (point[axis] - scene.size[axis] / 2.0) / zoom)`
  - converts: guide hit and drag (Rust)
  - under rotation: own copy of screen to world, camera is `[x,y,zoom]`

## D. wgpu canvas

- **BREAKS** `W/🗃️scene-state/📐️viewport-drag-and-accessibility-controls/🦀️.rs`
  - anchor: `pub fn screen_to_world(&self, sx: f32, sy: f32, origin: Rect) -> (f32, f32) {`
  - converts: screen to world
  - under rotation: scale and offset only
- **BREAKS** `W/🗃️scene-state/📐️viewport-drag-and-accessibility-controls/🦀️.rs`
  - anchor: `pub fn world_to_screen(&self, wx: f32, wy: f32, origin: Rect) -> (f32, f32) {`
  - converts: world to screen
  - under rotation: same
- **BREAKS** `H/🎨️paint/🦀️.rs`
  - anchor: `pub fn camera(x: f64, y: f64, zoom: f64, left: f64, top: f64, width: f64, height: f64) -> Self {`
  - converts: paint camera affine
  - under rotation: must be built from `view_matrix`
- **BREAKS** `W/⌨️scene-input/🦀️.rs`
  - anchor: `state.viewport.x -= drag_dx / viewport.zoom.max(0.01);`
  - converts: drag pan
  - under rotation: pan direction wrong
- **BREAKS** `W/⌨️scene-input/🦀️.rs`
  - anchor: `state.viewport = Viewport { x: anchor.0 - (x - inner.x - inner.w * 0.5) / zoom`
  - converts: wheel zoom
  - under rotation: anchor drifts
- **BREAKS** `W/⌨️scene-input/🦀️.rs`
  - anchor: `state.viewport.x += dx / zoom;`
  - converts: scroll pan
  - under rotation: pan direction wrong
- **BREAKS** `W/⌨️scene-input/🦀️.rs`
  - anchor: `state.viewport = Viewport { x: anchor.0 - (x - inner.x - inner.w * 0.5) / next, y: anchor.1 - (y - inner.y - inner.h * 0.5) / next, zoom: next };`
  - converts: trackpad pinch
  - under rotation: anchor drifts
- **OWNED ELSEWHERE** `W/⌨️scene-input/🦀️.rs`
  - anchor: `let anchor = state.viewport.screen_to_world((moved.last_x + ox) * 0.5`
  - converts: two-finger camera
  - under rotation: replaced by the two-finger hook (plan-tools 8.4); view branch must call `apply_gesture`
- **BREAKS** `W/⌨️scene-input/🦀️.rs`
  - anchor: `fn canvas_camera(surface_id: &str) -> (f64, f64, f64) {`
  - converts: camera tuple handed to gumball and presence
  - under rotation: no rotation
- **BREAKS** `W/🎨️scene-render-entry/🦀️.rs`
  - anchor: `let Some(camera) = request.fit(f64::from(bounds.w), f64::from(bounds.h)) else { return false };`
  - converts: framing
  - under rotation: fits the unturned box
- **BREAKS** `W/🖌️canvas2d/🔷️shape-fills-and-render/🦀️.rs`
  - anchor: `let Some(camera) = request.fit(bounds.w as f64, bounds.h as f64) else { return false };`
  - converts: framing
  - under rotation: same
- **BREAKS** `W/🖌️canvas2d/🔷️shape-fills-and-render/🦀️.rs`
  - anchor: `let camera = [f64::from(viewport.x), f64::from(viewport.y), f64::from(viewport.zoom)];`
  - converts: camera for the text field
  - under rotation: no rotation
- **BREAKS** `W/🖌️canvas2d/🔷️shape-fills-and-render/🦀️.rs`
  - anchor: `semio_renderer_wgpu_canvas2d_host::paint(scene, inner, (f64::from(viewport.x), f64::from(viewport.y), f64::from(viewport.zoom)), ctx.theme, ctx.draw); ⏎         order.close`
  - converts: camera for the gumball painter
  - under rotation: no rotation
- **BREAKS** `W/🖌️canvas2d/🔷️shape-fills-and-render/🦀️.rs`
  - anchor: `let (x0, y0) = viewport.world_to_screen(item.x0 as f32, item.y0 as f32, inner);`
  - converts: packet lines (and the rect, circle records after it)
  - under rotation: lines fine once converted; `width * zoom` rectangles stay upright
- **BREAKS** `W/🖌️canvas2d/🔷️shape-fills-and-render/🦀️.rs`
  - anchor: `let (sx, sy) = viewport.world_to_screen(layer.x as f32, layer.y as f32, inner);` (2 matches)
  - converts: legacy rect and image layers
  - under rotation: top left converted, width and height only scaled: upright rectangles
- **BREAKS** `W/🖌️canvas2d/🔷️shape-fills-and-render/🦀️.rs`
  - anchor: `let settling = super::scopes::canvas_zoom_settling(&scene.host_id, viewport.zoom, ctx.draw.clock_seconds());`
  - converts: effect settling
  - under rotation: keyed on zoom only; a turning view counts as settled
- **BREAKS** `W/🖌️canvas2d/🪣️packet-image-and-blend/🦀️.rs`
  - anchor: `let (wx1, wy1) = viewport.screen_to_world(inner.x + inner.w, inner.y + inner.h, inner);` (2 matches)
  - converts: checkerboard extent (first occurrence) and grid extent
  - under rotation: two corners do not bound a turned view; checker squares are pushed as upright rects
- **BREAKS** `W/🖌️canvas2d/🖼️scene-nodes-and-image-upload/🦀️.rs`
  - anchor: `let [right, bottom] = camera.apply([x + width, y + height]);`
  - converts: layer `clipRect`
  - under rotation: two corners give a wrong upright scissor; needs a polygon clip
- **SAFE** `W/🖌️canvas2d/🖼️scene-nodes-and-image-upload/🦀️.rs`
  - anchor: `let matrix=[(a/text_scale) as f32`
  - converts: painted text
  - under rotation: already uses the full matrix
- **SAFE** `W/🖌️canvas2d/🖼️scene-nodes-and-image-upload/🦀️.rs`
  - anchor: `ctx.draw.push_raster_quad_affine(`
  - converts: painted images
  - under rotation: already affine
- **BREAKS** `W/🖌️canvas2d/🎯️context-target/🦀️.rs`
  - anchor: `let camera = Affine::camera(x, y, zoom, f64::from(bounds.x), f64::from(bounds.y), f64::from(bounds.w), f64::from(bounds.h));`
  - converts: right-click target
  - under rotation: camera tuple without rotation
- **BREAKS** `W/🖌️canvas2d/🫥️scopes/🦀️.rs`
  - anchor: `offset: [(shadow.dx * zoom) as f32, (shadow.dy * zoom) as f32],`
  - converts: shadow offset
  - under rotation: offset is scaled but not turned
- **BREAKS** `W/🖌️canvas2d/🫥️scopes/🦀️.rs`
  - anchor: `(((value - origin) / self.zoom * 4.0).round() as i64).hash(&mut hasher);`
  - converts: scope texture revision
  - under rotation: assumes a translate-scale camera; rotation is not hashed, so stale textures
- **BREAKS** `H/🎯️targets/🧊️wgpu/🦀️.rs`
  - anchor: `GumballView { camera_x: camera.0, camera_y: camera.1, zoom: camera.2, width: f64::from(inner.w), height: f64::from(inner.h) }`
  - converts: gumball view
  - under rotation: no rotation
- **BREAKS** `H/🎯️targets/🧊️wgpu/🦀️.rs`
  - anchor: `let (to_x, to_y) = pivot_screen([left + width, top + height], view);`
  - converts: gumball body hit
  - under rotation: two-corner rectangle
- **BREAKS** `W/🗃️scene-state/✍️editor-ink-gumball-and-canvas-layer-wire/🦀️.rs`
  - anchor: `((x - self.camera_x) * self.zoom() + self.width * 0.5, (y - self.camera_y) * self.zoom() + self.height * 0.5)`
  - converts: gumball world to screen
  - under rotation: scale and offset only
- **BREAKS** `W/🗃️scene-state/✍️editor-ink-gumball-and-canvas-layer-wire/🦀️.rs`
  - anchor: `((x - self.width * 0.5) / self.zoom() + self.camera_x, (y - self.height * 0.5) / self.zoom() + self.camera_y)`
  - converts: gumball screen to world
  - under rotation: same
- **BREAKS** `T/🎭️scene-state/🔤️text-field/🦀️.rs`
  - anchor: `let placed = overlay.placement(camera, [inner[2], inner[3]]);`
  - converts: text field matrix
  - under rotation: camera `[x,y,zoom]`
- **BREAKS** `F/🖱️ui/🎬️scene/🔤️text-overlay/🦀️.rs`
  - anchor: `pub fn placement(&self, camera: [f64; 3], viewport: [f64; 2]) -> [f64; 6] {`
  - converts: overlay matrix law
  - under rotation: needs rotation

## E. Presence wire and peer overlay math (Rust)

- **BREAKS** `F/📡️replication/📡️wire/👥️presence/🪟️view-records-and-codec/🦀️.rs`
  - anchor: `Canvas { x: f64, y: f64, zoom: f64 },`
  - converts: peer view record
  - under rotation: no rotation; codec, decoder and tests follow
- **BREAKS** `F/📡️replication/👕️peer-overlay/🦀️.rs`
  - anchor: `pub fn canvas_point_to_screen(local_view: (f64, f64, f64)`
  - converts: peer pointer to local screen
  - under rotation: local rotation ignored
- **BREAKS** `F/📡️replication/👕️peer-overlay/🦀️.rs`
  - anchor: `pub fn canvas_peer_viewport_rect(`
  - converts: peer viewport
  - under rotation: upright rectangle
- **follows E** `R/👕️canvas-presence/🎯️targets/🧊️wgpu/🦀️.rs`
  - anchor: `pub fn canvas_screen_to_point(camera: (f64, f64, f64)`
  - converts: own pointer to world (board windows)
  - under rotation: boards do not rotate; change only with the shared record

## F. Draw plugin: pointer, preview, snapping, overlays

- **BREAKS** `CP/🎯️tool-context/🦀️.rs`
  - anchor: `pub fn canvas_point_to_world(viewport: &store::Viewport2d, x: f64, y: f64, viewport_w: f64, viewport_h: f64) -> (f64, f64) {`
  - converts: every plugin-side pointer position
  - under rotation: all tools act at the wrong point (callers: canvas-pointer-down, -move, -up, drawing-session)
- **BREAKS** `CP/🧲️snapping/🦀️.rs`
  - anchor: `[viewport.x - across, viewport.y - down, viewport.x + across, viewport.y + down]`
  - converts: visible region for snapping
  - under rotation: misses candidates in the turned corners
- **BREAKS** `CP/🖌️drawing-session/🦀️.rs`
  - anchor: `TracePointerJob::new_marquee(&document, context.start, end, false)`
  - converts: rectangle selection from two world points
  - under rotation: selects a document-aligned box instead of the screen rectangle; pass the four turned corners as a lasso
- **SAFE** `CP/🖌️drawing-session/🦀️.rs`
  - anchor: `DRAWING_MARQUEE_THRESHOLD_PX / self.window_config.viewport.zoom.max(1e-6)`
  - converts: screen lengths to document lengths
  - under rotation: rotation invariant
- **SAFE** `E/🖐️gesture-owners/🦀️.rs`
  - anchor: `let tolerance = session.pick_pixels() / session.window_config.viewport.zoom.max(1e-6);` (4 matches)
  - converts: pick tolerances (4 places)
  - under rotation: rotation invariant
- **SAFE** `S/🧬️schema/🧮️geometry/🎛️handles/🦀️.rs`
  - anchor: `let mut distance=8.0/zoom.max(1e-6);`
  - converts: handle hit radius
  - under rotation: invariant; the handles turn with the view
- **COSMETIC** `E/🎭️modes/✏️edit/🪟️windows/🖼️canvas/🦀️.rs`
  - anchor: `("transform".to_string(), semio_framework_value::ToValue::to_value(&vec![1.0, 0.0, 0.0, 1.0, below[0], below[1] + 10.0 / zoom])),`
  - converts: crop hint placed 'below'
  - under rotation: hint and every overlay label turn with the view (decide: counter-rotate text)
- **COSMETIC** `E/🎭️modes/✏️edit/🪟️windows/🖼️canvas/🦀️.rs`
  - anchor: `if let Some((crop,_))=cropped { meta.push(("cursors".to_string(), crop_cursors(crop,config.viewport.zoom.max(1e-6)))); }`
  - converts: cursor zones over crop handles
  - under rotation: resize cursor names point the wrong way
- **COSMETIC** `S/🧬️schema/🎬️scene/🧵️mounted/🚧️excess/🦀️.rs`
  - anchor: `let size = 14.0 / zoom.max(1e-6);`
  - converts: excess-drawing notice
  - under rotation: text turns with the view

## G. Added by the session after an independent search

- **SAFE** `H/🎯️local-select/🟦️.ts`, `drawPendingSelection`: only a line width, `3 / zoom`; the caller applied the camera.
- **NEW, checked** `S/🧬️schema/🧮️geometry/🏷️measure-labels` and `E/🎭️modes/✏️edit/🪟️windows/🖼️canvas/📏️measure-overlay` (being written elsewhere): they already take a full view matrix and derive the zoom from it. They need the real `view_matrix` as input, nothing else. Read in excerpts only.

## Decisions, not breakage

- Arrow-key nudge, Shift axis locks and 15° constraints, new rectangles and ellipses stay aligned to document axes. Recommended: keep.
- Paste and insert 'at the view centre' stay right (the centre is `x, y`).
- Zoom in, out and 100 % keep centre and therefore stay right.

## Not in the list on purpose

`infinite_canvas::camera` (`F/🖼️canvas/📷️camera/🦀️.rs`) and its other users (board, node graph, tiled map, world 2d overlays, ink, paint2d, icon render, VFS) keep rotation 0: rotation is a separate type, so they do not change. `Paint2dHost` uses `camera-math` and is unaffected while its functions keep their behaviour.

## Searches used

Recursive `grep -E` over `.rs .ts .tsx` in: `H`, `W`, `R/👕️canvas-presence`, `T/🎭️scene-state`, `T/🔄️canvas2d-host`, `F/🖼️canvas/🎨️react-renderer`, the draw `✏️editor` and `🏅️standards` trees; tests, stories, generated files, ink, node graph, map and world paths excluded.

```
\.zoom\b|[*/] *zoom\b|\bzoom *[*/]|[Cc]amera[\.\[][xy0-2]\b|camera_[xy]\b|camera\.(a|b|c|d|e|f)\b|screenToWorld|worldToScreen|screen_to_world|world_to_screen|Affine::camera|camera_content_affine|fitCanvasFrame|fit_inset|\.fit\(|getTransform|line_scale|zoomCameraAtScreen|wheelCameraAtScreen|canvasPinchCamera|canvasZoomInCss|zoom_settling|content_coverage|fit_camera|view_bounds|viewport_w|canvas_camera\b
```

Follow-up greps: `textOverlayPlacement|placement(`, `clip_rect|clipRect`, `canvas_point_to_screen|canvasPeerViewportRect`, `PresenceViewKind::Canvas`, `cameraX|camera_x`, `marquee`, `struct Viewport2d`, `pub struct Canvas2dScene`.

Weak spots of the method: a conversion that names its variables otherwise (for example `scale`, `k`) escapes these patterns; `T` beyond the two folders was only searched by the follow-up greps; the gumball painter's later branches, ink and `🎠️` host code outside these folders were not read line by line.
