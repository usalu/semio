# Cold Viewer thumbnail recovery

The scheduler formerly suppressed preparation whenever saved PNG metadata and leaf count matched. The Model renderer independently checks the exact stored content identity and decodes the PNG; these checks can fail despite matching metadata, leaving no recovery scheduled. It already falls back from an unreadable saved thumbnail to the instance-local prepared preview.

The scheduler now offers every visible supported original to the existing bounded cancellable worker, including when a saved thumbnail exists. The existing cache deduplicates by source and generation, bounds the visible set to eight, settles failures, and retires ownership. Valid saved thumbnails still render first; the extra background preparation for them is a deliberate cost until funded validation results can be shared with the scheduler. No new synchronous decode or durable document write was added.

A neutral fixture and Rust scheduler law cover a metadata-valid corrupt saved thumbnail, no thumbnail, unsupported MIME, and empty original. The law also checks that the corrupt thumbnail fails the existing encoded validation. The independent pngjs decoder rejected the same fixture bytes. The changed Rust file parsed with tree-sitter; no native build was started.

The Viewer scheduler and worker both admit PNG and JPEG. The shared paged decoder also has GIF support, but Viewer does not currently request GIF, and this change does not establish a GIF first-frame/orientation contract. Other formats remain unsupported. The native test and full browser recovery journey remain to be run by the coordinated build.

## Reusing renderer verification

The Model renderer's process-wide bounded mesh LRU is keyed by thumbnail descriptor and lens, and an entry with a rendered mesh was populated after a successful read and decode. Its live-envelope check, however, verifies only kind, MIME, dimensions and leaf count. A different snapshot can contain corrupt leaves under the same descriptor; the successful verification therefore does not prove that snapshot's live leaves. If the scheduler marked its plan exhausted on that cache hit, later LRU eviction could expose the corrupt current thumbnail without scheduling original recovery. A cache probe also must not block inside the retained owner, and the existing binding lookup allocates a key in the pending hook.

No cache predicate was added. A safe optimization requires funded verification tied to the exact snapshot/content custody, nonblocking lookup, and invalidation or re-offer when that evidence expires. The existing recovery continues to prepare supported visible originals under the bounded worker.
