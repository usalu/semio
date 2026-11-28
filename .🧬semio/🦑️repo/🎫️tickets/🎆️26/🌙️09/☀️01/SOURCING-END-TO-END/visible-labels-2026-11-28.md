# Visible labels, 2026-11-28

## Result
- `JOURNEY=surfaces ... journey-surfaces.ts en`: 40 of 40 PASS (`🗑️generated/vl-surfaces-en-final.log`).
- `... de`: 40 of 40 PASS (`🗑️generated/vl-surfaces-de-final2.log`). The first de run (`vl-surfaces-de-final.log`) stopped after 24 passes because the headless Chromium died (infrastructure), then it was rerun in full.

## Product changes
1. Active mode label. `activeModeChip` in `📺️renderer/.../🛠️ShellHelpers/🏷️labels/🟦️.tsx`; the navbar chip `data-slot="surface-mode-chip"` (icon, text, `aria-label` "Active mode: X" / "Aktiver Modus: X", `data-mode`) in `🏛️ShellHost/📋️panel-hosting/🔶️brand/🟦️.tsx`. Generic for every app that declares exactly one mode (a mode switcher keeps the job for several). Viewer shows View/Ansicht with the eye icon, editor Curation/Kuratierung with folder-open.
2. Action descriptions. `actionDescriptionText` (labels) feeds the palette row `description` (`🔸️search-items`) and the Actions rail rows (`actionRowLabel` in `🪟️window-panes`: title and aria-description). Palette rows keep the accessible name exactly the label: `🔎️ShellSearch/🟦️.tsx` sets `aria-label` = label, `aria-description` = description and hides the visible description from the accessibility tree. `ButtonView` sets `title` from the node description. The Restock button gets the declared `stockFromCatalogue` description via `try_describe`, from the single `STOCK_FROM_CATALOGUE_DESCRIPTION` pair in `editor-vocabulary` (also used by the manifest, so the descriptor text is unchanged; committed descriptor MATCH at staging).
3. Viewer Copy. `viewer_copy_emit` extracted from `ViewerClipboardWork` (`📋️clipboard/🦀️.rs`) and re-exported as `semio_plugin::app::viewer_copy_emit`.

## Tests
- `🛠️ShellHelpers/🧪️tests/🎛️active-mode-chip` 5 pass; `📝️action-descriptions` 4 pass (`repo test-file`).
- `🔎️ShellSearch/🧪️tests/🧩️component`: new test (name === label, aria-description === description, en+de) plus 8 existing, 9 of 9 pass with jsdom via `vitest.search.config.ts` (`repo test-file` has no DOM).
- Rust: `pool_tests::the_restock_button_describes_what_it_does_in_each_locale` (editor-tests, `editor_windows`) 1 pass; `mirror::viewer::sourcing::tests::viewer_copy_writes_the_selection_refuses_an_empty_one_and_never_mutates` (`semio-s-artifact-sourcing-curation-tests --lib`) 1 pass.
- Journey `journey-surfaces.ts`: viewer/editor mode chip text, icon, aria-label; palette rows (exact name, aria-description, description text) for stockFromCatalogue and setActiveExample; Actions rail rows title and aria-description; Restock tooltip and described-by text. All from the rendered UI, en and de. The descriptor is no longer read for these.

## Run notes
- Hub wasm rebuilt with `visible-labels-wasm.sh` (earlier attempts were SIGTERMed by the memory warden); module staging still stops at the missing beams component wasm after the sourcing module is staged (pre-existing). 6081 restarted by me as permitted.
- Pre-existing, not mine: `🛠️ShellHelpers/🧪️tests/🧩️component` fails 3 of 11 under bun plain (no `document`, blob mime).
- Scripts: `visible-labels-cargo.sh`, `visible-labels-wasm.sh`, `visible-labels-journeys.sh`, `vitest.search.config.ts`.
