# Time to the first 3D draw on the built site (2026-12-24, findings only)

Site: http://127.0.0.1:8794/ (localhost, site-final-5). Measured with `site-3d-timing.mjs` (this folder): headless Chrome, GPU through ANGLE Metal, 1600x1000, fresh context = cold, reload in it = warm. Three runs, load average 5 to 9, so the figures carry that noise.

## Result

| Norm | Run | Windows mounted | First 3D draw | Drawing settled |
| --- | --- | --- | --- | --- |
| EN 1993 | cold | 4.6-4.9 s | 5.6-6.1 s | 6.5-7.4 s |
| EN 1993 | warm | 3.8-4.0 s | 4.7-5.5 s | 5.7-6.5 s |
| DIN 4108 | cold | 3.1 s | 3.7-3.8 s | 4.2-4.4 s |
| DIN 4108 | warm | 2.3-2.7 s | 2.8-3.2 s | 3.4-3.8 s |

## The "up to 25 s" figure is a measuring artefact

The earlier observations (mine included) came from the Browser pane while it was hidden. There `requestAnimationFrame` ran 7 times in 6 s (longest gap 1 s), and at times not for 20 s or more: the `semio.hop.commit` spans (commit to next frame) lasted 22-40 s and all ended together when a tool call woke the pane. The turns that resumed with the frames were a window-size follow-up refresh, not the load: in a hidden document (`document.hidden`, no animation frames or size observers, timers clamped to 1 s, headless) EN 1993 has all lists, checks rows and the canvas at 4.3 s as when visible; only drawing waits and starts 0.15 s after the document is shown.

## Where the time goes (EN 1993 cold, first run, ms from navigation)

| Stage | When | Cost |
| --- | --- | --- |
| Fetch the 37 MB component (local) | 450-495 | 45 |
| Compile and instantiate, then the instance-open turn | 495-2070 | longest guest turn 578 |
| First refresh: the core builds all windows, panels and measures (the 3D scene is part of it) | 2280-4300 | 1980 wall |
| Patch install and paint (21 patches) | 3000-7200 | 880 install, 1290 paint, spread over the refreshes |
| Transfer and mesh decode | 3780 | `mesh.decode` 4; reply clone 0 |
| React mount of the shell (one long task) | 3700-4880 | 1180 |
| First draw after the canvas exists (three.js set-up, long task) | 4880-6140 | 950 |
| Draws until settled (4000 calls; DIN 4108: 1550) | 6140-7400 | 1260 |

Over the whole load: 147 guest turns, 1.7 s in the guest; 5 refreshes, 3.5 s wall in `refresh.guest`, so about half of a refresh is round trips and host-side acceptance, not guest compute. Transfer and meshes are not a cost.

## Not measured

The guest does not report the time of the 3D scene body apart from the other bodies of a refresh. Splitting `refresh.guest` per body needs a span inside the core.

## Candidates, in order of weight (not implemented)

1. First refresh (2 s): send the 3D body as its own, later refresh, or build the bodies in separate turns, so lists appear first.
2. The two long tasks (shell mount 1.2 s, three.js set-up 1 s): the windows are blank during both.
3. Cold against warm differs by about 1 s (compile).
