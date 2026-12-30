# Tender Layout import admission

Tender now checks layer object membership in frame paint order, matching the authored Layout membership rule. This refuses repeated membership across layers, repeated IDs within a layer, unbacked identifiers, non-string members and reversed paint order. Member IDs are consumed from borrowed iterators, so there is no secondary set of copied identifiers.

Both native Tender Layout readers now admit visible text frames with an absent or null visibility field, matching the native Layout default. They require the page's layer list to follow the authored layers and require pages and spreads to point back to each other exactly once. Explicitly hidden frames remain ineligible for applying Tender edits.

The opened Layout story index now borrows story IDs and contents from the parsed document. Existing Tender fields retain their allocations when the text is unchanged. The pointee-identity test reproduced the previous copying behavior and now passes. The membership and default visibility regressions also reproduced against the previous source.

The latest native Tender domain suite passed all 37 tests `20261229T165610007Z-51452-uhx2yr`. This includes the native read routes, exact published source, refusal of stale revisions and Layout/PDF source-related tests. SQLite independently matched all 14 layer projection cases and 10 admission cases `20261229T165555731Z-44601-xmknnz`. [SQLite oracle](check-layout-paint-order.mjs). The repository source-limit check passed.

The PDF output-copy harness currently passes five actual Source-effect tests, including allocator receipts, cancellation, extent bounds and exact transfer. The PDF name index also passes two real scheduler cases. The authenticated document-proof relay and actual Tender file action remain incomplete.

The alternate native descriptor run still waits for the relevant host reservation. The browser-site run remains in dependency recovery, and neither has produced a new entry in the Pages checkout. The checkout still has the standalone site assets.
