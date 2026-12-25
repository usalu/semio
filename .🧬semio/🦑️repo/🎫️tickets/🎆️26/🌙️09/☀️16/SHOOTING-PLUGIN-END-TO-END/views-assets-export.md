# Views, assets, export, keys

> Status as of 2026-12-25: see `production-readiness.md`; claims below may be outdated.

## Views
- World is Z-up (GLB mounted with +π/2 about X). Vectors: `✏️editor/🧪️tests/🧫️fixtures/🧫️standard-views`.
- Commands: `setStandardView{view}` (scene camera, incl. `perspective`), `setShotView{shotIds,view}`, `useCurrentView{shotIds}`, `viewThroughShot{shotId?}`. Controls: measure group "Camera views" of the scene window.
- Standard views are parallel and fitted. A shot sharing a saved camera gets its own slot first.
- The scene record now sends `projection` as a spec object with `projectionFrame: preserveCamera` (the string form made wgpu drop the whole camera). A parallel `preserveCamera` camera is zoomed by auto-fit (React `fitCameraFromBounds`, wgpu `apply_world3d_camera_fit`).

## Assets
- Catalogue "Import GLB…" opens the file picker.
- Document asset rows: show, replace model (`replaceAssetRequest` → `replaceAsset`, keeps id, shots and layer mappings), delete (`deleteAsset`, activates a neighbour first). Rename: inspector section "Active asset".
- No plugin drop route exists: the hosts open a dropped file as a new document. Not built.

## Export
- Names: label, else id; portable, unique ignoring case (`🧫️export-file-names`).
- React batch export continues after a failed image and names the failures (wgpu already did).

## Keys
`mod+o` import asset, `mod+e` export active, `mod+shift+e` export all, `shift+c` use current view, `shift+v` view through shot. Standard views have none: keybindings carry no arguments.

## Crate layering fixes
The panels and the scene window sit below the command and editor crates: `transient` is now mounted in the tests crate (re-exported upwards); `target_shots`, `style_preset`, `STYLE_PRESETS`, `MIXED_VALUE` moved to `🧰️ui-helpers-and-io` (re-exported by the commands).

## Checks
- `python3 views-logic-check.py`: pass.
- `python3 layer-inspector-logic-check.py`: pass.
- `python3 run-typescript-suite.py`: 249 pass, 5 fail (all "sharp pixels" clean-drawing raster laws, not touched here).
- World3d camera framing (`bun test`): 5 pass.
- `renders-world-3d-empty` cannot load: `Canvas2dHost` imports a missing `ShellHost/⌨️gesture-keys`.
- No Rust crate compiled.
