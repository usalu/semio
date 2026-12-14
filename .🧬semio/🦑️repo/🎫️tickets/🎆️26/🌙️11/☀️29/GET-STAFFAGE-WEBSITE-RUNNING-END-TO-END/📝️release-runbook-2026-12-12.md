# Staffage website release runbook (2026-12-12)

Research only: no build, no git write, no change to the deploy repo or the catalog. Paths are relative to the semio root `/Users/ueli/Documents/semio` unless absolute. Site = `🎓️teaching/🏛️architecture/🧍️staffage/🌐️site`. Dist = `<site>/📦️packages/🟦️typescript/dist/release`. Deploy repo = `/Users/ueli/Documents/staffage.semio-tech.com` (branch `⛳wip`).

Status today: the release build cannot run on this host. `📝️sonnet-release-path.md` (2026-12-12) says the local tree is half applied (origin retired, 146650 queued files), the repo graph service does not start, and the build was not run. The dist on disk is stale (see 2).

## 1. Build

- Verified run (2026-12-10, `🚀️deploy-2026-12-10.md`): exit 0, 382 asset modules, 553 s.
  ```
  cd /Users/ueli/Documents/semio
  SEMIO_BUILD_MODE=release SEMIO_VITE_CACHE_DIRECTORY=$PWD/.cache/b/p/m/vite/staffage-site \
    repo capacity run --memory=2400 -- <bun> <T>/build-traced.mjs release
  ```
  `<bun>` = `~/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun` (exists). `<T>` = the ticket folder. The note does not record the cwd, and `build-traced.mjs` imports `vite`, which must resolve from `<T>` (not verified).
- Readiness form (`📝️release-readiness.md` 2026-12-10, dist built 18:52, 17 min 39 s): from the site folder, `SEMIO_BUILD_MODE=release repo capacity run --memory=6000 -- <bun> --smol node_modules/vite/bin/vite.js build --config 🏗️builder/🌐️vite/🟦️.ts --mode release`. Output goes to `<site>/📦️packages/🟦️typescript/dist/release` (`outDir` = `dist/<mode>`, `builder/🌐️vite/🟦️.ts`).
- Repo form (not run, blocked 12-12): `repo capacity run --memory=2400 --language=en -- repo run @teaching/staffage-site:build --configuration=release --language=en`. Its `project.json` dependsOn `@semio-tech/assets:build`, `@semio-tech/ui-styling-tokens:generate`, `@teaching/staffage-dwg-rs:wasm`.
- Prerequisites: `SEMIO_VITE_CACHE_DIRECTORY` inside `.cache/b/p/m` (`viteCacheDirectory` rejects other paths); package `node_modules` symlink present; release throws on any catalog finding; the repo tree must be consistent (see status above).
- Memory (2026-12-13, payloads swapped after writing, `🎫️…/SINGLE-FAMILY-HOUSES-STAFFAGE-CATEGORY/reports/release-build-memory.md`): peak footprint 1.75 GB (1752 MB), max RSS 3.61 GB, 880 s wall; the transform phase is the peak (1.67 GB), writing and swapping stay near 1.0 GB. Request `--memory=2400` (peak plus 35 %). The older figures (4800 or 6000 MB, peak footprint 4.48 to 4.69 GB, 17 to 22 minutes) belong to the build that swapped the payloads into the bundle before writing and no longer apply. `SEMIO_VITE_CACHE_DIRECTORY` must be absolute (a relative one is rejected once the runner changes into the site folder). 3400 MB was once refused: "Strict inherited partition admission required" (12-10); 6000 MB was refused on 12-11 with `memoryUnreachable` (8.6 GB held by other apps on a 16 GB host). An interrupted build leaves `.staffage-unfinished` and chunks with `STAFFAGE_DEFERRED:` markers in the output folder; `check-release-artifact.mjs` rejects such a folder.

## 2. Verify the artifact

- The checker exists: `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️10/SINGLE-FAMILY-HOUSES-STAFFAGE-CATEGORY/release/check-release-artifact.mjs` (4166 B, 2026-12-10). Also `release/validate-catalog.ts`.
- Usage: `node <that path> [dist dir] [--require-current]`. Read-only. Its checks: CNAME is `staffage.semio-tech.com`; `.nojekyll` exists; `404.html` equals `index.html`; every inline script and style is hashed in the CSP; the recovery script precedes `#staffage-entry`; every link, script, CSS url and manifest icon exists; the DWG wasm validates; each asset module has a `sha256` revision, empty `issues` and a `header`, with no duplicate revision; the module count equals the manifest entry count; with `--require-current`, every catalog `🔣️.json` source hashes to a module revision.
- Result today (Node v24.15.0):
  - Static checks pass. Output: "390 valid catalog modules and 0 style renditions verified".
  - The "0 renditions" is a checker bug. It matches only `^🔣️\.json-.+\.js$`, but rendition chunks are named `🔣️-<hash>.js`. 1916 of them contain `semio.staffage-style/v1`, so renditions are not verified. Fix the regex before relying on the count.
  - `--require-current` fails with 28 drifted entries: 10 humans, 12 vegetation, `sectional-garage-door`, and 5 houses (`slope-cantilever-house`, `twin-cantilever-house`, `street-court-house`, `garden-veranda-house`, `courtyard-pool-house`). The dist is stale. Rebuild before any copy.
