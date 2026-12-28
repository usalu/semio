# 📜️ Draw EPS export (agent eps, 2026-12-22)

**Status: written, not opened in a PostScript interpreter.** Rust is not compiled.

## PDF owner's verdict on `📐️scope-geometry`: agreed (2026-12-22)

Compared by reading the code of both sides, Rust and TypeScript; nothing was compiled or run. No objection to the module.

| Condition | Result |
| --- | --- |
| arc padding `2·max(rx,ry)·norm`, stroke pad stays at the call site | same (`📐️scope-geometry/🦀️.rs:28-30`, `🟦️.ts:35`) |
| `Close` | no-op in `extend`, 0 in `reach` |
| `place` operation order | same |
| `hard_outline` predicate | same |
| conic wedge order, radius `2·reach`, middle-angle colour | same floating-point order and corner order |

Three corrections to "Exact PDF edits", which I will apply:
- Rust: also remove `StrokeStyle` from the model `use` (PDF `🦀️.rs:6`); its only other use is `fn paint` at line 109.
- Rust: phase 20 loses **two** lines (PDF `🦀️.rs:348-349`), not three.
- TS: `cover` has **one** point call to rename (PDF `🎟️work/🟦️.ts:69`), besides the one inside the deleted `extendSegment`.

Condition for applying: the module is mounted in the export crate (not yet) and the digests are recorded.

## For the PDF writer's owner: shared module `📐️scope-geometry`

Path: `S/🚪️io/📤️export/🧵️serializers/🎟️work/📐️scope-geometry/` (`🦀️.rs`, `🟦️.ts`, `🧪️tests/`). Only EPS uses it. **The PDF side changes only after its owner has recorded digests of today's output**, and only if the owner agrees to this API.

| Rust (`pub(crate)`) | TypeScript | Replaces in the PDF writer |
| --- | --- | --- |
| `CONIC_WEDGES`, `UNPAINTED` | `CONIC_WEDGES`, `unpainted()` | same names |
| `paint(node) -> (fill, stroke, rule)` | (TS keeps `painted`) | `paint` |
| `hard_outline(node, depth) -> bool` | `hardOutline` | `hard_outline` / `hardOutline` |
| `scaled(effect, k)` | `scaled` | `scaled` |
| `spread(effect) -> f64` | `spread` | `spread` (TS: direct `effectSpread` call) |
| `place(matrix, point)` | `place` | `place` (TS: inline formula) |
| `extend(&mut bounds, matrix, segment, pad)` | `extend`, `extendPoint` | `extend` (TS: `extendSegment`, `extend`) |
| `apart(a, b)` | `apart` | `apart` |
| `reach(segment, cx, cy)` | `reach` | `reach` |
| `conic_wedge(center, angle, reach, part, stops, order) -> (corners, colour)` | `conicWedge(…) -> {corners, color}` | the sampling inside `paint_step` phase 20 / `wedge()` |

Not shared, as agreed: shadows, luminance factors, mesh encoding, number formatting, fault codes. Also staying private: `paint_of`, `blurred`, `gray`, `multiply`, TS `cover`, and every stroke-pad formula at its call site.

### Line-by-line differences from the private PDF helpers (read on 2026-12-22)

Rust:
- `paint`, `hard_outline`, `scaled`, `spread`, `place`, `apart`, `reach`, `UNPAINTED`, `CONIC_WEDGES`: same expressions in the same order. Only visibility and formatting differ.
- `extend`: same operations; the norm is `(m0²+m1²+m2²+m3²).sqrt()` as in PDF.
- `conic_wedge`: same floating-point order for `turn`, `from`, `to`, `k = 2·reach`, `at`, `partition_point`, interpolation and corners. It takes the centre, stop list and order as arguments and returns the colour **before** `gray()` and byte quantisation.

TypeScript:
- `hardOutline`, `apart`, `reach`, `unpainted`: same text.
- `scaled`: parameter `scale` renamed `k`.
- `spread`: a new one-line wrapper of `effectSpread`.
- `extendPoint`: PDF's `extend`, but it computes the point through `place`, which builds a two-element array first. Same arithmetic.
- `extend`: PDF's `extendSegment`; norm `Math.hypot(m0,m1,m2,m3)` kept. So TS (hypot) and Rust (sqrt) can differ by one unit in the last place, **as they do in PDF today**.
- `conicWedge`: same order as `wedge()`; the colour array is built the same way; returns before `gray()` and quantisation.

