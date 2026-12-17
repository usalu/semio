# Partition Receipt Authority Gap

The current budget imports `pinnedPartitionCapacityV1` and `readPartitionReceiptBytesV1` from a missing `📌️receipt/🟦️.ts`; enforcement also imports the first function. The receipt controls published partition capacity and whether a base partition has a receipt. A bounded search found no alternative implementation of either symbol in the live framework, and the path is absent in retained cuts c12174b71443, ddb5623e9f50 and b03377150cd5. Existing tests assert pinned capacity and an independent oracle but do not alone establish the full required receipt validation and custody semantics. No replacement was fabricated and the live loader remains blocked on this owner.

The exact-capacity owned registry test ran through the stored repo generation: 42 passed, 0 failed (`20261216T232342597Z-79042-brumur`), including the added SQLite comparison.

## Existing reader restored

The existing `readImageReceiptBytesV1` in the elastic owner exactly matches the current pinned-capacity corpus: `image.json`, aligned safe integers at least 32 MiB, null for invalid and `missing` for absence. The new receipt module delegates directly to it; pinned reporting returns a valid receipt size or the supplied authored target. It creates no receipt, grants no authority, and leaves downstream custody gates intact. The budget test was red on missing module (`20261216T232952036Z-81071-t53o80`); after the repair it reaches an unrelated missing test sandbox owner (`20261216T233008419Z-81226-vgktdw`). A direct isolated valid, invalid, unaligned and missing receipt probe passed (`20261216T233027503Z-81371-vbu9g5`). Live loader advances to missing `openExistingNativeFixedPlatformV1`.
