# React terrain layer at 129×129: JS-side cost

Harness: `⚛️react-layer.ts` (command in its docstring), Node 24 (bun is not on PATH), load average 18–23, median of 15 runs. The mesh payload is synthetic (3.9 MB JSON). Wasm time is not included: the only built wasm (`.cache/b/p/m/browser/prototype/wasm-packages/`) is stale, refuses a 129 grid and has no `set_sun`. Canvas, GPU upload and React commit are not measured.

| Step | Before (ms) | After (ms) |
|---|---|---|
| Stroke: scene JSON to new geometry | 73.3, new session and blank terrain on each of 15 strokes | 13.0, 0 new sessions, 0 blank |
| Sun change (renderer relight) | 36.8 | 1.5 |
| First aspect ramp texture | 76.1 (every switch) | 31.2 (once per ramp), then 0.003 |
| Brush ring, first use after an edit | 33.4 | 1.9 |
| Brush ring, pointer move | 0.24 | 0.27 |
| Scene JSON parse (style + overlays) | 0.6 | 0.9 |
| Mesh `JSON.parse` / arrays to `BufferGeometry` | 8.7 / 1.1 | 10.0 / 0.9 |
| Contour declutter key per frame, 17 / 512 labels | 0.008 / 0.17 | 0.008 / 0.11 (unchanged code) |

Differences in unchanged rows are machine noise.

## Needed in Rust/wasm

- `TerrainSession.terrain_tile_mesh(z, x, y)` returning typed arrays (`Float32Array` positions, normals, four uv sets; `Uint32Array` indices) instead of `terrain_tile_mesh_json`: removes the 3.9 MB string, its serialisation and the 9–10 ms parse, the largest remaining cost of a stroke.
- Return vertex positions and normals separately from the ramp uvs, or keep indices out of an edit answer when the topology is unchanged.
- Pick was not measured in wasm here; see `📓️performance.md` for the native kernel (about 1 µs per ray at 65).
