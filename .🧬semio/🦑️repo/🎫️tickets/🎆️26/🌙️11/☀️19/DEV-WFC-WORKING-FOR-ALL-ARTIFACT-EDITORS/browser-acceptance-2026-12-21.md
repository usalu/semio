# WFC browser acceptance, 2026-12-21

Harness: the ticket-local time-travel scenario of `🌙️09/☀️22/WFC-PRODUCTION-READY-END-TO-END` (the copy in `WFC-END-TO-END` is older and is not used). The wfc variant (`✏️s/🧑‍💻dev/🎭️variants/🀄️wfc`) has no journey suite, so the repo journeys (`🧰️framework/.../🧑‍💻dev/🧪️testing/🧭️journeys`, matrix suites like `🌀️procedural/🧭️journeys`) were not extended; they need a suite, a matrix and one test file per row per variant, and none of their element ids can be confirmed without a served page.

## Order per variant (`--only 106,101,107,102,9`)

| Step | What must happen (a missing or unchanged observation fails) |
| --- | --- |
| 106 | the picker `playground.navbar.fixture` is visible; a non-default example (labels read from the example modules in English and German) is chosen from its listbox; the picker shows that label; the author-window surface digest (pixels, accessibility, geometry) differs from before |
| 101 | named action forms author edits (history +1 each) and the control workload is built |
| 107 | one authored probe edit changes the rendered input; the history Undo restores the exact pre-edit digest; Redo restores the post-edit digest |
| 102 | the preview is visible before the solve; start via the Fill tool; progress is visible and advances; Pause holds a stable incomplete count; Step advances it while paused and the paused preview changes; Resume; the run reaches Finalized/Abgeschlossen; the preview changes from the empty one and survives dismiss; the fill adds no history edit; a second run is paused or running and cancelled to Aborted/Abgebrochen with no history edit and the prior preview kept; a seed edit hides the stale solution and a refill renders again; bitmap only: `pin-preview` (Pin Solution / Lösung anheften) adds exactly one authored edit and the output canvas changes |
| 9 | the framework console and fault digest (page errors, console errors, HTTP failures) must be empty |

## Commands

Start the server first (one per variant, already running by the user): `repo dev playground <variant> react prototype`. Then from the repository root, per variant (`T` is `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️19/DEV-WFC-WORKING-FOR-ALL-ARTIFACT-EDITORS`):

```
repo dev time-travel --universal --variant bitmap --serve http://127.0.0.1:6041/ --renderer react --locales en,de --only 106,101,107,102,9 --scenario "$T/wfc-browser-acceptance.ts" --out "$T/🗑️generated/browser-bitmap"
repo dev time-travel --universal --variant grid2d --serve http://127.0.0.1:6042/ --renderer react --locales en,de --only 106,101,107,102,9 --scenario "$T/wfc-browser-acceptance.ts" --out "$T/🗑️generated/browser-grid2d"
repo dev time-travel --universal --variant wfc2d  --serve http://127.0.0.1:6043/ --renderer react --locales en,de --only 106,101,107,102,9 --scenario "$T/wfc-browser-acceptance.ts" --out "$T/🗑️generated/browser-wfc2d"
repo dev time-travel --universal --variant grid3d --serve http://127.0.0.1:6044/ --renderer react --locales en,de --only 106,101,107,102,9 --scenario "$T/wfc-browser-acceptance.ts" --out "$T/🗑️generated/browser-grid3d"
repo dev time-travel --universal --variant wfc3d  --serve http://127.0.0.1:6045/ --renderer react --locales en,de --only 106,101,107,102,9 --scenario "$T/wfc-browser-acceptance.ts" --out "$T/🗑️generated/browser-wfc3d"
```

The explicit `--only` is required (without it a `--universal` run drops plugin steps). The variant reaches the scenario through `--variant` (or `SEMIO_ACCEPTANCE_VARIANT`). The graph variants build 256 slots through public forms in step 101 (setup bound 900 s); `WFC_CONTROL_ARCHIVES` may point at prepared `<variant>-256.semio-archive` files to skip that. Smoke only (preview, start, finalize, render; bitmap): `--only 104,9 --scenario "$T/wfc-bitmap-smoke.ts"`.

## Checked against the current source