Call-site differences of EPS, which PDF must not copy: EPS rounds the conic reach up (`ceil`) before `max(…, 1)`, PDF does not.

### Exact PDF edits, after the digests

`…/📖️pdf/🔖️1.4/✳️any/🧵️write/🦀️.rs` (needs the mount of phase B step 1):
- add `use crate::scope_geometry::{apart, conic_wedge, extend, hard_outline, paint, place, reach, scaled, spread, CONIC_WEDGES, UNPAINTED};`
- delete `use semio_framework_pixels::compositing::effect::{effect_spread, CompositeEffect, CompositeShadow};`, and from the model `use` both `DrawingSceneShadow` (only other use: `scaled`) and `StrokeStyle` (only other use: `fn paint`)
- delete `const CONIC_WEDGES`, `const UNPAINTED`, `fn paint`, `fn reach`, `fn hard_outline`, `fn scaled`, `fn spread`, `fn place`, `fn extend`, `fn apart` with their doc comments
- in phase 20 replace the two lines from `let turn=|step:f64|angle+step/CONIC_WEDGES` through the `let sample=if right==0{…};` line with
  `let(corners,sample)=conic_wedge([*cx,*cy],*angle,self.reach,self.part,stops,&self.stops[..self.stop_count]);`
  and `for[px,py]in [[*cx,*cy],[cx+k*from.cos(),cy+k*from.sin()],[cx+k*to.cos(),cy+k*to.sin()]]{` with `for[px,py]in corners{`

`…/🧵️write/🎟️work/🟦️.ts`:
- add `import {CONIC_WEDGES,apart,conicWedge,extend as extendSegment,extendPoint,hardOutline,reach,scaled,unpainted} from "../../../../../../🎟️work/📐️scope-geometry/🟦️.ts";`
- delete `const unpainted`, `const apart`, `function reach`, `function hardOutline`, `const scaled`, `function extend`, `function extendSegment`; remove `,CONIC_WEDGES=360` from the constants line
- in `cover` rename its one point call `extend(bounds,m,…,0)` to `extendPoint` (the other one goes with `extendSegment`)
- in `wedge()` replace from `const turn=` through the `sample` computation with
  `const{corners,color:flat}=conicWedge([fill.cx,fill.cy],fill.angle,this.reach,this.part,fill.stops,this.record().stops);let sample:Color=flat;`
  and the vertex literal before `.forEach` with `corners`.
  The import path is counted from the file's folder; check it when applying.

## Failures, gaps and unverified points

- **No PostScript renderer has read any of these files.** `which gs ps2pdf pstopdf`: all "not found". No interpreter was seen in `node_modules` or on the paths searched; `pdfjs-dist` evaluates only PostScript functions. The check is a test-only interpreter of just the operators we emit (`🧵️write/🧪️tests/🔮️interpreter/🟦️.ts`), written by the same author as the writer. A shared misreading of the PLRM would pass. Open the files in a real interpreter (Ghostscript, Illustrator, Inkscape via Ghostscript) before calling the format done.
- Points that only a real interpreter can settle: `ImageType 4` with `MaskColor` and `MultipleDataSources` (also inside a pattern `PaintProc`); `ReusableStreamDecode` rewound with `setfileposition`, read through a fresh `RunLengthDecode` filter and released with `closefile`; `shfill` type 4 with an array `DataSource`; `strokepath clip` on dashed strokes; `setdash` with long arrays.
- **Rust is not compiled.** Nothing mounts it. It was re-read by hand only. Its test `🧪️tests/🦀️.rs` has never run, so byte equality of the twins is **not shown**: only the hand-written minimal file and the ASCII85 image data block are pinned for both.
- **`bun test` was not run and nothing was type-checked** (test hold). The three TS files parse (`bun build --no-bundle`). The checks below are a one-off bun script, not a passed test.
- **The person is not yet told how many parts were rasterised.** The count is in `progress.rasterised` and in the file (`%%SemioRasterisedScopes: N` in the trailer). A download completion cannot carry a notice today; the framework plan is `📢️plan-export-notices.md`. Until it lands, only the static sentence in the export description warns.
- **No `s.stdio.eps` artifact exists** in stdio. Whether the serializer registry accepts a dialect without one is not verified.
- Twin risk: arcs and conic wedges use each runtime's `sin`, `cos`, `atan2`. Numbers are rounded to 9 decimals; a value on a rounding edge could differ by one digit.

