# Selected media Rust wire staging

The staged anchor script proposes a typed attachment selector, revised fast encoder and decoder, original funded bytewise revision decoding, ordinary cursor state, and selector ID retirement. It validates 27 distinct anchors across 12 live SPR files in memory; no product file has been mounted or compiled. The selected ID is nonempty UTF-8 bounded to 4096 bytes; the revision is 32 raw bytes and checkpoint selection conflicts. The original path settles a byte receipt before inserting each revision byte.

This staging is incomplete and must not be mounted alone. All constructors, fixture vectors, generated twins and reactor ownership must be updated together. Test exact no-selector, Unicode, full 4096-byte ID, 4097-byte ID, empty ID, invalid UTF-8, invalid tag, truncated revision, conflicting checkpoint, trailing bytes, close at every frontier, refusal and capacity-grant behavior. Confirm RetireOwned derives for the selector and fixed array, and verify physical receipts and restore behavior with the repository's Rust test ingress. The ordinary cursor can suspend with selector-owned data and its retirement graph must be verified. The staged Rust test cases include UTF-8, max bound, invalid tag, empty, invalid UTF-8, truncated revision, conflicting checkpoint, and original decoder receipt/retirement checks through its existing harness. They have not run, and no build/test receipt is claimed.

The read-only repo project query failed with sealed graph store-Invalid; blocker g1-m12-1358 records it.

`SELECTED-MEDIA-RUST-CONSTRUCTORS.mjs` stages four ordinary-export constructor edits, including reactor custody and invocation-failure tests; all four anchors were validated in memory. The bridge currently submits no selector and needs an explicit selected-caller route.

The staged Rust test now embeds the independently decoded shared attachment vector (9007199254740993 sequence and revision, full 32-byte canonical revision) and asserts exact encoded bytes and original decode. The shared vector came from the ticket oracle trace; the Rust assertion has not run.

The constructor script also stages the explicit SPR facade reexport of `MediaExportSelector`; its anchor validates in memory.

`SELECTED-MEDIA-RUST-CORPUS.mjs` stages selector-null fields and trailing zero bytes for existing submit and checkpoint fixtures; both revised byte arrays matched their hex in an in-memory check. The current Rust corpus test already checks fast encode/decode and ordinary paged decode for both cases; tests remain unrun.
