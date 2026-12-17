# fund2d report

## Result: not mounted. No source file changed; the tree is exactly as found.

### Baseline re-measured (this session, unchanged tree)
Law `original_node_emission_publishes_and_undoes_with_exact_receipts`, publication turn 0: observed (87461, 48384) vs paid (59607, 34179), identical to prep2d. Unpaid: `mutation.inverse` 1932/958, `apply_diff_cold` 11643/5254, `prepare_one_item` 14279/7993.

### Why the funded route cannot be mounted as a bounded change
1. The funded raster route rests on a domain apply cursor (`RasterOneItemApply`, 752 lines plus `RetainedMutation*`/`RetainedDiff*` framework machinery). 2D has no retained-mutation or `RetainedDiffFragment` leaf for any mutation (grep under the puzzle plugin finds none). Only CreateNode has staged primitives (`create-node-source`, `candidate-receiving`, `inverse-receiving`, `create-output`, `typed-arc`, `failure-custody`), all unmounted.
2. "Remove the unfunded path, no dual route" therefore means every Puzzle2dMutation (delete node, connect/disconnect handles, manifest, compat, catalogs, selection transforms) needs a funded in-place apply. That does not exist; the mount map is CreateNode-only. Routing CreateNode funded and the rest cold would be the forbidden dual route.
3. The mount map itself lists framework gaps that block a lossless Store route: the Store `advance` error type is the narrow `OriginalReceivingPrimary` while receivers return full `NativeReceivingFailure` (a resident failure-reply interface is missing); the parent has no resident action selector; `next_close_work` is unimplemented; candidate completed-output retirement has no end-to-end native verdict; the sealer's opaque native-source and close-start Work contracts are open.
4. Splitting off only the second half (`prepare_one_item` to `OriginalPublicationAssembly` + sealer) would leave apply and inverse unfunded, so the law stays red, while adding a second owner ladder (close demands, cancel, terminal-empty) to a kit that currently passes 119 tests. I judged that churn not worth it without the apply cursor.

### Remaining work, in order
1. Resident parent for `Puzzle2dArtifactStorePreparation`: owners as `ManuallyDrop` slots (base, mutation, post, inverse, authority, factories) and `OriginalPublicationAssembly`, modelled on `RasterStorePreparation` (`close_demands`, `close_ladder`, `raster_owners_released`).
2. A `Puzzle2dOneItemApply` cursor with funded in-place apply for every mutation kind (or a RetainedMutation/RetainedDiffFragment schema port for 2D), including the inverse rows and `forget_derived`.
3. For CreateNode: mount the kit primitives per the mount map steps 1 to 5, with the resident failure-reply interface.
4. Replace `prepare_one_item` by `assembly.advance` then `sealer.advance` (`advance_publication` in the raster kit).
5. Then run, in order: the law; 2D unit lib (120/120); 2D `full2` and editor batches; 3D `editor-gestures` (mutation-latency law at 8 turns).

### Not run
Steps 2 to 4 of the requested order (blocked by the law).

## Files changed
None (this report only).
