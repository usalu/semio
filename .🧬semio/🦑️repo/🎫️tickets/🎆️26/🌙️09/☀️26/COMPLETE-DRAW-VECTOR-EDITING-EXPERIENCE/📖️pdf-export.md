# 📖️ Draw PDF export: paints, masks, clips, groups, effects (2026-12-22)

## Shared `📐️scope-geometry` module: conditions for unchanged PDF bytes (2026-12-22, accepted by the coordinator)

For the EPS session ([📜️eps-export.md](📜️eps-export.md), "Shared code"). Its API is not written down there yet.

| Helper (Rust / TS) | Condition |
| --- | --- |
| `hard_outline` / `hardOutline` | same predicate: it decides clip path or soft mask |
| `UNPAINTED`, `apart`, `extend` / `extendSegment` | arcs padded by `2·max(rx,ry)·norm`; the caller passes the stroke pad `width·max(miter,2)·norm` |
| `place` | same operation order |
| `spread`, `scaled` | same as `effect_spread` |
| `reach` | arcs add `2·max(rx,ry)`, `Close` is 0 |
| conic wedge corners and colours | 360 wedges, outer radius `2·reach`, flat colour at the middle angle, same floating-point order |

Stays in the PDF writer: object allocation, stream dictionaries, xref, operator and number tokens, `gray`, `blurred` (hard shadows stay vector, unlike EPS `active`), mesh encoding and byte costs, resolution and pixel caps, fault codes, the stop sort and pattern `/Matrix`.

## Byte records (before the refactor)

`🧵️write/🧪️tests/🧫️fixtures/🔏️digests.json` holds one SHA-256 per case and writer (every `🖼️paints-masks-effects` case and stroke-operator row), with one per header, object and xref tail, so a failure names the first changed object. Two writers, two records: Rust and TS byte equality is not a contract (the effect filters use different float widths and the blurred path allocates object numbers in another order). `SEMIO_RECORD_PDF_DIGESTS=1` adds missing records and never replaces one.

- TS: `🧵️write/🧪️tests/🔏️digests/🟦️.ts`. Record, then compare. **Not run**; the records are empty until then.
- Rust: `🧵️write/🧪️tests/🔏️digests/🦀️.rs`, **not mounted, not compiled**. To mount: in `🧵️write/🧪️tests/🦀️.rs`, after `mod original_vector;`, add `#[path="🔏️digests/🦀️.rs"]` and `mod digests;`; in `🚪️io/📤️export/📦️packages/🦀️rust/Cargo.toml` under `[dev-dependencies]` add `semio-framework-hash = { workspace = true }`.
- No dates or document ids: the writer emits no `/Info`, `/ID` or dates; both tests assert that in every dictionary and write each case twice.
- `🧫️fixtures/🔏️digest-cases.json` (beside the records, so the pixel fixture is untouched) holds the geometry the shared helpers see: arc outlines with thin and wide miter strokes inside a blurred mask (`extend`), clip pairs that are one clip path or a soft mask depending on the arc padding, a rotated, skewed, unevenly scaled outline under a group transform (`place`), conic paint on arcs (`reach`, wedges), and hard and soft shadows (`spread`, `scaled`). Each states a structural premise the tests check before hashing.
- The model has no shadow "spread" value: a hard shadow stays vector and never calls `spread`, so the soft-shadow case is the one that guards it.
- Arc and conic bytes come from each runtime's `sin`/`cos`/`atan2`; a record made on one operating system may differ on another. Untested.
- The records also move when the raster painter or effect filter changes, for the blurred cases.

## Failures and gaps first

- **Nothing is compiled, typechecked or run.** Edited TypeScript only parses (esbuild); the Rust writer and test only have balanced delimiters. No pixel was rendered.
- Rust effect raster: a few small strings (asset ids) are cloned outside the retained-work accounting; the standalone `advance` grants the raster child up to 1 GiB. The owned export's original stock was not checked against a full 4 Mpx effect raster; too small a stock would wait, not fail.
- A clipping mask whose outlines overlap, mix winding rules, number more than 64 or are faded is a vector `/S /Alpha` soft mask. Disjoint outlines (by control-point boxes) under one rule are a clip path.
- Conic paint is 360 flat triangles (1°), as in the SVG writer.
- TS frames a blurred scope one node per turn (Rust one segment per turn).

## Cost and limits (estimated from the formats, not measured)

