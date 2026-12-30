# Renderer and opening, 2026-12-28

Measured on the installed build at http://localhost:6310 (built 02:03), bundled Chrome, Apple GPU, 10-core 16 GB machine. Screenshots and raw data are in `🗑️generated/renderer-opening`.

## 1. Black mesh

Cause: the GLB states `baseColorFactor [0,0,0,1]` and nothing else, so glTF defaults make it a full metal (metalness 1, roughness 1). It has no diffuse term and the World has no environment map. Both themes were affected; dark only makes it worse.

GLB facts (checked in the served files):

| file | materials | normals |
| --- | --- | --- |
| hexagonal-cut-concrete-forest-left / right | one, black, default factors | all 57 primitives |
| metabolism bridge | black, default factors | present |
| capsule_J | white glass and white surfaces (metalness 0), black line strips | 34 triangle primitives have normals; the 67 without are line strips (drawn edges) |

The assets were not changed. Fix (renderer only): `🧩️glb-surface/🎨️material/🟦️.ts`.
- A material with black base colour, default metalness and roughness, no textures, glow or blending takes the theme's neutral matte surface. Black with any stated factor stays.
- Other metals borrow a neutral environment map while the world has none.
- Selected, hovered and other replacement paints shade flat where a primitive has no normals (they would otherwise be black).

`🗑️generated/renderer-opening/sheet.png` shows the real modules before and after in both themes (fixture, not the full World). Median luminance of the covered pixels: 7 before; 123 (dark) and 108 (light) after.

## 2. Slow opening

Timeline on a focused page (medians of 3, ms after navigation, installed build):

| view | load | shell | plugin ready | mesh request | first mesh draw |
| --- | --- | --- | --- | --- | --- |
| desktop block3d cold | 16.8 | 435 | 2887 | 3018 | 3104 |
| desktop block3d warm | 16.3 | 190 | 2543 | 2669 | 2743 |
| desktop block5d cold | 15.9 | 410 | 2941 | 3086 | 3178 |
| desktop block5d warm | 15.6 | 201 | 2363 | 2514 | 2594 |
| phone block3d cold | 15.9 | 441 | 2775 | 2875 | 2931 |
| phone block3d warm | 16.7 | 201 | 2093 | 2187 | 2235 |

Phone block5d opens on the plan tab; tapping "Welt" to mesh response took 339 ms (median of 3, load 13).

A focused page has no delay. The stall reproduces in a page that paints nothing (hidden Claude Browser pane, 375x812): plugin ready, but after 8 s the canvas was still 300x150 and no GLB had been requested. In that page `requestAnimationFrame`, `ResizeObserver` and `IntersectionObserver` never fire while `visibilityState` says `visible`; timers and message channels do. The canvas is sized by a resize observation, so the scene tree never mounted, and the mesh request and the progress indicator both lived inside it. A screenshot forces a frame, which explains a request arriving exactly when someone looked. That this is what happened in the 19:53:49 observation is an inference.

No idle callback gates the opening (the only one takes the last picture after a save).

Fix: `⏳️mesh-loading/🛫️opening/🟦️.ts` and `openWorldGlbSource` start the transfer and announce "Loading meshes / Netze werden geladen" from the World's DOM side, then hand over to the canvas consumers when they mount. Fixture with frames and resize observations withheld: request after 18 ms, progress visible, canvas unsized, and exactly one GLB request once painting starts.

## 3. Console error

`An unknown error occurred when fetching the script` is `navigator.serviceWorker.register('/semio-update-worker.js')` rejecting in the Claude Browser pane. In Chrome the same build registers and activates the worker with no console error (`🧪️opening-service-worker.ts`); the server answers the script with 200 `text/javascript`. Not changed.

Separate real error, block5d only, on every load (lane of the 5D editor, not changed): `app "s.block.block5d@1/*#editor" dropped action "setCamera" dispatched from window kind "block5d-world": no window kind declares it`.

## 4. Navbar at 1024 px

Cause: the centred cluster needs 513 px, the band between the parked panel tabs is 447 px, and the rest scrolled out of sight. Fix: hotkey hints leave below 1280 px, then app name and picker truncate, switches keep their size (`navbarCenteredClusterClassName`, Navbar centre wrapper). Checked by injecting equivalent CSS into the installed build: English 447 of 447 px, German 372 of 372 px (`navbar-block3d-1024-*.png`).

## Tests

- New, passing: `🎨️gltf-material` (compared with three's GLTFLoader), `🛫️mesh-opening` (compared with Lodash), with fixtures.
- Passing: material-faults, surface-look 22, navbar-centered-band 25, shared-border 73.
- World component suite: 37 pass, 2 fail (rig fault placement in the status stack; focus of the compute cancel button). Neither loads a mesh; believed unrelated, not proven against a tree without this change.
- `🪟️status-rail` cannot run: no Vitest config includes it.

## Unverified until the next full site build

The World as assembled: shading with shadows and outlines, the opening handover inside the real shell, the navbar with compiled Tailwind classes, German progress in place. No typecheck or cargo was run.

## Replica note

`🧩️glb-surface/🎨️material/🟦️.ts` was imported but absent here and was written in this lane. `🔲️shot-frame/🟦️.ts` was absent for a while and arrived later. If a fleet peer already holds a `🎨️material` module, compare before the copies meet.

## Scripts

`🧪️opening-timeline.ts`, `🧪️opening-phone-world.ts`, `🧪️opening-service-worker.ts`, `🧪️renderer-opening-fixture.ts(x)`, `🧪️renderer-opening-sheet.ts`, `🧪️navbar-probe.ts`.
