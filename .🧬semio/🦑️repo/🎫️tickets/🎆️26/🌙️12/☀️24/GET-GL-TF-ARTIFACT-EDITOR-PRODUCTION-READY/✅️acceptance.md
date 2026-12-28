# ✅️ Acceptance walk

Walked by hand in a real browser by the coordinator, on the dev server and again on the static build. A row counts only with a picture or a measured value; "the tests pass" is not a walk.

| # | Step | Passes when | Dev | Static |
|---|---|---|---|---|
| 1 | Open the page for the first time | Editor visible, language follows the browser, no console error, an example or a clear hint is shown | | |
| 2 | Open every example | Picture matches the same file in three.js (colours, textures, transparency, lights) | | |
| 3 | Open own `.glb`, `.gltf`, `.gltf` with `.bin` and images, `.zip`; by dialog and by drop | Same picture, statistics correct | | |
| 4 | Orbit, pan, zoom, frame, view presets, scene cameras; mouse, trackpad, touch | Smooth, no jump, no drawing at rest | | |
| 5 | Hover, click, box select, multi select, outliner select | Viewport, outliner and inspector agree; the material stays visible | | |
| 6 | Move, rotate, scale with the gizmo; typed values | Result exact, one undo step per drag | | |
| 7 | Rename, hide, show, reparent, group, duplicate, delete in the outliner | World position kept on reparent; delete removes the subtree | | |
| 8 | Material: colour, metallic, roughness, emissive, alpha, texture replace, remove, add | Visible within 100 ms, geometry not sent again | | |
| 9 | Add shape, light, camera, material; import into the scene | Appears selected, saved correctly | | |
| 10 | Animation: play, pause, scrub, speed, loop, clip choice; skin and morph | Smooth; rest pose exact after stop; document unchanged | | |
| 11 | Shading and light modes, exposure, tone mapping, grid | Each visibly correct | | |
| 12 | Undo and redo across all of the above | Document bytes equal to before | | |
| 13 | Save `.glb` and `.gltf`, open in three.js and `@gltf-transform/core` | Loads without validation errors, content equal | | |
| 14 | Export picture | File matches the viewport | | |
| 15 | Malformed files (20 and more) | Clear message, never a crash or a frozen page, previous document kept | | |
| 16 | 1 million triangles; 10,000 nodes; 10 MB file | Targets of `🧭️contract.md` | | |
| 17 | Reload, second tab, offline | Document kept; second tab does not destroy it | n/a | |
| 18 | English and German, light and dark, 375 px width | No clipped or untranslated text | | |
| 19 | Keyboard only, screen-reader names | Every control reachable and named | | |
| 20 | Other 3D apps (lowpoly, cad) after the shared renderer change | Look and behave as before | | n/a |
