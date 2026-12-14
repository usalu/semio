# Bay Roof boundary and paid layer writer

December 12, 2026 at 3:03 p.m. Pacific.

The latest guarded private candidate is `house-bcf-bay-roof-boundary-layer-planes` with inventory SHA-256 `1843071eb7fdd56884eecca80e35f77c76cd803525ad2f09ae7e667b02fbd658`. It admits the authored Bay Roof footprint, offsets one carrier or miter at a time, preserves the coincident bevel used by the warm offset, then removes the duplicate while flattening the exact bulged edges. The source fixture expects 104 cleaned points and reads the first three in warm order. It reads authored roof thicknesses incrementally to derive the first layer's local bottom and top.

The same candidate adds a staged IFC path to receive source-checked indexed points and triangles, publish Tessellation, emit the definition and same-storey placement, and append the source-key-derived `IFCSLAB` layer occurrence. The roof product now carries the graph seal consumed by the layer writers. This path still needs the in-progress paid triangulation and first-seen mesh vertex indexing before the source can feed it. The original graph fixture has yet to emit rows #1960–1965.

The indexed bulge API now shares the existing chord formula with batch flattening. This supplies a method referenced by the staged slab and roof cursors. The slab ear views had their deferred and triangle read implementations swapped. The simple view now returns empty deferred storage, and the holed view reads the paged deferred and triangle snapshots it already owns. The Bay's collinear boundary point needs that deferred restoration path to preserve warm triangle order.

## Verification

- Guarded inspection verified 214 paths in `20261212T230310904Z-11436-b73clz`. The collision audit parsed 199 Rust files with zero unconditional method collisions in `20261212T230310914Z-11437-cfebvp`. Eighteen targeted Rust files passed a separate syntax parse in `20261212T230310904Z-11435-vctjw8`. Candidate compilation and runtime execution remain open.
- In `20261212T230039544Z-9525-v5ta3i`, the independent boundary oracle derived the coordinates from the authored footprint and matched all 104 distinct serialized coordinates against both SHA-pinned historical IFC captures. In `20261212T225318889Z-4527-4iisds`, the separate historical mesh oracle verified the full ordered 208-point and 412-face digests, checked the layer representation and occurrence, and rejected a flipped first triangle. Neither oracle ran the staged Rust producer.

## Fleet and acceptance

Both exact historical cut holds were renewed to approximately 01:50 UTC. The replacement holder reported both cuts held in `20261212T225002994Z-1596-thk7bd`. Both holders were verified concurrently against both registry entries before the old owned holder was retired in `20261212T225028845Z-2131-glzwfn`. No shared source or daemon was overwritten. At 23:03 UTC, the fleet reported zero ready workers, two working, eleven silent, five offline and one absent with an incomplete reader. Terra High worked on the roof geometry and occurrence writer, and Terra Low checked historical output and the mesh seam.

The next checkpoint is the same paid ear continuation for the Bay cap, followed by alternating cap faces, side faces, and first-seen vertex indexing. Roofs after the first layer, later entities and relationships, production mounting, and fresh hosted/WASM, Stdio, WGPU, IFC–BCF GUID selection, and full cold House acceptance remain open.

[Authored boundary oracle](./verify-bay-roof-boundary.py) · [Historical mesh oracle](./bay-roof-mesh-oracle.md) · [Previous slab and roof checkpoint](./bim-house-slabs-first-roof-2248.md)
