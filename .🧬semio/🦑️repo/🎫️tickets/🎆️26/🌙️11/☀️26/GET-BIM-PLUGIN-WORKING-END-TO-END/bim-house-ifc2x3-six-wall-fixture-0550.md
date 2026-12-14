# BIM House IFC2X3 Six Wall Fixture

2026-12-13 05:50 UTC

The private fixture extends the actual House SnapshotRead and canonical IFC module from 0543 plus structural-analysis delta a011a811bb6433500d4ae6d0f9f6bc760e4605486345b4de4d186f802bee16a0. It reserves one item per active turn, renews 64 work units per turn and funds controlled retirement separately. The real snapshot implements both required source traits, has 13 materials, six wall types and seven authored property owners. RetainedOrderedMap get_index accesses fixed pages directly; its index order is key order.

The fixture walks the owner-history, world, context, subcontexts, first material and twelve successor materials with common, thermal and authoring owners. It expects material frontier #168 and six wall set receipts #176, #181, #188, #200, #207 and #214. These IFC2X3 rows are source-order predictions. The separately retained IfcOpenShell oracle verifies the authored wall content in two IFC4 captures; it is not IFC2X3 execution.

The private rebased delta is house-ifc2x3-six-house-wall-validated-source-fixture-delta, manifest SHA-256 7953a514422a37a5a3d4555cbe518fdee393f8c27a273240355a059718f3ad98, IFC object 5c2312ee31c59ce4dfa84004d2c30c8508ae34e33ed307f34582e4888df7574f and predecessor dc556ffa6fe2518e0d0c20a0b8e72fa6f3fa0e5df5558d07b6c9d0dc82221b35. The snippet parsed with rustfmt. No compiler, fixture, serialization or 64-work execution ran; the staged receipt replay and first-material owner chain must be validated on an authorized build host.
