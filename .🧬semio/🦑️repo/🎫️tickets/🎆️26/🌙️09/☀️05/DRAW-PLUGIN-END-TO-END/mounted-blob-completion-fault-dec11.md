# Mounted Blob Completion Fault

The held `b2f849…` PNG and JPEG reports both show the guest error `original Fault field violates its closed typed schema`. The real error precedes it: the host BlobWrite media type is typed Pack, while the browser route currently applies JSON parsing. The root agent owns that media-type correction.

The host completion catch in `blob-page-effect.ts` used generic `encodePackValue` for a Fault without `retainedProgress`. The real guest `FaultCursor` requires all four retained progress counters as exact unsigned Pack integers, so it rejects this otherwise valid error and masks the original cause. `encodeFaultPack` is the established first-party encoder: it supplies zero progress when absent and uses exact unsigned carriers.

`blob-completion-fault-pack.DRAFT.patch` changes the import and this one encoding call. The source matches both live and held component base; the one-entry no-write guard passes. `blob-completion-fault.test.ts` runs the actual extracted host completion method for BlobWrite, BlobLoad and archive-plan failure, verifies their payloads against the independent AJV Fault schema and exact unsigned counters, and checks abort propagation. It also confirms the held implementation fails the schema. Three tests and 28 assertions pass. This does not fix or establish the underlying media-type failure, and no live source was changed.
