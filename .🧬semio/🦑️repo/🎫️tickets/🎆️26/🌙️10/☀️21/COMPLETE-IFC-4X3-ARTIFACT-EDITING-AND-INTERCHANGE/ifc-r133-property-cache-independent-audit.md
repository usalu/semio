# Scalar property inspector: property-set rename cache

Bounded read-only source review; no browser, production source edit, or compiled test. Existing [scalar property browser test](ifc-scalar-property-browser.test.ts) exercises value validation, units and exact undo/redo; [property authoring test](ifc-property-authoring-browser.test.ts) covers added sets/properties and structural history. Neither test renames an already inspected property set using the generic root Name editor.

## Concrete source-derived defect

The scalar browser fixture appends property set `#20=IFCPROPERTYSET(...,'ViewportMeasurements',...,(#17,#18,#19))` and relation `#21` for wall `#16`. On that same input:

1. Select wall #16, inspect properties and observe a selector label beginning `ViewportMeasurements ·`.
2. Select #20 by entity ID and change its Name to `RenamedMeasurements` through the supported generic Name editor; export now contains the new set name.
3. Return to #16. The cached selector label still begins `ViewportMeasurements ·`. Clicking Inspect properties again reparses and fixes the label; undoing the set-name edit after that can leave the opposite stale label until another inspection.

The result follows from source, but this precise interaction has **not** been run in a browser. [app.ts](/Users/ueli/Documents/semio/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/app.ts):1624–1655 includes IFCROOT property sets and their declared Name in the generic entity editor; 2172–2185 stores parsed rows by selected product; 911–923 renders the cached `row.setName`. Generic Name commit at 3148–3172 uses scalar history without `stageEdit`. `showEdit` at 3082–3125 updates cached property *values* and entity text fields, but does not update or invalidate property rows for a changed property-set Name. Undo/redo passes through `stageEdit` at 3202–3221, whose nonstructural/no-geometry early return at 2325–2334 likewise leaves those rows intact. [properties.ts](/Users/ueli/Documents/semio/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/properties.ts):130–153 copies the set Name into each scalar row. This is a displayed-label inconsistency; no data loss or wrong scalar mutation is asserted.

## Narrow verification

Use the existing language-neutral scalar fixture inputs with the above wall/property-set IDs. Assert selector label against the exported STEP set Name after rename, reinspection, undo and redo; validate the exported entity and its unchanged property references independently with pinned WebIFC. A fix should invalidate or coherently refresh affected cached rows for every relevant Name change on commit and history replay while preserving selection and unrelated product caches. Explicitly cover an unset optional Name and multiple inspected products before assuming an incremental update is sufficient. Do not treat this static review as a green browser receipt.

## Prepared regression

[Browser test](ifc-property-set-rename-browser.test.ts) and [neutral scenario](ifc-property-set-rename.json) reuse the scalar-property fixture, the framework static-site server and the authored wall input. They authenticate the eight-file manifest using `IFC_EXPECTED_MANIFEST_SHA256` against `IFC_POC_TEST_DIR` before and after the scenario. The test checks all three labels, exact STEP bytes after rename, and the wall remaining selected through undo and redo. Invoke the explicit test path via `repo tools exec --light bun -- test ./<ticket>/ifc-property-set-rename-browser.test.ts` after setting both variables. Node syntax-only check passed `20261228T140522662Z-452-6jdxe6`; no browser was launched and an actual red result is not yet established.

## Independent authored fixture oracle

[Shared fixture builder](ifc-property-set-rename-fixture.mjs) now supplies the same bytes to the browser regression and [WebIFC oracle](ifc-property-set-rename-webifc.mjs); the browser assertions remain unchanged. The oracle pins the authored demo input, parses both versions through the existing pinned WebIFC adapter, verifies IFC4X3 schema, Name on #20, members #17/#18/#19, #21 mapping to #16/#20, and confirms that Name is the sole change in the only changed raw record (#20). It passed `20261228T141017177Z-7796-eru1u4` over 22 records. Baseline SHA-256 `0dea6bdc5b1f43717f5ddeb4f0667c38806a5d775e5ef224ac98818c5bf37339`; expected-after `ede527655cacc84a33d031dc6db70198f4cbabab9cb7d8d6319ce8553f7ed0b4`. The updated browser test passed syntax-only check `20261228T141028221Z-8311-z28jt0`; no browser execution is claimed.

## Authenticated R134 simulated-DOM checks

The [shared asset helper](ifc-jsdom-assets.ts) lets both JSDOM smokes use the live source by default, or use `IFC_POC_TEST_DIR` with required `IFC_EXPECTED_MANIFEST_SHA256` to authenticate the exact manifest and eight asset bytes before and after executing built `index.html`/`app.js`. Against ticket-generated R134 manifest `08931d4ad33749d78d4956a134e93fa7960c087909e762149c30aaed385bec98`, [property rename smoke](ifc-property-rename-jsdom-smoke.ts) passed rename, exact exports, undo/redo and unnamed-set paths in `20261228T142933808Z-89602-5nh3wl`. [Unicode Path smoke](ifc-unicode-path-jsdom-smoke.ts) passed accented import, source hash, conflicting-alternative refusal and retained export in `20261228T142946043Z-89851-vkif7g`. These use simulated DOM, stubbed canvas and downloads, not an actual browser, and do not replace the queued browser/release gate. No fixture bytes or production source were changed.
