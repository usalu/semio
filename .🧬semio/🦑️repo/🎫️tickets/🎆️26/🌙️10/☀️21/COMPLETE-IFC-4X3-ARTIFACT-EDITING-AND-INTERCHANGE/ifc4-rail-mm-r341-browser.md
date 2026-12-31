# R341 millimetre browser acceptance

The combined R341 browser acceptance uses [the controlled millimetre case](IFC4-RAIL-MM-CASE.json), pinned candidate manifest `c78033f1f7d46b389f4e0fba395e6be1b5a919cfdd2749720073b185a15f73b5`, and the [browser test](ifc4-rail-mm-r341-browser.test.ts). Inventory `20261230T174138603Z-74947-5qtq9v` confirmed ten files and 6,891,195 bytes. Two-build authentication is recorded in `20261230T174138562Z-74941-w9sht4`.

Managed Chromium passed one case and 84 assertions in `20261230T174219787Z-77686-d275ur`. German input `3500,` produced the exact native real `3500.`; the reading displayed `2800. mm`. All eight quantity values were checked read-only with mm, m², or m³ before, after and after undo. The selected raster changed, and the download matched the complete independently specified six-slot edit. Undo, redo, local draft save, reload, restore and restored undo/redo all returned the exact expected native bytes; no page errors occurred.

[Independent WebIFC download verification](ifc4-rail-mm-r341-download.test.ts) passed 39 assertions in `20261230T174749423Z-97657-yk0d4l` on the actual Chromium download. It confirmed the exact expected file, quantity ownership, eight names and values, mm/m²/m³ unit definitions, closed twelve-triangle geometry, eight corners, manifold edges, 0.3 × 3.5 × 8 metre spans and 8.4 cubic metre volume. The 3,507-byte download has SHA-256 `8d95de4e65fd788b7f980f5fa83253da830b2ce083dd3d6170f3a962d5aa5f6e` and is in the ticket generated folder as `r341-mm-chromium.ifc`.

The managed request waited approximately five minutes for memory before admission; blocker `g1-m18-1337` records this friction. No source was installed during this acceptance. System WebKit was not run for this candidate.
