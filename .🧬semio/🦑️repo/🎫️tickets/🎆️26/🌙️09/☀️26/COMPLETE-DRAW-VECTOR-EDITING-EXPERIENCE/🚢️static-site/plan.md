# 🚢️ Draw as a static site at draw.semio-tech.com

Read on 24 December, nothing built or run except the two scripts here against a dummy folder. Paths: M = `🧰️framework/🛍️products/💻️os/🔨️modules`, D = `M/🧑‍💻dev`, R = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library`.

## Core

**A supported command exists, but it has no proof for draw.** `repo run @semio-tech/framework-os-dev:build-draw-react-release` (generated at `R/🏗️build/🕸️graph/📥️inference/🎮️playground-targets/🟨️.mjs:325-343`, running `D/🚚️distribution/📜️script.ts:32-57`). The variant is baked in, so `/` starts directly in draw with no playground picker. Output: `.cache/b/p/m/vite/release/<16 hex of "os-dev:draw:react">/out`, with `index.html`, `404.html` (`…/🌐️site-html/🟦️.ts:71-95`) and `.nojekyll` (`:16-38`, `:226-230`). No release build of the draw component or of a draw distribution exists in `.cache`.

**Missing, in order of weight**

1. **Local drawings are not kept.** The only persistence bindings are `folder`, `hub` and `ephemeral` (`🧰️framework/🔨️modules/🛰️backbone/🔑️persistence-binding/🟦️.ts:63-71`). `folder` is served by the dev server's plugin only (`D/🔌️vite-plugins/🧱️backbone-vite-plugin/🟦️.ts:66`, endpoint `M/🏪️store/👷️worker/⚙️constants/🟦️.ts:7`). `💾️durability.md` says the same: without folder or hub an edit is memory only. On a static host a reload or closed tab loses the drawing (the close guard only warns). Needs a browser-local event log (IndexedDB, `durability: "strict"`, `navigator.storage.persist()`, storage keys that survive site updates) as a fourth host of the existing folder lane. Not verified by running; the walk row `reload-keeps-the-drawing` decides it.
2. **The component may not fit.** Prototype `semio_hub_draw_component.core.wasm` is 193,017,370 bytes (184 MiB); GitHub refuses files over 100 MiB. It is 176 MB code and 15 MB data, gzip level 1 gives 35 MB. The release size is unmeasured. Measure it first. If over: size-oriented release profile for this component (`R/🏗️build/🎚️mode/🦀️profile`), then `wasm-opt`, then splitting the component. Git LFS does not work on Pages.
3. **The distribution layout is closed.** `D/🚚️distribution/📇️layout.json` lists 14 chunks and 69 assets; any other emitted chunk or asset stops the build (`D/🚚️distribution/🟦️.ts`, `distributionChunkName`, `distributionAssetName`). It was never checked against a draw build. Expect one or two rounds there.
4. **Component and font files keep stable names** (`D/🚚️distribution/🔌️components/🟦️.ts`, `productionBrowserSources`; `🔌️plugin-modules/🖍️draw/…`). With ten minutes of caching a visitor can get a new shell with an old component. They need a content-hashed directory, referenced from the hashed entry.
5. **No export step for one app.** `export.mjs` here does it (keeps `CNAME`, `README.md`, `.git`, keeps the previous generation's hashed files, refuses foreign files, never commits). The existing CDN export belongs to the play site only (`🏢️semio-tech/🎡️play`).

**Biggest risk:** item 2 (can the site be published at all), then item 1 (is it safe to use).

## GitHub Pages constraints

- **No COOP/COEP needed.** No shared memory in any of the draw wasm files (import and memory sections read). `crossOriginIsolated` only lowers the worker count to 1 (`🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🔑️chrome-prefs/🟦️.ts:88-96`). The heartbeat `SharedArrayBuffer` is optional (`🧰️framework/🔨️modules/🎭️actor/📮️shard-client/⚙️options/🟦️.ts:17-19`, `🗃️state/🟦️.ts:70`, `⏱️watchdog/🟦️.ts:59`; worker side `M/🔌️plugin/🌐️browser-bundle/🏗️materialization/🧵️shard-worker-source/📨️message-handler/🟦️.ts:45`). Rust builds with `-Z threads=0` (`.cargo/config.toml:12-56`, a compiler setting, not wasm threads). This is not the risk it looked like; the walk on a header-less server is the proof.
- Custom domain at the root: no base path. `publishedPageUrl` is identity there.
- Total size: prototype modules 198 MB and engines 44 MB; with the shell far below 1 GB. Git history grows by the changed wasm at every deploy.
- Emoji paths are fine on Linux if NFC and exact case; `serve.mjs` and `scan.mjs` check both.
- `.wasm` is served as `application/wasm`; HTTPS comes from Pages.

## Product without a server

| Item | State | Where |
|---|---|---|
| starts in draw | yes | variant baked in |
| developer UI | example picker (`playground.navbar.fixture`) and sync card with folder and hub stay visible; hide them in the distribution | `M/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost` |
| language | browser language, else an explicit EN/DE picker; no silent default | `ShellHost/🟦️.tsx:151-161`, `🖱️ui/🌐️i18n/🟦️.ts:136-148` |
| visible EN/DE switch | only in the general settings; add one to the navbar | `📌️ChromePanels/⚙️settings-general/🟦️.tsx:181` |
| page `lang`, title, description | `lang="en"` fixed for a string title (`🌐️site-html/🟦️.ts:203`), title `semio · os` (edit 1.1 in `🧾️edits/static-site.json`), no description | |
| open and save files, import, export | in the app; save uses the File System Access picker with download fallback | `📤️SegmentedDownload/🟦️.ts:60` |
| hub-only functions | the message must be checked in the walk; no hub URL is baked in unless `S_HUB_URL` is set | `…/🌐️vite/🟦️.ts:261` |
| offline start | no: the only service worker is the hub's plugin module store | `M/🔌️plugin/📇️registry/🌎️hub-source/🟦️.ts:173` |
| update keeps drawings | origin storage is not touched by files; the future store needs a versioned, forward-only schema | |
| licences | no notices are shipped (packed fonts `🔤️guestslim-typst-fonts.bin`, KaTeX, pdf.js, Noto Emoji, AGPL-3.0 code, CC BY-ND 4.0 assets) | `LICENSE.md`, `🧰️framework/🔨️modules/🖼️assets/LICENSE.md` |
| private data | prototype modules and engines: no local path, mail, token, localhost or user name found. The shell has a `http://127.0.0.1:7777` fallback (`ShellHost/🔐️identity-binding/🟦️.ts:133`) and a local-host check (`🔗️AgentBridge/🛰️offer/🟦️.ts:45`) that the scan will report | |
| source maps | off in release (`🧰️framework/🔨️modules/🏃️process/🏗️build/🎚️mode/🟦️.ts:20-29`) | |

