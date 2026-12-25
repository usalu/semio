
## Sun shadows, ground, colours, render quality (World3dHost, any world-3d window)

Host element: `.semio-world-3d-host` (attributes `data-shadows`, `data-render-quality` = `level:autoTier`, `data-ground-datum`, `data-sun-json`).

1. Open a 3D window with a few walls and a floor, sun not set. Expect: `data-shadows="on"`, a soft faint shadow next to the model on the ground, four facades distinguishably shaded, a face towards the default light (front right, from above) showing its material colour (compare with the swatch; nothing darker-shifted or washed out).
2. No shadow acne (stripes) on walls or floor, no gap between a wall's foot and its shadow, shadow not cut off at any side after zoom to fit (Shift+1). Repeat with a model 500 m wide and with a single chair.
3. Set the sun (`environment_json.sun = {enabled:true, azimuth, elevation}`): at azimuth 0 the shadows point to -X, at 90 to -Y; elevation 10 gives long shadows that are not clipped; elevation below 0 gives no sun and no shadow.
4. Grid and shadow ground: model resting on z=0 or with a basement, `data-ground-datum="0"`; move everything 2 m up, the attribute and the grid follow to 2.
5. Click and marquee on the empty ground still deselect / select as before (the catcher is not pickable).
6. Open the "Render quality" pane (bottom right, slider icon); operate it with the keyboard only (Tab, arrows). Switch the shell language to German: "Darstellungsqualität", Automatisch/Niedrig/Mittel/Hoch. Low: no shadows, no crease edges, canvas pixel width = CSS width. High: canvas pixel width = 2x on a 2x display. Reload: the choice stays. A second 3D window follows at once.
7. Automatic: while orbiting, `canvas.width/clientWidth` drops to 1 and the shadow stays put; within half a second of release it returns to 2. Wheel zoom does not flicker between resolutions.
8. With CPU/GPU throttling (4x-6x) orbit for some seconds, release: `data-render-quality` becomes `auto:medium`, then `auto:low`; without throttling it climbs back after a few orbits.
9. Idle: with the picture still, the performance panel shows no animation frames drawn (frameloop demand).
10. Console: no three.js shadow-map or shader warnings.

## Edges, glass, section cut, hover and selection (World3dHost)

Model: two rooms with walls, a floor slab, a window with a material alpha below 1, and a second document with more than 512 elements (batched path, status line "Drawing … objects"). Run every step on both.

1. Edges: look at the house from outside. Expect only edges of visible surfaces; no interior wall, far corner or slab edge showing through a wall. Orbit and zoom close along a long wall: outlines sit exactly on the corners (no drift at the far end), no broken or flickering (stitched) lines at grazing angles.
2. Glass: a pane with alpha < 1 shows what is behind it; its edges stay visible; from both sides; opaque parts of the same mesh stay opaque. (BIM still sends alpha 1.0 for library materials: use a face without a known material, or the colour is opaque by data.)
3. Shadows with glass: with shadows on, sunlight reaches the floor through a pane, also when pane and frame are one mesh; the frame still casts.
4. Section on (window measure, X axis, offset through the building): cut walls show a filled cap, also in the large document. The cap follows the offset slider without leftovers or a missing last chunk.
5. Section: move the pointer over the empty space where the removed half was: nothing highlights and a click there deselects (or picks what is visible behind). Click on a cap: the cut element is selected. Turn the section off: the removed half is pickable again.
6. Hover: the element keeps its material colour with a light theme-secondary tint. Select: stronger primary tint, material still recognisable. Same colours in the small and the large document. Glass stays translucent while selected.
7. Select an element behind another (outliner click): its outline in the primary colour is visible through the front element, only for selected ones. Deselect: it disappears. Select several, and all, in the large document.
8. Disabled/locked and provisional elements look as before; face-orientation shading still shows blue front and red back; a heatmap stays readable when selected.
9. Draw a wall with the tool and drag for some seconds: in the browser memory/three info the geometry count (`renderer.info.memory.geometries`) does not keep growing.
10. Console: no shader compile errors (tint patch, instanced attribute `world3dTint`, more than 16 vertex attributes on textured batched meshes).

