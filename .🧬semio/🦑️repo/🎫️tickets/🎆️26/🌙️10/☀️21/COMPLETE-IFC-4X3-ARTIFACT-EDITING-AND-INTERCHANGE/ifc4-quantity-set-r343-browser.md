# R343 reversed quantity SET Chromium acceptance

The [ticket-only Chromium test](ifc4-quantity-set-r343-browser.test.ts) serves the composed R343 raw package, pinned by independent inventory `20261230T175342257Z-12872-k3qfm3` to SHA-256 `6f497263fcf6a60ad431108e64592532f7dd0a2a1b8f71bc7dd4d6bdddad3812` (10 assets, 6,929,997 bytes). The language-neutral [SET cases](IFC4-QUANTITY-SET-CASES.json) supply the reversed authored aggregate and canonical six changed IDs; [the millimetre case](IFC4-RAIL-MM-CASE.json) independently defines the six exact token substitutions.

Managed Chromium passed one test and 53 assertions in `20261230T175436444Z-16121-bp68e7`. German input `3500,` produced the complete exact expected download with the reversed aggregate untouched; Undo returned every original byte. Height, both side areas and both volumes, including their read-only state and project units, were verified before, after and after Undo. No page errors occurred.

The [independent WebIFC oracle](ifc4-quantity-set-r343-download.test.ts) reopened the actual Chromium download and passed 38 assertions in `20261230T175512689Z-21016-zn7g63`. It verified the reversed references, quantity owner, all eight names, values and unit overrides, project units and a mesh with 36 indices, eight corners and physical spans of 0.3 × 3.5 × 8 metres. The downloaded file is 3,507 bytes with SHA-256 `05d7f4d2fa7264aa1731028e83b9313b6870b799b3053b3bae3de5a4724303d5`; it resides in the ticket generated folder as `r343-quantity-set-chromium.ifc`.

This verifies the raw R343 candidate; it does not install it or establish a full browser or release regression. R341 evidence was not overwritten.