- Dist versus deploy copy: `diff -rq` differs in `404.html`, in the entry chunk (`🌐️-l5_BySET.js` in dist, `🌐️-BUPbZPGX.js` in deploy) and in rendition chunks.

## 3. Copy to the deploy repo (2026-12-10 steps)

1. Run the checker, then `rsync -a --delete --exclude .git --exclude .DS_Store <dist>/ /Users/ueli/Documents/staffage.semio-tech.com/`.
2. Confirm with `diff -rq <dist> <deploy> -x .git -x .DS_Store` (identical).
3. Review `git status` (2026-12-10: 2309 new, 162 deleted, 3 modified), then commit and push on `⛳wip`. The owner does this; the agent does not.

- Survives: `.git` and `.DS_Store` (rsync excludes them, including from deletion). `CNAME` and `.nojekyll` come from the dist, so the dist must contain them (the checker asserts both). Neither the deploy repo nor the dist contains a `README`. If one is added to the repo root, add `--exclude README.md`, or `--delete` removes it.
- Stale hashed chunks: `rsync --delete` removes deployed files absent from the dist (the 162 deletions on 12-10). Nothing else prunes them.

## 4. Size limits (measured on the current dist, 2375 files)

- Total 682,586,506 B (650.97 MiB; `du` 655.7 MiB). Under the Pages 1 GB site limit. Measured only, not re-checked online.
- Largest file 4,155,235 B (`🔣️.json-D1PG5cuU.js`, about 4 MiB). No file over 50 MB or 100 MB. The WASM is 1,821,824 B.
- Deploy repo `.git` is already 250 MB (du). Each release adds blobs to history.

## 5. Local smoke test (static server, browser)

- Server: `bun <serve.mjs> <dist> 6073`, with `serve.mjs` at `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️17/STAFFAGE-WEBSITE-CDN-REDEPLOY-READINESS/serve.mjs`. The `.claude/launch.json` configuration `staffage-site-release` runs it on `http://127.0.0.1:6073/`. Unknown paths get the real `404.html`. Base path `/`.
- Routes (hash, per `🔨️modules/🗺️routing`): `#/` overview; `#/houses` category; `#/houses/<asset>` detail; `#/all`; `#/compare?p=…`; `#/collections`; `#/playground`. Query: `st=<style>` (realistic, goofy, aquarell, manga, futuristic, retro), `vp=model` (3D), `view=thermal`.
- Click list from 2026-11-29 (`🌐️site-e2e.md`, not re-run here): overview; a detail page; `?vp=model`; `?view=thermal`; compare; collections; playground; the SVG export (45 668 B blob); German switch (`lang="de"`); mobile 375×812 (no overflow). Add for houses: `#/houses`, each house, each style the manifest row lists, 3D, exports.
- Existing tests: `🌐️site/🧪️tests/` (vitest, run via `repo ./📜️script.ts test`): `catalog-release`, `host-document`, `stale-chunk` (recovery, jsdom), `model-split`, `flow-worker`, `deferred-payload`, `watch`, `label-fit` and `idle-overview` (Playwright, Chromium not installed on this Mac). React suite under `🎯️targets/⚛️react/🧪️tests`: 394 passed, 1 skipped (12-10). These test source, not the dist. The dist smoke is manual.

## 6. Registering the house renditions

- Rendition file: `🗂️catalog/🏠️houses/<asset-id>/🎭️styles/<style>/🔣️.json` (`version: semio.staffage-style/v1`). Checked by `validateRendition` in `🔨️modules/🗂️catalog/🩺️check`.
- Style registry: `🗂️catalog/🎭️styles/<style>/🔣️.json` exists for all six styles. No change needed.
- Manifest row: `🗂️catalog/🔣️.json`, entry `styles` array. The UI offers a style only when its row lists it (`loadRenditions` filters `entry.styles`; the viewer defaults to `["realistic"]`). `manifestStylesIssues` requires the row to equal realistic plus the on-disk rendition styles. The release build does not run it.
- Bundling: the React glob `../../../../🗂️catalog/*/*/🎭️styles/*/🔣️.json` (`📚️catalog/🟦️.ts:39`) includes disk renditions automatically. Presence alone does not show them on the site.
- Scale: a rendition is offered only where its `validRange` covers the scale, and for axonometric/3D only where it has volumes at that scale (`🎭️styles/🟦️.ts`).
- Current state (live tree, counted during this run): 23 house rendition files on disk against 40 slots (8 houses × 5 non-realistic styles). 17 slots are missing: manga 8, retro 6, aquarell 3. Rows list only 3 of the 23 (slope: goofy, futuristic; courtyard: goofy). The other 20 on-disk files are not offered. "40 new" is therefore not the missing count; confirm the intent.
- Realistic-only assumptions: no house-specific style code found. The `styles: ["realistic"]` defaults are generic: `entryOf` in `🎯️targets/⚛️react/🔨️modules/📚️catalog/🟦️.ts:200` (for assets absent from the manifest), the viewer's `?? ["realistic"]` fallback, and `buildManifestEntry`-style defaults. The house rules (`🏠️house/🟦️.ts`) cover the building block, not styles. Not exhaustively checked.

## Open

- Fix the checker's rendition regex and rerun `--require-current` after a fresh build.
- Confirm the 40-renditions intent and update the `styles` rows.
- Repo lock: the origin retirement on g1-m03 (`sonnet-release-path.md`) must be resolved, or the build runs on another machine.
