# Clean Drawing Contract

A shot drawing is made of clean line chains and merged fill regions. It keeps the layers of the source model, and the user may map them.

## Found in the present exporters

- Fills: one path per triangle, painter-sorted by mean depth and enlarged by 0.5 px to hide seams. Interpenetrating or cyclic faces are drawn wrongly.
- Lines: segments are classified one by one. A hidden span may lie under a visible one, collinear pieces stay separate unless `mergeLines` is on, and no line is drawn where two surfaces intersect.
- Source identity is dropped before the export. The groups name only line classes.

Rust and TypeScript share both defects.

## Shared rules

- Projected coordinates are f64 pixels with the origin at the image centre, y down. Smaller depth is nearer.
- All 2D topology is decided on one integer snap grid of 1/1024 px. After snapping, endpoints are equal or distinct; no later tolerance test decides topology.
- Every kernel works in bounded steps, can be cancelled, and gives the same result for any insertion order.
- One JSON fixture per kernel drives Rust and TypeScript. An established library confirms the expected values.

## Kernel 1: fill regions

Input: projected triangles `(points, paint, opacity)`, boundary segments and viewport bounds. Output: per paint, closed loops with holes.

1. Clip the boundary segments to the viewport, add the viewport frame, snap them and split them at every crossing, T-junction and overlap (snap rounding).
2. Extract the faces of the planar arrangement by half-edge traversal.
3. Label each face with the paint of the nearest opaque triangle at an interior point, or background.
4. Remove each arrangement edge whose two sides have equal labels, and join the rest into loops. Remove collinear vertices.

Neighbouring regions share exact coordinates. No overdraw is used. Transparent surfaces are separate layers above the opaque regions, ordered by depth.

## Kernel 2: line cleanup

Input: classified segments `(points, class, source)`. Output: per class and source, polylines.

1. Snap, and drop zero-length segments.
2. On each carrier line, merge overlaps. Priority is outline, visible, hidden: a lower class keeps only what no higher class covers.
3. Heal flicker: a run shorter than the healing length between two runs of one class takes that class. Isolated fragments below the minimum length are dropped.
4. Chain segments through degree-2 nodes, and through junctions along the straightest pair. Remove collinear vertices.

Dashes run along a whole chain.

## Kernel 3: surface intersections

Input: triangles in world coordinates with a body identity. Output: segments where triangles of different bodies, or non-adjacent triangles of one body, cross. Shared edges and coplanar contact give no segment. A spatial index keeps the pair search near linear.

## Fill style

`shaded` (light per facet, equal colours merge), `flat` (one colour per material) and `tones` (light in a chosen number of steps).

## Layers

Each source layer is a group that holds the class groups. Without a mapping the source name is used. A mapping entry selects a source layer and may set a target name, colour, line weight, fill and visibility. Several sources may map to one target.

### Drawing fields

These join `ShootingDrawing`, its patch, and the `drawing` object of the icon and export request.

| Field | Type | Default | Range |
|---|---|---|---|
| `creaseAngle` | number | 30 | 0 to 180 degrees |
| `intersectionLines` | bool | true | |
| `fillStyle` | `shaded`, `flat`, `tones` | `shaded` | |
| `fillTones` | integer | 3 | 2 to 16 |
| `layerMappings` | list | empty | at most 256 entries, unique `source` |

A mapping entry is `{ source, target?, color?, width?, fillColor?, visible }`. `source` and `target` have 1 to 256 characters, colours are hex, `width` is 0 to 64 and `visible` defaults to true. An absent optional value keeps the drawing's own style. `color` and `width` apply to the visible and outline lines; hidden lines keep the hidden style.

`mergeLines` is removed: lines are always cleaned and chained. A crease is an edge whose faces meet at more than `creaseAngle`. Authored lines and BRep edges are always drawn.

### Source layer of a primitive

The first rule that gives a non-empty name decides. Both renderers use the same fixture.

1. The nearest `extras.layer` string from the node up to the scene root.
2. The outermost named node, skipping nodes that are the only child on the way down from the root.
3. The mesh name, then the material name.
4. The empty name: the drawing has one unnamed source layer.

A `SEMIO_brep` edge may carry `layer`; otherwise it belongs to the unnamed layer. GLB writers in this repository emit `extras.layer` wherever their model has layers.

### SVG structure

`<svg>` holds, in this order:

1. `<g id="background">`.
2. `<g id="fills">` with one group per target layer.
3. `<g id="hidden-lines">`, `<g id="visible-lines">` and `<g id="outline-lines">`, each with one group per target layer.

All fills lie below all lines, so a neighbour's fill never covers a line on a region border. A target group carries `inkscape:groupmode="layer"`, `inkscape:label` and `data-layer` with the layer name, and a unique valid `id`. Targets keep their order of first appearance. A drawing with only the unnamed layer has no target groups.

## Raster drawing

- A raster export has exactly the requested pixel size. The device pixel ratio has no influence.
- Its lines are the vector drawing's own lines, rasterized at that size. There is no second edge pass, so PNG and SVG lines agree in position and width.
- With `fillStyle` `shaded`, the surfaces are the 3D render at that size, anti-aliased. With `flat` or `tones`, the fills are the vector fills, rasterized.
- Surfaces use the same colour transform in PNG, SVG and preview: linear light, then sRGB, without a filmic curve. Ambient, sun and emissive intensity apply everywhere.
- The switches for background, fill and each line class act on PNG as they act on SVG.

## Interaction speed

- Drawing work runs in time slices of at most 4 ms on the interactive thread, or on a worker.
- The last complete drawing stays visible until the next one is complete, and a camera change cancels stale work within one slice.
- View-independent work is done once per model: decoding, welding, face adjacency, creases, surface intersections and BRep payload. A camera change repeats only projection, visibility, cleanup and regions.
- Targets on the reference Mac mini in an optimized build: a new drawing within 100 ms for 10k triangles and within 500 ms for 100k. A benchmark records both.

## Assembly

Both exporters follow these steps, with these constants.

1. **Candidates per mesh.** Boundary edges, creases above `creaseAngle`, smooth silhouettes, authored lines, BRep edges (a mesh with BRep edges gives no mesh creases or boundaries), and surface intersections when `intersectionLines` is on. A candidate keeps the source layer of its primitive; an intersection takes the layer of the first body.
2. **Region boundaries.** Fills need every place where paint can change, whatever the line switches say: mesh boundaries, all silhouettes, edges between triangles of different paint, intersections, and near-plane cuts.
3. **Classification.** Each candidate is projected, clipped and split into hidden, visible and outline spans by the present visibility kernel. Layers with `visible: false` give neither lines nor fills, and do not occlude.
4. **Cleanup.** All classified spans go into one cleanup with a healing length of 0.5 px and a minimum length of 0.25 px. The source is the target layer index. A switched-off class still takes part, so that it hides lower classes, and is dropped from the output.
5. **Paint.** A paint is the target layer, the encoded sRGB colour and the opacity. `shaded` lights each facet with its geometric normal, transformed by the inverse transpose. `tones` rounds the light amount `max(n·l, 0)` to `fillTones` steps. `flat` uses the unlit base colour. `fillColor` of the drawing or the mapping replaces the base colour and is not lit.
6. **Output.** One path per paint and target layer with `fill-rule="evenodd"`; coordinates have at most three decimals. One path per class and target layer for the lines; dashes run along whole chains. Smooth chains from BRep curves and `lineEasing` may use curve commands.