## Release profile

- To build: the draw component (release), the engines flow, surface, editor, graph and the others in `frameworkOsEngineSourceOwnersV1("distribution")`, fonts, canvas runtime assets, `@semio-tech/assets:build`, then Vite. The one command above orders all of it.
- Duration (estimate from recorded runs, not measured for this target): component final 10 to 31 minutes wall each, median 24 (`BUILD-SEMIO-TECH-PLAY-FOR-CDN-DEPLOYMENT/release-fleet-offload.md:38`); a cold release of everything 1 to 3 hours.
- First trial from the prototype build: the same command takes `…:build-draw-react` with configuration `prototype`, reusing the cached component and engines. It is good for proving the layout, the header-less boot, the language and the walk locally. It cannot be published: the 184 MiB file is over the limit.

## Order of work

1. Release component, measure size.
2. Prototype distribution, fix the layout, run `check.sh` on it.
3. Browser-local persistence.
4. Hashed component directory, notices, developer UI, language switch, title.
5. Release distribution, `check.sh`, `export.mjs`, the user commits.

## Tools here

- `zsh check.sh <folder> [journey-id…|all]`: scan, header-less loopback server (stopped by pid), walk in EN and DE (default `reload-keeps-the-drawing`; `CHECK_WALK=0` skips it). Tested: syntax, scan, server answers 200 and 404, export twice; the walk itself has not been run through it.
- `repo export.mjs <distribution> <pages folder>`.
- Scan the exported folder, not the raw distribution: `CNAME` and `README.md` are required.

## Release stage (24 December, later)

Modules in `M/🧑‍💻dev/🚚️distribution`: `🏷️release` (stage), `🗜️payload` (core compile), `🪣️fill` (verified, resumable download), `📴️offline` (service worker), `🚀️boot` (page boot, EN/DE). Tests: `node --experimental-vm-modules --test` on `🗜️payload/🧪️tests/🟦️.ts` and `🏷️release/🧪️tests/🟦️.ts`. Edits still to apply before the release build: `🧾️edits/static-site.json` (1.1, 2.1–2.3); without 2.2 a server that declares `content-encoding` breaks the component load.

From the repository root, with `T` = this ticket folder:

```sh
repo run @semio-tech/framework-os-dev:build-draw-react-release
dist=$(ls -td .cache/b/p/m/vite/release/*/out | head -1)
staged="$T/🗑️generated/release"
repo "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🏷️release/🟦️.ts" "$dist" "$staged"
repo "$T/🚢️static-site/export.mjs" "$staged" /Users/ueli/Documents/draw.semio-tech.com
zsh "$T/🚢️static-site/check.sh" /Users/ueli/Documents/draw.semio-tech.com
```

Check that `$dist` is the draw output (its `🔌️plugin-modules` holds `🖍️draw`); the staged folder must be empty.

Timing: `repo "$T/🚢️static-site/serve.mjs" <folder> <port-file>`, open `http://127.0.0.1:<port>/__measure` in Chrome, Safari and Firefox, then reload once.

