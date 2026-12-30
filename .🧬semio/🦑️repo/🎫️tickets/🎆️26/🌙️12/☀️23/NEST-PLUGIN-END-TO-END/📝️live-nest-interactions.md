# Live iteration, inventory and target sizing

The two-dimensional editor now uses the displayed solver proposal to count placed parts and used sheets. It filters proposals against current quantities, overlays valid rows by copy, and counts distinct physical sheets. Manual part dragging remains available where a saved copy can still be placed. The projection no longer expands every possible copy per catalogue row. Planar reports use the already published solver counters during a run. Linear reports show placed and unplaced elements, target length, placed material length, and curve utilisation in both editor and viewer.

Linear multi-selection now supports dragging as a group with fixed relative arclength offsets. An invalid member invalidates the whole edit. The preview and commit paths check the plan captured at grab time and drop the gesture if it has changed. A concurrent change between command dispatch and application remains possible under the existing whole-rules mutation contract.

A selected primitive 3D target now exposes a resize handle. Dragging streams the new target into the solver and cancellation removes it from the effective problem. Committing emits one document mutation. Deletion or a committed geometry change causes the next gesture update to abort. A concurrent change between command dispatch and application remains possible under the existing whole-container mutation contract.

## Evidence

- The shared inventory fixture passed the production Rust projection in an isolated harness and an independent SQLite query. It covers array deduplication by physical copy, moving a copy to a different sheet type, ignoring stale rows beyond current quantities, and manual availability before publication.
- The report fixture passed the actual formatting functions and linear engine in a Rust harness. Independent length calculations checked target length, material length, and utilisation.
- The linear group fixture passed an independent SQLite check for offsets and whole-group rejection beyond a run. The focused native interaction tests were cancelled while queued for host capacity.
- Three.js independently validated the primitive target sizing vectors. Native resize and solver rebind tests remain unverified. A parser-only check accepted the editor, gesture and report sources.
- The current native 3D check is still live. The command bootstrap obtained its small grant and the actual compiler reservation remains queued. The Pages checkout has the previous release. Local free disk was 12.4 GiB at the latest sample, below the previously observed release reserve. Fleet verification found no validated alternate.

## Supporting notes and scripts

- [Inventory oracle](live-inventory-check.py)
- [Report oracle](live-report-check.py)
- [Linear group interaction](linear-group.md)
- [3D target resizing](📝️nest3d-target-resize.md)
- [Fleet release host audit](release-host-audit.md)
