# Staffage end to end, lane sonnet-final (2026-12-13)

Live tree, no catalog asset written. Deploy repo untouched. Scratch deleted.

## 1. Whole-catalog check CLI

| Check | Result |
|---|---|
| Whole catalog, no `--asset`, 3000 MB | Admitted by the gate. `✓ manifest` (manifest, styles, renditions, folders: clean). Assets are checked one after the other in one process: 3 assets (barista, basketball-player, beach-volleyball-player) took 12 min, all `✓`. At that rate (human clips are the slowest) the 390 assets need many hours, so the run was stopped. |
| Per asset (`--asset <id> --quiet`, 1500 MB, 2 to 3 parallel) | Houses are the heaviest: 6 to 12 min each. Clean `✓`: garden-veranda-house, corner-football-house, courtyard-pool-house, hillside-badminton-house, slope-cantilever-house (5 of 390). stacked-box-house and street-court-house were still waiting in the capacity queue after 22 min (other lanes held the memory) and were cancelled. |
| `✗` list | none found; 385 assets were NOT checked with the CLI (not run, not failed). hawthorn, rowan, common-ash, stone-pine, stacked-box-house: not covered. |
| Indirect evidence | The release build gate (throws on any catalog finding) passed, and the artifact checker verified 390 modules with empty `issues`. That is the validate stage only, not the balance/scale sampling. |

Owner of the remainder: whoever has CPU time; suggest `--category` runs overnight (about 3 parallel, 1500 MB each) or a faster `--samples` profile in CI. No Fable modelling action is implied by this lane.

## 2. Release build

| Check | Result |
|---|---|
| First attempt | FAILED to load the site Vite config: `uiMinifyBuildPlugin` and `uiNoBrowserExternalBuildPlugin` not exported by `ui-react/build-tooling`. Cause: lost work. The public surface lacked both; the implementation file lacked `uiNoBrowserExternalBuildPlugin`. |
| Fix (code defect, claimed and released) | Restored `uiNoBrowserExternalBuildPlugin` (fails the build at `buildEnd` listing `  <module> imported by <file>`, only for ids Vite resolves to `__vite-browser-external`), added `OwnedBuildResolver` and `buildEnd` to the owned plugin type, exported both plugins from the public entry. The test `🌐️site/🧪️tests/🚫️browser-externalized` could not run (fleet prerequisite `@semio-tech/assets:build` refused: strict partition admission); the real release build ran with the guard and passed. Please run that test once the fleet is healthy. |
| Build | `bun --smol vite build --mode release` with 2400 MB: exit 0, `built in 18m 45s`, waited about 50 min for admission. |
| `check-release-artifact.mjs --require-current` right after the build | pass: static shell, links, CSP, DWG wasm, 390 modules, 1950 style renditions, 0 drift. |
| Same checker 30 min later | FAIL, drift `dancer`, `traveller-with-rolling-suitcase`, then also `olive-tree`: those catalog files were edited after the build (modelling lanes still writing; mtime 22:57 to 22:58, build ended 22:57). Not a build defect. A last rebuild is needed after the modelling lanes stop. Owner: coordinator/code (rebuild), Fable modelling (stop edits). |
| Build warnings | `referenced in ... didn't resolve at build time` for the cursor SVGs (`/🖼️assets/👆️cursor/...`, runtime paths); they load with 200 at run time. |

## 3. Browser smoke on the built dist (port 6073, built-in browser)

| Area | Result |
|---|---|
| Overview | loads; categories without images show the deliberate `Load this category` button (idle loading); no errors |
| 10 categories + `#/all` | all draw (humans, animals, vegetation, furniture, appliances, objects, vehicles, machinery, components, houses); pictures looked at (humans, vegetation, houses, vehicles); no console error, no rejection |
| Detail page per category | labrador-dog, hawthorn, park-bench, laptop, street-lamp, city-car, excavator, cantilever-balcony, walking-commuter, stacked-box-house: correct page titles (asset, category), drawing shown (cantilever-balcony and houses viewed) |
| 3D `vp=model` (garden-veranda-house) | draws (wireframe house on terrain, viewed) |
| Thermal `view=thermal` | house: coloured surface temperatures with legend (viewed); person in manga: shows the note that measured views use the realistic model, plus progress with Cancel |
| Compare `#/compare?p=...` | loads, two panels, thermal and drawing; the second id in `p=a,b` was ignored (both panels walking-commuter): check the URL grammar, possibly my parameter format |
| Collections, playground | load; playground lists the 390 assets; collection cards fill slowly |
| Styles on a house (street-court-house) | goofy, aquarell, manga, futuristic, retro each change the drawing (palette differs: blue futuristic, brown retro) |
| Styles on a person (walking-commuter) | all 5 look distinct (viewed) |
| German | complete on the house page (title, controls, drawing labels, document title) |
| Mobile 375x812 | overview, house, person, vegetation: no sideways scroll (scrollWidth 375) |
| Exports (street-court-house, retro) | SVG 33 400 B `<?xml`; PDF 25 975 B `%PDF-1.7`; DXF 25 004 B `999`; DWG 13 708 B `AC1024`; GLB 1.67 MB `glTF` v2; FBX 139 kB `Kaydara FBX Binary`; Model JSON 601 kB `{"version":"semi...`; 3D ZIP 15.2 MB `PK`; PNG ZIP 42.5 MB `PK`; MP4 95 kB `ftypisom`; WebM 203 kB EBML `webm` |
| Console | no error from the site (only my own probe script errors) |
| Network | 250 resource entries of the session, 0 with status 400 or higher |

Limits: files were checked by signature and size, not opened in other programs; the browser pane is small and the host was loaded (category pages took 10 to 90 s to draw); not every asset, view, scale and style was opened. The 48 house combinations were covered by the earlier trial check.

## Findings and owners

| Finding | Owner |
|---|---|
| Lost `uiNoBrowserExternalBuildPlugin` and public exports (fixed here, see 2) | code (done); run `🚫️browser-externalized` test when fleet works |
| Fleet: `test-file` prerequisite refused "Strict inherited partition admission required"; `repo` log "promotion of the live tree failed (requireNxAuthorizerEntrySitesDeclaredV1 not found in 🔏️authorizers/🟦️.ts)" | code (repo lane) |
| Whole-catalog check too slow to finish (hours) and capacity queue starved by other lanes | code / coordinator |
| Dist drifts again (dancer, traveller-with-rolling-suitcase, olive-tree) | rebuild after modelling stops |
| Category pages draw only after 10 to 90 s on a loaded host; cards of the previous view still hold the draw queue when navigating away (vegetation stayed blank for about 30 s after leaving `#/all`) | code (queue cancellation on unmount), low priority |

## Files changed

- `🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🛠️build-tooling/🟦️.ts`
- `🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/📦️packages/🟦️typescript/🛠️build-tooling/🟦️.ts`
- this report
