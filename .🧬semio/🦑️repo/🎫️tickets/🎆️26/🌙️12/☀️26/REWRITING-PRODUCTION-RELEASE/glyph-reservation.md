# Glyph shelf reservation

The rasterizer preflights alpha allocations with the same shelf function used by `pack_glyph`; `pack_glyph` commits cursor, pixels, dirty flags and glyph map only after admission. The new reservation validates source size, channels, target capacity and cursor bounds, rejects arithmetic overflow, reserves a transparent one-pixel outer/glyph border, wraps shelves and returns new state without mutating input. Empty glyphs consume no atlas area. Separate alpha and RGBA pages follow the same rules.

Language-neutral `📦️shelf-reservation/vectors.txt` supplies placement, wrapping, color, full, malformed bitmap, undersized page and empty cases to the module test. Existing renderer integration coverage `🧰️framework/🔨️modules/🖱️ui/🧪️tests/🔬️targets-wgpu-text-renderer/🦀️.rs` checks full-page refusal across layout methods. The referenced rasterization and packing unit test modules were created exclusively. They cover invalid size, full-page refusal and read-only probing without changes to pixels, cursors or caches; successful independent alpha/RGBA copies; and malformed/full pack refusal without mutation.

Standalone `repo tools exec --light rustc -- --edition=2021 --test ...` required a 3,584 MB capacity grant despite the light flag; it was cancelled while queued to unblock the release-critical Cargo request.

The pure shelf test uses the ticket input `shelf-test.rs` to nest the module, respecting `pub(super)`. Its repo rustc session was cancelled before compilation to unblock the release-critical Cargo request; the integration tests have not run. No third-party packing oracle is installed.

## Missing widget cursors

`🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/🪀️widgets/🧰️kit/🦀️.rs:512` declares and reexports the absent `📏️glyph-cursor/🦀️.rs` and its `GlyphBoundsCursor`, `GlyphBoundsStep` and `GlyphBoundsToken`. Repository-wide searches found no callers, test fixtures or documentation of these types; only existing synchronous `text_face_affine_bounds_on` at line 477 and its affine-quad tests provide related behavior, not a cursor API contract. The immediately following `📷️fit-cursor/🦀️.rs` and its reexports are also missing, likewise without repository Rust callers. No cursor source was created because the requested real semantics are not established. `repo claim who` reported no editor but warned its claim store had thousands of unprocessed events, so the result may be stale.