## The transparency rule (differs from the brief in one point)

Vector stays vector. A scope is rasterised if it has: group or node opacity below 1, a blend mode, a blur or drop shadow, a soft mask (anything but disjoint opaque outlines under one winding rule), or partly transparent paint, gradient stops or image samples. The outermost such scope counts.

The brief says "an opaque image of that scope over the export background". That would cover whatever lies beneath the scope, and blend modes need it as backdrop. So the image holds **the scope plus everything painted below it in its rectangle**, over white. Later objects paint over it as vector. Pixels nothing covers are masked out (colour key magenta), so a transparent export has no white box around them; partly covered pixels are blended with white. 2 px per unit, coarser above 4 Mpx per scope.

Alpha exactly 0 or 1 is not transparency: images and patterns with such samples stay as authored, with a colour key. An opaque sample that is exactly (255,0,255) in a masked image is written as (255,0,254).

## Other limits

- A drop shadow without blur is rasterised (the PDF writer keeps it vector).
- Image and pattern samples are unsmoothed, as in the PDF writer. The PNG painter smooths image layers, so these differ visibly from the PNG export.
- Images are three colour planes, each `RunLengthDecode` under `ASCII85Decode`. Flat areas shrink about 60×. Photographs and diagonal or radial gradients hardly shrink (worst case about 3.8 bytes per pixel as before), so those can still hit the 25 MB refusal.
- **Time** is the shared painter's (see below). The EPS writer's own part of a 2000 px case is about 2 %.
- Reusable streams keep their compressed data in interpreter memory; raster planes are closed after use, asset planes live until `restore`.
- Rust: cloned path lists and paints for the raster input are not charged to the retained-work ledger; `next_demand` mirrors the PDF writer and was not exercised against the owned stock.
- Title longer than 4096 bytes is refused (`drawing.export.eps-title-limit-exceeded`).

## Shared code (checked on request)

| Piece | Result |
| --- | --- |
| number formatting | TS imports `pdfNumber` from the PDF writer. Rust: the PDF writer uses plain `Display`, there is no function to share. EPS rounds to 9 decimals first. |
| deflate | `FlateDecode` not used. The deflate inside `PngEncodeJob` is `ZlibEncodeCursor`, `pub(super)` in `PX/🗜️deflate`; its public users (`PngEncodeJob`, `PngRowEncoder`) emit only RGBA8 PNG chunks with filter bytes, not an RGB sample stream; and the TS PNG encoder writes **uncompressed** blocks, so twins could not produce equal bytes. `semio-framework-deflate` has a public resumable `RetainedDeflateEncoder`, which the export crate does not depend on and which has no TS twin. A later `FlateDecode` needs that dependency plus a TS compressor with the same output. |
| ASCII85 | `filters::ascii85_encode` **would fit** per chunk (3072-byte chunks are multiples of 4, so `z` groups stay right; strip `~>`, then wrap lines and guard a leading `%`). Not reused because the export crate cannot reach it: `semio-s-artifact-stdio-pdf` is only a **dev**-dependency of `semio-s-artifact-draw-drawing-write`, and the function is compiled in `semio-s-artifact-stdio-pdf-inferences` (`standards::v1_7::subsets::base::modules::filters`), a large crate. Using it means a new runtime dependency in `Cargo.toml`. No TS twin was found beside it. `🧰️framework/🔨️modules/🗜️deflate` was checked as a home: stdio's PDF filter crate (`semio-s-artifact-stdio-pdf-filters`) depends on it, the draw export crate does not (only transitively through pixels). So the encoder stays local. |
| conic mesh | Wedge corners and colours are in `📐️scope-geometry`; the encoding stays per writer. |
| scope raster | The painter `RasterSceneJob` is shared. The framing (`effect_step`, `scope_step`) is private state of `PdfWriteJob` and rasters only the blurred scope without backdrop. |
| helpers | Moved into `📐️scope-geometry` (top of this file); EPS has no copies left. `cover` and `inflated` are EPS's own. |

