# Two borrowed Canvas2d lanes

**Status:** The unused two-lane SDK and its dedicated tests were removed on coordinator instruction. This note records the explored design, not current production capability. The existing single-lane APIs remain.

Framework implementation adds `CanvasBorrowedLane`, `canvas2d_surface_from_two_borrowed_pages`, and `canvas2d_surface_from_two_borrowed_pages_with_content`. The APIs take independently typed borrowed layer and raster sources, their precomputed whole-lane digests and contiguous segment metadata. They publish one requested page globally per surface, preserve the existing resource owner/key/page protocol, reject invalid extents or excess metadata, and never request an entire source except when that source fits in one page. Overlay remains independently inline as in the existing one-lane seam. The content variant preserves explicit requests and fresh reference pushes and refuses receivers that do not advertise content support, because inlining a manifest would materialize it.

Changed paths:

- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪟️window/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🦀️.rs` (public SDK re-exports)
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪟️window/🧪️tests/🚚️scene-resources/🦀️.rs`

The existing neutral `canvas.json` fixture supplies non-ASCII multi-page data; tests reconstruct both lanes separately and decode with `serde_json`, track page-read lengths and inactive-source accesses, reject a truncated segment, verify fresh content arrives, and verify unsupported receivers are refused. Existing single-lane entry points remain untouched. No new dependencies or lock changes. These tests are present but were not executed: host capacity remains below admission threshold with a long queue. Rust compilation and runtime behavior remain unverified. In particular this seam does not implement native receiver inlining, the staged persistent manifest, or accounting of the current content map and fresh-reference list.
