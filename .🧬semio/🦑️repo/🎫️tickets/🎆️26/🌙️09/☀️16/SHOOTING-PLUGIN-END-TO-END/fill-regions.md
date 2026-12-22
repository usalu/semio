# Kernel 1: fill regions

Exact, merged, seam-free visible regions for the drawing export. Rust `📐️projection/🗺️regions/🦀️.rs` (`pub mod regions`), TypeScript `⚛️react/🔌️host-ports/🗺️fill-regions/🟦️.ts`. Not yet integrated into the SVG exporters.

## API

Rust (`Regions`, `Region { layer, paint, loops: Vec<Vec<[f64; 2]>> }`, `RegionStep { Pending, Finished(Vec<Region>) }`):

```rust
pub fn new(dimensions: (u32, u32)) -> Self
pub fn add_surface(&mut self, points: [[f64; 3]; 3], paint: u32)
pub fn add_translucent(&mut self, points: [[f64; 3]; 3], paint: u32)
pub fn add_boundary(&mut self, points: [[f64; 3]; 2])
pub fn step(&mut self) -> RegionStep
pub fn progress(&self) -> f64
pub fn close_step(&mut self) -> bool
pub fn is_empty(&self) -> bool
```

TypeScript (`Region`, `RegionStep = { state: "pending" } | { state: "finished"; regions }`):

```ts
new Regions(width: number, height: number)
addSurface(points: readonly [Point3, Point3, Point3], paint: number): void
addTranslucent(points: readonly [Point3, Point3, Point3], paint: number): void
addBoundary(points: readonly [Point2 | Point3, Point2 | Point3]): void
step(): RegionStep
progress(): number
closeStep(): boolean
isEmpty(): boolean
```

## Caller contract

- Coordinates are centred pixels, y down, smaller depth nearer.
- Every edge where the visible paint may change must be a boundary: surface outlines, paint changes, intersections of surfaces. Triangle edges are not added by themselves.
- Boundaries are added before the first `step`.
- One `Region` is one edge-connected area: `loops[0]` is the outline (positive shoelace area), the rest are holes (negative). Areas meeting only at a corner are separate regions.
- Layer 0 is opaque. Layers 1.. are translucent, far to near in each face. Draw regions in output order (layer, paint, geometry).

## Design

1. Clip boundaries, add the frame, snap to 1/1024 px (`floor(v·1024 + 0.5)`, the same in both languages).
2. Snap rounding with hot pixels: proper crossings (i128 / BigInt rounding) and endpoints; each segment is routed through every half-open pixel it meets. A grid indexes segments, pixels and edges.
3. Half-edge face traversal; hole cycles find their face by a leftward exact ray.
4. One interior sample per face (halfway from the longest edge to the next edge); nearest opaque surface from a three-level grid. Depth ties (relative 1e-9) go to the smallest paint.
5. Union faces of equal paint per layer, trace the outlines, split pinched cycles. A collinear vertex is removed only if it has degree 2 in the union of all kept edges, so neighbours share exact coordinates.

## Verification

```sh
python3 ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️16/SHOOTING-PLUGIN-END-TO-END/regions-isolation.py"
python3 ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️16/SHOOTING-PLUGIN-END-TO-END/regions-isolation.py" --ignored --nocapture
repo --language=en tools exec --light bun -- test "./🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🔌️host-ports/🧪️tests/🗺️fill-regions/🟦️.ts"
repo --language=en tools exec --light bun -- run "./.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️16/SHOOTING-PLUGIN-END-TO-END/regions-timing.ts"
```

Rust: 6 passed (timing test ignored). TypeScript: 6 passed, including the shared fixture, `polygon-clipping` areas and a `sharp` rasterisation against a depth-sampled reference (0 mismatching interior pixels). `regions-expect.ts` regenerates the fixture.

## Timings

1600×1200, 100 000 triangles, 20 000 boundaries, Apple silicon, load average about 11.

| Scene | Rust -O total (load) | longest step | Bun total (load) | longest step |
|---|---|---|---|---|
| mesh, 2000 regions | 27–39 ms (8–13 ms) | 0.7 ms | 147 ms (67 ms) | 5.5 ms |
| scattered triangles | 73–160 ms (18–42 ms) | 3.7 ms | 398 ms (108 ms) | 7.8 ms |

The scatter scenes of the two languages use different random generators.

## Limits

- Viewport at most 32 768 px per side (keeps TypeScript arithmetic exact).
- A face thinner than the difference between a surface edge and its snapped boundary (about 1/1024 px) takes whatever its single sample sees.
- Steps are bounded by work, not strictly: building vertex stars, the per-layer reset and the final sort are each one linear part, and one long segment or face is not split while crossing, routing or labelling.
- Crossing count drives cost: many long boundaries crossing each other grow quadratically.
- Collinearity is exact on the grid: a snapped T-junction on an oblique edge can leave a vertex 1/1024 px off the line.
- Not run through `cargo`; the TypeScript test is not listed in a project's `runtimeSourceEntries`.
