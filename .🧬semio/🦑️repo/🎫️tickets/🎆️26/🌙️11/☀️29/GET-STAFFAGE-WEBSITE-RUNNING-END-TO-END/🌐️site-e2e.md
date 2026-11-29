# 🌐️ Staffage Website End to End on the Final Code (2026-11-29, macOS arm64)

Predecessor without a ticket record, referenced and left in place: `☀️05/GET-STAFFAGE-WEBSITE-RUNNING-END-TO-END` (`📝️research.md`, `🌐️verification-2026-11-29.md`). Earlier evidence: `☀️22/GET-STAFFAGE-RUNNING-END-TO-END-AND-FINISH-ALL-STAFFAGE-TICKETS/linux-s1-site.md` and `browser-check.md`.

Every command ran through `repo capacity run --memory=<MB>` (at most two at a time) with the pinned bun, via `run.sh` in this folder. `repo run @teaching/staffage-*` was not used: it reads the whole project graph first (open point of the Linux note).

## Result

| | Check | Result |
| --- | --- | --- |
| a | Typecheck, site (`tsconfig.json`, includes the React target through its paths) and React target (`tsconfig.json`) | React exit 0. Site first red with 2 errors in a repo file (`🧰️framework/…/🧵️lane/🏊️pool/🧩️image/🟦️.ts`, `shard.key` is `string \| null`); fixed, then exit 0 |
| b | Full React suite (default level) | 45 files, 394 passed, 1 skipped (the long-level whole-archive case), exit 0, 105 s |
| b+ | The skipped case at `SEMIO_TEST_LEVEL=long` (`catalog-loading`) | 17 of 17 passed, 664 s of a 900 s budget, exit 0 |
| c | Site test target (default level) | 6 files passed, 2 skipped; 21 passed, 11 skipped, exit 0. Long level: `flow-worker` and `model-split` pass; `idle-overview` and `label-fit` cannot start because Playwright's Chromium is not installed on this Mac (not downloaded; the idle memory was measured in the built-in browser instead) |
| d | Release build (`SEMIO_BUILD_MODE=release`, Vite config of the site) | exit 0, 375 asset modules, 0 catalog findings (a release rejects any module with findings), 720 s first run, 718 s after the manifest fix, in `🌐️site/📦️packages/🟦️typescript/dist/release` |
| e | Browser smoke of the release build, launch configuration `staffage-site-release` (port 6073) | all pages below load; no console message, every request 200 |

## (e) Smoke in the built-in browser

| Step | Seen |
| --- | --- |
| Overview `#/` (1440 × 900) | 375 authored · 0 planned in nine categories, 23 collections; categories below the fold show "Load this category" until the reader gets near |
| Detail `#/humans/barista` | side elevation 1:100, 1.73 m, clip `latte-art-pour` playing |
| 3D `?vp=model` | dark line model drawn within 10 s |
| Thermal `?view=thermal` | thermal elevation with legend and air flow options |
| Compare `#/compare?p=barista~dark-line&p=barista~thermal` | two panes, line and thermal, one clock |
| Collections, Playground | both open, 23 curated collections, playground asset list filled |
| Export | the SVG button produced a 45 668 B `image/svg+xml` blob named `barista_latte-art-pour-t0p80_elevation_dark-line_1-100.svg` (the page's download hook was intercepted, no file was saved) |
| German | `lang="de"`, title and all controls German, kept after navigation |
| Mobile 375 × 812 | German overview list of the nine categories, collections, compare, playground; `scrollWidth` 375 (no horizontal overflow) |
| `#/humans/running-child` after the manifest fix | loads, German text, no console message |

Console: no messages in any step. Network: about 450 requests listed, all 200 OK (module chunks, fonts, `staffage_dwg-*.wasm`, workers).

## Idle overview renderer memory (the open point)

Measured as the resident size of the browser tab's renderer process (`ps`), fresh tab, 1440 × 900, overview left alone:

| Time | 15 s | 30 s | 60 s | 90 s | 120 s | 150 s | 180 s |
| --- | --- | --- | --- | --- | --- | --- | --- |
| first tab | 528 MB | 542 MB | 611 MB | 701 MB | 694 MB | | |
| second tab | 504 MB | 610 MB | 590 MB | 650 MB | 666 MB | 743 MB | 717 MB |

Plateau about 700 MB; JS heap 70 MB, 46 561 DOM nodes, 464 SVGs, 0 canvases. Linux note: 2 to 3 GB. The cure (bounded live previews and page count from the Linux lane A to D repairs) holds; nothing more to cure. After walking through 3D, thermal, compare and playground in one tab the renderer held 1.5 GB, which is the 3D stage and not the idle overview.

## Reds and cures

1. **Site typecheck: `string | null`** in the lane image pool of the repo build (`reclaimLeakedLaneImagesV1` guard): a shard without lane key is now left alone (`shard.key===null` returns `undefined`). File: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/🧩️image/🟦️.ts`.
2. **Manifest disagreed with an asset** (real finding): `🗂️catalog/🔣️.json`, entry `running-child` listed 6 poses, the asset has 7 non-key poses (`toe-off` was added with the flight phases). The whole-archive test reported `manifest-mismatch` on `entries[4].poses`; the app would have shown the same manifest issue once all categories loaded. The entry now lists the exact 7; all 375 entries compared against their assets, no other pose mismatch. The release build does not run `validateManifest`, which is why it passed (not changed).
3. **`catalog-loading` whole-archive case timed out at 300 s** (also in the Linux note). Cause: 375 `validateAsset` runs take about 11 minutes here (0.45 to 4.5 s each, run on 3 threads), more than the quick budget. The test is now `atTestLevel(it, "long")` with `testLevelBudgetMs("long")` like the other whole-archive tests; the assertion is untouched. The build runs the same per-asset check on every release.
4. Five reds in the first full React run (3 in `grid-scroll`, 1 in `model-viewer-page`, 1 `catalog-loading`) came from machine load next to the build; `grid-scroll` and `model-viewer-page` passed alone and in the clean full run.

## Left open

- `repo run @teaching/staffage-site:*` still reads the whole project graph first (not measured again; the native runners were used).
- Release build takes 12 minutes because of the 375 per-asset checks.
- Playwright Chromium missing on this Mac, so `idle-overview` and `label-fit` (long) were not run here.

## Files

- `🗂️catalog/🔣️.json`, `🎯️targets/⚛️react/🧪️tests/📚️catalog-loading/🟦️.tsx` (under `🎓️teaching/🏛️architecture/🧍️staffage/`)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/🧩️image/🟦️.ts`
- `.claude/launch.json` (configuration `staffage-site-release`)
- this folder: `run.sh`, `build-traced.mjs`, `profile-check.ts`, `🌐️site-e2e.md`
