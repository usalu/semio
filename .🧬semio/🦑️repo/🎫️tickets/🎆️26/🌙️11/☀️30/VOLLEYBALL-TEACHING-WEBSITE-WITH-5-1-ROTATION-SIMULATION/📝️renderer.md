# 📝️ Renderer: timeline contract, figure sampler, cameras, 3D scene, tactics board

Paths are relative to `/Users/ueli/Documents/semio/🎓️teaching/🏐️volleyball` unless they start with `🧰️framework`. Everything below is built and green: 9 volleyball test files with 275 tests (the renderer owns 174 of them), 13 framework viewer test files with 185 tests, `tsc` clean on both packages.

## 1. The contract the rally choreographer writes

`🧬️schema/🎬️timeline/🔣️.json` (JSON Schema 2020-12, `semio.volleyball.timeline/v1`) with the typed twin `🧬️schema/🎬️timeline/🟦️.ts` (`Timeline`, `Snapshot`, `timelineIssues`, `TIMELINE_SCHEMA`).

- Frame: metres, origin at the court centre on the floor, `x` towards the opponent (net at `x = 0`, our side `x < 0`), `y` up, `z` to the right of a player on our side who faces the net. Yaw `0` faces `+x`, positive yaw turns towards `+z`: heading `(cos yaw, 0, sin yaw)`, right `(-sin yaw, 0, cos yaw)`.
- `Timeline`: `players[]` (`id`, `team` home or away, `role`, `number?`, `nameKey?`, `keys[]`), `ball.keys[]`, `markers[]`, `arrows[]`, `guides[]`, `events[]` (captions).
  - Player key: `timeS`, `position` (floor point below the root; `y` is extra lift, the clip supplies the jump), `facingRad`, `clip` (staffage clip id), `clipTimeS`, `clipRate?`, `blendS?` (crossfade from the previous clip, default 0.15 s), `highlight?`. Position is linear, yaw along the shortest arc, the clip is stepped at its key. Keys at 30 Hz or finer are recommended.
  - Ball key: `timeS`, `position`, `velocity?` (Hermite when both neighbouring keys have one), `angularVelocity` (rad/s, world frame), `visible?`. Two keys at one time are a contact: the later holds from then on and the trail never crosses it.
  - Markers (`target`, `serve-spot`, `landing`, `note`), arrows (`movement`, `ball`, `overlap`, polylines on the floor, a `ball` arrow is the preview flight) and guides (overlap rows and columns with status `ok`, `fault`, `info`) show between `fromS` and `toS`.
  - No text is stored anywhere: every label is a translation key (`nameKey`, `labelKey`, caption `key`).
- `Snapshot` is one instant: `timeS`, `discipline`, `selectedId`, `players[]` (position, facing, `clip`, `clipTimeS`, optional `blend` of the outgoing clip, `highlight`), `ball` (position, angular velocity, `visible`, `trail` newest first), `markers`, `arrows`, `guides`.
- `sampleTimeline(timeline, timeS, { selectedId, trailCount, trailStepS })` in `🔨️modules/🎞️snapshot/🟦️.ts` is deterministic and order independent. The package barrel exports it as `snapshotAt` because `🏐️ball` already owns the name `sampleTimeline` there; the site imports the module directly.

Discrepancy to know: the early header of `🔨️modules/📐️units/🟦️.ts` described `z` as up. The renderer uses the frame stated in the task (`y` up), which is also what the ball module's canonical frame says; the plain `{ x, y, z }` shape is the same.

## 2. Figure sampler `🔨️modules/🧍️figures/🟦️.ts`

