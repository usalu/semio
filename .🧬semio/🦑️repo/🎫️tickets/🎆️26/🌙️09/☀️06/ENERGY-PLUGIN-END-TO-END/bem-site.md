# bem.semio-tech.com: static energy editor

State 2026-12-24. Nothing of energy has been built yet. `/Users/ueli/Documents/bem.semio-tech.com` (branch `⛳wip`) was only listed.

## What exists

| Requirement | State |
| --- | --- |
| Build of energy and only what it needs | exists already: target `@semio-tech/framework-os-dev:build-energy-react-release` bundles the prepared session's component closure (energy and its stdio kinds), browser support, fonts and canvas assets, no landing page. No new Play selection needed |
| Start example | `VITE_SEMIO_DEFAULT_EXAMPLE=demo`, read by the React entry |
| Title, description (en, de), canonical, `CNAME`, `.nojekyll`, `404.html`, size limits, no other semio host; from BIM's site: service worker for documents and blobs, gzip engine cores, content-hashed folders, loading bar, no local paths | `🏢️semio-tech/🎡️play/🔨️modules/🌐️static-site/` (selection `energy` in its `🔣️.json`); 1 test passes |
| Plain static server like GitHub Pages (no COOP/COEP) and check | same module, `serve` and `check` |
| Single-host and start-example checks in the browser | `acceptance/scenarios/08-single-host.ts` (never run) |

`SharedArrayBuffer` is only an optional faster heartbeat in the shard worker; without COOP/COEP nothing depends on it (read in `shard-worker-source`).

## The five faults BIM paid for, and where each is covered

| Fault | In the export | Checked by |
| --- | --- | --- |
| 1 no server: nothing saved, two tabs overwrite | service worker `storage-worker.js` | `09-site`, `30-edit-undo-reload` |
| 2 returning visitor gets old interface with new component | content-hashed folders; `--previous <deployed folder>` keeps the last deployment's folders | export test; BIM's `site/deployments.mjs` for the browser |
| 3 autosave before the example loaded | fixed in live (BIM finding 63b) | `09-site` reload |
| 4 undo does nothing after a reload | **NOT in live**: `undo-after-reload-live.patch`, `undo-clock-guest-live.patch`, `undo-refusal-guest-live.patch` (BIM ticket) still apply forward; they must be in before the snapshot | `09-site` |
| 5 slow or broken first load | loading bar with "try again" (`page-start.js`) | `09-site` (cuts one answer through `/__break`) |
| 6 interface and component from different sources | one sealed snapshot for both; `site/descriptor-check.mjs` | before the bundle |

## One snapshot for both

`components describe energy` and the bundle must read the same sealed tree: `site/bundle.mjs <copy of that snapshot> <out>` (after BIM's `build.mjs`), then `site/descriptor-check.mjs <copy> <copy>/.cache/b/p/m/browser/prototype/modules/<energy folder>`. BIM's copy (`~/.frz/planb`) is BIM's: energy needs its own, made with `source.sh` / `rest.sh` once the component's build root exists. Hold that build root and `~/.frz/deps/s-node_modules` (BIM keeps it). The Vite build peaks near 3.4 GB: one at a time, `repo capacity run --memory=900 -- …`. Release command without local-only settings; fall back to them only when a build stands still with "0 running".

## Settled (from BIM's finished site, `bim.semio-tech.com`, read only)

| Point | Answer |
| --- | --- |
| Blob and document routes without a server | BIM's service worker answers `/semio-backbone` and `/semio-blob` from IndexedDB; taken over into the export (`🗄️browser-storage/`, copied from BIM's ticket `site/`) |
| `/_semio` probes | BIM's site has no hub and no server; confirm energy shows no failing request (`08-single-host`) |
| Mode | BIM shipped a **prototype** component with a production bundle, not a release build. Take the same: proven, and a release component recompiles every unit for a small gain |
| Start example | `VITE_SEMIO_DEFAULT_EXAMPLE=demo` in the environment of the bundle step; if the task drops it, open `?example=demo` |
| Output folder | `.cache/b/p/m/vite/<mode>/<sha256("os-dev:energy:react")[0:16]>/out`; else `--from` |

## Commands, in this order

Run in `/Users/ueli/Documents/semio` on energy-main's word. Local-only settings (nothing leaves the machine, the fleet drive is not touched):

```bash
export SEMIO_LANGUAGE=en SEMIO_OFFLOAD=never SEMIO_OFFLOAD_FLEET_SLOTS=0 SEMIO_UNIT_CACHE_REMOTE=off SEMIO_STAGE_CACHE_REMOTE=off SEMIO_FLEET_FETCH=off CARGO_BUILD_JOBS=3 SEMIO_COMPILER_PARALLELISM=3 SEMIO_BUILD_MODE=prototype; unset SEMIO_FLEET_STORE_ROOT
```

1. Hold every checkout snapshot (in a second terminal, `<pid>` is the shell that builds): `<bun> .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/ENERGY-PLUGIN-END-TO-END/hold-snapshots.ts <pid>`. On 2026-12-24 there were eight sealed ones; BIM's site comes from `d86e745d9b92`.
2. Component, engines, modules and session (the development route does all of it and serves port 6106 for a first look):

```bash
repo ./📜️script.ts dev playground energy react prototype
```

3. Production bundle over the staged parts:

```bash
NODE_ENV=production VITE_SEMIO_DEFAULT_EXAMPLE=demo repo run @semio-tech/framework-os-dev:build-energy-react --configuration=prototype
```

