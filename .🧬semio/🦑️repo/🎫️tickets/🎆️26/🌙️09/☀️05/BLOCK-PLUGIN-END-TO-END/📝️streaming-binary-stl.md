# Bounded binary STL producer

Common Puzzle assembly now exposes `stream_stl::BinaryStlWriter`, separate from existing product export. It writes the binary STL header and one 50-byte triangle record at a time into caller-owned slices. The caller supplies the exact `u32` triangle count, finite uniform scale, and triangles; it drains each pending record before supplying the next. The writer validates finite and f32-representable scaled coordinates, computes face normals from the output vertices, emits zero normals for degenerate triangles, refuses over-count and incomplete output, and reports the exact total as a `u64`. It stores no triangle pages and performs no I/O. Caller owns backpressure, progress, cancellation, input validation beyond coordinate representation, transforms and final publication.

The language-neutral `binary-stl-stream.json` fixture contains two triangles and exact binary STL bytes. The local `stl-three-oracle.mjs` independently parsed those fixture bytes with Three.js `STLLoader`, checked scaled vertices, normals and triangle count, and passed. Rust tests compare streamed output at several chunk sizes against those bytes and use the independent `stl_io` reader, plus invalid and boundary cases. Those Rust tests were not run; the Three.js pass verifies the fixture, not runtime writer output. No Puzzle5D export integration or mounted test is claimed.

Changed product/test paths relative to `✏️s/🔌️plugins/🧩️puzzle`: `🔨️modules/🧩️assembly/🦀️.rs`, `🔨️modules/🧩️assembly/🧊️stream-stl.rs`, `🔨️modules/🧩️assembly/🧪️tests/🔬️unit/🦀️.rs`, `🔨️modules/🧩️assembly/🧪️tests/🧫️fixtures/binary-stl-stream.json`. The retained `stl-three-oracle.mjs` script is in this ticket.


## GLB triangle to STL pump

`glb_stl_pump::StreamingStlPump` coordinates one `GlbTriangleCursor` and the fixed-memory binary STL writer. The caller declares the exact total face count and positive finite units per metre, admits primitive cursors in order, serves each exact next byte range and drains caller-owned output slices. The pump refuses excess or incomplete face counts and becomes unusable after an input or writer error. It retains neither source pages nor emitted output, and does not own job grants, cancellation, I/O, scene planning or publication. Puzzle STL uses 1000 units per metre.

The neutral `glb-stl-pump.json` fixture joins an indexed GLB triangle, two ordered primitive instances, transformed Z-up positions in millimetres and exact STL bytes. `glb-stl-pump-three-oracle.mjs` independently decoded the GLB source accessors and parsed fixture STL through Three STLLoader; it passed for two faces and normals. The Rust pump test drives 25 source/output page-size combinations and independently parses produced STL through `stl_io`, with count and source-offset failure tests. Rust tests were not run; Three validated fixture bytes and not the Rust pump. This module is not integrated into a product export.

Additional paths relative to the Puzzle plugin root: `🔨️modules/🧩️assembly/🧵️glb-stl-pump.rs`, `🔨️modules/🧩️assembly/🧪️tests/🔬️pump-stl/🦀️.rs`, `🔨️modules/🧩️assembly/🧪️tests/🧫️fixtures/glb-stl-pump.json`, and the assembly root mount. The Three oracle script is retained in this ticket.


## Retained output sink

The separate Puzzle5D retained module `📤️stl-output-sink/🦀️.rs` owns a generic `StlByteProducer` contract and `StlOutputSink`. The caller admits an exact total and limit with `begin_original`, drives `next_demand` and `advance` under the same Source, transfers the sealed queue with `take`, and continues controlled `close_step` until terminal. It maintains at most one staging Vec of up to the framework 4 KiB chunk size; queue birth, page allocation with actual-capacity accounting, chunk transfer and seal use the original Source APIs. The caller implements the local producer trait for the triangle/STL pump and retains all source and producer ownership. The sink itself is not wired into the product job.

The neutral fixture includes decision cases and a 9,000-byte stream with expected 4096/4096/808 chunks. An independent Python chunk oracle verified complete bytes and chunk sizes. Rust Source harness tests are authored for denied birth, NeedInput resume, funded multi-chunk output and transfer, controlled sink and queue retirement, and cancellation with a partial page. The retained crate now enables `semio-framework-job/testkit` as a dev dependency. These Rust tests have not run, and the Source accounting and runtime behavior are not claimed verified. Product integration, live source custody and native/guest admission remain open.