- `loadFigure({ asset, scale = 200, style, styling, clips = "all" }, { signal, onProgress })` prepares and caches one model per (asset, scale, style, clip set): staffage `modelOf` (via the single adapter `🧍️figures/🔌️staffage/🟦️.ts`), kernel tessellation, viewer `Scene`, and every clip baked at 60 Hz. Asynchronous (yields every ~12 ms), reports `(fraction, label)`, rejects with the signal's reason and caches nothing when aborted.
- `bakeClip(model, clip, { hz = 60, rootMotion = "in-place" | "travel", signal, onProgress })` caches per (model, clip, rate, root motion). A table row is one 4x4 matrix: first one per rigid node that carries geometry, then `world(joint) x inverseBind` per skin joint, so rigid and skinned figures use one path. Root travel is removed (the choreographer owns where a figure stands).
- `poseFigure(model, clipA, tA, clipB | null, tB, weightB, place, placeOffset, matrices, matrixBase, palette, paletteRow)` is the per-frame call: two interpolated clips blended, multiplied by the placement matrix, written straight into the stage's matrix slots and palette rows. Zero allocation (heap growth after GC over 20 000 frames of 12 figures stays below 256 KiB).
- `placementInto(out, offset, x, y, z, yawRad, scale)` is the one transform between the two frames. Staffage is right-handed with `+Y` up, `+Z` ahead and `+X` left of the figure. At yaw 0 staffage `(X, Y, Z)` maps to volleyball `(-z, y, x)`; the matrix equals three.js `T(p) Ry(pi/2 - yaw)`.
- Accuracy: linear interpolation of baked matrices leaves a chord error of at most `a dt^2 / 8`: under 6 mm for the hand of a dribble at 60 Hz, under 1 mm at 240 Hz (measured in the test).
- Skinned path verified with `doctor-with-clipboard` (palette equals three.js `world x inverseBind`); the rigid path with `basketball-player`.

## 3. Cameras `🔨️modules/🎥️camera/🟦️.ts`

Pure, deterministic, allocation free per frame. `RIGS = first-person, third-person, top, side, end-line, broadcast, orbit`.

