# Sparse insertion into a private XLSX worksheet

The forward array writer now has a staged ordered merge for vacant cells within a cloned row and vacant rows within cloned sheetData. The containing writer supplies one source-qualified insertion gap and an already authored XML node at a time. Gaps index the original physical child sequence, including comments and other children outside the XLSX cell or row vocabulary. Multiple nodes can share a gap and retain their authored order.

The merge binds the private vector slot, its original backing fingerprint and the source issuer. It reserves one exact-sized destination, detaches into the framework’s original-vector cursor and moves each original node once. It does not duplicate child payloads. An original node pulled from the native cursor retains its selected gap until the append settles. A missing gap or authored item does not spend work at that frontier. The private slot receives the new vector only after both sequences finish. For cancellation, the candidate owner hands the original and discarded backing to native retirement. This keeps all discarded XML held and leaves the original worksheet available to the Store.

## Evidence

Run `20261213T131658656Z-16267-buurf2` passed five transfer tests and four ordering tests. SQLite independently reproduced all six language-neutral ordering cases. The tests cover existing XML sibling order and payload identities, repeated gaps, an initially empty row, short grants, a foreign source issuer or vector, a wrong authored ordinal, and cancellation between original take and append. An interleaved fixture with 4,096 originals and 4,096 insertions used one new backing and 16,388 modeled forward work units, excluding birth and retirement. This component result does not measure worksheet clone, calculation, save or UI latency.

The transfer fixture mounts the actual native allocator and the actual original-vector admission, size quote, and extraction method bodies. XML values, Store effects, replies and retirement completion are modeled. The release observation checks custody handback. Full native compilation, registered retirement and end-to-end cancellation are still pending. [Reproducible fixture](🗑️generated/store-array-sparse-insert/verify.py)

## Integration

The parent must exclusively own the private worksheet copy, prove the XML parent and exact existing sequence, and derive each gap and authored node from the same dense destination ordinal. It must route the close cursor through the correct original retirement loan before releasing this owner. After physically inserting a child, the parent must account for its changed private index before reusing a dense original-cell proof. The currently staged existing-cell frontier does not yet accommodate those shifts.

The merge is linear in original plus inserted child count for the selected vector. The broader forward path still owns a worksheet clone. Sparse access cost across large sheets and current-revision performance remain release gates. [Existing-cell proof and disposition](store-forward-candidate-dec13.md)
