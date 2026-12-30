# 📓 note-io (2026-12-24)

## On disk
- Export: one placed scene (`🚪️io/🎬️scene`) drives own SVG, PNG, PDF 1.4, DXF and DWG writers (`🚪️io/🖌️render`). Bounds cover negative coordinates, rotation and stroke width; whole, selection and frame.
- Native kind drawing: `🧩️widgets/🖨️export` (wrapping, runs, tables, TeX subset, images, smoothed strokes).
- Markdown, HTML, text, CSV, TSV out (`📤️export/📝️content`) and in (`📥️import/📝️content`), registered through `🔁️interchange`.
- SVG and DXF import fixed, CAD y axis flipped, binary importers size-limited, import ids from a content digest.
- Six leaves moved from upstream mirrors into the v1 mirror.
- Importer moved into the schema crate; `note-guest` is now moving it and `widgets` into their own crates (per-crate source limit).
- Outside my files: `DirPerms`, `FilePerms` added to the `wasm-port` wasi re-export.

## Run
- `check -p semio-s-artifact-note-note-v1 --lib`: exit 0, before the crate split.
- Schema crate tests, filter `io:: content:: export::`: 23 passed, 2 failed (SQLite snapshot; `note-guest` has them).
- v1 lib tests: never ran. First build: 16 compile errors (15 private test helpers, 1 schema constant path), fixed, checked by reading only. Then a broken framework crate; the last queued run was withdrawn.

## Unverified
- Every v1 test: geometry, SVG/PNG/PDF/CAD oracles (usvg, resvg, png, lopdf, dxf), round trips, truncated input.
- The build after the crate split; the last link-filter and `SemioPoint2` import edits.
- `repo` check, `🔒️dependencies.json` users for the new dev-dependencies, guest wasm build with the new PDF dependencies.

## Left
- Run `test -p semio-s-artifact-note-note-v1 --lib -- io::` after `note-describe` is queued and the split is done.
- Links are not carried into SVG or PDF. Widgets outside the native six draw text without face metadata.
- Generator and oracle carrier codecs (`🏭️generator`, `🔮️oracles`) still describe the old export shapes.
