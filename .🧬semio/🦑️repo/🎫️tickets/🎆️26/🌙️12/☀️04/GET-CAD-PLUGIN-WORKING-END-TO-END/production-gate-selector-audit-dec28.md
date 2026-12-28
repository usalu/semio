# Production candidate gate selector audit

Audited the script names registered in `production/qualify-candidate.mjs` for Search-as-Action selectors, stale Building docking assumptions, and disabled-row handling. No browser or build was run.

## Findings and changes

- `production/reimport-run.mjs` now invokes `s.interaction("Import CAD File")` for native file selection. STEP export now invokes `s.interaction("Export STEP (exact solids)")`. Search-based format exports remain on their authored command-search route.
- `production/import-cancel-accepted-run.mjs` now invokes `s.interaction("Import CAD File")` before each trusted native picker operation.
- `production/full-copy-edge-run.mjs` now invokes `s.interaction("Import CAD File")` before the native picker.
- Syntax-only Node checks passed for all three changed drivers.

The drivers previously opened Search, filled `Import`, and expected an `Import CAD File` button under Shape. This was the stale Search-to-button path. Their shared `s.interaction` helper in `production/checks-lib.mjs:77-90` opens the Actions pane and clicks the exact titled row. Root's Building gate already proved this path through three imports; no new browser run was started here.

## Other listed gates

- `production/cad-tool-starts-run.mjs:16-27,34-40` timestamps trusted clicks on `[data-slot=window-action-pane] [role=treeitem]`, then waits for the prompt. `production/checks-lib.mjs` selects exact tool titles in the Actions tree. This is the actual path behind the 340–642 ms timing, not WindowSearch.
- `cad-responsive-browser-dec26.mjs:134-151` exercises Search only as a touch-target open/close control and selects Line from the Actions pane.
- `cad-materials-planes-browser-dec26.mjs:404-413` uses `test.search("pl")` to explicitly exercise command Search starting Plane from Three Points. That is an intentional Search workflow.
- `cad-workspaces-browser-dec26.mjs:16-20,72-87` uses the Building dock tab. The `cad-play-building` ID remains the authored `WINDOW_KIND_ID` at `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🏢️building/🦀️.rs:23`, so no stale-ID evidence was found.
- `production/actions-run.mjs:58-60,67,99,116` detects and reports disabled entries and deliberately skips them; no disabled action is counted as executed.

## Latency note correction

The earlier latency trace's WindowSearch observations were not the measured path. The probe in `production/cad-tool-starts-run.mjs` timestamps trusted clicks only inside `[data-slot=window-action-pane] [role=treeitem]`, and the shared helper selects through that Actions tree. The WindowSearch observations in `cad-action-prompt-latency-dec28.md` are contextual only and must not be used to explain the measured 340–642 ms interval. CAD action dispatch and the zero-delay preview hop remain on the measured path.
