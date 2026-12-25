# Lowpoly browser journeys (`lowpoly-journeys.ts`)

Run against the static site at `http://127.0.0.1:6079/`, from the repo root, through the memory gate:

`SEMIO_LANGUAGE=en repo capacity run --memory=1500 -- bun "<ticket>/lowpoly-journeys.ts"`

Options: `--lang=en|de` (default `en`), `--only=a,b`, `--list`, `--url=`, `--timeout=300` (seconds per journey). One browser at a time. Output: `🗑️generated/journeys/<lang>/{results.json,<name>-end.png,<name>-failed.png}`; `results.json` is merged by journey name, holds median and maximum per latency, and is written after every journey (the piped stdout arrives late).

A journey fails on a guest crash (restart notice or `plugin.actor-instance-lost`), an `input #N <action> refused` it did not list in `seat.expected`, a page error, console error, crash, failed request or HTTP >= 400.

Chromium comes from `PLAYWRIGHT_BROWSERS_PATH`, else the repo cache, else `~/.l/3f08/xlsx-work/browsers`.

Journey files: `lowpoly-journeys.ts` (core), `journeys/{features,modeling,scene,exchange}.ts`.

## Live page facts

- Model, UV and viewer surfaces: `data-surface-id` `window:lowpoly-main`, `window:lowpoly-uv`, `window:framework.window.mesh`.
- Lowpoly data is Y-up; instances carry the rotation that shows it Z-up.
- Utilities are armed by shortcut (`g r s`, `Shift+B/E/I/K`); engagement chips are `lowpoly.opt.*`.
- The gumball is drawn at `gumballTarget` (the pivot, not the object origin); `data-gumball-hits` lists only move handles.
- Command rows: `command.<app>.<verb>`; execute button `command-<app>.<verb>-execute`.

## State on 24 December (component built that morning, `en`)

68 of 128 journeys run; the others (most `layers-*`, `tree-*`, `modal-*`, `io-*`, `view-*`, `reload-*`) not yet.

Pass (38): boot, add-box, add-torus, pick-face, gumball-mode-move, undo-redo, extrude, export-obj, gumball-move, viewer, phone-touch, object-delete, add-plane, add-cylinder, add-cone, add-ico_sphere, add-sphere, add-pyramid, add-wedge, add-stairs, add-tube, pick-object, import, export-ply, export-stl, object-join, object-group, latency-select, latency-drag, latency-extrude, modal-extrude, keyboard-only, tree-rename, io-export-glb, io-import-obj, modal-inset, modal-bevel, tree-hide. `de`: boot, add-box.

Fail (30):

| Cause | Journeys |
| --- | --- |
| Guest crash (second edit, painting); `setCamera` refused on entering paint mode | primitive-parameters, transform-field, paint-brush, paint-eraser, paint-3d, uv-unwrap, uv-window, latency-stroke |
| Refused input | fill, layers-opacity (`paintFill` completion-unconfirmed), object-copy-paste (`paste` plugin.internal) |
| Drag on a rotate or scale handle orbits the camera | gumball-mode-rotate, gumball-mode-scale |
| Click picks no vertex or edge (`componentIds` stays empty) | pick-vertex, pick-edge |
| Added object lost on reload | reload |
| Not in this build: example picker, colour picker, palette, texture size, PNG import, mirror offset | gallery-*, colour-*, texture-size, png-import, mirror-offset |
| Typed line does not open; no orthographic camera; German tree row buttons | typed-transforms, modal-loop-cut, view-standard, german-panels (causes not examined) |

Also seen: `joinObjects` and `extrude` are refused as non-manifold on the default Hexagonal example (the journeys use the reference cube).

Latency (ms, median / max): first drawn canvas 4779; selection 141 / 452; drag tick to redrawn frame (screenshot polling included) 336 / 548; extrude tick 343 / 460.

## Failures of the 24 December full run (page starts with "house")

Source changes only; nothing below has been run in a browser or compiled. Journeys type-check.

| Journey | Cause | Fix |
| --- | --- | --- |
| gumball-move, gumball-mode-*, snap-gumball-*, latency-drag | Journey aimed past or beside the arrow: the drawn arrow ends at 0.61 gumball units and is 0.022 thick, so the press orbited | `grip` reads `data-gumball-hits`, probes until `data-gumball-handle-hit` names the handle; documents of one cube |
| modal-extrude-drag | Journey read the value while the drag still streamed | wait until the preview rests |
| typed-operation-value | Journey: extruding by -0.5 has area 28, not 20 | area and bounds |
| axis-lock-typed | Journey parsed the old readout source | parses `READOUT_WORDS` |
| paint-stroke, paint-3d, latency-stroke | Paint tools belong to Paint mode; arming them in the model window is fixed in source, not on the page | paint-stroke enters Paint mode; `utility` does not press an armed tool again |
| colour-picker, colour-palette | Journey selectors: swatches are `button[data-slot=color-swatch]`, the hex field has key `hex` | new selectors, wait for the field |
| view-projection-list | Product (framework renderer): toggling to orthographic from a free view keeps zoom 1, the model is a dot | open |
| view-framing, german-modeling | The canvas element was replaced during a screenshot (blank canvas in the failure picture, cause unknown) | `grab` retries; german-modeling announces its expected refusal |
| gallery-house | Journey: house is already loaded | opens tree first |
| primitive-parameters, tree-duplicate, tree-reorder, reload-tree | Journey assumed one object | counts relative to the document; move up is one place |
| object-group | Journey compared keys of the open command panel | object tree rows only; native test `a_group_is_one_undoable_edit` |
| latency-select | Journey counted any selection-JSON change (hover too) | waits for `componentIds` |
| tree-structure | The Artifact panel first showed the boot document (hexagonal) before the house | waits for the row text; if it stays stale this is a product bug |

The blend and opacity journeys use the current select and slider. The runner keeps one browser with a fresh context per journey; `--only=a,b` and bare names are accepted.

Framework: `data-gumball-hits` places `moveX/Y/Z` at 0.85, beyond the drawn arrow (0.61).
