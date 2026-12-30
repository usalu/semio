# 🎛️ Report `ui-2`: the open points of the React target

`M` = `🎓️teaching/🏛️architecture/🧍️staffage/🎯️targets/⚛️react/🔨️modules`, `X` = `M/../🧪️tests`

## Done

1. **Overview follows the conditions.** Desktop, tablet and phone have "Season and place" (closed). Friezes draw seasoned plants and leave out the summer ink of plants; the phone's vegetation tile becomes live (`M/🏠️overview/🌳️seasonal/`, loaded lazily). Without conditions the stills stay and the engine is not loaded (tested).
2. **`<staffage-figure>`** solves its thermal view in the season's air; `environment` and air attributes still win. `airOf` is now one function in the engine, shared with `useSeasonEnvironment`.
3. **Gaps found by the new cases and closed:** playground files (section, plan, 3D) had no season in name or title; export while a plant was still on its way named the new day over the old geometry (now disabled until it arrives); PDF info, PNG-sequence `metadata.json` and GLB/model title did not name the season; comparison panes did not name the stage.
4. **Keyboard and screen reader:** maps are `application` with a spoken key help (EN/DE); Tab was trapped in the large map (disabled zoom-out button in the cycle); the second half of a stage that wraps the year was a duplicate tab stop.
5. Other fixes: `Place` type in the season CLI; `rig.kind` in `🧪️tests/🍂️season` (another worker rewrote the file twice meanwhile); vite types on the engine; import depth in `M/🧩️element` (another worker's house code, broke `tsc`); stale phone media-query stub in `X/🚀️mount-archive` (the "manifest called once" failure of report-ui: the design system's mobile query changed).

New cases: `X/🍂️season-exports`, `X/🍂️season-pages`; extended: `X/🌍️conditions`, `X/🧩️custom-element`; fixture entry `arrival` in `🧫️fixtures/🌍️conditions`.

## Ran (native node, one process at a time; the warden stopped most runs, each repeated)

| What | Result |
|---|---|
| `tsc` React package (last run, after all edits) | 0 errors |
| `tsc` library | 11 errors, none from this work: 10 in `🗂️catalog/🩺️check/⚖️moment/🎹️keyer`, 1 in `🧪️tests/🧊️model-catalog` |
| season-exports 7/7, season-pages 6/6, conditions 16/16, custom-element 4/4 | pass |
| mount-archive 5/5, downloads 10/10, model-downloads 27/27, model-view 35/35 | pass |
| playground-tabs: all 31, only in `-t` groups (the whole file never survived) | pass |
| playground-compose 13, playground-drag 11, compare-state 8, address-roundtrip 29, air-controls 16, search-filter-sort 16, language-selection 10 | pass |
| multi-tab-events 6, style-model 16, drawing-pool 9, drawing-transport 4, catalog-payload 8, favorites-persistence 7 | pass |
| overview-layout 6, preview-liveness 7, level-warming 3, viewpoints 36, viewpoint-pages 13 | pass |
| grid-scroll | **14 pass, 5 or 2 fail**, see below |

The cases in the last four rows except playground and compare ran before the last edits to exports, `useSeasonedAssets` and the compare pane; those edits do not touch what they cover.

## Open

- `X/🗂️grid-scroll`: its viewport stub reads a comma query as "and", so its two phone cases (390×800, 320×640) get the desktop layout and fail. Reading it as "or" fixes them and fails five others that expect the desktop strip at 400 px height, which the design system now calls mobile (`max-height: 499px`). A product decision, not from this work; the file is unchanged.
- `X/🧊️model-viewer-page`, `🚀️direct-fallback`, `⚙️settings-focus` carry the same stale `(max-width: 767px)` stub; not run.

## Did not run

- `X/📱️responsive-pages` (and `📱️responsive-navigation`): a feature file only, no test to run.
- Library tests: the PDF writer (its Subject now names the pose or clip), `🧪️tests/🍂️season`, the season CLI.
- No browser look: the overview panel's height on desktop, the phone tile, the map help.
