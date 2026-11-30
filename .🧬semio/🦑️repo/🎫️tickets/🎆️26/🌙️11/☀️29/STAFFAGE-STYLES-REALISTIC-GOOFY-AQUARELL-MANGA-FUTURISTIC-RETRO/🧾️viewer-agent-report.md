# 🧾️ Viewer agent report: styles in the React viewer and site

Project root `S` = `🎓️teaching/🏛️architecture/🧍️staffage`, React target `R` = `S/🎯️targets/⚛️react`.

## What was built

| Area | File | Change |
|---|---|---|
| Lazy loading | `R/🔨️modules/📚️catalog/🟦️.ts` | `import.meta.glob` for `🗂️catalog/🎭️styles/*/🔣️.json` (registry) and `🗂️catalog/*/*/🎭️styles/*/🔣️.json` (renditions) as plain JSON chunks (no `?staffage-asset`: the deflate/findings pipeline is shaped for `{ asset }` envelopes and would mis-parse style files; the asset glob now excludes the registry folder). `CatalogSource.styles` / `.rendition` (optional), `CatalogStore.loadStyles`, `loadRenditions(entry, { signal, progress })`, snapshot fields `styles` and `renditions`, hook `useStyleLoading` with progress and cancel/retry. |
| Style logic | `R/🔨️modules/🎭️styles/🟦️.ts` | `styleUnavailable` (reasons `analytic`, `none`, `failed`, `range`), `drawnStyle` (realistic until a rendition is loaded), `styleReason`, `stylingOf` (registry entry + loaded rendition = `Styling` for the evaluation). |
| Address | `R/🔨️modules/🗺️routing/🟦️.ts` | `ViewerState.style` (initial value `realistic`, explicit), `st=<id>`, compare pane token `asset~view~selection~viewpoint~air~style`, address problems for unknown style and style with a measured view. |
| Search | `R/🔨️modules/🔎️search/🟦️.ts` | `Filters.styles`, parameter `sty=`, match = asset lists every checked style. |
| Viewer | `R/🔨️modules/🎛️viewer/🟦️.tsx` | "Style"/"Stil" `Segmented` after the representation control, six styles, disabled options carry `aria-disabled` + `aria-description` reason; measured views disable all but realistic with a visible note; progress/cancel while renditions load; 3D model notes it stays realistic; `useStyles` hook shared with detail and compare. |
| Compare | `R/🔨️modules/⚖️compare/🟦️.tsx`, `🧮️panes/🟦️.ts` | per pane style select (disabled options with reason), pane style in the address. |
| Cards and filter | `R/🔨️modules/🗃️browse/🟦️.tsx` | `StyleChips` (non-realistic styles of the manifest row) in the card footer and phone list, style filter group. |
| Downloads | `R/🔨️modules/📤️downloads/🟦️.ts`, `🔬️detail/🟦️.tsx` | request carries the drawn style; file names `<asset>_<what>_<viewpoint>_<view>_<style>_1-<denominator>.<ext>`; style in SVG metadata and the PNG/ZIP comment. |
| Plumbing | figure, stage, sheet, viewpoints, previews, placed, element | `style` prop/option (realistic where a surface has no style choice). |
| i18n | `R/🔨️modules/🌐️i18n/🔠️english/🎭️style.ts`, `🔡️german/🎭️style.ts` | all style texts, key for key. |
| Chrome | `R/🔨️modules/🪟️chrome/🟦️.tsx` | `SelectField` options may be `disabled`. |

## Tests

`R/🧪️tests/🎭️style-select/` (`🟦️.tsx`, `🥒️.feature`): `st=` and compare-pane round trip, `sty=` round trip and matching, disabled reasons (range, none, analytic, failed, loading), viewer control with an injected style source (in range, out of range, measured view, German), i18n completeness en/de. Existing tests were updated for the explicit `style` (manifests list `styles`, requests carry `style`, new file names).

## Pipeline plumbing (small, in `R/🔨️modules/🧮️pipeline/🟦️.ts`)

`DepictionRequest.style` (required) and `styling?: Styling`; `evaluateState(asset, query, selector?, styling?)` keys its memo on the style id and keeps `state.styled` when a depiction re-evaluates; `figureFrame` evaluates with `request.styling`. Figure, stage, three-view sheet, viewpoints `sheetOf`, downloads, detail export request and compare panes pass `styling` (produced by `useStyles` / `stylingOf` from the loaded registry and rendition). A style whose rendition is not loaded, not offered for the scale or with a measured view draws realistic.

## Results

- `repo typecheck` over all react modules and tests: no error in touched files. Two errors remain that are not mine: `🔨️modules/🗂️catalog/🎭️styles/🟦️.ts:138` (Shape vs RenditionShape, schema agent) and `🧪️tests/🧰️support/🧊️.ts:7` (missing `gltf-validator` types).
- `repo test-file` `🧪️tests/🎭️style-select/🟦️.tsx`: 17 passed, including an end-to-end test that loads the real registry and the real `standing-adult` goofy rendition through the bundled glob loaders and draws a goofy scene that differs from the realistic one.
- 20 existing react test files (address, downloads, compare, viewpoints, viewer pages, custom element, figure, clock, flow, search, catalog loading, detail, playground, air and model controls) pass; `🗂️grid-scroll` and `🧊️model-downloads` pass at `SEMIO_TEST_LEVEL=long` (they exceed the 15 s quick budget on a busy host, independent of this change).
- Site: `staffage-site-native` (port 6072) served the app; the Style control renders with six options, a measured view disables all but realistic with the reason, an unknown or measured-view link reports in words, the style filter `sty=` narrows the grid, no console errors. The run target `repo run @teaching/staffage-site:dev` waited for host capacity and was not used.

## Open points

- The manifest `🗂️catalog/🔣️.json` lists only `["realistic"]` for every entry at the time of writing (schema agent), so no non-realistic style is offered in the running site yet; the moment `styles` lists the renditions the control enables them (the loader and drawing are proven by the end-to-end test).
- Renditions are loaded as plain JSON chunks without the findings pipeline; semantic validation (`validateRendition`) runs in the catalog validator, not in the browser.
- Styles with 3D (`volumes`) stay a follow-up: the 3D stage keeps showing the realistic model and says so.
