# Canvas Layer Retirement Quote

Scope: the actual `CanvasLayerRetirement` and `CanvasPainterClose::close_batch` in `wgpu-mounted-canvas-grouped-funded-candidate-dec13.zip`, SHA-256 `711def8ed908aeab84fb815e8b5c3feb0f5193e5812d599cbf8c7ab1c77e3382`; it descends from funded-batch parent `8f73ab8b57bce11d328f0897a970510d4902b6cedb19bb51065aa98b6587093a`. No Painter, caller, held-budget or live product file was edited. No production bound was wired.

## Exact per-layer totals

For the immutable layer *as it will enter CanvasLayerRetirement*, let:

- `S` be the number of owned strings with nonzero capacity.
- `V` be the sum of lengths of every owned vector, including nested vectors.
- `A` be the number of owned vectors with nonzero capacity.
- `B` be the sum of each string capacity and each vector capacity multiplied by its element size, in bytes.

With checked additions and checked capacity multiplications, the child cursor requires exactly `T = S + V + A + 1` successful retirement units, including its final terminal unit. Each nonempty vector pops one element per unit; after the last pop its nonzero-capacity backing consumes another unit. Each nonzero-capacity string consumes one unit, including an empty string with reserved storage. Its aggregate child receipt is `copied_items=T`, `copied_bytes=0`, `retained_capacity_bytes=0`, `released_bytes=B`, and maximum next-demand depth is 4 when any typed unit exists, otherwise 1. The nested children are retired before their owning vector elements are popped. This is the current state machine's receipt measure of allocation capacity, not necessarily the allocator's physical resident memory.

The field inventory needed for the exact sum is: root kind/id/name and optional data_url/role/utility/blend_mode/fill_rule strings; points, seams, transform and clip_polygons vectors; segments and each segment kind; groups and each group id/blend mode; fill kind/color/stops and every stop color; stroke color/dash/cap/join; image asset_id/src; text content; clip_paths, each clip segments and every segment kind, and each clip fill_rule; and valid gumball gesture action strings, selection_ids and every selection string, and bodies. Optional absent, empty-capacity strings and zero-capacity vectors contribute nothing. Inline scalar fields and the current TextFace enum do not own allocations. This inventory must be updated if the schema or retirement machine changes.

The quote is linear in number of nested records if computed from the layer: `next_demand` reveals only the first unit, and two layers can have identical first demand and equal string lengths but arbitrarily different later capacities. Reading the whole layer in one admitted step would be unbounded. A safe exact quote needs an original-owner, resumable immutable scan cursor with bounded work and explicit progress/cancellation, or trusted per-layer `S,V,A,B` metadata built incrementally at ingress and maintained through every ownership transfer. The scan or ledger must stay tied to the exact unchanged layer until its ownership is transferred to retirement; a free-floating quote after dropping the immutable loan can become stale. Checked arithmetic failure must refuse before mutation and preserve the original owner.

## Parent batch coordinates

For only those `T` child units inside current `CanvasPainterClose::close_batch`, its added header is

`H = size_of::<RetainedCloneGrant>() + size_of::<RetainedCloneProgress>() + size_of::<CanvasPainterCloseStep>() + size_of::<usize>()`.

The layer-unit portion consumes `2*T` copied items, `H*T` copied bytes, `T` performed work units, `B` released bytes and depth at most 4. Compute sizes on the target and use checked arithmetic. This excludes the separate layer-to-retirement transfer, painter parts, source/raster/group retirement, original owner loan, reserve/settle, outer receipts and cleanup. The transfer itself, when that branch is next, costs the batch header plus `size_of::<CanvasLayer>() + size_of::<CanvasLayerRetirement>()` copy bytes, two items and one performed work unit. A hold scoped to just one layer is sound only if the caller/close-batch stops at that exact boundary: the current batch can continue after that layer ends and begin retiring another owned part or layer.

`CanvasGroupPainter::begin_close` removes groups, segments and text from its last layer into separate retirement parts. A quote captured before this split is not the exact quote of the residual layer. Their ownership/capacity ledger must be partitioned atomically and their own distinct retirement costs funded; simply reusing the original total for one child does not quote the parent.

## Defensible but pessimistic bound

If a trustworthy original-owner budget `B_upper >= B` is available, all currently supported vector element types have nonzero size, so `V <= B_upper`, and every positive-capacity string or vector owns at least one byte, so `S + A <= B_upper`. Therefore `T <= 2*B_upper + 1`, and total child release is at most `B_upper`. Apply checked arithmetic; overflow must refuse. For the layer-unit part of this exact batch implementation, the corresponding conservative coordinates are items `2*T_upper`, copy `H*T_upper`, work `T_upper`, release `B_upper`, depth 4. This is a mathematical bound conditioned on the stated exclusive-allocation ownership and exact cursor implementation, not a practical reservation recommendation. Large strings make it extremely loose, and it may exceed available quotas even when the real retirement is small. A future zero-sized vector element, hidden custom destructor or unaccounted external owner invalidates the proof.

A logical source byte length, count of layers, current next demand or projection-only allocated-capacity receipt is not a trusted `B_upper`. The projection transfers strings out of the parsed DslValue with `std::mem::take`; those allocations do not appear as newly retained capacity in the target projection receipt. A valid ingress ledger must include original parsed string capacities and all typed backing allocations, preserve ownership exactly once through extraction/splitting, and not release/reuse that credit early. A whole-producer bound may safely exceed one layer's B only when exclusive custody and no double-release have been established. If that ledger is unavailable, the bound is not admissible.

## Native evidence

`check-canvas-layer-retirement-bound-dec13.py` extracts the exact staged wire types and retirement implementation from the verified parent and links real cached serde/serde_json; its job grant/progress definitions are a minimal stand-in, not the real Job crate or Painter. Run `20261213T094647452Z-489-381zze` passed four tests. A measured allocator upper bound of 0 bytes produced 1 unit and 0 release; 2,192 bytes produced 38 units and 2,192 released bytes; a reserved empty nested group string gave a 65,766-byte bound, 5 units and 65,766 released bytes. Another actual-layer test shows identical first `next_demand` while later release differs by at least 65,536 bytes. The sample tests illustrate, rather than prove, the all-fields inequality; the proof above depends on the audited field and step inventory. No Job hold, outer receipt or production admission was exercised.

The language-neutral arithmetic fixtures in `canvas-layer-retirement-quote-cases-dec13.json` were independently checked with SQLite 3.50.4 in run `20261213T094833421Z-4073-wjvbp6`. This verifies the listed arithmetic examples, not allocation-ledger provenance or the integration contract.
