# 🔡️ CFF outlines in the framework font reader

## State
**Written, not compiled and not tested.** The one fleet call (`fleet run test-file` on the CFF TypeScript test) was refused with `no-cut` (no live replica cut); blocker `g1-m10-685`. No local test, typecheck or build was run because of the test hold. Nothing here is verified against the TypeScript or Rust compiler.

The only executed code is the fixture author (`🧪️inputs/author-cff-fixtures.mjs`), which uses opentype.js alone. It confirmed that opentype.js reads the synthetic fonts and Libertinus, and produced the expectations.

## What a user can do
Nothing new in Draw yet. The font reader accepts `OTTO` (CFF 1) fonts and the framework catalog offers `Libertinus Serif` and `Libertinus Serif Italic`. Draw needs the schema owner's family and italic field.

## Files (under `🧰️framework/🔨️modules/◻️2d/📝️text/🔤️font`)
- New `🔡️cff/{🦀️.rs,🟦️.ts}`: header, INDEX, DICTs, charset, FDSelect/FDArray, subroutines, Type 2 interpreter (path, flex, hint operators, implicit width, `endchar` with accent composition, FontMatrix).
- `🦀️.rs`, `🟦️.ts`: `FontFace` `long_loca/loca/glyf` replaced by `outlines: TrueType | Cff`; `OTTO` admitted.
- `🧵️outline/{🦀️.rs,🟦️.ts}`: CFF branch, same grants, cancellation and point/contour/segment limits.
- `🧵️run/{🦀️.rs,🟦️.ts}`: cubic segments placed into runs.
- `📇️catalog/{🦀️.rs,🟦️.ts}`, its policy fixture and schema: two families over the compiler-world OTFs (not copied).
- Tests: `🔡️cff/🧪️tests/{🦀️.rs,🟦️.ts,🧫️fixtures/🔣️.json}`, imported by `🧪️tests/🟦️.ts`.

## Test coverage (written, not run)
- Every glyph of both Libertinus faces: opentype.js 1.3.4 (TypeScript), ttf-parser (Rust), plus shared segment totals.
- ` éÄñÅgß` through cmap, including the empty space glyph.
- Synthetic fonts: all path and flex operators, hints and masks, local and global subroutines, CID, accent composition, FontMatrix, empty glyph.
- Malformed input: shared error messages, every prefix and single-byte corruptions of the synthetic fonts, truncated Libertinus, per-glyph work ceiling 200000.
- Libertinus pair kerning (GPOS): opentype.js (TypeScript), rustybuzz (Rust). The kerning reader itself was not changed.

## Outline consumers (read, not run)
Run placement handled only quadratics; it now handles cubics in both languages. Paragraph placement, scene copy, paint bounds, raster (PNG), SVG and PDF writers already branch on both quadratic and cubic. DXF/DWG export text nodes rather than outlines.

## Untrusted input
Typed `CffError` with identical messages in both languages. Limits: operand stack 48, subroutine depth 10, 131072 tokens per glyph, 96 hints, DICT 4096 bytes. The interpreter holds fixed or bounded state.

## Deliberately refused
Type 2 arithmetic and storage operators (typed error), CFF2, font collections, accent composition over the Expert charsets or in CID fonts.

## Open
- Run: `🔡️cff/🧪️tests/🟦️.ts`; the Rust tests of `semio-framework-2d-text-font`, `-catalog`, `-run`, `-shape`; the existing font TypeScript tests (`FontFace` shape and catalog family count changed).
- Libertinus shaping beyond simple Latin (GSUB `mark` uses a mark filtering set) is untested.
- Draw: add the family to `DrawingFontFamily` (TS, Rust, JSON), map italic to `Libertinus Serif Italic`, grow `catalog`/`fonts` `[_;4]` in `🎬️scene/🔤️text`.
