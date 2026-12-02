# Fixed Camera for Staffage Clips

Staffage drawings use a shared window in world coordinates through playback and scrubbing. The window includes the clip endpoints, authored poses and events, and samples throughout the timeline. This applies to the archive, comparison panes, three-view sheets, previews, and embedded figures. Axonometric framing projects the solids before hidden-surface removal so the camera can be fitted without fully drawing each sampled pose.

The interactive 3D camera fits the selected scene over the clip, then holds its target through playback and seeking. Resizing fits the same bounds to the new viewport. Manual camera controls can take over from automatic fit.

Each standalone loop displays one complete period, including any authored travel within that period. Replaying a travel loop starts it again at its original placement. Thermal overlays use that displayed period for alignment. Staffage explicitly placed in a composition uses its existing placement coordinates and travel.

## Verification

- The planar regression exercises every authored frame of the catalog tennis forehand and the reference walk. Three.js independently calculates the union of the per-frame extents.
- The axonometric regression checks the fully drawn tennis forehand key poses against the window obtained from projected solids.
- The 3D regression compares the camera target to a Three.js bounding box built from posed vertices. It checks scrubbing and resize from portrait to landscape.
- The embedded-figure regression checks that scrubbing into a later loop displays the expected phase and returns to the same SVG window.
- Eight targeted suites passed, covering figure rendering, model playback, viewpoints, viewpoint pages, drawing transport, clock determinism, airflow controls, and the shared viewer’s follow modes.
- TypeScript reports two existing argument errors in the asset findings tests at lines 124 and 145. The changed files produced no diagnostics.

The window uses sampled motion and authored boundaries for long clips. Brief extrema between samples across the full catalog were not verified.
