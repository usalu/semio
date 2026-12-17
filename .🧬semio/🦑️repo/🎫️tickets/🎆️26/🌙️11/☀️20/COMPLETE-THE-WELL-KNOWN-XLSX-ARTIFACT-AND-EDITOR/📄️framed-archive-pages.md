# Framed Archive Page Receiving

The funded tag 32 decoder currently reserves contiguous parent fields before reading the trailing member count. A bounded route must retain separate paged pack and SPR fields for all member counts and keep the member roster as an owned donor. Tag 43 keeps its existing merge route.

Received command pages are `FixedCommandPage`, whereas archive pages are `PagedBytes`; they are distinct owners. The funded `PagedCommandReader` exposes byte and contiguous-Vec field transfers, but no funded page-to-page transfer. Add a bounded fragment transfer and account for its copy, page allocation, source cursor advancement, and retirement before connecting the archive decoder. The output owner must retire both page fields and the roster under the original grant, including cancellation and malformed frames.

The owner-side result should expose sequence, `DocumentArchiveParentPages`, and the member donor without changing the wire `AppCommand`; dispatch must take this payload into the common archive-load path. Test zero and nonzero members, above-one-megabyte fields, finite per-turn grants, cancellation, malformed input, and exact allocation and retirement receipts.
