# 📥️ 205: chunk-fed STEP, STL and OBJ decoders

Public interface of `205-chunked-decoders.patch` (applied after stacks B, C, D). Nothing compiled or run.

## Where to import from
| Decoder | Type | Output | Import path |
| --- | --- | --- | --- |
| STL (ascii or binary) | `StlDecoder<S = MeshData>` | `S: StlSink` (`MeshData`, `TriangleMesh`) | `semio_framework_mesh_engine::io::chunked` |
| OBJ | `ObjDecoder` | `MeshData` | `semio_framework_mesh_engine::io::chunked` |
| STL or OBJ for the kernel | `TriangleDecoder` | `TriangleMesh` (f64) | `semio_framework_3d_brep_mesh_io`, re-exported by `semio_framework_3d_brep_engine` |
| STEP | `StepDecode` | `StepDecoded` | `semio_s_artifact_stdio_step_geometry::geometry` |

The trait and its types are re-exported by all three owners. No manifest or lock file changes.

## Common interface
```rust
pub const CHUNK_BYTES: usize = 65_536;

pub struct DecodeLimits { pub maximum_bytes: u64, pub maximum_records: u64, pub maximum_record_bytes: u64 }
impl DecodeLimits {
    pub const UNBOUNDED: Self;
    pub const fn new(maximum_bytes: u64, maximum_records: u64) -> Self; // maximum_record_bytes = 1 MiB
}

pub enum DecodeCode { ByteLimit, RecordLimit, RecordTooLong, ChunkTooLarge, LengthMismatch, Truncated, NotUtf8,
    Syntax, UnresolvedReference, Unsupported, Empty, OutOfMemory, Cancelled, Closed }
impl DecodeCode { pub fn as_str(self) -> &'static str; }
pub struct DecodeError { pub code: DecodeCode, pub offset: u64, pub detail: String } // Display: "<code> at byte <offset>: <detail>"

pub enum DecodePhase { Reading, Building, Complete }
pub struct DecodeProgress { pub phase: DecodePhase, pub bytes_read: u64, pub bytes_declared: u64, pub records: u64, pub work_done: u64, pub work_total: u64 }

pub trait ChunkedDecoder {
    type Output;
    fn push(&mut self, chunk: &[u8]) -> Result<(), DecodeError>;              // one turn, work bounded by the chunk
    fn finish(&mut self, records: usize) -> Result<Option<Self::Output>, DecodeError>; // call until Some
    fn cancel(&mut self);                                                      // releases every buffer
    fn progress(&self) -> DecodeProgress;
    fn peak_bytes(&self) -> u64;                                               // declared upper bound of retained memory
}
pub fn decode_whole<D: ChunkedDecoder>(decoder: D, bytes: &[u8]) -> Result<D::Output, DecodeError>;
```

## Constructors
```rust
StlDecoder::<S>::new(declared_bytes: u64, limits: DecodeLimits) -> Result<Self, DecodeError>
ObjDecoder::new(declared_bytes: u64, limits: DecodeLimits) -> Result<Self, DecodeError>
TriangleDecoder::stl(declared_bytes, limits) / TriangleDecoder::obj(declared_bytes, limits) -> Result<Self, DecodeError>
StepDecode::new(declared_bytes: u64, limits: DecodeLimits) -> Result<Self, DecodeError>

impl StepDecoded {
    pub fn solid_count(&self) -> usize;
    pub fn publish(self, kernel: &mut Brep, unit: StepLengthUnit) -> Result<StepImport, BrepError>; // as import_step_reported
    pub fn publish_solid(self, kernel: &mut Brep) -> Result<(GeometryHandle, Vec<StepAdjustment>), BrepError>; // as import_step_solid
}
```

