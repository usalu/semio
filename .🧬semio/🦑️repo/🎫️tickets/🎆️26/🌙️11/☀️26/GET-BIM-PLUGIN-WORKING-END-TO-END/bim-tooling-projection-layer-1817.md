# Cargo-neutral tooling follow-on

The standalone review bim-tooling-projection-layer-review.json has SHA-256 10f5275846425c085f3ee5bef638380b7cbfa02c17a6bf95c9f36244bb6b310b. It is intended after the mounted DXF cancellation test layer and changes exactly two content-addressed source objects, with no manifest or lock change:

- checkout-snapshot/🟦️.ts: frozen preimage 7fb986ba6722c53e2d0dd78af91bf8847d405870986c20c843085b349d5658c0; projection-only postimage 5a38fbb4cd406f8c4b3005cc17a7147c17f018645e9265b09416667d7dc487cc.
- dependencies/💾️storage/🟦️.ts: frozen preimage 236c82ac5f1887bbe2579d085d454af005291aa3b6a2b7da8723c4b9675e9cd7; planned-capture postimage 368e6f8a2205ec6d689a8c2e595cecc94043c7f637fbe87c934ee5d378d3b96c.

Neither path occurs in the inspected frozen-to-1739 staged chain or the mounted test layer. The checkout postimage retains the frozen observeCheckoutSourceDigestV1 and replaces only the bounded verifyCheckoutSnapshotV1 section with the current verifyCheckoutProjectionV1 implementation and its shared verifier. The live file has a separate change to observeCheckoutSourceDigestV1; that extra change is excluded. The storage postimage equals the pinned live file; its three diff hunks cover the custody type import and requested planned-capture callback/marker. The prepared files are objects under 🗑️generated/sheet-objects, not shared source edits.

Run 20261230T181636892Z-48074-8n5h89 validates the review against both the production schema and AJV, checks protected-path negatives and path uniqueness, independently selects the two entries with SQLite, verifies the staged-chain preimages and object digests, reconstructs the exact projection boundary, checks the three storage hunks and transpiles both TypeScript sources with Bun. The check is bim-tooling-projection-layer-check.mjs, SHA-256 56730b3bb6052f403ebd6cbbea67199d6ee318768041ab0648384f4e78de5bfa. Transpilation is not typechecking, runtime testing or proof of the future sealed candidate. A tree-sitter check was unsuitable for the existing storage syntax; the Bun transpiler accepted both selected objects.

After the mounted DXF layer has a published candidate receipt, verify its bytes and digest, then use the existing governed entry with a fresh generated receipt. Substitute <TICKET> and <MOUNTED-RECEIPT-SHA256>; do not invoke before that parent exists:

```sh
SEMIO_LANGUAGE=en repo tools exec --light bun -- '<TICKET>/bim-candidate-layer.ts' '<TICKET>/🗑️generated/bim-candidate-source-dxf-cancel.json' '<MOUNTED-RECEIPT-SHA256>' '<TICKET>/bim-tooling-projection-layer-review.json' '10f5275846425c085f3ee5bef638380b7cbfa02c17a6bf95c9f36244bb6b310b' '<TICKET>/🗑️generated/bim-candidate-source-tooling.json'
```

The source-layer preparer must independently recheck the sealed parent, paths, preimages, postimages and neutral lock closure. No candidate source, lock receipt, native build or test was created by this preparation; any intervening source drift must refuse the layer.
