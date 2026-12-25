# Review of `l3-large-import-stage1.patch` (sha256 d8566423…), raster-content, by reading, 2026-12-24

**Verdict: do not apply yet.** It dry-runs clean on l3 but would not compile, and would not admit large pictures.

## Blockers
1. **The feature stays refused.** `reserved-import/🦀️.rs` `decode_step` already starts with `image_storage::admit_header(bytes)?`, which refuses PNG, JPEG, GIF, BMP, TIFF and WebP above `MAX_IMAGE_PIXELS` (16 MiPx) with `raster.import.extent`. The patch adds its call a few lines further down, so it never sees a large picture. Fix: run the old check only where `admission::picture_header` is `None`, and call `png.admit_header` there.
2. **Missing crate dependencies** (dev-dependencies do not count, rustfmt cannot see it):
   - `raster-import-ingress`: `semio-framework-pixels-tiles` (admission, `pixel_limit`) and `semio_plugin::Fault` in `Refusal::fault`/`admit_header`. Use `semio_framework_diagnostic::Fault` (already a dependency), do not add `semio-plugin`.
   - `raster-editor` (resource-policy): `semio-framework-pixels-tiles`.
   - `raster-diff` (tile-repaint): `semio-framework-pixels-tiles`.
   The tiles crate is not in `[workspace.dependencies]`; use a `path` entry as the dev-dependencies do.
3. **A wrong notice.** `raster.import.extent` now says 67,108,864, but the 16 MiPx ways still raise that code (the old header check, so GIF/BMP/TIFF/WebP after fix 1; `image-store` uses it for the format limit). Give the format limit `raster.import.format-limit` in `image-store` and leave the extent text at 16,777,216, or raise the two under different codes.

## Your three questions
1. Returning the fault before `with_body` is fine once it is the diagnostic `Fault` (`From<Fault> for OriginalTurnFailure` exists; the existing first line does the same).
2. `pixel-source` is used by selection (`select-pixels`) only; the stroke kernel's `validate_extent` is the selection outline; composite takes the tiled branch before its `validate_extent`, so stored layers pass; reopen is changed by your hunk. So none of those stops paint, export or reopen of a stored layer. Not traced: the canvas bounds in `content-render` (line 429).
3. The ceiling is only intersected with the caller's budget (the law shows it), so 256 MiB reserves nothing. It also applies to clipboard admission, which stays bounded by 16 MiPx. Whether the import's caller lends 96 MB per turn is not shown anywhere I read.

## Also
- `image-storage/🧪️tests` (header extent, over-budget PNG) expect the 16 MiPx refusal for PNG; fix 1 must update them.
- `hold` grows wasm memory for good, also when it refuses.