| Item | File bytes | Working memory |
| --- | --- | --- |
| conic paint | 12 960, plus 10 800 with stop alpha; 1024 layers with translucent conic fill and stroke ≈ 49 MB | negligible |
| image or pattern asset | width × height × 4, once per asset (twice if also used inside a luminance mask) | source only |
| blurred scope | pixels × 4, at most 4 194 304 pixels (≈ 16 MB) per scope | ≈ 72 bytes per pixel in Rust (≈ 300 MB), ≈ 40 in TS |

The owned export admits 25 165 824 bytes. A conic mesh, asset or effect raster that cannot fit is refused before it is built, with `drawing.export.pdf-<conic-mesh | embedded-image | blurred-layer>-limit-exceeded` (notice rows added by a7f4468a8c5650ddb). A scope larger than 4 Mpx is sampled below 2 px per unit instead of refused.

## What the PDF holds

| Drawing | PDF |
| --- | --- |
| linear, radial fill and stroke | shading pattern (`PatternType 2`), stop alpha through a luminosity soft mask |
| conic fill and stroke | free-form triangle mesh shading (`ShadingType 4`) pattern, alpha mesh as soft mask |
| image pattern fill and stroke | tiling pattern with the asset image and its `SMask`, unsmoothed |
| group opacity, blend | isolated transparency form, one `ca`/`CA`/`BM` at its invocation |
| hard clip outlines, disjoint | one clip path inside the group form, points in document units |
| alpha, luminance mask | ExtGState `SMask` `/Alpha` or `/Luminosity`; luminance colours are converted with the canvas coefficients (0.2126, 0.7152, 0.0722) before PDF reads them |
| drop shadow without blur | vector: shadow colour through the content's alpha, offset |
| layer blur, blurred shadow (Rust and TS) | one image of that scope only, filtered by the draw raster job; `PDF_EFFECT_RESOLUTION` = 2 px per unit (less above 4 Mpx); everything else stays vector |

`%PDF-1.4` covers every construct used (transparency, soft masks, blend modes: 1.4; mesh shading: 1.3). The page now declares a `DeviceRGB` transparency group.

## Structure changes

- Object numbers are allocated as needed (were `7 + node * 11`); resource names are the object number (`/X12`, `/G13`, `/S14`, `/P15`).
- Fill and stroke are painted by separate `f` and `S` operators (was `B`).
- An asset used several times is one image XObject (plus its soft mask).
- Progress stays one bounded step per turn, cancellable, with the existing retirement; the TS effect raster runs as a child `RasterSceneJob`.

## Files (under `…/✳️any/🚪️io/📤️export/🧵️serializers/🗿️artifacts/📖️pdf/🔖️1.4/✳️any/🧵️write/`)

- `🦀️.rs`, `🎟️work/🟦️.ts`, `🎟️work/🏗️body/🟦️.ts`
- `🧪️tests/🖼️paints-masks-effects/🟦️.ts` (new), `🧪️tests/🧫️fixtures/🖼️paints-masks-effects.json` (new), `🧪️tests/🦀️.rs` (new test, two resource assertions), `🧪️tests/xref-records.json` (32 → 128 nodes: fewer objects per node now)
- `🧪️tests/🔮️oracle/{🐍️.py,🟦️.ts}`: whole-page rendering

## Checks to run

Tolerance: 6 per channel at interior sample points, PDFium at 1 px per unit, against the PNG painter (TS) and hand-derived colours (TS and Rust).

- `🧵️write/🧪️tests/🖼️paints-masks-effects/🟦️.ts`
- `🧵️write/🧪️tests/🟦️.ts`
- `🧵️write/🎟️work/🧪️tests/owned.test.ts`
- `…/🚪️io/📤️export/🧵️serializers/🧪️tests/✒️stroke-operators/🟦️.ts`
- Rust: the draw export crate, filter `pdf`

## First run (`draw-ts-10.log`) and what changed

- Hang: the TS `layerState` phase selected two new objects in turn, so turns alternated for ever on any layer with its own opacity or blend. The first object is now created without being selected.
- `paintState` is visited again by every paint pass with ink, as the cancellation law lists it.
- Laws that changed rightly: objects are allocated per use. An opaque solid layer is one entry (was 11), and the 8 reserved slots are listed free, so `xref.json` states `7 + nodes + 8`. A shared image is one object, so `xref-records.json` needs 320 layers to span two xref pages.
- Shadow failures: the TS draw raster job had lost its effect support (no `effect` left in `📷️raster/🟦️.ts`), so the PNG reference and the embedded blur raster had no shadow. a38dfb3755ffdd9a3 restored it and fixed a `sceneEffect` bug; not a PDF writer change. Not rerun yet.
