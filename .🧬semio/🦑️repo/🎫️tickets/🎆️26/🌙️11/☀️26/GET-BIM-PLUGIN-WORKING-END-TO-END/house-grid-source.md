# House Grid Source

The House building has six grid lines. Source key order emits the horizontal axes `g-1`, `g-2`, `g-3`, followed by vertical `g-a`, `g-b`, `g-c`. Each emits two point rows, an open polyline, and an IFCGRIDAXIS (#3375–3398). Placement #3399 is relative to the building; IFCGRID #3400 lists the vertical axes before the horizontal axes and uses the concatenated source keys in that same grouped order. Its rooted GUID namespace is `IFCGRID:{building_key}`.

`🗑️generated/ifc-original-building-grid.rs` stages a paid source-scoped inventory and per-row borrowed view. It counts and filters one authored row per turn and preserves the warm vertical classification. The caller must handle the warm duplicate-axis rule if either directional group is empty. `verify-house-grid.mjs` verifies the six source-derived rows and grouped grid fields in both retained IFC captures. The source cursor has only been parsed, not typechecked or driven under funded grants. No IFCGRIDAXIS or IFCGRID writer is included.

## Grid-axis writer candidate

`🗑️generated/ifc-original-grid-axis.rs` stages a typed same-graph IFCGRIDAXIS receipt using the original building-grid source adapter and incremental row assembler. It proves source order, typed predecessor, both point coordinates and the exact open polyline before appending. The candidate requires writer registration, an upper adapter and a funded fixture; Rustfmt parsing is the only Rust verification performed. The final IFCGRID row and its placement are not included.

## Grid product candidate

`🗑️generated/ifc-original-grid-product.rs` stages a typed aggregate that verifies the retained axis chain against every original source slot, emits a local placement relative to the original building cursor, and builds the vertical/horizontal axis lists and source-key text. It currently requires both axis directions; the warm duplicate-axis fallback remains unimplemented. Registration, upper fixture, Rust typecheck and funded execution remain outstanding.
