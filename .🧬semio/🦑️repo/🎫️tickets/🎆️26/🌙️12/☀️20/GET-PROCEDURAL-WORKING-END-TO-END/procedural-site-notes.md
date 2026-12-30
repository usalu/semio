# procedural.semio-tech.com static site

## Command
`repo run @semio-tech/semio-tech-play:procedural-site -- <folder>` (engines, assets, catalog, components first, then the site)
Direct, without building dependencies (the mode variable is required):
`SEMIO_BUILD_MODE=prototype repo ./🏢️semio-tech/🎡️play/🔨️modules/🌀️procedural-site/📜️script.ts site <folder>`

Judge a folder: `repo ./🏢️semio-tech/🎡️play/🔨️modules/🌀️procedural-site/📜️script.ts check <folder>`

## Parts
- `🏢️semio-tech/🎡️play/🔨️modules/🌀️procedural-site`: manifest + schema, start page, direct links `#/generation2d`, `#/generation3d`, checker, publish step (only replaces files its own `🔣️site.json` lists; `.git`, README stay).
- Reuses the play Vite build (`SEMIO_TECH_PLAY_SITE=procedural`), one origin, component cores as `.gz.bin`.
- `⚛️play-shell.tsx` extracted from play `🟦️.tsx`.

Browser check: `procedural-site-browser-check.md`.

## Not verified
Nothing was built or opened in a browser: Vite build, start page rendering, the extracted shell, gzip loading, total size.
The localhost rule of the checker may flag library strings in a real bundle; tune after the first build.

## Sizes (12-22 prototype cores, measured read-only)
| module | raw | code | data | gzip -9 |
|---|---|---|---|---|
| flow | 334.1 MB | 312 | 20 | 49.6 MB |
| procedural | 219.4 MB | 200 | 17 | 35.0 MB |
No name or debug sections (only `producers`, ~0): nothing to strip for the site.

A later release build: same `opt-level s` + thin LTO for components, so little by itself. Candidates, unmeasured: `opt-level z`, `lto = fat` with `codegen-units = 1`, `wasm-opt -Oz` on the cores, and finding what makes 200-300 MB of code (generic duplication; `share-generics` is already on).

## First load (from static reading of the loader)
2d: procedural + flow-extension-draw; 3d: procedural + flow-extension-brep + -math; plus the flow_core engine wasm. The flow component is in the boot plan but never compiled, so it is not preloaded. Declared in the manifest (`firstLoad`); every other extension loads when a node needs it and is then cached.
Files: cores are named after their bytes; `sw.js` keeps them and hashed Vite assets; the start page downloads with progress (en/de) and retry.

## Tests
2026-12-24, run 20261224T051600713Z-97894-n6gunb through one-local-run: procedural-site/🧪️tests 🟦️.ts 12 pass, ⚛️site.test.tsx 4 pass, 0 fail. Not covered: the build script, the page entry, the extracted shell, the Vite build.

## Building from an owned snapshot (2026-12-24)
`SEMIO_OWNED_SOURCE_SNAPSHOT=<copy> SEMIO_BUILD_MODE=prototype repo ./🏢️semio-tech/🎡️play/🔨️modules/🌀️procedural-site/📜️script.ts site <folder>`

| part | source |
|---|---|
| host TypeScript, renderer, workers bundled by Vite | copy (`ownedSourceVitePlugins`, now also in builds) |
| site files and play modules under `🏢️semio-tech` (not in the copy) | live |
| component modules incl. `🌉️bridge.js` | copy (built by the component build) |
| shard worker | copy (written by the site script over the live publication) |
| app channel | read from the copy, checked against its descriptor contract; checker compares every component descriptor |
| generated catalog | live; identical to the copy's on 2026-12-24 |
| surface, editor, node graph, flow browser wasm | live products cache, as the dev server does; no app channel in these crates |
| fonts, preview2 shims, canvas assets | live |

Engines from the copy are not covered: their producers read `SEMIO_RUN_SOURCE` only, live scripts refuse it, the output paths are shared with live builds, and the flow browser producer has no entry usable for a copy. Only known route for the three renderer engines: a harness like `GET-BIM-PLUGIN-WORKING-END-TO-END/snapshot-wasm-proof.ts`.

2026-12-24: owned-source plugin test 3 pass (incl. a real Vite build with a worker); procedural-site 14 + 4 pass, run 20261224T070519511Z-99611-z383be. 0 fail.

## Size, loading, failures (24 Dec, second site agent)
- Published: build by-products removed (`🍽️requests`), only referenced `🖼️assets` copied; `check` fails on a requested file that is absent and on a published by-product. Downloads per editor 293.0/313.3 MB -> 105.8/126.1 MB (trial components).
- Start page: editor shell deferred (`🐢️deferred`), UI elements imported by module: 7.3 MB entry chunk -> 1.7 MB; page 2.1 MB raw, ~0.42 MB gzip in 12 requests.
- Worker answers `HEAD` from the cache (the host probes descriptors; offline editors crashed). Offline start, resume and redeploy checked with `site-sw.mjs`; registration works in Chromium, the Browser pane failure is the pane.
- Faults: `trial-findings.md`. Patch check: `bun shell-release-test.ts`.
