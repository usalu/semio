# Editor speed measurement (host-surfaces)

## Command

From the repo root, with the browser build served (change `--url` to the running origin). Run one model at a time on an otherwise idle machine.

```sh
T='.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/GET-BIM-PLUGIN-WORKING-END-TO-END'
for model in house office empty; do
  repo tools exec --light bun -- "./$T/bim-editor-speed.ts" --url http://127.0.0.1:6307 --model $model --out "$PWD/$T/🗑️generated/editor-speed-$model.json"
done
```

Options: `--samples 8` (hover takes three times as many per view), `--bytes off` (no worker message counting, use it for the cleanest latencies), `--memory off` (skip the second, diagnostics-enabled run).

## What is measured

| Name in the report | Input | Target (p95) |
|---|---|---|
| `open.plan`, `open.world` | page load until the view is complete | none |
| `hover.*`, `wallPreview.plan`, `drag.plan` | real pointer moves | 16 ms |
| `commitWall.*`, `commitDrag.*`, `undo.*`, `switchStorey.*` | wall tool `w` and two clicks, drag of that wall, mod+z, PageUp/PageDown | 100 ms |
| `openSchedule.schedule` | the "Show" button of the first schedule | none |
| `frames.panPlan`, `zoomPlan`, `zoomWorld`, `orbitWorld` | middle drag, wheel, left drag | 16.7 ms frame interval |
| `perAction` | guest commands and render turns (hop spans), worker message bytes | none |
| `guestMemory.peakBytes` | guest memory trace | none |
| `everBlank`, `actions.*.blankFrames` | frames in which a view had no canvas or a single colour | 0 expected |

Every figure carries its method in the JSON. `missedTargets` lists misses. A commit or undo that never became visible counts as missed. The exit code is non-zero only for functional failures (page error, a view that never completes, a commit the plan never shows, a missing control).

## How to read it

- Visible change is read off a 256x256 downsample of the window's canvases once per frame. Changes smaller than about a quarter of a downsampled pixel can be missed; they show up in `withoutVisibleChange`, not as a fast time.
- Times have a resolution of one frame (16.7 ms at 60 Hz), so a result at the 16 ms target means "next frame". The readback itself costs time; `probeSamplingMaxMs` reports the worst case. To force WebGL canvases to be readable the probe turns on `preserveDrawingBuffer`, which adds a little GPU cost.
- Hover over empty space changes nothing and is counted in `withoutVisibleChange`.
- `renderer` names the GPU. A SwiftShader value means software rendering and the frame times do not count.
- `installedSurfaces` lists the surface ids the probe saw installed. If none of them contains `bim-edit-plan`, the revision-based numbers are empty for that reason and the probe needs a fix, not the editor.

## Status

Tested without a server: option parsing, statistics, memory line parsing, byte counting and that the in-page probe is self-contained (`bim-editor-speed.test.ts`, 5 pass; `tsc --strict` clean). Selectors were checked against the live TypeScript by reading. The script has never run in a browser, so expect to adjust the gesture positions (wall, drag, storey focus) on the first run.

Not covered: the wgpu shell, mobile and tablet viewports, and the latency of opening a schedule that needs a tab switch first (the default layout shows the schedule window).
