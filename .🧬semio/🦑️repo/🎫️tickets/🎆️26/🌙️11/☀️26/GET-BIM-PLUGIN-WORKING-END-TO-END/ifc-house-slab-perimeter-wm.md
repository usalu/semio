# Issued House Slab Perimeter: WM

WM extends VT with an issued-source boundary cursor. It starts only after the same slab's funded preparation completes, charges one retained cursor item at admission, and charges one work unit for each emitted point or completion. It checks revision, lease, operation, generation, parent and slab ordinal, and retires under the original retirement loan. It keeps only scalar edge/sample state and does not allocate a point vector.

For each authored edge it invokes the same `BulgeSeg::flattened` producer used by warm `loops::flatten`, indexing the start and interior vertices while omitting that edge's shared endpoint. This preserves the 0.5 bulge and the warm operation order before later ring deduplication and triangulation.

Independent inspection of the pinned House JSON and circular geometry found center (8.875, 2.5), radius 1.875, midpoint (10.75, 2.5), 90 chords for the curved edge and 95 emitted boundary samples in total at 0.1 mm tolerance. The staged House Rust regression checks every emitted point bit-for-bit against warm `loops::flatten`, the sample count and midpoint, incomplete/foreign/ordinal refusals and retirement. It was not compiled or run.

This cursor does not prove a valid simple polygon, generate triangles or a mesh, calculate bounds/quantities, or enable cold IFC export. WM depends on VT's slab preparation and shared layer-stack helper. No live file was modified and no Cargo command was run.
