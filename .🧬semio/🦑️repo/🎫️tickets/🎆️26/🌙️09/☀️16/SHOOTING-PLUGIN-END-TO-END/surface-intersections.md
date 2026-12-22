# ✂️ Surface intersections (Kernel 3)

Built in Rust (`IconRenderHost/📐️projection/✂️intersections`) and TypeScript (`react/🔌️host-ports/✂️surface-intersections`). Not yet wired into an exporter.

## Design

- `insert` canonicalises the vertex order and drops non-finite and degenerate triangles (their index is still counted).
- Broad phase: Morton codes, incremental merge sort, implicit bounding box hierarchy. Every phase works in bounded steps.
- Narrow phase: coordinates local to the pair's first vertex, plane distances classified with the tolerance `max(1e-7 · shorter longest edge, 16 ε · max |coordinate|)`, both triangles cut to the other plane, overlap on the common line.
- No segment: two or more shared vertex positions, coplanar pair, overlap not longer than the tolerance.
- `bodies`/`triangles` are ordered by body, then geometry. Emission order depends only on the set of triangles.
- Default limits: 2,000,000 triangles, 500,000,000 work units, 1,000,000 segments. A failure is permanent.

## Verification

| Command (repository root) | Result |
| --- | --- |
| `python3 <ticket>/intersections-native-tests.py` | 5 passed |
| `repo --language=en tools exec --light bun -- test "./…/IconRenderHost/🧪️tests/✂️surface-intersections/🟦️.ts"` | 4 passed, 975 assertions |
| `tsc --noEmit --strict --noUncheckedIndexedAccess` on module and test | clean |

Fixture: `📐️projection/🧪️tests/🧫️fixtures/✂️intersections/🔣️.json` (13 cases), written by `intersections-fixture.py`. Oracle: brute force with three-mesh-bvh `ExtendedTriangle.intersectsTriangle`, with the same degenerate, adjacency and coplanar exclusions; segment count, endpoints and total length agree on every case.

## Timings (loaded 16 GB Mac, load average about 12)

| Scene | Rust `-O` | Bun |
| --- | --- | --- |
| 100,050 triangles, 50 standing walls, 4,416 steps | 61–117 ms, longest step 0.07–2.8 ms | 455 ms, longest step 2 ms |
| 100,000 stacked near-identical triangles to `WorkLimit` | not measured | 13.2 s, longest step 110 ms (cause not isolated) |

## Limits of the result

- A contact line split by diagonals arrives as several collinear pieces, and may arrive more than once (several triangle pairs, or a line along a shared diagonal). Kernel 2 line cleanup must merge them.
- Triangles sharing two vertex positions give nothing, also across bodies: a wall standing exactly on a floor diagonal, with coinciding end vertices, gets no line.
- A contact along mesh edges (edge on edge, T-junction) is reported and duplicates that edge.
- Faces that should be coplanar but are noisier than the tolerance may report crossing lines.
- `insert` after the first `step` is refused.

## Open for the integrator

The new TypeScript test is not listed in the Shooting `📋️project.json` `runtimeSourceEntries` or `📜️script.ts`.
