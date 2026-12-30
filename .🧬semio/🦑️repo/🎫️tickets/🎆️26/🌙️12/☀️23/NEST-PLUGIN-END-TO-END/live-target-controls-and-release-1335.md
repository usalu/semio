# Live target selection and release status

The 2D Transform tool now shows a curve grip above the first vertex. Hover resolves to the target, a click selects it, and dragging the grip enters the existing guarded vertex edit. A placement that covers the entire curve stays selectable along its body. Planar stock has a separate heading marker outside the sheet material. All visible copies of one stock kind resolve to that kind, and selection exposes the existing resize handles and inspector. Both affordances share their positioning between painting and hit testing.

The 3D viewport now gives each obstacle the same typed identity as the document tree and inspector. Copies of one container share the authored obstacle target. Two containers can have obstacles with identical names. Focused host checks confirm separate interaction and hover targets.

The spatial solver retains provisional warm rows across target-only changes during preparation. It holds them until validation and rebuilds once when a target and committed placement change together. The committed row takes precedence and reservations and held rows are reconciled. The earlier preparation work makes warm setup yield during dedicated planar and spatial fill runs. Fill Remaining invoked during an active regular Nest run still uses its synchronous path.

Unplaced linears now have a bounded staging area with 16 stable authored slots, room for up to eight selected copies from the document tree and a reserved slot for the held copy. Their markers and hit regions use the same projection. An unplaced copy can be dragged immediately. The drop projects the pointer to the curve within the active reach, validates the requested pin, and uses the existing guarded commit and cancellation path. Placed copies retain the existing drag path. The drag logic moved into the existing editor-model package to keep the main crate within its source budget.

Spatial preparation now overlays only changed committed keys onto retained warm rows. A concurrent peer edit or removal leaves other provisional placements available to the refreshed solver. Changed keys are reconciled in the existing held/reservation loop and preparation rebuilds once. [Spatial regression](spatial-target-preparation-boundary-audit.md).

## Verification

Focused Rust checks passed for curve grip priority, the actual 2D curve solver and paint function, stock heading geometry across copies, the 3D obstacle identity codec, and the actual spatial fill engine with retained reservations, mesh fitting, and rejected warm-copy recovery. Bun ran the production World3d selection and hover grouping functions with the 3D obstacle identities. SQLite independently checked selection IDs, hit geometry, the linear drag reference, and all five spatial preparation fixture containment cases. Focused staged-marker, drop projection, and canonical placement-delta checks passed against extracted Rust logic. [Linear staging evidence](linear-staged-canvas.md). Repository Rust regressions cover canvas press, obstacle scene records, stock headings, and spatial rebind. Those regressions still need managed native execution. The Nest size gate reported no over-limit units. The final 2D main crate is 261,624 of 262,144 source bytes.

## Release

The supported release request on session 26831 captured sources, completed the command import gate, published its graph admission memo, and began reading owners. The graph worker handed off its checkpoints after exceeding its live heap threshold. The replacement received memory, replayed its admission memo and processed all 1,602 graph owners. The release remains in graph planning. The host volume was below the native compiler's 8 GiB minimum after bounded cache collection, and the fleet readiness reader could not read the fleet store. A remote attempt for the spatial Rust tests reached worker selection but the scheduler ultimately returned Unauthorized.

The capture preceded the latest target edits. Any accepted receipt from this run needs a current-source comparison before Pages delivery. No new Pages build is staged. Current-source native and mounted browser acceptance remain open. See [release evidence and production route](release-output-audit-1228.md).


The cache diagnostic uncovered and resolved two command defects needed to reach safe reclamation. The CAS and source-cut product suites passed all 89 tests. The promoted tool's unreferenced dry run reported zero candidates across 1,057 objects. The general CAS preview and cache deduplication preview also found zero bytes to reclaim. The latest host sample measured 4,482,871,296 free bytes. [Cache repair evidence](cas-collector-schema-blocker.md).
