# Disk Watermark Policy Custody

Both held ddb and c121 cuts contain identical authored `floor`, `images` and `admission.hostEmergencyBytes` in `🏗️build/🌡️host-capacity/🧹️disk-watermark/🔣️.json`; live data lacks all three despite current TypeScript requiring them. The retained schemas likewise define and require the corresponding fields, while the live closed schema omits them.

The held floor engages below 10% of volume, clamped to 16–96 GiB; its lookahead counts 25% of remaining claims, capped at 5% of volume clamped to 4–24 GiB. It requires compaction before eviction and identifies overlay and CAS sparse images. The held image object contains the five watched partitions, soft 12 GiB/15%, hard 5 GiB/6%, hysteresis 4 GiB/3%, partition-specific areas, compaction and grow controls. The held host emergency value is 4 GiB. The exact JSON objects and schema definitions are in either held cut and should be read there, not reconstructed from this prose.

The live policy and schema independently add required `failureMaximumMilliseconds`, absent from held data/schema. Replacing the complete live files with retained versions would lose that later change; any repair must reconcile both authored contracts. No product file or process was modified by this inspection.

## Independent Policy Fixture

Ticket-local `disk-watermark-policy-vectors-dec17.json` and `disk-watermark-policy-oracle-dec17.ts` compare Ajv's draft-07 validator with the repository validator on seven cases: the authored policy, ID-only overlay and path-bearing external image, three malformed image forms, missing `failureMaximumMilliseconds`, and an unknown root field. The actual `diskFloorSparseImagesV1` output is also compared with `landOverlayVolumePathsV1` and the external image's resolved home paths. Run `20261216T233237389Z-82447-rzgxx0` passed all cases through the installed repo's stored-generation fallback. An initial run used the wrong Ajv draft and was corrected before this passing run. This does not exercise live storage cleanup.
