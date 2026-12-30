# WGPU linked artifact linkage

Restored both previously missing owner modules from g1-m22 with SHA-256 verification and exclusive creation. The frame owner requires `readLinkedSnapshotV1`; the identical existing local snapshot verification was extracted into that shared export without changing its validation or the local revision checks. Both restored modules loaded in Bun and the shared linked-read suite passed (16 tests).

The local tree contains no caller of `createWgpuLinkedReads` or `updateWgpuLinkedCatalog`; this repair resolves missing imports but does not establish end-to-end WGPU linked-read wiring.

The missing number-input discriminator schema was restored byte-for-byte from g1-m22 (SHA-256 ca99199d769c5920882b1118b5cff6a9e16e9f9fd72becfe2ef36f60882d7a13); its existing Ajv input-constraints suite passed (3 tests).
