# 🎯️ targets.ts: the four speed targets of the BIM editor

From the repository root, against a server that already runs (`browser-acceptance/session.ts` and other load off):

```sh
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/GET-BIM-PLUGIN-WORKING-END-TO-END"
REACT=production PORT=6321 sh "$T/planb-serve.sh"
repo tools exec --light bun -- "$T/browser-acceptance/targets.ts" --url http://127.0.0.1:6321 --component "<name of the served component>"
repo tools exec --light --cwd="$PWD/$T/browser-acceptance" bun -- test ./targets.test.ts   # bun finds no test in a hidden folder from the root
```

`planb-serve.sh` is the macOS/Linux test route; any server with the BIM playground works. Options: `--repeats` (at least 10), `--only open,tool,wall,material`, `--build development` (labelled as such), `--open-timeout-ms`, `--out`. Ctrl+C stops and keeps the samples taken. Exit code 1: refused, cancelled, or a measure with fewer valid samples than asked. Raw samples: `$T/🗑️generated/targets/<time>-<build>.json`, rewritten after every sample.

## What is measured

| name | from | to | target |
| --- | --- | --- | --- |
| `open.cold.*` | navigation to `/?example=house`, a new browser per sample | usable: shell ready and the first frame of the plan's finished picture (no progress bar, unchanged for 1.5 s once the problems chip shows); complete: the later of usable and the visible problems chip | 3 s, 10 s |
| `open.warm.*` | the same address again in the same browser | the same | none set |
| `tool.key` | key event (`c`, `w`, `s`, `d`) | frame after the visible tool step chip changed | 100 ms |
| `wall.delete` | `Delete` on a picked wall | first frame of the plan that shows it as before the wall was drawn | 200 ms |
| `wall.draw` (extra) | press of the second click | first frame of the picture the plan keeps after the commit, not the preview | 200 ms |
| `material.add` | press on "Add Material" | frame after a new "Material N" row is on top at its place | 200 ms |

Median and quartiles interpolate between ranks (type 7). Each sample holds two readings, before and after: the 1, 5 and 15 minute load average (none on Windows), the free memory and the share of busy CPU time since the previous reading (that of the after reading covers the sample). A sample that is not valid is kept in the raw file and left out of the numbers. `unanswered` counts samples without a result; the verdict on the target counts them as slower than any other.

## The build

React: its renderer registers itself with a hook the script puts into the page (`bundleType` 0 production, 1 development) and the served React modules are searched for development files. Anything else than the asked build ends the run. The component: every wasm module the page loaded, read back and hashed; a change during the run ends it.

## Assumes

- English shell, 1600×1000, headless Chromium of the repository.
- `?example=house` is Family House, and the server has no kept, edited copy of it (use a port with a fresh data folder).
- The strip at 8 % of the plan's height, 20 % to 50 % of its width, is free, so a wall can be drawn, picked at its middle and deleted. A sample counts only if the plan then looks exactly as before.
- One load before the cold samples warms the server's own caches; "cold" means a cold browser, not a cold server.

## Not shown by these numbers

- Optimisation level and debug assertions of the component: not readable from the module. `--component` is only the caller's word.
- `firstChangeMs` of the raw wall samples is the first changed frame of any kind (highlight, preview gone); the reported time is the finished result.
- Frames are read back in the page after the frame callback, not from the display; the compositor and screen delay are not included.
- Only the plan is watched: the 3D window may still be drawing when `open.*` ends.
- `open.*` needs a shell that shows the problems chip (`window-tool-result`); with an older copy, or with the command pane open, it times out and reports no result.
- A finished bundle: `serve.mjs` serves module by module through Vite; the output says so.
- The hook and the canvas probe (`preserveDrawingBuffer`, a picture read per frame during opening and wall edits, `readMs` in the raw wall samples) add some cost of their own.

## ccx-measure.ts: one command for the next component against 1223e

```sh
repo tools exec --light bun -- "$T/browser-acceptance/ccx-measure.ts" --url http://127.0.0.1:<port> --component "<name>"
repo tools exec --light --cwd="$PWD/$T/browser-acceptance" bun -- test --smol ./ccx-trace.test.ts
```

Pass 1 (diagnostics off) takes the times: 10 opens, 10 tool keys, 20 walls. Pass 2 (`--diagnostics 1`) draws 20 walls again and keeps the `[TRACE]` lines of each draw, from the second click until the plan is checked and 3 s more passed. The table is written to `$T/ccx-measurement-<time>.md`. `targets.ts` takes `--walls <n>` (exactly n walls) and `--diagnostics 1` for it. A UI refresh is not printed by the React shell: it is counted when a body renders again, so the number is a lower bound. 1223e figures: `ccx-1223e.json`.
