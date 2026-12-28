# 🐉️ draco lane

`KHR_draco_mesh_compression` primitives are decoded and drawn; the document stays unchanged, so saving is lossless.

## Where

- Decoder: `G/🚪️io/🐉️draco` (crate `semio-s-artifact-stdio-gltf-draco`, no dependencies). `decode(bytes, &[(semantic, unique_id)], &DracoLimits) -> Result<DracoMesh, DracoRefusal>`.
- Glue: `G/🚪️io/🦀️.rs` (`draco_mesh`, `draco_needed`, `draco_source`, `draco_extension`). `decode_accessor` unpacks an accessor without a bufferView that a Draco primitive packs, so bounds, bodies, validation and inferences need nothing else.
- Cache and budget: one decode per distinct input, held with the meshopt results under the shared 512 MiB. A decode may hold what the shared cache leaves free; if that is too little, the cache is emptied and the decode repeated. `DracoMesh::peak` reports the most it held. It is also limited to the triangle and point counts of its accessors.
- Component types: each packed accessor must have the component type of the stream, as the extension requires accessors to match the decompressed data; otherwise `invalid-draco`. Nothing is converted.
- `scene_assembly`: findings in `✅️validate`, the bufferView is part of the mesh content key, `KHR_draco_mesh_compression` is a supported extension.
- A primitive whose accessors carry their own bufferViews (fallback) is read from those and not decoded.

## Supported

Bitstream 2.2 triangle meshes. Metadata is skipped. Sequential connectivity (compressed and plain indices). Edgebreaker with standard and valence traversal, holes, handles, split symbols, attribute seams. Tagged and raw rANS symbols. Depth-first and prediction-degree attribute order. Generic, integer, quantized and octahedral-normal attributes. Difference, parallelogram, constrained multi-parallelogram, portable texture coordinate and geometric normal prediction, with wrap and canonicalized octahedron transforms.

## Refused, by name

| Finding | Cause |
|---|---|
| `unsupported-draco` | version other than 2.2, point cloud, predictive edgebreaker traversal, deprecated prediction schemes (2, 3), non-canonical octahedron transform, 64-bit attribute that is requested, primitive mode other than `TRIANGLES` |
| `invalid-draco` | not a Draco stream, inconsistent or truncated data, missing unique id, accessor counts, component counts or component types that disagree with the stream, a non-finite or beyond-32-bit float position that a prediction needs, no indices accessor |
| `compressed-data-too-large` | over the budget or the declared counts |

`TRIANGLE_STRIP` Draco primitives, which the extension allows, are refused.

## Fixtures and verification

- `draco/draco-fixtures.ts` writes `🐉️draco/🧪️tests/🧫️fixtures/draco.json` (run: `repo <path>`). Streams: `draco3d` 1.5.9 encoder, plus one hand-written stream for what that encoder cannot emit (nested metadata, compressed sequential indices, uncompressed integers). Expected values: `draco3d` decoder only. Large arrays are stored as FNV-1a hashes.
- Meshes: triangle, plane, holes, torus (with metadata), seamed cube, two-part mesh with colours, joints, weights and signed extras, random non-manifold soup, spheres (normals outwards and inwards), and large variants; several speeds, quantizations and both methods.
- `draco/prototype.mjs` is a JavaScript twin of the Rust decoder, written from the same reading of the format. It matches the `draco3d` decoder bit for bit on all 127 generated streams (99 are kept as fixtures, and `types.json` holds the component type case). This verifies the algorithm, **not the Rust**.
- **The Rust is not type-checked and no Rust test ran.** Only `rustc -Zparse-crate-root-only` passed. Crate limits measured after the rework: draco 2210 lines, snapshot 2914 (limit 4000).
- Branches the twin never executed on any stream: plain indices stored as u32 (2^21 points and more), a few octahedron edge cases, zero-length normals.

## Sizes and shapes (`draco/draco-stress.ts`, twin against `draco3d`)