4. Export and check:

```bash
<bun> "🏢️semio-tech/🎡️play/🔨️modules/🌐️static-site/📜️script.ts" export energy /Users/ueli/Documents/bem-export-1
```

```bash
<bun> "🏢️semio-tech/🎡️play/🔨️modules/🌐️static-site/📜️script.ts" check /Users/ueli/Documents/bem-export-1 -- <bun> ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/ENERGY-PLUGIN-END-TO-END/acceptance/run.ts" 08-single 09-site 10-examples 20-selection 30-edit 40-run 50-exchange 60-language 72-authoring 78-draw 80-results 84-german
```

`00-boot` and `99-console` always run. The list is the mounted state only; `results` and `german` may need trimming after the first run. The export folder must be new or empty; `<bun>` is any bun 1.4 under `~/Library/Caches/semio/runtimes/bun/`.

Deploying is the user's step:

```bash
rsync -a --delete --exclude .git --exclude README.md /Users/ueli/Documents/bem-export-1/ /Users/ueli/Documents/bem.semio-tech.com/
```

## Machine needs

| Need | Amount |
| --- | --- |
| Memory for the component | BIM's grants were 4,929 and 5,116 MB above the 3,276 MB floor: about 8.5 GB available. At 07:00 only 4,856 MB were available |
| Disk | build image 7 GiB free, host 25 GiB free (soft watermark 25) |
| Crates | limit check passes (`crate-limits.md`), lock files refreshed |

## Still to verify at the first build

1. Step 2 and step 3 were never run for energy. If the distribution task refuses, BIM's way is `site/build.mjs` (vite called directly with `SEMIO_PLUGIN`), pass its output with `--from`.
2. Documents persist through the service worker: `30-edit-undo-reload` on the exported site.
3. No bundled example carries weather; a run binds Denver first.
4. Total size is unknown until the build; the export refuses files of 100 MB and a site of 1 GB.

## Interface prepared (2026-12-24, 11:22) — replaces the live-source route above
The component (tree `587baaf29039`, see `energy-tree.md`) speaks app channel **26**; live speaks 27, so the interface does **not** come from live.

| Step | Command | State |
| --- | --- | --- |
| Source | `sh "<ticket>/site/source.sh"`: BIM's `~/.frz/site-1223e/src` cloned to `~/.frz/energy-site/src`, energy folders from live, `energy-site-shell.patch` | done |
| Imports | `repo tools exec --light bun -- "<ticket>/site/imports-check.ts" ~/.frz/energy-site/src` | 157 files; one miss, `🏭️bridge/📜️script.ts`, a developer script |
| Type check | `tsc` over our files | **not done**: it grew to 10 GB and the memory guard ended it; run it with no build beside it |
| Bundle | `site/bundle.mjs ~/.frz/energy-site/src ~/.frz/energy-site/dist` | after the link (Vite needs about 3.4 GB) |
| Export | `SEMIO_SITE_SOURCE=~/.frz/energy-site/src <bun> …/static-site/📜️script.ts export energy <new folder> --from ~/.frz/energy-site/dist --descriptor <folder of the built descriptor pair>` | checked with BIM's bundle as stand-in: 1354 files, 145 MB, first visit 37.8 MB, no finding |

The export refuses a component whose `executionProtocol.appChannelVersion` differs from the interface's `APP_CHANNEL_VERSION` (tried: with live as the source it refused the version 26 component). Test `static-site.test.ts`: 2 pass.

## Descriptor
The committed pair of 12-20 lacks 23 actions, so the site takes the pair this build generates. The export needs `--descriptor <folder>` and refuses when the descriptor in the bundle is not byte for byte that one, or lacks one of the 23 ids (`🔣️.json` → `selections.energy.requiredActions`). Tried: the committed pair is refused, naming all 23. `static-site.test.ts`: 3 pass.
Acceptance on the exported folder includes `72-authoring` (create and delete), `78-draw` (draw zone, add window) and `50-exchange` (export model).

## Interface source refreshed (13:20) and site tests
`site/source.sh` rebuilt `~/.frz/energy-site/src` from BIM's current `site-1223e/src` (channel 26; imports resolve as before; only our five shell-patch files differ from BIM's). New since the 11:20 copy:
| Area | BIM's change |
| --- | --- |
| Unreadable stored documents | new `🚫️unloaded-document/🗄️keep-stored` (keep, name, folder), changed notice, document events, close |
| Identity | `🔒️identity-document-ports` and its directory state |
| 3d view | new `⏳️fit-arrival` (first visit), mesh render, paint and projection, `🌐️World3dHost` |
| Panels and chrome | `🧲️panel-dock`, `🖼️Panel`, `🧭️PanelTabBar` (wrap), chrome class names |
| Build and storage | os `📋️project.json` and `📜️script.ts`, vite `🗄️backbone-storage` |

Tests after BIM's: `acceptance/first-visit.ts <export> <work>` (four first visits and reloads frame the model alike; pictures to look at) and `acceptance/upgrade.ts <first> <second> <work>` (a drawn zone over an update). For the first site the two releases are two exports of the same component under other release folders; the test prints which it was. Both bundle; **neither has run**.

## Order after the link
Bundle; export with `--descriptor` (and a second export with `--previous` for the upgrade); `first-visit.ts`; then `acceptance/run.ts` through `static-site check` with `72-authoring 78-draw 50-exchange 40-run 80-results 30-edit 84-german 08-single 09-site` (console is `99`); `upgrade.ts`.
