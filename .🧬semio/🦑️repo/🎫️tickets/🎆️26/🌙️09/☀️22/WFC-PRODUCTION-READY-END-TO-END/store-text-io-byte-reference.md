# Store text I/O byte reference

The descriptor-emitter compile on source cut `4963c0e9c079` failed at `ArtifactStoreSnapshot::archive_byte_references`: the trait named `semio_framework_replication::ByteReference`, but the declared replication dependency exposes its library as `protocol`. The captured and live source and manifest were identical before the change. The repository's existing Store code already uses the `protocol` dependency, so no dependency change is appropriate.

The trait now names `protocol::ByteReference`, the existing public reexport of `semio-framework-replication-mutation`'s canonical `ByteReference`. SPR reexports that same type, preserving the existing archive consumer contract. No behavior or trait shape changed and the manifest remains byte-identical to the cut. The Python TOML/source-chain probe failed before the source repair (`20261228T135212385Z-15096-tw240r`) and passed after it (`20261228T135307456Z-16207-f5h6gp`). This is source-level validation; the descriptor emitter has not been recompiled. A new source cut is needed.

Current source SHA-256 `2538689eee7d3bf01f74da5f121110f630a06548045bdb0913a44eb2f77340c0`; unchanged manifest SHA-256 `38781f69bf64f2302eed9b785b7d4a0bc7c13a6f6255ea642b531a30c1b286b2`. Two analogous references in the separate space-member owner were reported to the root agent for coordination.
