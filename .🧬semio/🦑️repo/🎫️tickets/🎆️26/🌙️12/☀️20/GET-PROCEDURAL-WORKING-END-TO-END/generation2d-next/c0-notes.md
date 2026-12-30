# 🏎️ c0: speed baseline (patch only; nothing built or measured)

`c0-speed-baseline.patch`, `patch -p1 -F0` at the root, on stack A alone. Of the stack B patches only `c4a-binary-lane` shares a file (`extension-runtime`), in other hunks.

## Counters (assert on these, never on time)

| name | increments at | side | enabled by |
|---|---|---|---|
| `ui.render <body key>` | each `app.render` in `⚛️reactor/🏃️runtime/🧰️ops/🖥️surface-render` (`count_render`) | guest; console line `[TRACE] count ui.render <body>` | `localStorage SEMIO_RUNTIME_DIAGNOSTICS=1` before load |
| `preview.build` | derived by the reader: `ui.render` whose body key ends in `preview` | | same |
| `canvas.frame` | `renderFrame` of `🗂️layers-session` | host, `globalThis.__semioCounters` | the harness creates that object |
| `canvas.path` | `buildScenePath` when it builds a `Path2D` (layers and clips) | host | same |
| `scene.page.read` | `runCapturedExtensionEffect`, capability `readScene` | host | same |

`ui.render` counts attempts, a `not ready` retry included. Rect clips built with `new Path2D()` are not counted. React renderer only; the wgpu renderer counts nothing.

## Law style for c1–c5

- Host law (bun or browser): `globalThis.__semioCounters = {}`, act, assert the delta of a name, e.g. pan: `canvas.path` = 0 after the first frame; delete the object afterwards.
- Browser law on guest work: collect the console lines and assert the delta, e.g. hover sweep: `ui.render` = 0; one slider change: `preview.build` = 1.
- A Rust law cannot read these lines; it counts through its own seam. A new host counter is a new member of `RuntimeCounterName` in `🎭️actor/🩺️diagnostics` plus one `countRuntime` call.

## Run (port 6021, `generation2d` variant rebuilt with the patch, server already serving)

```sh
export SEMIO_TEST_SERVICE_ORIGIN=http://127.0.0.1:6021 SEMIO_TEST_FILE_OFFLOAD=never SEMIO_LANGUAGE=en
export SEMIO_SPEED_TABLE="$PWD/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/GET-PROCEDURAL-WORKING-END-TO-END/generation2d-next/c0-speed-table.md"
repo test-file -- '✏️s/🧑‍💻dev/🎭️variants/🌀️procedural/🧭️journeys/🌀️generation2d/🧪️tests/🏎️speed/🟦️.ts'
repo test-file -- '🧰️framework/🔨️modules/🎭️actor/🩺️diagnostics/🧪️tests/🧮️counters/🟦️.test.ts'
```

`SEMIO_SPEED_SIZES=6` limits the sizes. One browser at a time. Each size is built twice (unarmed for times, armed for counters), because diagnostics also turns on verbose traces.

## Table

`widgets | interaction | first paint ms | last paint ms | ui.render | preview.build | canvas.frame | canvas.path | scene.page.read`. Medians per interaction: hover = 30 moves, parameter = one slider arrow, pan = one 10-move middle drag, zoom = one wheel tick. Times are from the start of the input to the first and last clear of the preview canvas; `-` means it did not repaint. Settled = 1.5 s without a canvas clear or counter change.

## Assumptions the first run has to confirm

- The size plans work: 6 = Demo + 2 rectangles; 32 = Demo doubled 3 times; 200 = 6 doubled 5 times + 8. Duplicate of 96 nodes in one edit may be refused by an authoring cap (`Expected 192 widgets`); then only the 200 row is missing.
- Worker console lines reach `page.on("console")` (the script fails if none arrive).
- The first `slider` in the page is the Demo width slider and changes the preview; middle drag pans; the plain wheel zooms or moves the camera.
- `repo test-file` passes `SEMIO_SPEED_*` through and allows a 30-minute test.
- Outside `journeys` in the suite on purpose: it is a measurement, not a matrix row. A taxonomy law over the journey test folders may object.

## Checked

Patch applies with `-F0` on copies of the live files; TypeScript strips without syntax errors; the counter fixture passes under plain node. **Not run**: bun test, typecheck, cargo (two new dependencies of `semio-plugin-runtime-ops-surface`, lock entry included in the patch), any browser. No third-party comparison for the counter test.
