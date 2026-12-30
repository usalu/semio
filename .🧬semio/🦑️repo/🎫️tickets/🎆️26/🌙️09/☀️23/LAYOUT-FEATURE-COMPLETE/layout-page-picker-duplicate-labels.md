# Distinguishable Page choices in Blueprint and Preview

Rename two different pages to **Cover** and ** Cover **. Open the **Page** combobox in either Blueprint or Preview. Before this change, the control contained two choices the user could address only as “Cover.” It supplied two different internal page IDs behind indistinguishable labels. The same issue can occur with a blank page’s numbered fallback and an authored title such as **Page 1**. A touch user reading the open list and a voice-control user trying to name either option could not identify the intended page.

The shared Page combobox now compares display labels after collapsing whitespace and lowercasing. When there is a conflict, it shows every choice with its localized position in document order. For example, **Page 1 · Cover** and **Page 2 · Cover** in English, or **Seite 1 · Cover** and **Seite 2 · Cover** in German. An unnamed page keeps its existing numbered fallback. Numbering the colliding list once avoids a new conflict with an authored title already shaped like a numbered option. Lists with distinct labels keep their existing presentation. The change is limited to this selector; it uses the authored page IDs and the window-scoped **setActivePage** action.

## Verification

The neutral `page-picker-duplicate-labels.json` covers case and surrounding whitespace, the collision with an unnamed page fallback, and retention of unique authored names. The mounted Layout test checks choice labels, exact IDs, unchanged page titles and independent Blueprint and Preview selections in both languages. Its native run remains pending.

[The independent UI witness](layout-page-picker-label-oracle.mjs) compiles the live Rust label logic with the pinned Rust compiler and checks the resulting options by accessible role and name with Testing Library in JSDOM. It verifies option focus and the intended page IDs, and checks that the existing renderer supplies the names and tags the action with the addressed window. The witness failed on the old labels in `20261227T141421910Z-37936-ui57fm` and passed all six cases in `20261227T141453375Z-40864-6725c3`. All three affected Rust files parsed in `20261227T141459736Z-41583-lld9zc`. No full build or Chromium run was started.

## Active-page announcement follow-up

With two pages both titled **Cover**, use the Next Page keyboard command while focused on Blueprint or Preview. The app successfully changes its active page ID, but the normal engagement status previously continued to render `Cover`. The real shared engagement component has `role="status" aria-live="polite" aria-atomic="true"`, so retaining exactly the same displayed text loses the page change announcement.

The active-page status now uses the same localized label projection as the Page chooser. From **Page 1 · Cover** to **Page 2 · Cover** the status now changes even though each source title is identical. The status still uses the first page when its selected ID is stale, and unique titles preserve their existing wording. Both helpers are imported from the actual editor-panels terminology crate, also correcting a live module reference in the authoring-layer chooser.

The independent witness compiled the exact picker and status label functions and failed when both status strings were still **Cover** in `20261227T143515089Z-24654-rgluve`. Testing Library then resolved options and observed distinct live status text for all eight English/German cases in `20261227T143622733Z-26989-919883`. The five Rust source files parsed in `20261227T143616738Z-26850-o8cel1`. The mounted test now also checks the actual window engagement payload for both independent selected pages. No app build or browser session was started.

## Mounted Chromium journey for both locales

[Open the pending journey](pages-duplicate-page-labels-journey.mjs) against the next live Pages build from the repository root:

```sh
repo tools exec --light --language=en bun -- "$TICKET/pages-duplicate-page-labels-journey.mjs" "$LIVE_PAGES" en page-labels-en
repo tools exec --light --language=en bun -- "$TICKET/pages-duplicate-page-labels-journey.mjs" "$LIVE_PAGES" de page-labels-de
```

The journey boots a fresh Blank Layout in the selected locale. It creates three pages through the real **Add Page** palette command and its **After Page** field. It selects and renames all four pages via the Artifact rows and Inspector’s committed Name field. The checked-in bilingual fixture supplies the two identical authored titles, one distinct title, an empty title, and the expected accessible labels. Export JSON must confirm the literal committed names and all four real generated page IDs.

The journey addresses each window by its own dock tab and its qualified Page combobox. It opens the list with Enter, verifies every label by accessibility role and exact name, confirms the exact page ID in each option, and uses Home, Arrow keys and Enter to commit the selection. It then uses the actual Next/Previous Page keyboard bindings with the appropriate dock tab owning focus. It checks the expected text in the affected window’s `role=status` region without re-opening that region after the key press, and reads the other window’s published page to prove independent selection. It records both overlay-address and page-equality evidence in the ticket’s generated directory and captures a screenshot if the run fails.

Run `--check` without a package to verify the script’s imports and shared fixture. That check passed in `20261227T144414046Z-55614-3hp3yp`. Chromium has not run for this journey. The shell, authored controls, and locale activation are therefore unverified on an actual package.

## Artifact Page rows

The Artifact Pages section used each raw authored page title as its treeitem label. Two pages called Cover occupied different stable rows and ran the correct page activation, yet shared the same spoken name. The section now projects the same page navigation names as the Blueprint and Preview pickers and engagement status. It derives ordinals against the full document before slicing the virtualized rows, so a first visible row can still disambiguate a same-named page outside the window. Unique authored names retain their wording. [Artifact page rendering](</Users/ueli/Documents/semio/✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🗿️artifact/🦀️.rs:243>)

The existing neutral bilingual fixture now includes the Artifact section key, row key prefix and three independent virtual window positions. A mounted Rust test projects one row at a time and checks its name, stable key and original page activation against the full fixture. The browser journey now expects the final accessible titles on the addressed Artifact rows before proceeding to each window picker. The separate ICU/Testing Library oracle failed on the old Artifact rendering in `20261227T151701204Z-6502-yz2599` and passed across eight localized cases in `20261227T151727515Z-7461-yspeu9`. The updated journey fixture check `20261227T151727447Z-7462-lvy98m` and Tree-sitter parsing of both Rust files `20261227T151850428Z-13972-8hes6j` passed. Native and mounted browser execution remain pending. [Neutral fixture](</Users/ueli/Documents/semio/✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/page-picker-duplicate-labels.json>) [Independent oracle](./layout-artifact-page-label-oracle.mjs) [Mounted journey](./pages-duplicate-page-labels-journey.mjs)
