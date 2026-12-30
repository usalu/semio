# Draw retained-cut test imports

The retained-cut scanner `20261227T081506580Z-67964-m6kcwn` reported missing JSON for new-drawing, text-style, and layer-flags plus the image-metadata byte-tree import. All three JSON files have since synchronized into the live checkout; their exact SHA-256 digests were measured in `20261227T082128948Z-99084-n3qv4e`. They were preserved without edits. The retained build cut remains immutable and does not gain these later files.

The metadata test named the former `🗃️byte-reference` path and `ByteTreeJob` API. The actual maintained TypeScript module is `📡️replication/🎮️mutation/🧱️byte-reference/🟦️.ts`, which exposes `writeByteFile`. The test now uses that writer's read and storage callbacks and checks every stored blob and the returned root for private traces. Its Sharp oracle still verifies the cleaned image metadata and orientation.

Focused verification: new-drawing, layer-flags and image metadata, 23 tests and 61 assertions, `20261227T082229894Z-6926-drr8pc`; text-style font and style cases, 2 tests, `20261227T082331930Z-16456-wko587`. The latter used the ticket-local Vitest config and the existing OpenType oracle. No production implementation or retained snapshot was edited.
