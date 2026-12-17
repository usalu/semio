# XLSX occupied cell proof from retained placement

December 13, 2026 at 19:17 Europe/Berlin.

The previous staged occupied-cell proof started a full original worksheet scan for each cell. The new staged proof borrows the exact occupied site from the accepted placement driver and reissues the original row and cell references under the same Store Work binding. It validates physical position, original source, issuer, and fresh settlement before lending the cell. Cancellation can return the fixed proof without committing an edit.

Run `20261213T181708407Z-5281-7ri8yz` passed 10 Rust tests. The occupied case checked budget denial, wrong issuer and sibling, two native projections, fresh settlement, and the existing styled-cell classifier using the same proof. In the fixture each occupied proof used 13 modeled Work units after placement. The scanner used 183 and 62 turns for the two occupied placements with no second worksheet traversal. ElementTree independently confirmed the exact two original cell paths, values, and preserved style. The fixture models Store Work accounting and does not measure live editor latency.

The guarded delta and reproducer are under `🗑️generated/store-array-occupied-placement`. The occupied replacement or clear still needs to complete through the production sparse scheduler and bounded worksheet writer. The native shuffled-order builder is staged separately and undergoing its own verification. Live registration, mounted edit and undo verification, and the performance matrix remain open.

A fresh replica status still showed g1-m11 retired for stale-base publication, unverified shared source trust, and a pending upgrade rejected over a missing native module. Work remained in staged candidates. [Replica evidence](coordinator-convergence-dec13.md)

The parallel Hub lane staged a schema-first approval result separating committed and unchanged outcomes. Fourteen portable cases passed the local validator and independent AJV oracle. It covers the public approval shape. Native recipient wiring, bounded warning delivery, and ledger replay remain open. [Hub contract evidence](🗑️generated/hub-no-journal-contract/RESULT.md)
