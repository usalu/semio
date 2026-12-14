# Native 0018 component compiler faults and recovery

Native 0018 passed the actual 1,033-unit component plan on short lane `pfbca7c`. The prototype run compiled 874 units and stopped before linking. Its compiler diagnostics identified four distinct source faults.

| Fault | Restored boundary |
| --- | --- |
| Missing `PagedPngRasterSource::byte_span` | `PagedRasterLease` borrows the contiguous bytes in its actual backing page. The encoder still limits the copy to the supplied span and grant. |
| Missing `TypedOperationResultLane::CommitWitness` | The actor restores the declared witness wire tag 17 and the census-only ephemeral lane 16. Tag 16 is excluded from result-page decoding. |
| Missing `ArtifactOriginalQueryResult` | The store restores the original result enum, and the plugin SDK re-exports it for the existing codecs. The synchronous query still refuses until it has an actual retained candidate owner. |
| `RetireOwned` rejecting `always_ready` | The shared derive restores the authored acyclic readiness proof and keeps recursive retirement separate. Several live scene and typography types use it. |

The initial lane parity test also found the verb-probing classifier omitted the two restored names. The retained match arms were restored and run `20261213T083249692Z-6249-h5x8sn` passed 20 assertions. The restored Rust files passed focused Rust 2021 parser checks. Native 0019 is the fresh live retry.