## Frozen from the first public release

People keep drawings in their browser, so from the first release a command row number and the codec identity may never change. Release step: record the command order (the `app_commands!` rows of the draw editor, in order) and the codec identity of the released build as a fixture, and add a native test that fails when a later build renumbers or drops a row (new rows only at the end) or changes the codec identity. Not written yet.
- Browser store format (`Policy.format`, database `semio-local-documents`, saved-file header): a later format MUST ship an upgrade step for format 1 data. Without it the app reports that data as written by a newer version and reads nothing.

## Release command (24 December, rehearsed; supersedes the command lines above)

```sh
zsh "$T/🚢️static-site/release.sh" <output-folder>            # snapshot, build, finish, stage, scan, visit, walk
zsh "$T/🚢️static-site/place.sh" <output-folder> <pages>      # dry run
zsh "$T/🚢️static-site/place.sh" <output-folder> <pages> --apply
```

- Takes the newest finished cut that holds draw (`SEMIO_RELEASE_PRODUCTS` names another). Prototype-profile wasm for the first version.
- Red check: the output folder is not written. `CHECK_WALK=0` or `SEMIO_RELEASE_OVERLAY` gives a site that `place.sh` refuses.
- The script traces the files a first start asks for; a first visit downloads only those (43 files, 41 MB compressed; 19.4 s to the drawing surface at 20 Mbit/s, simulated), the service worker keeps the rest at low priority and says "ready offline" only then; files needed earlier are fetched at once. A changed site is never mixed in.
- Order inside the start, estimated at 20 Mbit/s: the draw core is 28.6 MB = 11.4 s of the 19.4; typst fonts after the first picture -3.5 s (component or shell change), or gzip of that file in the stage -1.2 s; release-profile core with wasm-opt about -1 to -2.5 s; compile while streaming at most -0.3 s (compile 0.3 s); brotli would save about 4.5 s but needs an own decoder.
- The first-release record is `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🧪️tests/🧫️fixtures/🧊️first-release/🔣️.json` (test `🧪️tests/🧊️first-release/🦀️.rs`, not yet compiled): `packSchemaHash` is empty until the published build reports it.

## Preview and release (24 December)

- `SEMIO_RELEASE_KIND=preview` (default): the page shows a closable notice that drawings may not open in later versions; `place.sh` says PREVIEW. `release`: no notice, and refused until `packSchemaHash` is recorded in the first-release fixture (record `commands` and the hash from the build that is published).
- The packed typst fonts (8.8 MB) are no longer shipped: no component of draw names them (its fonts are inside the component); the scan turns red if a later build names them and the file is missing. Cold start at 20 Mbit/s: 16.0 s.
- `DecompressionStream` does not accept brotli in Chromium 156 (Playwright) or Chrome 160 here; nothing brotli is shipped. WebKit and Firefox engines are not in the Playwright cache: untested.

## Not tested (tell the user with the release)

- Firefox and Safari/WebKit: no engine for automated checks is installed, so only Chromium was tested.
- GitHub Pages itself (its compression of wasm is assumed for the load times).

## Cold-start repetition (24 December, afternoon)

- 66 cold starts at 20 Mbit/s of the :6066-matching build, one browser at a time (memory and disk profiles, many with the page's CPU slowed 4×): 65 showed the drawing surface within 15–19 s. In one the browser process itself went away (all workers and the page closed at once, no page crash, no error); cause not proven, `🚶️walk-kit/acceptance.mjs` handles the same on this machine. No start hung.
- A start that does hang now says so after 30 s with a reload button (`visit.mjs … stalled`, part of `check.sh`); before, only the loading placeholder stayed.

## Traps of a release (27 December)

- **Never build from a copy of a source clone.** The clone's `node_modules` links resolve back into the original, the bundler then takes two copies of the same packages, and the site grows by several chunks and megabytes. Build from the frozen clone itself (`SEMIO_RELEASE_SOURCE`). `preview-e9s` and the first `preview-e11` were built from copies and are not to be used.
- **The notices are the list of what is in the package** (`notices-list.ts`: modules the bundler emitted, crates of the cut's locks, fonts in the folder, copied code); `licences.mjs` turns `check.sh` red when one of them has no notice. Re-bundling the page entries to guess the list missed 74 packages.

## Release notes: code and data copied into the tree

| What is shipped | Where it came from | Licence text kept in |
| --- | --- | --- |
| Icons under `🧰️framework/🔨️modules/🖼️assets/🔣️icons/` | derived from https://github.com/lucide-icons/lucide (parts from Feather) | `lucide-licence.txt` (ISC and MIT) |
| `🔣️icons/🔣️shortcodes.json` | pinned snapshot of https://github.com/github/gemoji (taxonomy entry `external-emoji-shortcodes`) | `gemoji-licence.txt` (MIT, GitHub, Inc.) |

Both texts were read from the projects' own LICENSE files on 27 December.
