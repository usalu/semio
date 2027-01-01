# Puzzle5D selected assembly geometry

The product export route is `Puzzle5dExportWork::step` → `puzzle5d_export_publication` → format-specific assembly → `mesh_bytes`. Current document `semio-blob:` references are unavailable to `mesh_bytes`; no range session was previously requested, and absent bytes became a box. Assembly now borrows caller-provided geometry via `export_snapshot_assembly_with_bytes`, preserving packaged/data URL resolution, and the command publication exposes the same seam. It errors for missing selected representation, missing selected or retained bytes, and unreadable selected geometry instead of silently producing a box. Standalone format serializers inherit the same refusal.

The neutral `selection.json` fixture and Rust unit exercise selected secondary geometry supplied through the seam, absent and corrupt bytes, invalid selection, and independent `gltf` parsing. A Python standard-library independent JSON check verified the fixture selection and triangle glTF asset/version and position count; this does not execute Rust. No native test was started because the coordinator already has a queued scoped Rust test and the machine is below memory and disk admission thresholds.

Full product hydration remains open. `Puzzle5dExportWork` still supplies no byte map. Framework current-range session is being authored separately by the coordinator. A correct integration must capture document operation authority, request bounded ranges, retain paid pages across distinct meshes with cancellation and release, and pass geometry to the seam. `Piece::geometry` and the current assembly parser require contiguous full bytes and run synchronously, so a paid paged source cannot yet process the production 1.44 MB mesh without an incremental/paged parser and serializer or an honestly enforced size refusal. No production export completion is claimed.

Changed files under `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🖐️5d/🏅️standards/🔖️1/🪆️subsets/✳️any`:

- `🚪️io/🧊️assembly/🦀️.rs`
- `🚪️io/🧊️assembly/🧪️tests/🔬️unit/🦀️.rs`
- `🚪️io/🧊️assembly/🧪️tests/🧫️fixtures/selection.json`
- `✏️editor/🎮️commands/📤️export-snapshot/🦀️.rs`


## Range authority and bounded GLB framing

The Puzzle5D factory declares `exportSnapshot` as its sole document-original-read tool; an existing unit suite asserts this. The retained export command has no range/resume/close state machine yet and continues to refuse unavailable retained meshes.

The SDK range session was inspected: it captures the operation identity and revision, admits bounded pages, retires each receiver before exposing the page, and cancels outstanding requests and retires replies, host and wake during close. This is source inspection only. Its tests currently cover extent and reply-size predicates, not an actual host roundtrip, cancellation or release. Native WGPU currently refuses the effect.

Assembly now includes a range-driven GLB framing scanner in `🔨️modules/🧩️assembly/📖️glb-ranges.rs`, mounted in `🔨️modules/🧩️assembly/🦀️.rs`. It inspects only 12-byte and 8-byte headers, validates GLB extent, version, alignment and JSON-first framing, and yields source payload offsets. The neutral `glb-ranges.json` fixture and Rust unit exercise the scanner and independent glTF parser; Python struct and JSON independently checked the fixture. The Rust test was not run. This scanner does not parse GLB JSON or geometry, own byte pages, serialize an assembly, or change the export route.

Further required work: paid page collection for multiple URLs, operation-scoped range resume and cancellation, a resumable paged glTF decoder, incremental geometry and output writing, and web/native host admission tests. The existing assembly decoder requires a contiguous source slice and materializes all geometry synchronously.

Additional changed paths relative to `✏️s/🔌️plugins/🧩️puzzle`: `🔨️modules/🧩️assembly/📖️glb-ranges.rs`, `🔨️modules/🧩️assembly/🦀️.rs`, `🔨️modules/🧩️assembly/🧪️tests/🔬️unit/🦀️.rs`, `🔨️modules/🧩️assembly/🧪️tests/🧫️fixtures/glb-ranges.json`, plus `🗿️artifacts/🖐️5d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🔧️play-app-retained-commands-and-tool-proofs/🦀️.rs` and its editor unit test `🔌️in-port-and-lane-verbs/🦀️.rs`.

