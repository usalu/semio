# Static site of a plugin (bim.semio-tech.com), state 2026-12-24

From a linked component to a folder GitHub Pages can serve. All scripts are in this folder; nothing is written into the live tree.

## Steps
| # | Command | Result |
| --- | --- | --- |
| 1 | `SNAPSHOT=<build root> FRAMEWORK_ROOT=<tree of the framework, live if left out> SITE_NAME=site-x SITE_PATCHES="<patches>" sh source.sh` | `~/.frz/site-x/src`: plan B's dependencies, sources. Takes about 10 minutes (file by file). |
| 2 | `sh rest.sh ~/.frz/site-x/src <build root>`; `TREES="🧰️framework" sh rest.sh …` | Assets and library links. **The interface has to come from the build root of the component, not from live**: the live shell refused a component of yesterday (`IO contract fields do not match`). `descriptor-check.mjs` finds this. |
| 3 | `sh component.sh ~/.frz/site-x/src <component.wasm>` | Transpiles the component into the copy, stages assets (`stage-assets.mjs`), builds (`build.sh`), finishes (`finish.mjs`) into `~/.frz/site-x/deploy`. |
| 4 | `bun work.mjs <url> <folder> en,de`, `race.mjs`, `deployments.mjs`, `check.mjs` | Acceptance in the installed Chrome. The app's browser pane allows no service worker. |
| 5 | `bun finish.mjs <src> <dist> <deploy folder>` | Writes the deploy folder; keeps `.git`, `CNAME`, `README.md`, `LICENSE`. Keep the folder with `release.json` between releases. |

## Settings
- Component: prototype profile. 214 MB, 34 MB as `.wasm.gz.bin`, which the generated loader unpacks (`📦️distribution/🗜️cores`). GitHub refuses files over 100 MB.
- Vite: `command: "build"`, `mode: "prototype"`, `NODE_ENV=production`, `SEMIO_PLUGIN`, `SEMIO_RENDERER=react`, `SEMIO_FLEET_FETCH=off`; see `build.mjs`. Engines that were never built get a stand-in and are listed.
- Memory: the Vite build peaks at about 3.4 GB for a minute. `repo capacity run --memory=900 -- sh build.sh …` is admitted; without a reservation the memory guard ends it.

## Without a server
- Documents and pictures: `storage-worker.ts`, a service worker at the root, answers `/semio-backbone` (GET, HEAD, PUT) and `/semio-blob` from IndexedDB like the Vite plugins of the development server. A write replaces only the version that tab last saw, else 409. `S_DATA_DIR` has to be set at build time, `finish.mjs` renames it to `/documents` and refuses any path of this Mac.
- `/_semio` (hub, relay, agent bridge): not present. No `S_HUB_URL`, so the shell stays local only and asks nothing.
- No special response headers are needed.

## What has to be held
- The build root of the component (`~/.l/3f08/c/<digest>`), until the site is built from it.
- `~/.frz/planb/src` (dependencies, caches) and `~/.frz/deps/s-node_modules`: a copy of the libraries below `✏️s`, because an installation in live deletes the version other copies link to.

## Faults already paid for
Autosave before the example had loaded kept an empty document; undo did nothing after a reload (new actor per page); a link covered the status bar; old shell with new component after a deployment (folders carry content hashes now); a page that worked in the dev server but not in the bundle because a worker read live files (`worker.plugins` needs the same pin).