## Files (new only; also `…/🧵️serializers/🎟️work/📐️scope-geometry/`; EPS files under `…/✳️any/🚪️io/📤️export/🧵️serializers/🗿️artifacts/📜️eps/🔖️3.0/✳️any/`)

- `🦀️.rs` (serializer; refers to `crate::owned::EPS_FACTORY`, which phase B adds)
- `🧵️write/🦀️.rs`, `🧵️write/🟦️.ts`, `🧵️write/🧬️schema/🟦️.ts`
- `🧵️write/🧪️tests/{🦀️.rs,🟦️.ts}`, `🧪️tests/🧫️fixtures/🔣️.json`, `🧪️tests/🔮️interpreter/🟦️.ts`

## Bytes and time

**All times below are the TypeScript twin, run with bun on this Mac. The app runs the Rust writer, which nobody has compiled or measured.** One run each; repeated runs of the same scene varied by about 30 %.

`maxOutputBytes` 25 165 824. "First" is the uncompressed writer, "now" is RunLength planes, merged rasters and batched painter turns.

| Scene | bytes first | bytes now | ms first | ms now |
| --- | --- | --- | --- | --- |
| 2000×2000 px translucent, flat | 15 200 752 | 238 759 | 25 421 | 11 400–13 200 |
| 2000×2000 px translucent, horizontal gradient | 15 200 752 | 1 397 209 | 24 909 | 17 400 |
| three stacked 2000×2000 px translucent | refused | 238 759 | 27 648 (refusal) | 26 700–38 600 |

The small fixture scenes are under 0.3 s before and after; their sizes are 0.4 to 74 KB (the largest is the conic mesh).

### Where the time goes (2000×2000 px, one translucent scope)

| Part | before batching | now |
| --- | --- | --- |
| shared painter `RasterSceneJob` | 26 411 ms (77 %) | 12 838 ms (98 %) |
| runtime and job bookkeeping | 7 733 ms (22 %) | 107 ms (0.8 %) |
| masking, planes, run-length, ASCII85 | 269 ms (0.8 %) | 133 ms (1.0 %) |
| byte output | 59 ms (0.2 %) | 26 ms (0.2 %) |
| total | 34 472 ms | 13 104 ms |

The writer's own part was above 10 % because it asked the painter for one turn per job turn. It now hands the painter the caller's whole quantum (at most 4096 turns). Planes and ASCII85 were not worth rewriting. The Rust writer still asks for one painter turn per step, as the PDF writer does; whether that costs time there is unmeasured.

**The painter dominates and belongs to the main session.** The TS PNG export of the same scene at 2000×2000: 11 450 ms (painter 10 575, encoder 874) for one scope, 45 126 ms (painter 44 216) for the stacked scene. So the EPS export costs about what painting the scene costs.

## Merged rasters

The writer first walks the plan without writing and notes every transparent scope. An earlier image moves into a later one when they overlap, the joint rectangle is not larger than both together, the joint rectangle loses no resolution, and no hard clip around the later scope would cut the earlier one. One image is written at the place of the last scope, with everything below it in the joint rectangle. Objects between stay vector and are covered; objects above stay above. The trailer count stays the number of scopes, not of images.

Seven fixture scenes (stacked, partly overlapping, disjoint, wide diagonal, vector objects between and above, chain of three, hard clip): merged and unmerged output render to identical pixels at 2 px per unit. `mergeRasters: false` (TS) and `keep_rasters_apart()` (Rust, tests only) produce the unmerged reference.

Three stacked layers are one image and one pass, but that pass composites four layers instead of two, so it takes two to three times as long as one layer.

## Hand checks really run

`bun` 1.4.2 from `.cache/b/t/m/bun/…`, scripts in `scratchpad/eps/` (`check.ts`, `regions.ts`, `module.ts`, `negative.ts`, `bench.ts`; not in the repo), one process at a time. `scope-geometry`: its fixture passes in TS; its Rust test has never run.

