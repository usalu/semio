# 📚 Long documents in the page editor

Shorthand: `B` = `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base`, `P` = `B/✏️editor/🖼️page`, `E` = `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements`, `C` = `E/📐️Canvas2dHost`.

## Why the browser closed at 120 pages

The host memory warden stopped it. Neither the renderer nor a worker crashed.

- Run record `~/Library/Caches/semio/state/3f08bbea/f/runs/20261222T215056250Z-65500-ssg9ru/`: the first failing line is `newContext: Target page, context or browser has been closed` after 24.2 s.
- `~/Library/Caches/semio/host-capacity/warden/warden.log`: `cancelled headless-browser pid 65519 (… probe-open-scaling …, 3842 MB): its memory is over the cap of 3604 MB for headless-browser`.
- Cause: `probe-open-scaling.ts` called `pane.close?.()`, but `session()` in `journey-kit.ts` returned no `close`. Each file left a context of about 1.2 GB open, and the sum passed the cap at the third file.
- Counter-check, one browser per file (run `20261222T221901735Z-94687-ievcxw`, exit 0): 120 pages peak at 1524 MB, 20 pages at 1548 MB. Neither browser closed.
- Fix: `session()` returns `close`, and the probe calls it and launches with `BROWSER_ARGS`. Rerun with 20, 60, 120 and 250 pages in one browser (run `20261222T224657996Z-42907-ztd7tk`): exit 0 after 36 s, no close.

All four size fixtures are refused at import on the served build (`PDF semantic import requires the reference reader for Roles after 0 pages`), so no browser number exists for an open long document. Import belongs to the main session.

## What was slow, and what replaces it

Read from the code: the canvas painted every page on every change, the wheel could only zoom, the Pages window had no pictures, and search highlights covered all pages.

1. **Page window.** The guest paints the visible pages plus 2 on each side, in steps of 4, at most 64. 16 more pages per side are blank sheets, and one strip per side stands for the rest.
2. **View report.** A scene layer with `role: "meta"` tells the host to scroll with the wheel, when to adopt the scene camera (`cameraRevision`), and when to report the view. The host answers with `show-page-range {y, height, revision, zoom?}` when the view leaves the current page or nears the painted end. Reports for an older revision are dropped.
3. **Wheel.** A plain wheel scrolls, ctrl or cmd zooms at the pointer, shift goes sideways.
4. **Page pictures.** A 96 px PNG per page, drawn from the same painted objects as the canvas and only for rows the Pages window builds. Clicking a picture selects its page.
5. **Both hosts.** The browser host and the desktop (wgpu) host follow the same fixture, `C/🧪️tests/🧫️fixtures/📜️page-window/🔣️.json`.

## Results as run

| Check | Result |
| --- | --- |
| React `page-window` and `Interpreter` suites | 295 passed, 2 failed: the world-3d selection lane and the icon-render lane table, in scene-lane code this work did not touch |
| React canvas suites (`input-contract`, `canvas-framing`, `canvas-board-hosts`, `paint-count`, `gesture-sample`) | 5 failures left, all in `input-contract`: 3 Escape-cancel laws without a handler in the sources, 2 on a missing `CameraPublicationScopeContext` export |
| Types of the edited canvas, tree and interpreter files | no errors in these files; the whole project ran out of memory at 3 GB |
| Rust: page editor `long_document` (holds the before and after paint costs) | queued on the compile lock, not compiled yet |
| Rust: desktop `canvas2d_tests` | queued on the compile lock, not compiled yet |

## What needs the rebuild

Everything a user sees. The served overlay holds older canvas host files and its guest does not send the page window layer, so the TypeScript was not copied there.

## Known limits

- Page pictures show text as bars and gradients as their mean colour.
- A far scrollbar jump in the Pages window uses one uniform row height, so it can land a few rows off.

## Changed files

- Guest view: `P/🔭️view` (`🦀️.rs`, `🪟️page-window`, `🎬️actions`, `🖼️thumbnails`), `P/🖼️page-picture`, `P/🎬️actions`, `P/🧱️model` with its Rust package, `P/🗺️scene` with `🧊️paint-cache`, `P/🔆️image-preview`, `P/🪟️windows`
- Guest state: `B/✏️editor/🫧️transient` (`🦀️.rs`, `🧬️schema`, `👁️set-view`, `🧵️work`)
- Action rosters: `B/✏️editor/🦀️.rs`, `B/✏️editor/🧰️kit/{🧾️pdf14,🧾️pdf17}`, the PDF 1.4 `🧪️pdf14-canvas.json`
- Guest tests: `P/🧪️tests/🔬️unit` (`📚️long-document`, `🧪️long-document.json`, `🧪️page-picture.json`), `B/✏️editor/🧪️tests/🔬️unit/📝️registered-edit`
- Browser host: `C/{📜️page-window,🖍️layer-paint,📷️camera-math,🗂️layers-session,🔶️scene}`, `C/🔮️oracles/🖱️mounted-input`, `E/🗣️Interpreter/🧱️node-tree`, `🧰️framework/🔨️modules/🖼️canvas/🎨️react-renderer`, its re-export in `🧰️framework/📦️packages/🟦️typescript`, `🧰️framework/🔨️modules/🖱️ui/🧱️elements/🌳️Tree/🍃️item`
- Browser tests: `C/🧪️tests/📜️page-window` with its fixture, `E/🗣️Interpreter/🧪️tests/🪪️container-node-ids`, the React test config
- Desktop host: `E/🎞️Scenes/🎯️targets/🧊️wgpu` (`🗃️scene-state`, `📷️scene-camera-dispatch`, `🖌️canvas2d`, `⌨️scene-input`), the crates `🎭️scene-state` and `🎨️scene-canvas2d`, `E/🗣️Interpreter/🎯️targets/🧊️wgpu/🖱️scene-interaction`, `E/🎞️Scenes/🧪️tests/🔬️wgpu-canvas2d`
- Ticket: `journey-kit.ts`, `probe-open-scaling.ts`, `probe-long-memory.ts`, `generate-page-picture-reference.ts`