## Merged batching, section-aware selection (World3dHost)

Model: the BIM office example (about 2000 elements), and a large one (50,000) if available.

Frame rate, before and after, same machine, same window size, render quality fixed to High (Automatic would hide the difference):

1. Before = a build without this change; after = with it. Open the office example, wait until no status line shows, zoom to fit (Shift+1).
2. In the DevTools console run, then orbit with the middle button in a steady circle for the whole 10 s:
   `let n=0,worst=0,last=performance.now(),from=last;const tick=(t)=>{worst=Math.max(worst,t-last);last=t;n++;if(t-from<10000)requestAnimationFrame(tick);else console.log((n/(t-from)*1000).toFixed(1),"fps, worst",worst.toFixed(0),"ms")};requestAnimationFrame(tick)`
3. Repeat with the section on, with shadows off (quality Low) and while moving the pointer over the model without a button (hover).
4. Draw calls: Performance panel or the Spector.js extension, one frame. Expected before about 4000; after, two per chunk (surfaces, outlines) per material and state, plus one per repeated mesh (32 copies or more), plus shadow and cap passes.
5. Record the numbers for both builds in the report. Target: about 60 fps orbiting the office example; the 50,000 model stays operable and draws progressively.

Behaviour (office example):

1. Loading: elements appear progressively with "Drawing … of … objects …"; the page stays responsive. Switch to another model mid-load: the old one stops at once.
2. Move or resize one element: it updates in the next frame, nothing else flickers, no status line.
3. Hover and select (also many, also all): same colours as before, halo through walls, no stall. Arm a tool and disarm it: nothing redraws visibly.
4. Click picks the element under the pointer; with face granularity the exact face. Glass is picked and shows what is behind it; check panes overlapping panes from several angles (blended chunks are sorted per chunk, not per pane).
5. Sub-element mode and gumball drag on one element of the large document: it is drawn once (no ghost copy left in the merged chunk) and returns after deselecting.
6. Section on: caps on every cut element; marquee (window and crossing) and lasso over the removed half select nothing there; a straddling element is selected by its kept part only; click and context menu ignore the removed half.
7. Zoom far out: tiny parts may vanish, a selected or hovered one never does; zoom in: all return. No popping while orbiting at normal distance.
8. Shell in French (or no language): status lines show English and German joined, never English alone.
9. `renderer.info.memory.geometries` stays flat while editing repeatedly.

## Ambient occlusion (quality High, or Automatic with frames to spare)

Model: two rooms with walls, floor and a window pane with alpha < 1; section and a label visible.

1. Quality High, camera at rest: inner corners and wall/floor joints darken softly within a quarter of a second; flat walls stay clean (no grain, no banding, no dark halo around silhouettes). Host attribute `data-ambient-occlusion="on"`.
2. Orbit, pan, wheel zoom, keyboard arrows, view cube click, zoom to fit: no occlusion while the camera moves, back once after it rests.
3. Rest for 10 s with a Performance recording: no frames. Hover and select: occlusion stays, no flicker.
4. Quality Medium and Low: none. Automatic: none right after load; after orbiting smoothly once it appears at rest (only if the measured frames were under 18 ms); on a slow machine it never appears.
5. View cube stays undarkened; labels and dimension overlays unchanged; anti-aliasing of edges unchanged when occlusion appears.
6. Section on: cap faces are shaded like flat faces, the removed half casts no occlusion. Glass shows occlusion of what is behind it, without black panes.
7. Transparent background (icon or shot frame): page still shows through, no grey veil.
8. Orthographic and axonometric projections look like perspective; curvilinear has no occlusion and no errors.
9. Switch High and Low 20 times: `renderer.info.memory.textures` returns to the same value. Console: no shader or framebuffer errors. (`renderer.info.render` counts only the last quad while occlusion is on: count draw calls on Medium.)
10. Large model on High: note fps of hover and gumball drag with the camera at rest (each such frame draws the model twice).