The unreadable-geometry guard also covers implicit catalog defaults that resolve to `semio-blob:`; the Rust test includes a corrupt implicit retained mesh regression. This is not yet a native test pass.


## GLB accessor range planning

`glb_ranges::mesh_accessor_ranges` now parses separately supplied JSON metadata through the existing first-party glTF document reader, without fetching BIN payload bytes. It limits JSON input to 65,536 bytes, requires one embedded BIN buffer and validates primitive accessor shapes, count agreement, checked offset and length arithmetic, view and buffer bounds, alignment, strides and component layout. It returns physical BIN offsets, span lengths, element widths, stride, count, component code and normalization for each supported primitive accessor. POSITION, NORMAL, TEXCOORD_0, COLOR_0 and indices are planned. Sparse accessors, matrices, external or multiple buffers, skins, animation, required extensions, extension-backed primitive/view/accessor data, unknown attributes and unsupported topology explicitly fail. It does not decode element values, check their finiteness or index bounds, process materials or image data, schedule paid work, or integrate with the product export. JSON parsing and output allocation remain synchronous under a bounded input, and the caller must use a BIN chunk from the same framed source.

The new neutral `🔨️modules/🧩️assembly/🧪️tests/🧫️fixtures/glb-accessors.json` contains a real indexed triangle. Python struct and JSON independently verified positions, indices and expected physical spans. The Rust test exercises the `gltf` third-party reader, stride and invalid bounds/external/sparse cases; it was not run and no native or guest admission is claimed. Remaining work includes resumable paid metadata parsing and range ownership, component and index decoding, transforms, materials, serializer output and host integration.


## Resumable accessor components

`AccessorCursor` in the common GLB range module validates a `MeshAccessorRange`, then exposes `next_offset` and `advance` for bounded input fragments. It holds at most four pending bytes, checks exact absolute source offsets and range overflow, skips stride gaps, and emits one element/component/value at a time. It decodes all glTF scalar component types and normalized signed/unsigned byte and short values. Nonfinite geometry values and out-of-range indices remain the semantic consumer responsibility. It does not own host page requests, buffers, cancellation, geometry accumulation, transforms or serialization.

The language-neutral `🔨️modules/🧩️assembly/🧪️tests/🧫️fixtures/accessor-stream.json` covers interleaved floats, signed and unsigned normalization, u16 indices and u32 values. An independent Python `struct` oracle passed all six cases. Rust tests feed 1-, 2- and 7-byte slices, check scalar positions and wrong/overflow offsets, and compare the indexed triangle with the independent `gltf` reader. These tests are authored but have not run. No product job or runtime verification is claimed.


## Per-mesh declaration footprints

A proven contiguous-writer admission bound is not yet available: assembly traverses scene instances, clones transformed geometry and materials/textures, expands topology, and calls format-specific serializers with allocations and output not bounded solely by accessor declarations. The mounted command was not changed or gated.

`mesh_geometry_footprints` now summarizes checked planned accessors per declared mesh: primitive and vertex counts, explicit and implicit index counts, decoded scalar counts, and summed source span bytes. It rejects malformed ranges, duplicate semantics, inconsistent vertex counts and arithmetic overflow. Span totals count shared or overlapping references repeatedly; these are source-declaration counts before scene instances, not output byte counts, memory demand, actual index validity or a writer admission proof.

The neutral indexed triangle fixture states its exact footprint; independent Python struct/JSON checked it. Rust tests compare vertex and index counts with the independent `gltf` reader and cover shared spans, implicit indices, duplicate semantics and overflow; they are authored but not run. Changes are in `🔨️modules/🧩️assembly/📖️glb-ranges.rs`, `🔨️modules/🧩️assembly/🧪️tests/🔬️unit/🦀️.rs`, and `🔨️modules/🧩️assembly/🧪️tests/🧫️fixtures/glb-accessors.json` relative to the Puzzle plugin root.
