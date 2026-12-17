# Puzzle browser check, 13 Dec (js13)

## Where the core is read and why a hand-placed package is refused
- Storybook (.storybook/main.ts) and the dev serves resolve @semio-tech/puzzle-wasm through frameworkOsEngineDeliveriesV1 under the products cache partition (slot wasm-packages/d30e56a055ea2d5bde08382c). The slot is an artifact store with digest checks; a manual copy is refused, so no copy was made.
- The package is served openly instead: js13-storybook/main.ts re-uses the repo Storybook config and prepends managedWasmPackagesVitePluginV1 with root = browser-linked-13b/package (no change to product sources). Storybook started with CACHE_DIR (storybook cache, the repo node_modules is not writable) and SEMIO_VITE_CACHE_DIRECTORY under .cache/b/p/m (the repo's own path law).

## Launch policy
Repo policy (testing/browser schema): new headless chromium, args swiftshader + enable-unsafe-webgpu + use-webgpu-adapter=swiftshader. js13-browser-surfaces.mjs uses it, warms up once, judges the reload, reports the adapter.

## Results
| surface | status | evidence |
|---|---|---|
| 2d story concrete-forest | painted (looked at it) | adapter google/swiftshader (software); 0 console errors; page screenshot shows grid with the one-node forest circle |
| other surfaces | not run yet | |

## Update 2: all viewers, interaction, GPU, product question (pictures in 🗑️generated/js13-browser)
| surface | status | picture |
|---|---|---|
| 2d concrete forest | painted (1 node) | viewer-2d-concrete-forest.png |
| 2d nakagin | painted (tower of many nodes and edges; no texts legible at this zoom) | viewer-2d-nakagin.png |
| 2d overview-select | painted (2 nodes, 1 edge); click on node alpha selects it (data-board-selection-json [] -> ["alpha"], red fill and ring) | viewer-2d-overview-select.png, viewer-2d-select-before.png, viewer-2d-select-after.png |
| 3d concrete forest | painted, one placeholder cube | viewer-3d-concrete-forest.png |
| 3d nakagin | painted, tower of cubes | viewer-3d-nakagin.png |
| 3d orbit | works with MIDDLE button drag (camera position changed from [57,-75,64] to [-119,1.6,22]); a left drag on empty space starts a box selection and selected all parts | viewer-3d-orbit-before.png, viewer-3d-orbit-after.png |
| 5d concrete forest | painted | viewer-5d-concrete-forest.png, viewer-5d-concrete-forest-hardware.png |
| 5d nakagin | painted | viewer-5d-nakagin.png |
| 5d capsule dream | painted (point-cloud of 2880 parts; the canvas-only screenshot timed out after 17 s, the page picture is fine) | viewer-5d-capsule-dream.png |
All with 0 console errors, software adapter google/swiftshader. Hardware (--gpu hardware, args enable-unsafe-webgpu, Vulkan, angle=vulkan) works: adapter amd/rdna-3, same picture.
Editors, js12-browser-edit.sh: not started (coordinator hold).

## Findings per question
1. Grey cube = placeholder by design in stories. 3D story header (🎭️3d-world story line 6) and 5D story header: instances are built without `url`, so World3dHost draws its neutral box. Fixture representations exist (forest: "/mesh/🧊️hexagonal-cut-concrete-forest-left.glb"; nakagin: capsule_*.glb, base.glb) and the GLBs exist under framework assets (abbau-aufbau forest-left glb; metabolism/representation balconies/*). The `/mesh` route is a mesh-collection playground asset that stories cannot declare. The real editor resolves each object's kind to a representation url (puzzle3d session instance-residency, line 153: kind_meshes.resolve(object), fallback PUZZLE3D_FALLBACK_MESH_KIND) and the dev serves register the mesh route (plugin registry playground discovery). Not verified in a browser (editors on hold). Smallest fix: the story resolves the url like the block 3D story does (resolveMeshAsset from the framework mesh catalog plus ?url imports) and passes it as the instance url. Note the nakagin catalog may not contain every capsule glb (block story documents one missing identity).
2. The outlier is the "Base · b" part: 1 of 180 rows, kind Base, mesh /mesh/base.glb, origin 0,0,0, identity orientation. All other 179 parts sit at x -23..-2.7, y -12.6..-2.8, z 7.5..39.6; the Base's two vortices (core rectangular bottom, both at local -7.5,-7.7,7.5) are exactly at the tower's lowest level z 7.5. So the Base is the foundation block under the tower: part of the fixture, placement not lost (2D graph: 180 nodes, 179 edges, connected). It looks isolated only because the placeholder cube hides the real base mesh, which would reach to the tower. The small marks are its vortices.
3. "?" is not an icon, it is the author avatar placeholder: wgpu timeline paint_history_avatar draws initials of the author, `graph_timeline_avatar_initials` returns "?" when there is no name, and with no author the code falls back to "?" (event-feed-and-timeline rs lines 687 and 707). The story's historyColumnsFromParts sets `authors: []`. Smallest fix: the story supplies an author (for example a generated local author), or the paint shows no avatar when `authors` is empty (preferred, product side).
4. Capsule Dream rows show ids because the row description is `part.partKind ?? part.id` (5d story line 139) and Dream's part-kind values are uuids (e.g. 277768b5-...) whose names live in an external kind catalog (header `kind-catalogs=child_id=kind-catalogs-a57dbb...`); the inline `parts [...]` catalog in the DSL is empty and the referenced catalog artifact is not in this checkout. Nakagin stores the kind name text directly in part-kind. So the fixture has no names at hand and the story has no lookup. Smallest fix: the fixture carries the catalog inline (generation), or the story takes the name from `part-2d.text` (Dream rows have text="Nakagin Capsule Tower,,,b" style labels).

## Product question: user without WebGPU
- Board2dHost: factory.create() failure goes to `fail` (board-lifecycle-and-sync lines 33-47), which does setSessionError(failure); Board2dHost then `throw sessionError` (Board2dHost/🟦️.tsx line 38). The shell fault boundary (🐚️Shell/🧯️fault-boundary, 54 lines) renders `{fallbackLabel}: {message}` with the raw English exception text ("no WebGPU adapter", from canvas gpu-session create_canvas_surface). The fallback label is a shell label, the message itself is not translated.
- Existing precedents: (a) the Rust comment on create_canvas_surface says the adapter is acquired first so a deviceless 2D fallback can still paint; (b) flow surfaces already fall back to `present: "2d"` draw-list replay without navigator.gpu (flow wasm host runtime requestFlowSurfacePresentation, tests host/draw-list); (c) the OS coordination story shows an English-only "WebGPU unavailable: <reason>" panel (os stories coordination, navigatorGpuUnavailableReason). No en/de message for boards exists.
- Smallest clean place: the host layer, not the Rust error. In Board2dHost `fail`, classify the failure as a typed fault code (for example `gpu.unavailable`) and let the fault boundary render a shell label with en and de text (shellLabel in 🛠️ShellHelpers/🏷️labels), keeping the raw text as the detail line; the same label for World3dHost and the 5D host.

## Do the editor targets take the package the open way?
No, not the same way. `activate-puzzleNd-react-prototype` (framework-os-dev, target name built in ♻️activation/🎯️target) stages the editor plugin modules (plugin wasm per plugin, `/plugin-modules/<pluginId>/...`) and writes an activation receipt; the serve start and the Storybook static dir judge staged modules by receipt and source content hash (stagedModuleVerdict, ♻️activation lines 271-280), so a hand-placed module reads as unactivated or source-changed. That is a different artifact from the puzzle-wasm core package. Whether 6012-6014 also resolve @semio-tech/puzzle-wasm through the managed plugin was not read to the end; if they do, the same ticket-local config approach works for that part, but the plugin modules still need the activation (nothing staged exists now under .cache/b/p/m). The time-travel targets depend on that activation (5d-react verify-lifecycle dependsOn activate-puzzle5d-react-prototype). Nothing started.