- 10 fixture scenes: same bytes for work grants 4096 and 1; 7-bit ASCII; lines at most 255; minimal file equal to the hand-written one; ASCII85 block equal to Python `base64.a85encode`; all sample points within 6.
- Interpreter paths rendered by librsvg (Sharp) against hand-written SVG: mean difference 0 (3 scenes with an SVG reference). Fill regions against polygon-clipping (second script, `regions.ts`): the three polygon regions match exactly; the arc disc is within 0.01 of π·r².
- Against the framework PNG painter at 2 px per unit: mean difference at most 0.07 of 255, except the pattern/image scene (1.88, image smoothing as above; comparison off there).
- Output, work, conic mesh, raster and title refusals carried their codes; cancel at 0, 3, 40, 400, 3000 turns published nothing and retired.
- Negative control: changed colour shows in the pixels; a removed `grestore`, a removed `moveto` and an added `showpage` are refused.

To run centrally: `🧵️write/🧪️tests/🟦️.ts` and `🎟️work/📐️scope-geometry/🧪️tests/🔬️unit/🟦️.ts`; Rust after phase B: export crate, filter `eps`. The fixture is generated once; it is maintained by hand from now on.

## Phase B edit plan

Paths relative to `S`. Anchors were read on 2026-12-22 unless marked. No `Cargo.toml` change: the export crate already depends on every crate the writer and the module import.

### 1. Mount: `🚪️io/📤️export/🦀️.rs`
Anchor (occurs once):
```
        #[path = "."]
        pub mod pdf {
```
Insert before it:
```
        #[path = "."]
        pub mod eps {
            #[path = "."]
            pub mod v3_0 {
                #[path = "🧵️serializers/🗿️artifacts/📜️eps/🔖️3.0/✳️any/🦀️.rs"]
                pub mod any;
            }
        }
```

Also in the same file, before the anchor `#[path = "🧵️serializers/🎟️work/🦀️.rs"]`, mount the shared module:
```
#[path = "🧵️serializers/🎟️work/📐️scope-geometry/🦀️.rs"]
mod scope_geometry;
```

### 2. Dialect
`pub const EPS_DIALECT` is already in the new `🦀️.rs` (`s.stdio.eps`, `3.0`). `🚪️io/🟦️.ts`:
- after `const PDF = parseDialectCoordinate("s.stdio.pdf@1.4/*");` add `const EPS = parseDialectCoordinate("s.stdio.eps@3.0/*");`
- before `  { from: DRAWING, into: PDF, fidelity: "Lossy", sniffs: false },` add `  { from: DRAWING, into: EPS, fidelity: "Lossy", sniffs: false },`
- Check first (assumed): that no registry test requires a stdio artifact for the kind. If one does, stdio needs `📜️eps` as an artifact.

### 3. Owned producer and factory: `🚪️io/📤️export/📦️owned/🦀️.rs`
| Anchor | Change |
| --- | --- |
| `use crate::serializers::artifacts::pdf::v1_4::any::write::{PdfWriteJob, PdfWriteRetirement, PdfWriteLimits};` | add `use crate::serializers::artifacts::eps::v3_0::any::write::{EpsWriteJob, EpsWriteRetirement, EpsWriteLimits};` |
| `pdf:Option<PdfWriteJob>,pdf_close:Option<PdfWriteRetirement>,` | append `eps:Option<EpsWriteJob>,eps_close:Option<EpsWriteRetirement>,` |
| `pdf:None,pdf_close:None,` | append `eps:None,eps_close:None,` |
| `if selected&&!["png","svg","pdf"].contains(` | `["png","svg","pdf","eps"]` |
| `if !["png","svg","pdf","dxf","dwg","txt","json"].contains(` | add `"eps"` |
| `if self.options.format=="pdf"{` (**2 places**: `vector-prepare`, `vector-bounds`) | put before each: `if self.options.format=="eps"{let title=owners.title.take().unwrap_or_default();owners.eps=Some(EpsWriteJob::new(plan,EpsWriteLimits{view_box,max_output_bytes:RAW_OUTPUT_LIMIT,max_work:1000000000},title));self.phase="eps-write";}else ` |
| `"pdf-write"=>{` | add before it `"eps-write"=>{let progress=owners.eps.as_mut().unwrap().advance_original(cx).map_err(\|error\|semio_s_artifact_draw_drawing_model::drawing_fault(error.domain_message()))?;if !progress.done{return Ok(false);}let(close,pages)=owners.eps.take().unwrap().into_retirement();owners.eps_close=Some(close);owners.raw.as_mut().unwrap().pages=pages.unwrap();self.phase="output";},` |
| `"json"=>("s.stdio.json","rfc8259"),_=>` | insert `"eps"=>("s.stdio.eps","3.0"),` before `_=>` |
| `fn pdf_demand(` | add `fn eps_demand(…)` with `serializer_demand(request,"eps")` |
| `fn pdf_admit(` | add `fn eps_admit(…)` with `serializer_admit(request,grant,"eps")` |
| `pub const PDF_FACTORY:` | add `pub const EPS_FACTORY:OwnedSerializerFactory=OwnedSerializerFactory{demand:eps_demand,admit:eps_admit};` |