- `createCameraRig(kind)`, `setRig(rig, kind)`, `updateCamera(rig, snapshot, aspect, dtS, reducedMotion?, court?, selectedId?)` returns a `CameraPose` (`eye`, `target`, `up`, `fovY`, `orthoHeight`, `orthoBlend`, `near`, `far`); `viewMatrix`, `projectionMatrix`, `perspectiveMatrix`, `orthographicMatrix` (column-major, OpenGL clip space, identical conventions to gl-matrix); `goalOf` (the rig's goal), `gazeOf` (head-turn limits: 80 degrees sideways, 60 down, 55 up).
- Flights are critically damped springs with the exact solution (`dampStep`): stepping `dt` in halves equals one step. A change of rig flies for `transitionS` at a gentle rate, perspective and orthographic blend through `orthoBlend` (element-wise blend of both matrices), reduced motion snaps.
- Rigs: first person at 1.75 m above the player looking at the ball within the head limits (and straight ahead when the ball is hidden); third person 4.5 m behind and 2.6 m above, looking 1.5 m ahead and a bit towards the ball; top and side orthographic and fitted to the court for any aspect (top: our side at the bottom, the player's right is the picture's right; side: our side left); end line behind our baseline; broadcast on the sideline, offset towards our end so the net is never edge on, following the ball in x; orbit around a target.
- Orbit input as pure functions: `orbitRotate` (drag), `orbitZoom` (pinch or wheel), `orbitPan` (two fingers, target kept over the court), `orbitKey` (arrows turn, shift plus arrows pan, `+` and `-` zoom, `0` or Home reset), `orbitFromPose` (orbit starts where the previous rig left the camera).

## 4. Framework extension (domain neutral) `🧰️framework/🔨️modules/🧊️3d/🗿️model/🖥️viewer/🎭️stage/🟦️.ts`

`load(scene)` takes one scene, so the viewer gained a multi-instance, dynamic API without changing existing behaviour (the 12 existing viewer test files still pass):

- `sceneOfGeometry(items, materials)` builds a `Scene` from raw triangle and line data with optional capacity for dynamic primitives; `mergeScenes(parts)` concatenates prepared scenes into one library and returns the offsets of every part; `Stage` lists per frame any number of rigid instances (matrix slot) and skinned instances (own palette rows), copies material slots for per-instance tints, sorts blended draws back to front and lines last, refuses beyond its preallocated capacities.
- Contract additions: `Draw.indexCount?` (draw a prefix of a primitive), `RenderBackend.updateVertices?(start, count)` (WebGL2 `bufferSubData`; the software backend reads the scene directly), `posedPositions(..., draw?)` so the software backend honours instance matrices and palette offsets.
- Test `🖥️viewer/🧪️tests/🎭️stage/🟦️.ts` (11 tests): merged libraries and instance lists equal the one-document `frameOf` picture pixel for pixel, skinned instances equal three.js `SkinnedMesh`.

## 5. 3D scene `🔨️modules/🧊️scene3d/🟦️.ts`

- `Scene3dRenderer(backend, { figures: { indoor?, beach? }, background?, teamMaterial?, maxFigures = 16 })` with `render(snapshot, pose, aspect, dtS)`: pure drawing on any `RenderBackend` (headless on the software backend). One library is uploaded once: both courts (free zone, surface, 5 cm lines, indoor attack lines), nets (posts, striped antennas, 7 cm tape, 10 cm mesh that sags at mid-span), the 18-panel ball with seam lines, blob shadows, rings, markers, 10 movement ribbons, 10 guide ribbons, 2 ball-path ribbons, 2 preview lines, the trail, plus the figure meshes.
  - Players: home blue `#1d5fd1`, away `#d9480f`; the team colour replaces the materials whose English title matches `/jersey|shirt|uniform|trikot|torso|chest|thoracic|ribcage|pelvis/i` (override with `teamMaterial`). Handcrafted volleyball players should name the jersey material "Jersey" and the shorts "Shorts"; skin and shoes keep their colour.
  - Selected player: gold ring; related: thin cyan ring. Target marker, movement ribbons with arrowheads, ball preview as floor ribbon and 3D line, ball trail, overlap guides coloured by status.
  - Ball: orientation integrates `angularVelocity` with signed `dt` (a seek leaves the spin phase arbitrary); net contact: when the ball crosses the net plane inside the mesh between two snapshots the mesh rings out as a damped wave (state reset on a seek).
- `createScene3d({ canvas, figures, rig, reducedMotion, maxPixelRatio = 2, backend = "auto" | "webgl2" | "software", onBackend })` returns `Scene3d`: WebGL2 with software fallback at half resolution, `resize` (ResizeObserver, pixel ratio capped), `start(source)` loop that sleeps while the page is hidden or the canvas is off screen, `draw(snapshot, dtS)` for a caller's own loop, `setRig(kind)`, pointer drag, two-finger pinch and pan, wheel, keyboard (`SCENE3D_KEYS`), double click reset, focusable canvas with `touch-action: none`, `dispose()`.
- Geometry in `🧊️scene3d/🧱️geometry/🟦️.ts`, all counter-clockwise from outside (tested).
- Static props are procedural. When the Fable staffage props (`volleyball`, `volleyball-net-system`, `volleyball-court`, ...) land, they enter through the same `mergeScenes` path as extra library parts.

## 6. Tactics board `🔨️modules/🖼️scene2d/🟦️.ts`

`renderSceneSvg(snapshot, { texts, court?, zones: "home" | "both" | "none", paddingM, idPrefix, lang })` returns SVG markup. User units are metres, our side at the bottom, the net a horizontal line, the player's right is the picture's right. Zones 1 to 6 numbered on the home side (indoor), players as discs (home) or rounded squares (away) with the localized role abbreviation, a heading wedge, a double ring for the selected player, movement arrows, ball path and trail, overlap guides, targets. Accessibility: `role="img"` with `<title>` and `<desc>`, every group has `<title>` and `aria-label` from `Scene2dTexts` (no built-in text), unique prefixed ids, text halo, shape plus colour. Colours are CSS custom properties (`--vb-home`, `--vb-away`, `--vb-floor`, ...) so the page themes it.

## 7. Tests, oracles, fixtures

| Test dir | What | Independent reference |
|---|---|---|
| `🧪️tests/🎥️camera` (88) | matrices, spring, rigs, transitions, orbit input | gl-matrix 3.4.3 live, numpy 2.5 matrices and scipy 1.18 DOP853 spring in `🧫️fixtures/🎥️camera` |
| `🧪️tests/🎞️snapshot` (27) | ball track, yaw, crossfade, trail, scrubbing | scipy `CubicHermiteSpline`, `numpy.interp`, `arctan2` in `🧫️fixtures/🎞️snapshot` |
| `🧪️tests/🖼️scene2d` (12) | golden SVGs, markup, accessibility | saxes XML parser, numpy and `xml.etree` re-derivation (`🐍️.py`), golden in `🧫️fixtures/🖼️scene2d` |
| `🧪️tests/🧍️figure-sampler` (19) | bake, interpolation error, blend, placement, palette, cache, cancel, cost | kernel `poseModel`, three.js Matrix4 |
| `🧪️tests/🧊️scene3d` (19) | geometry winding, ball, courts, net, library, tints, net wave, spin, pixels, cost | gl-matrix projection of the ball and net into software-rendered pixels |
| `🧪️tests/🧊️scene3d-canvas` (9) | fallback, sizing, loop pause, reduced motion, orbit input | jsdom |

Every directory has `🥒️.feature`; Python oracles `🐍️.py` write (`--write`) or check their fixtures. Oracle registry `🔮️oracles/🔣️.json` got six entries: `volleyball-gl-matrix-camera`, `volleyball-numpy-scipy-camera`, `volleyball-three-figure-placement`, `volleyball-saxes-svg`, `volleyball-scipy-hermite-snapshot`, `volleyball-numpy-etree-scene2d` (the other entries are the other agents'). Run from `📦️packages/🟦️typescript`: `npx vitest run --config ../../🧪️tests/🎚️config/🟦️.ts` (the framework tests need a Vitest policy through the repo tools; an ad-hoc config with the same globs ran them green).

## 8. Benchmark numbers (Apple silicon desktop, Node 24 and WebKit)

Asset: `basketball-player` (19 rows per figure, 24 draws) until the volleyball players exist.

| Measure | Result |
|---|---|
| Pose 12 figures per frame (blend on half of them) | median 12.4 us, p90 12.7 us; heap growth after GC over 20 000 frames below 256 KiB |
| Whole `Scene3dRenderer.render` incl. camera update and draw listing, 12 players, 316 draws, null backend | median 0.035 ms, p90 0.047 ms (scale 500: 106 126 triangles per frame) |
| Real WebGL2 in WebKit, 1440 x 810, scale 200, 12 players: submit time of `draw` | 0.31 ms per frame, 330 draws, 197 690 triangles, GL error 0 |
| Bake of a 0.5 s clip at 60 Hz | 31 frames at 0.13 ms of kernel pose each (about 4 ms); model + tessellation about 100 ms at scale 100 |

Mid phone budget: the budget is one sixth of desktop speed, so 60 fps needs the CPU path below 2.7 ms on the desktop; the tests assert that bound for both the sampler and the whole frame, and the measured numbers are about 200 times and 75 times below it. On the GPU side use `scale: 500` on phones (about 8.6 k triangles per figure, 106 k per frame) and `scale: 200` on desktop (about 16 k per figure); mobile GPUs handle several million triangles per frame. Pixel ratio is capped at 2 and the backend degrades to half-resolution software when WebGL2 is missing.

## 9. Known limits and decisions

- Real GPU time cannot be measured from a hidden embedded page (`gl.finish` returned at once); the CPU and submit numbers are real, the GPU headroom is an estimate from the triangle count.
- Hidden pages throttle `setTimeout`, which the staffage model builder uses to yield; bake in a visible tab or accept slower progress there.
- Ball spin and net wave depend on the history of snapshots (documented, reset on seek); every other part of the picture is a pure function of the snapshot.
- `@teaching/staffage` is reached by relative path through one adapter (`🧍️figures/🔌️staffage/🟦️.ts`, browser safe) and one node-only loader (`📥️files/🟦️.ts`), because no workspace alias exists for it yet; the barrel entry `📦️packages/🟦️typescript/🟦️.ts` got the timeline, snapshot and extra camera exports (scene3d stays out of the barrel on purpose so the site can lazy load WebGL code).
- A browser harness that mounts the real `createScene3d` is in `🌐️browser-harness/` (`esbuild main.ts --bundle --format=esm --loader:.json=json --outfile=bundle.js`, then any static server).
