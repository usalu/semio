# Standalone IFC Pages R215

R215 was staged December 29 at 17:21 UTC. The checkout has eight byte-verified assets totaling 6,517,756 bytes. Inventory SHA-256 `76449eae37cdfd32ec4d978e7af62e1aa2800c206874540f59e1f66d72312e2e`. The user retains commit and push.

The IFC4.3 property editor now recognizes when browser textarea normalization is the only difference from imported text. A property with original CRLF or bare CR no longer triggers a pending-edit confirmation on navigation, and applying it without a visible change preserves the original IFC bytes and Undo history. Editing the displayed text stores the new value and remains reversible.

- An unchanged mixed-line-ending IFCTEXT field reproduced the unexpected prompt in the exact R214 Pages checkout `20261229T171950111Z-84832-ztag37`. The neutral STEP vector and the R215 Chromium suite cover clean property navigation, no-op Apply, intentional text change and byte-exact Undo. Existing text property and new text authoring regressions passed too, totaling 3 tests and 40 assertions `20261229T172043152Z-8652-eyizlr`.
- Ordinary strict TypeScript `20261229T172023652Z-99278-0l2zq6`. Ordinary builds `20261229T172023652Z-99277-0wrrps` and `20261229T172052489Z-12758-eg02k7`. Authentication `20261229T172058335Z-15443-4zwzie`. Stage `20261229T172104736Z-18582-wthxku`. Independent installed comparison `20261229T172112432Z-21779-35cxrw`.

The complete managed Chromium sweep last ran successfully on R210. The R211 sweep remains waiting behind Cargo and catalog requests. Native Rust execution and authenticated shared IFC editing remain open. [R214 geometry evidence](ifc-r214-release.md) · [R210 regression evidence](ifc-r210-release.md)
