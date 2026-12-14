# Spatial Zone Quantity Handoff

The spatial publication owner already retains all three issued Zone occurrences through its `OriginalIfcZones` child and retires that child after Grid and Area Schemes. The two private source stages expose a source-checked loan of that child and an ordinal loan of its completed occurrences. The Zone quantity run can borrow the retained owner without transferring its receipts.

- Existing occurrence loan: `bim-editor-zone-quantity-occurrence-loan-1927-delta`, manifest `63c05b422d4fd48e5a93be73f5ad6b44299e42ebce5d91ad8a5af715130c4ce3`.
- Spatial owner loan: `bim-editor-spatial-zone-loan-1951-delta`, manifest `b45a7adfb79cca186cd65dbc7a998327591f95802e1da2601bd41d8acc097b27`.
- Fixture splice: `bim-spatial-zone-loan-fixture-1951-delta`, manifest `24ba55e753db6224f8a39345b8ec0e1127a823c2b4a359e269107f4d5ea4d3c0`.

Combined source overlay parsing passed run `20261213T195744485Z-68221-ee8gdy`; the fixture checks Zone IDs 3356, 3361, and 3366. No Cargo or funded runtime execution occurred.

The inventory returned by `first.checkpoint().1` is the same retained inventory that Ground and Upper Space owners extend in place. The first checkpoint alone can exist before completion; require the Upper Space checkpoint before publication. The Space quantity owner checks the inventory has 12 entries at admission and replay. Retain the first owner and inventory at stable addresses until its borrowers finish.