## Contract
- `declared_bytes` is the exact size of the file. A larger declared size than `maximum_bytes` is refused by `new` (`ByteLimit`). More bytes than declared is `LengthMismatch`; fewer at `finish` is `Truncated`.
- A chunk longer than `CHUNK_BYTES` is `ChunkTooLarge`. Any chunk length from 0 up to it gives the same result.
- The first `finish` closes the input. It answers `Ok(None)` while work remains. `records` bounds the faces built (STEP) or triangulated (OBJ) per call.
- Errors are sticky: every later call returns the same error. After `cancel`: `Cancelled`. After the output was taken: `Closed`.
- `maximum_records`: triangles (STL, OBJ after fan triangulation) or entity instances (STEP). `maximum_record_bytes`: one line (STL, OBJ) or one statement (STEP).
- `offset`: STL and OBJ reading errors give the start of the line or the header field. STEP errors give the start of the statement: the one being read, or during building the face (else solid) being built. Errors without a place (and OBJ building errors) give the byte count read.
- STL: binary if `84 + 50 * count == declared_bytes`, else ascii if the text starts with `solid` (after BOM and space), else binary. The same rule as before.
- Localization is the caller's, keyed by `DecodeCode::as_str()` (`decode.byte-limit`, ...). `detail` is English.

## Peak memory (`peak_bytes`), plus `maximum_record_bytes` capped at declared, plus 64 KiB
| Decoder | Bound |
| --- | --- |
| STL to `MeshData` | 7 x declared (2 x once known to be binary) |
| STL to `TriangleMesh` | 13 x declared (4 x once known to be binary) |
| OBJ | 64 x declared |
| STEP | 64 x declared |

The factors are derived from the smallest possible records, not measured.

## Turns that are not bounded by `records`
OBJ: the closing index check, vertex normals and (for `TriangleDecoder`) the copy to `TriangleMesh`. STEP: solid ordering at the first `finish`, unit resolution at the last, and `publish` (merge into the live model). All are linear in the records.

## Usage
```rust
let mut decoder = TriangleDecoder::stl(total, DecodeLimits::new(64 << 20, 100_000))?;
for leaf in leaves { decoder.push(leaf)?; }                 // one leaf per turn
let mesh = loop { if let Some(mesh) = decoder.finish(1024)? { break mesh; } };
let cursor = MeshImportCursor::from_triangle_mesh(mesh, tolerance)?; // its limit: 100_000 triangles
```

## What the patch reuses and changes
- STEP: `parse_step_entities` now drains the chunk-fed `StepScan`; `StepBuild` is unchanged apart from `current()`. `;` and `/* */` inside strings and comments no longer break statements (the old split did).
- OBJ: lines go into `ObjTextReader` as they arrive; its face turns run in `finish`.
- STL: binary facets share `stl_facet` with `BinaryStlReader`. The ASCII reader and the prefix detector moved from mesh-io to the mesh engine; `TriangleRead::Stl` drains `StlDecoder`.
- The certifying `StepSolidDecode` and the base64 `ObjDecode` and `StlDecode` are not touched.
- A binary STL that is too short now fails at the first `step` of `TriangleRead`, not in its constructor.

## Tests (not run)
Fixtures: `mesh-engine/.../📥️chunked/🧪️tests/🧫️fixtures/🔣️.json`, `step geometry/🧪️tests/🔬️unit/chunked-read.json`. Rust: mesh-engine lib tests, mesh-io lib tests, step geometry lib tests. Oracle: `bun test` on `📥️chunked/🧪️tests/🟦️.test.ts` (three.js loaders). STEP has no third-party oracle, only parity with the whole-text import.

## Open: two crates exceed the 4000 line budget (second reading, not fixed)
Counted with `readRustSourceClosureV1` and `rustSourceCountsV1` (no features, macOS cfg) on stacks B+C+D with 200..205:

| Crate | Lines before 205 | Lines with 205 |
|---|---|---|
| `📐️step/…/📐️geometry` (`semio-s-artifact-stdio-step-geometry`) | 3977 | 4251 |
| `🏗️mesh-engine` | 3543 | 4231 |

The component pass rejects both. It needs a crate split (with lock file entries, so with cargo): the chunked decoders into their own crate, and STEP scanning and chunked reading out of the geometry crate.
