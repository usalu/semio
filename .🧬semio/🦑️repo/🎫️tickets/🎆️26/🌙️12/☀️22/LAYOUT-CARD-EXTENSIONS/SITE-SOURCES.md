# 🧲️ Sources taken for the static site build (24 December 2026)

Paths: `F` = `🧰️framework/🔨️modules`, `M` = `🧰️framework/🛍️products/💻️os/🔨️modules`, `E` = `M/📺️renderer/🧑‍🎨engine/🧱️elements`. Folders name every file taken below them.

"published" = the fleet journal holds a newer publication than the live bytes (or live lacked the file); the bytes read from the publisher matched its hash (`site-take.py`). "unpublished" = `peer-newer.py` said NEW. Replaced files are under `🗑️generated/replaced`.

## Taken (read only, `repo fleet mesh call`)

| Files | Origin | State | Why |
|---|---|---|---|
| `M/🧑‍💻dev/🚚️distribution/🌐️static-site/{🟦️.ts,🏃️execution,🎛️sites,📏️rules,🧬️schema,🧪️tests}` | g1-m22 | absent, published | publication script of the site |
| `E/🎨️ThemeScopeHost/{🟦️.tsx,🌈️scope,🧪️tests,🧫️fixtures}` | g1-m22 | absent, published | ElementHosts, ShellHost refresh |
| `E/🕸️NodeGraph/{❔️shortcut-help,🫥️empty-hint}` | g1-m22 | absent, published | NodeGraph imports |
| `E/🛠️ShellHelpers/🔗️launch-link` (with 🪝️hook) | g1-m22 | absent, published | ShellHost imports |
| `E/🧩️BlockListHost/🟦️.tsx`, `M/📺️renderer/🧑‍🎨engine/🧪️tests/🧩️block-list-interaction`, `F/🖱️ui/🧪️tests/📱️form-phone-layout`, `F/♾️infinite/🎲️board/{🚪️io/📝️text,🧬️schema}/🎯️dag-input/🟦️.ts` | g1-m22 | older or absent, published | same publication |
| `E/🛠️ShellHelpers/🧊️model-file`, `F/📐️geometry/🔺️triangulation/🟦️.ts` | g1-m21 | absent, published | model import and its geometry |
| `E/🏛️ShellHost/⚡️host-effects/📥️document-load-effects`, `M/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🌐️browser-host`, `…/🧪️tests/🧭️command-funnel` | g1-m21 | older, published | same publication |
| `E/🧭️TiledMapHost/{🎛️map-actions,🔍️place-finder,🚦️tile-notice,🛠️map-editing,🧾️map-attribution}`, `F/🖱️ui/🎯️targets/⚛️react/{📦️packages/🟦️typescript/📥️source,🗿️framework-exports}` | g1-m07 | older, published | one change across ui and map |
| `E/🏛️ShellHost/{🗄️shell-uri-documents/🟠️close-document,🧵️backbone-worker/📬️document-event-messages}` | g1-m01 | older, published | same publication |
| `E/🏛️ShellHost/🗃️browser-documents/🧪️tests/{📸️capture,🧩️component}`, `E/🌐️World3dHost/🧪️tests/🧫️fixtures/🎥️engagement-camera.json`, `F/⏯️tool-run/🧪️tests/🧫️fixtures/👻️trace-visibility.json` | g1-m01 | absent, published | tests of the above |
| `E/🏛️ShellHost/🚑️guest-recovery/🧪️tests/🖱️shell-restart` | g1-m11 | older, published | same publication |
| `E/🏛️ShellHost/🚑️guest-recovery/{🧫️fixtures,🧬️schema}/📚️committed-edits` | g1-m11 | absent, unpublished | read by that test |
| `E/🎁️sample-offer`, `E/🏛️ShellHost/🎁️sample-hand-over`, `F/🖱️ui/🧱️elements/🌳️Tree/🧪️tests/🧫️fixtures/💁️row-title` | g1-m01 | absent, unpublished | ShellHost imports, Tree test |
| `E/🏛️ShellHost/🪪️shell-session`, `M/📺️renderer/🧑‍🎨engine/🧪️tests/🎞️window-frame-render-isolation/🔣️.json`, `F/🛂️manifest/🧫️fixtures/🧰️utility-group-label.json` | g1-m15 | absent, unpublished | identity state imports, two tests |

`E/🛠️ShellHelpers/🗂️byte-file-import` arrived by replication while this ran.

## Written here (no machine had it)

`offerSelectedFilesV1` in `E/🛠️ShellHelpers/🔩️plumbing/📥️downloads-and-file-requests/🟦️.ts`, imported by `🎁️sample-hand-over`; all 19 reachable machines lack it. The next file selection settles with the offered files without a chooser, and `fileChooserAllowedV1` admits it. New: `🧪️tests/🟦️.ts`, `🧫️fixtures/🔣️.json` beside it (`bun test`, 3 pass; no third-party comparison). Its author may publish another version.

`ShellHost/🟦️.tsx` and the other callers carrying our changes were not touched.

## Proof
`node site-dry.mjs` (esbuild, in memory): browser entry, 2253 modules, 0 unresolved relative imports or missing named exports. `node site-dry.mjs --build` (vite config, dev and site scripts): 4885 modules, 0 errors. No type check, no vite or wasm build.

Tests run with `bun test`: static-site 6, launch-link 19, sample-offer 13, shell-session 10, byte-file-import 3, all pass; ThemeScopeHost 8 pass, 2 need a DOM runner.

## Generated, absent here
- `@semio-tech/framework-surface-rs`, `@semio-tech/framework-editor-rs`, `@semio-tech/flow-core` (and `🌐️flow-browser.js`), `@semio-tech/framework-os-node-graph-rs/framework_os_node_graph.js`
- `M/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/renderer-modules/wgpu/semio-renderer-wgpu-component{.js,_bg.wasm}`, `…/🎞️frame-worker.js/🟨️.js` (no machine lists it)

Other hits of the build pass are `bun*` built-ins and one placeholder path (`🧭️sites/x.mjs`).

## Open: replication lags on g1-m17
- At 19:10 many publications from 18:52 to 19:07 (World3dHost, ShellHost, WorldTerrainLayer, static-site, dev builder) had not arrived.
- At 19:06 `BlockListHost/🟦️.tsx` was set back to its 18:00 publication; the 18:39 one had been placed here earlier. Files listed above can be overwritten the same way until replication catches up.
- Before the release build: `python3 journal-index.py --hours=500` until no `older`/`absent` line concerns `M` or `F`, then both `site-dry.mjs` runs again.
