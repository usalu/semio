# Earlier IFC property browser acceptance

Pinned private, shared, and type-owned fixtures were generated in `20261228T193304616Z-77587-7uhxos`. IFC4 product #30 and IFC2X3 product #17 reference property #9001 via set #9002 and relation #9003. The edit acceptance target is Reference A changed to Täg 42. The byte and WebIFC oracle passed its independent synthetic control on 55 IFC4 and 25 IFC2X3 records (`20261228T193316034Z-78076-wdbcpi`).

Chromium verified the authenticated query-only candidate `01e632f3e2b10f73ad755e09ecaadc5707a487590d9e4f3bf816ac7a3e240923` using its actual packaged Worker. IFC4 private and shared rows reported Reference A as read-only in English. IFC2X3 showed the same value and Schreibgeschützt in German. Changing occurrence selection cleared its previous property. Both actual downloads were byte-identical to their source fixtures (`20261228T193513611Z-82558-cmu9te`). The query-only candidate awaits resource-bound review before release.

Use `ifc-private-label-browser-fixtures.ts --compare` with the actual two browser paths after the private property edit, mixed metadata/property history, undo, redo, and export. Shared and type-owned variants must remain read-only. Independent WebIFC checks the exact entity roster, typed value, and every record outside the single IFCLABEL slot. Browser edits remain pending.

The first bounded browser candidate `348f44884920d11bb4fe8c98b7e9429b7c297e6928c014a204bcfc881ce837f7` passed private IFC4 and type-owned IFC2X3 inspection. A 4,097-member fixture produced the localized inspection limit in both English and German while native export stayed enabled. Actual IFC4 and IFC2X3 downloads matched the input bytes (`20261228T194353604Z-99832-30gu01`). A source-scope review removed the unused private mutation implementation from the release plan. The exact final bundled byte comparison remains pending.

## Editable browser release gate

Use the pinned full product candidate. On each private fixture, inspect the selected wall and verify that Apply becomes available only after exact tuple eligibility. An oversized value must leave history and source unchanged. An accepted edit must set Reference to Täg 42. Undo and Redo must clear the old property panel until a new inspection obtains the updated revision. Export only after returning to the property-only edited state, so the existing byte comparison can require a single changed STEP value.

For IFC4, save one named local draft containing an accepted property command and a subsequent Name command. Restore that draft in a second tab at the same origin. Undo the Name and verify the property still holds its value. Export from the restored session and compare it with the original fixture and independent WebIFC. Check a shared fixture separately. Two browser tabs exercise same-origin IndexedDB recovery and source replay. The mounted multi-actor Hub gate remains independent.