- Window ids match: `wfc-bitmap-input`, `wfc-bitmap-output`, `wfc-grid2d-grid`, `wfc-grid2d-preview`, `wfc-graph` (wfc2d and wfc3d), `wfc-2d-preview`, `wfc-3d-preview`, `wfc-grid3d-grid`, `wfc-grid3d-preview`.
- Surface ids exist: `wfc.bitmap.input|output`, `wfc.grid2d.surface.grid|preview`, `wfc.graph`, `wfc.wfc2d.preview`, `wfc.grid3d.grid|preview`, `wfc.3d.preview`.
- Action ids and argument names match for the authored forms: bitmap `change-seed`, `resize-output` (+ `periodic` toggle default true); grid2d `change-seed`, `create-tile {id, weight}`, `resize-grid`; wfc2d/wfc3d `change-seed`, `create-tile {id, label, weight}` (editor command), `create-slot {id, x, y, width, height}`; grid3d camelCase `changeSeed`, `createTile {id, label, weight, r, g, b, a}`, `changeTileColor {tileId, r, g, b, a}`, `resizeGrid {width, height, depth}`.
- Bitmap Pin Solution: the editor command is `pin-solution` (not in the palette); the window action the harness presses is `pin-preview` on `wfc-bitmap-output`, labelled Pin Solution / Lösung anheften. Still valid.
- Tool-run states: Running/Läuft, Paused/Pausiert, Complete, ready to finalize / Fertig, bereit zum Abschließen, Finalized/Abgeschlossen, Aborted/Abgebrochen, Failed/Fehlgeschlagen match `⏯️tool-run/🏷️actions-labels`; controls `toolRunStart|Pause|Resume|Step|Abort|Finalize|Dismiss` exist.
- Examples (id, English, German): bitmap flowers-24 Flowers 24 / Blumen 24, rooms-16 Rooms 16 / Räume 16; grid2d terrain Terrain / Gelände, pipes Pipes / Rohre; wfc2d hex-ring, terrain-ring, two-room-corridor, wall-roof-facade-strip; grid3d blocks Building Blocks / Bauklötze, pipes-3d 3D Pipes / 3D-Rohre; wfc3d tower-stack, two-room-corridor, wall-roof-facade-strip. Read from source by the harness, so a rename fails loudly.
- Stale before this change: the harness had no example selection and no undo/redo; the schema fixed three steps. Both are now in the cases table and schema (`acceptance.steps`, per-variant `examples` and `history.form`).

## Verified without a server

- `repo tools exec --light bun -- <ticket 09/22>/wfc-browser-check.ts`: Ajv schema accepts the cases and refuses a variant with one example, a variant without a history form; five scenario modules load; acceptance order `[106,101,107,102]` and its step functions exist for every variant; example labels for all five variants resolve in both languages.
- `bun test` of `wfc-acceptance-witness.test.ts`: 4 pass (undo/redo witness against an independent SQLite truth table, non-default example choice, example labels against an independent regex read of every example module and folder).
- `repo test-file --dry-run` discovers that test file (plain, budget 300 s).
- Pinned Chromium 156 launches headless with the repository WebGPU flags (`wfc-webgpu-probe.ts`) against a secure-context blank page: `navigator.gpu` present, adapter vendor google/swiftshader, canvas 2D available, no console or page errors. On `about:blank`/`setContent` (insecure context) `navigator.gpu` is absent, which is expected, not a fault.

## Not verified

- No run against a served page: example picker option names, history Undo/Redo control ids (`framework.history.undo[.run]`/`redo`), probe edit values (bitmap 13x11, grid2d 13x11, grid3d 5x5x5, slot `history-probe` at 0,0 3x3 for the graphs) and whether the probe slot is inside the visible graph viewport are source-derived only.
- Undo restoring the exact pixel digest depends on deterministic painting; a failure there is reported, not tolerated.
- `repo typecheck` did not run (exit 75: the typecheck kernel had no sealed snapshot and its promotion did not finish); the only type evidence is that bun transpiled and ran every changed module.
- The pause/step/cancel observation depends on the workload being slow enough; a completion race fails the verdict by design.
- A native or WGPU renderer is out of scope (the scenario refuses WGPU).

## Files changed

- `🌙️09/☀️22/WFC-PRODUCTION-READY-END-TO-END/wfc-browser-scenario.ts` (steps 106 and 107, `acceptance` mode, `exampleLabels`, `nonDefaultExample`, `undoRedoWitness`)
- `🌙️09/☀️22/WFC-PRODUCTION-READY-END-TO-END/wfc-browser-cases.json`, `wfc-browser-schema.json`, `wfc-browser-check.ts`
- `🌙️09/☀️22/WFC-PRODUCTION-READY-END-TO-END/wfc-acceptance-witness.test.ts` (new)
- this ticket: `wfc-browser-acceptance.ts`, `wfc-webgpu-probe.ts`, `wfc-example-labels.ts`, this note