Changed paths under the Puzzle5D any subset: `✏️editor/🧵️retained/🦀️.rs`, `✏️editor/🧵️retained/📤️stl-output-sink/🦀️.rs`, `✏️editor/🧵️retained/📤️stl-output-sink/🧪️tests/🦀️.rs`, `✏️editor/🧵️retained/📤️stl-output-sink/🧪️tests/🔣️.json`, and `✏️editor/🧵️retained/📦️packages/🦀️rust/Cargo.toml`.


## Reusable scene and multi-piece preflight

`OwnedSceneTriangles::advance` now performs one node or primitive transition and reports `Progress`, `Primitive` or `Complete`. It does not allocate during traversal. `OwnedPiecePreflight` validates the actual pose and counts each surface primitive incrementally. Its completed `finish` returns the original parsed scene, exact piece summary and a separate `SceneTraversalRetirement` owner; an incomplete finish returns the original preflight unchanged. `OwnedSceneTriangles::finish` likewise returns the scene and traversal owner only after traversal completion. `StlAssemblyCount` atomically checks and accumulates piece counts, surface faces, non-surface losses and materials, with exact binary STL byte size.

For Source-funded construction, `scene.traversal_workspace()` starts with empty storage. Caller pays `SceneTraversalWorkspace::birth_demand`, repeatedly executes `prepare_step` under the Source effect quoted by `next_demand`, and retains the actual allocation receipts. A ready workspace moves into `OwnedPiecePreflight::new_prepared` or `scene.into_placed_with_workspace` only after the caller pays the matching fixed owner move quote. Failed admission returns both original scene and workspace. Caller pays each `advance_demand`, fuel and returned owner move, and retires `SceneTraversalRetirement` under the same Source before using the recovered scene for another pose. The convenience constructors allocate synchronously and are not the paid product path.

The neutral `stl-multi-piece-plan.json` covers two poses including mirrored scale, repeated node mesh instances and non-surface losses. Independent Python JSON traversal verified each count and the 284-byte total. The authored Rust tests compare against a third-party `gltf` traversal, test source-effect workspace preparation and retirement, invalid poses, atomic overflow and reusable ownership; they have not run. No product job or runtime admission pass is claimed. The common assembly crate adds `semio-framework-job/testkit` as a dev-only dependency.

Changed paths relative to the Puzzle plugin root: `🔨️modules/🧩️assembly/🪟️glb-scene.rs`, `🔨️modules/🧩️assembly/🧪️tests/🧫️fixtures/stl-multi-piece-plan.json`, and `🔨️modules/🧩️assembly/📦️packages/🦀️rust/Cargo.toml`.


## Source-funded typed scene preparation

`glb_triangles::scene::prepare::GlbScenePreparation` accepts an already owned typed `GltfDocument` and checked BIN chunk. `begin_original` validates constant-time document/BIN prerequisites and adopts the document only after a same-Source grant; rejection leaves the original slot untouched. The caller repeatedly pays `next_demand` and calls `advance`, then funds `take_scene` and separately retires the preparation owner. Cancellation and errors retain untransferred document, spans, labels, roots and marks for controlled retirement. The typed document is explicitly re-exported by the scene module.

The existing asset version checker advances one byte per turn. Span counting, position attribute search, numeric validation, label admission, root selection and inferred-parent scanning advance at most one item per turn. Position and index numeric validation now share the allocation-free `numeric_accessor_span` with the existing synchronous metadata path. Vector and label allocation are Source-effect funded with actual capacity receipts; each contiguous plan backing has a 65,536-byte cap and refuses larger requests. Inferred-root marks transfer into the scene owner for later controlled retirement. This is a bounded current implementation, not a fully paged metadata index: large span/root directories refuse rather than spill into pages.

The neutral `scene-preparation.json` fixture is checked independently by Python against the actual GLB metadata, explicit and inferred roots, span count and face count. Rust Source harness tests are authored for denied grant and document custody, explicit/inferred roots, completion and transfer, invalid BIN and cancellation retirement. They are unrun; neither paid Source runtime nor product integration is claimed. Common assembly now depends on existing `semio-framework-job` for Source binding.

Changed paths relative to the Puzzle plugin root: `🔨️modules/🧩️assembly/📖️glb-ranges.rs`, `🔨️modules/🧩️assembly/🪟️glb-scene.rs`, new `🔨️modules/🧩️assembly/🧰️glb-scene-prepare.rs`, `🔨️modules/🧩️assembly/🧪️tests/🧫️fixtures/scene-preparation.json`, and `🔨️modules/🧩️assembly/📦️packages/🦀️rust/Cargo.toml`.