722 of 722 streams match, also after the memory rework: 255, 256, 257, 65535, 65536, 65537 and 300000 points, both methods, speeds 0 to 10, with and without seams and deduplication; 4000 separate pieces, random soups up to 90000 triangles (many split symbols), a fan of valence 20000, up to 127 components. Neither `draco3d` encoder can emit compressed sequential indices, so those are hand-written and reference-decoded. One run stopped after case 708 without printing an error: the host memory guard cancelled the script (pid 42589) at 3090 MB because it ran without a capacity grant. It was not a decoder defect, and three later runs covered all 722 cases. The script now runs each batch in a process of its own; heavy runs go through `repo capacity run --memory=<MB> -- …` (`draco/draco-checks.sh` runs all of them under one 1 GB grant).

`🧫️fixtures/sizes.json` holds digests of 14 hand-written streams at the width limits; the Rust test `index_width_limits_decode_as_the_reference_does` rebuilds those streams itself. Its `encoded` list (parameters and digests of the large encoder cases) is a record only; no Rust test reads it.

## Memory

The budget now counts what is held at once. Indices are `u32`, tables are flat, symbol tables, traversal scratch, per-decoder order arrays, value arrays and seam tables are freed as soon as their stage ends, predictions run in place, attributes are decoded one decoder after another, and an attribute without interior seams gets no table of its own.

Peak for normals, two texture coordinate sets with seams of their own and tangents, points about half the triangles, edgebreaker speed 0 (the worst of the measured settings). Measured on the twin, which makes the same claims as Rust with native sizes, at 100352 and 199712 triangles (110.1 and 109.9 bytes per triangle) and scaled linearly; the Rust itself has not run:

| Triangles | edgebreaker speed 0 | edgebreaker speed 7 | sequential |
|---|---|---|---|
| 1 million | 105 MiB | 86 MiB | 57 MiB |
| 3 million | 315 MiB | 256 MiB | 170 MiB |

Budget: the shared 512 MiB (`MAX_DECODED_VIEW_BYTES`), unchanged. It takes 1 million such triangles with about five times to spare and 3 million with room for some held results, while wasm32 keeps the rest of its 4 GiB for the document, the accessor expansion and the render bodies. Not counted: the compressed input, allocator overhead and the `f64` copy `decode_accessor` makes of one accessor at a time. A mesh that shares no vertices (three points per triangle) costs several times more per triangle and was not measured; 3 million of those are likely refused.

## Dequantization at wide bit counts

No change was needed. Rounding the divisor `2^bits - 1` before the division (draco, Rust) and rounding the quotient once cannot differ: the divisor is exact up to 24 bits, and beyond that the difference is below half a unit in the last place. `draco/draco-quantization.ts` checks 208192 ranges at 1 to 30 bits (0 differ); `draco3d` matched the twin bit for bit on positions at 21 to 28 bits (its JavaScript encoder aborts at 29).

## Fuzzing (`draco/draco-fuzz.ts [seed]`)

Three seeds of 60000 truncated, flipped, spliced and number-inflated variants: every one ended in a result or a named refusal, none in another exception; the slowest took 35 ms (run after the memory rework). The twin refuses where the Rust does, with the same budget claims and the same step limits. A twin cannot show Rust panics: direct indexing was audited, debug-build overflow was reviewed by reading, and `hostile_streams_are_refused_without_panicking` has not run.
- The specification was read only through page summaries, which gave no pseudo-code; details were settled from knowledge of the format and confirmed by the reference decoder.

## Open

- Compile and test (see `🧾️requests.md`).
- Fixed in the glue, not measured: `draco_source` now resumes at the last match, the budget total sums accessors without re-reading every primitive, and the cache is searched newest first by bytes first. Still quadratic in the worst case: accessors visited against primitive order, and the meshopt cache.
- A sparse accessor without a bufferView that no primitive packs still searches all primitives.
- No progress or cancellation inside one decode, as for meshopt.