Assumed, check while editing: the title is filled before `vector-prepare` for every format (the `prepare` phase sets `owners.title`), and every other match or list on `options.format` falls through correctly for `eps`.

### 4. Command
- `E/🎮️commands/📤️export-document/🧵️export/🦀️.rs`: after `"pdf" => ("s.stdio.pdf", "1.4", "application/pdf"),` add `"eps" => ("s.stdio.eps", "3.0", "application/postscript"),`. The file extension is the format string (`&[self.stem, ".", self.format]`, from the formats plan; not re-read).
- `…/🧬️schema/🔣️.json`: `"format":{"enum":["png","pdf","svg","dxf","dwg","txt","json"]}` gains `"eps"`.

### 5. Manifest option and texts: `E/🛂️manifest/🦀️.rs`
- After `semio_plugin::ActionArgOption::new("pdf", LocalizedLabel::native("PDF", "PDF")),` add `semio_plugin::ActionArgOption::new("eps", LocalizedLabel::native("EPS (PostScript)", "EPS (PostScript)")),`
- In the `exportDocument` description replace `vector-painted PDF page, ` with `vector-painted PDF page, Encapsulated PostScript (transparent parts become images), ` and `vektorgezeichnete PDF-Seite, ` with `vektorgezeichnete PDF-Seite, Encapsulated PostScript (transparente Teile werden zu Bildern), `.

### 6. Fault notices: `S/🧬️schema/📢️fault-notices/🦀️.rs`
Next to `("drawing.export.pdf-blurred-layer-limit-exceeded", …)` add, with that row's EN and DE texts ("The drawing is too complex for this export. Export a selection or choose PNG." / "Die Zeichnung ist für diesen Export zu komplex. Exportiere eine Auswahl oder wähle PNG."):
`drawing.export.eps-` + `output-byte-limit-exceeded`, `work-limit-exceeded`, `scope-depth-exceeded`, `gradient-stop-limit-exceeded`, `conic-mesh-limit-exceeded`, `embedded-image-limit-exceeded`, `rasterised-scope-limit-exceeded`, `rasterised-scope-refused`, `number-limit-exceeded`, `unresolved-geometry`.
- `drawing.export.missing-authoritative-eps-image`: texts of `…missing-authoritative-pdf-image`.
- `drawing.export.eps-title-limit-exceeded`: "The name of the drawing is too long for EPS. Shorten it and export again." / "Der Name der Zeichnung ist für EPS zu lang. Kürze ihn und exportiere erneut."

### 7. Notice for rasterised scopes
Not part of the EPS batch. `📢️plan-export-notices.md` is accepted as its own batch after the export formats are mounted; EPS ships first with the fixed sentence of step 5.

### 8. Closed lists
- `📦️owned/🧪️tests/serializer-ids.json`: add `{"format":"EPS","id":"s.draw.drawing/1/*->s.stdio.eps/3.0/*"}`; in `serializer-ids.test.ts` counts `7` become `8` and the enum gains `"EPS"`. That test expects an `id:` field the factory struct no longer has (see the formats plan) and should fail today.
- `📦️owned/🧪️tests/🦀️.rs` format arms, `E/🧪️tests/🔬️unit/🖼️canvas-laws/🦀️.rs` row `("eps", ".eps", "application/postscript", &b"%!PS-Adobe-3.0 EPSF-3.0"[..])` in the `for (format, extension, media, magic) in` list, `E/🧪️tests/🌉️args-bridge` (not read).
