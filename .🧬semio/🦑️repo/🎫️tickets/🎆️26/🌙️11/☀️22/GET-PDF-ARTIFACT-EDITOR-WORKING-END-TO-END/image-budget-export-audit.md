# Image Budget Export Audit

The repository budget consumer imports `nativeImageBudgetNowBytesV1`, but it is absent from both the image shard implementation and its TypeScript entry. Neither held source cut defines it. The live consumer describes a volume share less a memory swap reserve and bounded by current host floor/headroom, and the schema declares the reserve as twice RAM capped at 64 GiB. No implementation or test oracle specifies the exact calculation. The consumer also passes RAM to `nativeImageBudgetBytesV1`, whose current implementation accepts only volume.

No storage budgeting or retirement logic was changed: the missing operation is an incomplete policy implementation, not a demonstrable stale export. A repair needs an authored equation and boundary fixture covering unknown volume, low free space, allocated image blocks, floor and swap reserve, followed by the explicit package export.

The requested policy is now implemented: the existing scaled volume budget is reduced by the authored bounded RAM reserve, and the current budget is capped at allocated image bytes plus host free bytes above the existing host floor. Omitting RAM preserves the earlier static result; unknown volume retains the existing no-floor behavior. The shared boundary vectors passed an independent SQLite calculation, and the earlier independent volume tests also passed (4 tests, 35 assertions). No Rust shard twin exists at this path.

The next live import failure is `nativeImageGrowCeilingBytesV1`; its rotation module and entry also lack the rotatability and blocker operations used by the same caller. Journal admission is defined elsewhere, but the host-derived ceiling equation and blocker rendering have no identified authored oracle, so no rotation policy was changed.
