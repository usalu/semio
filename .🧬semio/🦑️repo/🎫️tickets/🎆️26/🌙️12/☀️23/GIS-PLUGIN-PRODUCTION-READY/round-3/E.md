# ⛰️ Worker E: terrain view (React/three, TypeScript only)

## Works now (terrain windows)
- Readout at the lower left: latitude, longitude, height, slope. At most one pick per frame, gone off the terrain, last tap on touch, no live region.
- Measure (`d`): up to 200 points; map, ground and straight length, segments table, profile over the whole line, lowest/highest/ascent/descent. "Closed outline": plan and surface area, cut and fill against a reference height (empty = mean outline height); a crossing outline is refused. Undo (button, Backspace), Clear (Escape), Finish (button, Enter, double click/tap), Copy as CSV. Typed coordinates add points.
- Compass at the lower right: north arrow turns with the camera (click or Shift+N = north up); Top/N/E/S/W buttons or Shift+3…Shift+7 (by physical key; Shift+1/2 stay the fit flights, plain letters and digits are the app's); flights of 200 ms like Shift+1, none with reduced motion.
- Water level in the legend: switch, slider, number; the terrain's own material paints ground at or below the level (no second surface, so nothing fights in the depth buffer); flooded area and volume (all ground below the level, connected or not). Kept on this device per document and window (`💾️kept-view`, key `<window>#terrain-water`), no Rust setting.
- Cast shadows of the relief (true heights, window's sun) in the elevation and hillshade displays when quality casts shadows (off in low). Computed once per sun/grid change in 8 ms slices (4–18 ms in all at 129x129), so no per-frame cost.
- One right-hand column (no element at the lower left, where the dock opens): measure panel and legend share one scroll; below it load status, readout, compass, credits; same at phone width.

## Decisions
- The host's axis cube is hidden in terrain scenes: canvas sprites cannot give keyboard, screen reader or 44 px targets, so the DOM compass replaces it.
- Readout, shadows, water and measure need an elevation grid; streamed tiles have none of them.

## Files (under `…/🧑‍🎨engine/🧱️elements/`)
- `🗺️WorldTerrainLayer/`: `🟦️.tsx`, new `🧱️tile`, `🖥️hud`, `🎯️readout`, `🧭️compass`, `🌊️water`, `🌘️shadows`, `📏️measure/{🗂️store,🛤️path,📐️surface,📋️csv}`, `📏️measure/🪧️panel/{🗣️words,📈️profile}`; changed `📏️measure` (sampling, schema, scene, panel, tests), `🧭️legend/🟦️.tsx`, `🚦️load-status/🪧️line/🟦️.tsx`, `👆️pointer/🧪️tests`.
- `🌐️World3dHost/🟦️.tsx`.

## Tests
- Layer, vitest: 61/61 in 17 files with the HUD test. Layer, bun: 18/18. Oracles: d3-geo (lengths, areas), three (surface, slope, camera, shadow rays), Python `📐️surface/🧪️tests/🐍️.py` (volumes).
- `🌐️World3dHost/🧪️tests/🏔️terrain-hud` mounts the real host (WebGL, wasm session and flight faked): legend, readout, compass and measure panel, chords and panel keys act once. 1/1.
- Host `.tsx` suites with the repo config, no stub: identical names before and after my host edits (modelling 4, component 19, render-quality 1, marquee-frame 1 fail; gesture-bar, multi-touch, menu-key pass). Other host vitest and bun files: as before.
- `tsc` on the layer and host: no error from my changes; 7 errors remain in the host (canvas-device, rig, drawing bounds) and 2 in `🖌️brush/🧪️tests/⭕️outline.test.ts`.

## Not verified
- Nothing was seen in a browser: no layout check at 1024x768 or 375x812, no 60 fps measurement, no look of water, shadows or compass, no real clipboard or touch.
- No test mounts the water plane or runs the shadow hook.
- No ticket was opened or closed by this worker.

## After the first browser run
- Water showed through hills (depth precision): the plane is gone, `🌊️water/🎨️material` colours the terrain. Headless Chrome on the demo grid: top-view wet area within 0.1 % of the flooded area at 57, 98 and 180 m, no shader errors.
- Readout never appeared: r3f's canvas has `pointer-events: none`; the hook now listens on `events.connected`. Checked in headless Chrome with a real r3f canvas.
- Panel and legend cut off: they share one scroll, the compass stays below it. Not checked in a browser.
