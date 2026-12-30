# 🎨️ generation2d 2D engine audit: style and text (read-only)

Scope: fill, stroke, width, joins, caps, miter limit, dashes, gradients, opacity, fill rule, text layout, fonts, shaping, outlines. Read-only: no source edits, no builds, no tests, no git writes. All paths are relative to the repo root `/Users/ueli/Documents/semio`. Line numbers were read from the files; where a number is not given, the claim rests on a grep hit or a function name.

Abbreviations used below:
- **DRAW** = `✏️s/🔌️plugins/🌊️flow/🧩️extensions/🖍️draw`
- **GEN2D** = `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d`
- **2D** = `🧰️framework/🔨️modules/◻️2d`
- **FLOW-DRAW** = `🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖍️drawing`
- **STDIO-DRAW** = `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🖊️drawing`

---

## 1. How a style value travels

1. **Operator inputs** (DRAW `🦀️.rs`): `draw.style.fill` (573–589) takes solid RGBA only. `draw.style.stroke` (593–610) takes `width` and RGBA only. `draw.gradient.linear` (690–714) takes two stops. `draw.clip.apply` (717). `draw.text` (676–686) takes x, y, text, size and family.
2. **Hard-coded values** (DRAW `🦀️.rs:279`): `StrokeStyle { cap: Butt, join: Miter, dash: Vec::new() }`. Cap, join and dash cannot be set from any operator.
3. **Kernel** (FLOW-DRAW `🧱️kernel-impl/🦀️.rs:41–53`, `111–114`): stores the values as given. `set_stroke` has no validation. `text` checks finite coordinates, size > 0 and content ≤ 4096 bytes.
4. **Scene JSON** (FLOW-DRAW `🧭️kernel-types-and-path-segments/🦀️.rs:161–171`): `Text` serialises `family` (not `font`). New nodes start with `fill: None`, `stroke: None`, `clip: None`, `opacity: 1.0` (FLOW-DRAW `🗄️store-and-geometry/🦀️.rs:72–73`).
5. **Preview** (2D `🟦️.ts`): `paintDrawingScene` (143) applies opacity (149), clip (150–151), fill (paintFill 102), stroke with cap, join and dash (paintStroke 123–128), and text (165–178).
6. **Export** (GEN2D `🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🦀️.rs`): `semio_drawing_from_scenes` (186) rebuilds a `SemioDrawingSnapshot` for SVG, PNG and PDF.
7. **Snapshot schema** (STDIO-DRAW `🧬️schema/📸️snapshot/🦀️.rs:99–107`): `DrawStyle` has only `name`, `fill`, `stroke`, `stroke_width`, `opacity`. There is no field for cap, join, dash, miter limit, clip, gradient or font.

Consequence: anything not in `DrawStyle` is lost before any writer runs. That covers clip, gradients, cap, join, dash and text family.

---

## 2. Feature matrix

Legend: ✅ honoured · ❌ dropped silently · ⚠️ divergent · 🚫 not reachable from any operator · 🔇 accepted but unused

| Feature | Declared input / contract | Operator reachable? | Preview (2D `🟦️.ts`, canvas) | Export (GEN2D io → SVG / PNG / PDF) | Verdict |
|---|---|---|---|---|---|
| Solid fill | `draw.style.fill` (DRAW 573) | ✅ | ✅ paintFill 102 | ✅ filter `kind=="solid"` (io 224) | OK |
| Linear gradient fill | `draw.gradient.linear` (DRAW 690); `FillStyle.linearGradient` (contract) | ✅ | ✅ (2D 102–121) | ❌ io 224 keeps only `solid`, so shape is unfilled | **Wrong result** |
| Radial gradient fill | `FillStyle.radialGradient` (contract, TS 102–121) | 🚫 no operator | ✅ if present | ❌ dropped (io 224) | 🚫 + wrong result if set |
| Gradient on text | same as above | ✅ via draw.style.fill? No, only linear op | ✅ | ❌ `fill.or(black)` (io 268); svg-and-pdf 58 `_ => "black"` | **Wrong result (black)** |
| Stroke colour and width | `draw.style.stroke` (DRAW 593–610) | ✅ | ✅ (paintStroke) | ✅ `stroke`, `stroke-width` (STDIO-DRAW `🎨️svg/🔖️1.1` 75–79) | OK, see W8 for negative width |
| Stroke cap | `StrokeStyle.cap` (contract) | 🚫 hard-coded Butt (DRAW 279) | ✅ `ctx.lineCap` (2D 124) | ❌ no cap field in `DrawStyle` | 🚫 dead; would be wrong if set |
| Stroke join | `StrokeStyle.join` (contract) | 🚫 hard-coded Miter (DRAW 279) | ✅ `ctx.lineJoin` (2D 127) | ❌ no join field | 🚫 dead; would be wrong if set |
| Dash array | `StrokeStyle.dash?` (contract) | 🚫 hard-coded empty (DRAW 279) | ✅ `setLineDash` (2D 128) | ❌ no dash field (STDIO-DRAW 99–107). Rust `serialize_svg` (FLOW-DRAW `🧾️svg-and-pdf-export` 67) emits dasharray, but GEN2D does not use that writer | 🚫 dead; would be wrong if set |
| Dash offset | none in contract | 🚫 | ❌ | ❌ | Missing; only in unwired stroke engine (see M1) |
| Miter limit | none in contract (`ctx` default = 10) | 🚫 | ⚠️ canvas default 10 | ⚠️ PDF hard-codes 4 (STDIO-DRAW `📖️pdf/🔖️1.7` 124); SVG default is 4 | ⚠️ inconsistent, not exposed |
| Opacity (node) | `SceneNode.opacity` (contract) | 🚫 no operator | ✅ `globalAlpha` (2D 149) | ✅ folded into colour alpha (io 202, 223) | 🚫; works when set |
| Fill rule | none in contract | 🚫 | ⚠️ canvas default nonzero | ⚠️ SVG writers default nonzero; 2D `drawingSceneToSvgMarkup` hard-codes `evenodd` (2D 242) | ⚠️ inconsistent |
| Clip | `SceneNode.clip` (contract); `draw.clip.apply` (DRAW 717); kernel `apply_clip` (FLOW-DRAW kernel-impl ~118) | ✅ | ✅ clip (2D 150–151) | ❌ io never reads `clip`; SVG/PNG/PDF writers have no clip (grep: no match) | **Wrong result** |
| Text font family | `draw.text` family channel (DRAW 681) → serde `family` (FLOW-DRAW types 171) | ✅ | ❌ reads `entry.node.font` (2D 166), which is never emitted → always `sans-serif` | ✅ SVG/PNG via family; ❌ PDF always Helvetica (STDIO-DRAW pdf 28, 145–146) | **Wrong result** |
| Text size | `draw.text` size (DRAW 681); kernel refuses size ≤ 0 (kernel-impl 112) | ✅ | ✅ | ✅ SVG/PNG; ❌ PDF fixed 12 pt (pdf 28, 145) | **Wrong result (PDF)** |
| Text fill absent | node `fill: None` by default (store 72–73) | ✅ | ❌ invisible: `if (entry.fill)` guard (2D ~169–170) | ⚠️ exports paint black (svg-and-pdf 58; io 268) | **Wrong result (preview)** |
| Text anchor / baseline | TS contract `DrawingNode.text` (anchor, baseline) | 🚫 kernel `text()` has no such args (kernel-impl 111) | ✅ if set | ❌ PDF ignores anchor | 🚫 |
| Text stroke | `TextStroke` (`📡️text/🦀️.rs:161–168`) | ✅ via draw.style.stroke | ✅ | ⚠️ keeps width and colour; cap and join hard-coded `butt`/`miter` | ⚠️ |
| Text opacity | `TextReplyBody.opacity` (`📡️text/🦀️.rs:173`) | 🚫 | ✅ | ✅ | 🚫 |
| Font weight / style | `FontCatalogAdmissionJob::new(family, weight, …)` (catalog 🦀️.rs:36) | 🚫 no channel | — | — | `weight` not used in the lines read (not confirmed across full body) |
| Text shaping / outlines | `📝️text/🔤️font/` (shape, kerning, outline, run) | not wired to the 2D scene path (preview uses native canvas, export uses family string) | native canvas text | not outlined on export | Shaping exists, not on the product path |
| Stroke outline engine | `🛤️path/🖊️stroke/🦀️.rs` (caps, joins, dash, miter, cancel, progress) | 🚫 zero callers in DRAW, FLOW-DRAW, GEN2D, renderer | — | — | **Unwired** (M1) |

---

## 3. Wrong results (ranked, most severe first)

**W1. Clip is dropped from every generation2d export.**
Preview applies `entry.clip` (2D 150–151). `semio_drawing_from_scenes` never reads `clip` (GEN2D io 186–277). SVG, PNG and PDF writers have no clip support (grep of STDIO-DRAW and FLOW-DRAW finds no clip). A page with `draw.clip.apply` looks clipped on screen and unclipped in every exported file.

**W2. Gradient fills are dropped in exports; gradient text becomes black.**
- io 224: `fill` is taken only when `kind == "solid"`. A linear gradient shape therefore exports with no fill at all.
- io 268 and svg-and-pdf 58: a text node whose fill is non-solid falls back to `black`.
The preview shows the gradient. The export shows no fill or black text. There is no refusal and no warning.

**W3. Authored text font is ignored in the preview.**
- The kernel emits `family` (FLOW-DRAW types 171).
- The TS contract and the preview read `font` (2D 166; `DrawingNode` text variant in `📐️drawing-contract/🟦️.ts`).
- So every text node previews as `sans-serif`, even when `draw.text` set Anta, Kelly Slab or Share Tech Mono.
- Why tests missed it: the alignment oracle (`📝️text/🧪️tests/⚓️alignment/🟦️.ts:31–34`) builds its own scene and injects `font` only when the vector has one. It never passes through the real kernel JSON, so the `family`/`font` mismatch is never exercised. The `.feature` file's "Authored Font Families" scenario therefore passes without testing the product path.

**W4. PDF writer ignores family and size, and hard-codes styles.**
STDIO-DRAW `📖️pdf/🔖️1.7/✳️any/🦀️.rs`:
- Text is always Helvetica (line 176) at a fixed `TEXT_SIZE = 12.0` (line 28), used at line 145. The header (line 4) documents "Helvetica 12 pt", so the size loss is documented, but the family loss is only partly documented (line 9).
- Strokes always use butt caps, miter joins and limit 4 (line 124). Dash and clip are not written at all.
- Shapes are filled or stroked, never both with their own colours beyond what io passes (lines 127–131).

**W5. Text without an explicit fill is invisible in the preview but black in exports.**
2D `🟦️.ts` (~169–170) draws text only `if (entry.fill)`. `draw.text` never sets a fill, and `register` defaults `fill` to `None` (FLOW-DRAW store 72–73). A user who does not add `draw.style.fill` sees empty text in the viewer and black text in SVG, PNG and PDF.

**W6. Negative or NaN stroke width is accepted unchecked.**
DRAW 279 takes `read_channel_number(input,"width").unwrap_or(1.0)` with no range check. The kernel `set_stroke` does not validate either (FLOW-DRAW kernel-impl 45–46). The preview skips widths ≤ 0 (2D ~`entry.stroke.width > 0`). The exporter writes the number as given (GEN2D io 226; STDIO-DRAW `🎨️svg/🔖️1.1` 78–79), so an exported SVG can contain `stroke-width="-1"`. The preview and the export disagree.

**W7. Draw extension PDF export writes fixed grey with no width, colour or text.**
FLOW-DRAW `🧾️svg-and-pdf-export/🦀️.rs:149–151` sets `0.1 0.1 0.1 rg` and writes only path operators. Text is skipped (`segments.is_empty()`). Stroke width and colour are not written. `drawing/🦀️.rs:59` imports `serialize_pdf`. I did not open `store.export_pdf` to confirm it calls `serialize_pdf`, so treat this as likely, not verified.

**W8. The TypeScript SVG markup disagrees with the canvas on fill rule and drops most style.**
2D `drawingSceneToSvgMarkup` (230–245):
- `fill` is `none` for any non-solid fill (237).
- Text is never emitted (`nodePath` returns `[]` for text, 2D 89).
- Clip, cap, join and dash are not written.
- Hard-coded `fill-rule="evenodd"` (242), while the canvas uses the default `nonzero`.
It is used by a package and a plugin-composition agreement test, not by the product export, so impact is lower. Still a wrong result if anyone calls it.

---

## 4. Promised but missing (ranked)

**M1. The stroke-outline engine is unwired.**
`🛤️path/🖊️stroke/🦀️.rs` implements caps (138), joins (132–135, miter limit fallback to bevel), dash runs (263–290), a miter limit validated in 1..1000 (84–86), tolerance 1e-6..16 (86), cancellation (307) and progress (312). Its tests use tiny-skia (`🧪️tests/🎟️work/🦀️.rs:11`) and a `sharp` oracle (`🧪️tests/🔮️oracle/🟦️.ts:2`). A grep for `StrokeOutlineJob`, `StrokeOutlineInput` and `StrokeGeometryStyle` finds no callers in DRAW, FLOW-DRAW, GEN2D or the renderer; the only hit is a pixels retirement test. So caps, joins, dashes and miter limits never reach any output. The product draws strokes with native canvas or raw SVG attributes instead.

**M2. Operators expose much less than the contract.**
- No operator for cap, join, dash, dash offset, miter limit or radial gradient.
- No operator for node opacity or fill rule.
- No channel for text anchor, baseline, font weight, italic or fill.
- The DRAW `draw.style.stroke` operator (593–610) is the only stroke entry point, and it takes width and colour only.

**M3. Snapshot schema cannot represent what the preview renders.**
`DrawStyle` (STDIO-DRAW schema 99–107) has no clip, gradient, cap, join, dash, miter or font fields. Any future operator that sets those values would be silently lost on export unless the schema grows first.

**M4. Font catalogue is small and has no weight or style.**
`FONT_SOURCES` lists 4 families: Anta, Kelly Slab, Share Tech Mono and Noto Emoji (catalog 🦀️.rs). `FontCatalogAdmissionJob::new` takes `weight` (catalog 36), but I did not see it used in the lines I read. Draw text has no weight, italic or variant channel.

**M5. No font embedding in PDF; WinAnsi only.**
The PDF header (STDIO-DRAW pdf 9–10) states text is Helvetica/WinAnsi with no embedded font. Characters outside WinAnsi are not handled. The test string `"Grüße 東京 🐈\nA&B"` (`📡️text/🦀️.rs:472`) includes CJK and emoji, so the PDF output for that content is lossy. This is documented but not refused.

**M6. Export tests check structure, not style.**
- PDF test (`🧪️tests/🔬️unit/🦀️.rs`) only checks that lopdf opens the file and that it has one page (lines 11–17 of the test file). It does not check colour, width or text.
- SVG edited-width test (GEN2D `🧪️tests/🖼️edited-svg/🦀️.rs:62–63`) checks `width=` and the count of `<path`.
- No export test covers dash, clip, gradient or cap/join.
- The alignment oracle injects `font` into its own scene (W3).

---

## 5. Useful, already correct

- **U1. Explicit refusals in the scene-read wire.** `🔐️scene-read/📝️text/🦀️.rs:10` documents that clipped and gradient text is refused. `🔐️scene-read/🦀️.rs` refuses unrepresented strokes, and `🔐️scene-read/🧪️tests/🦀️rectangle.rs:58–88` asserts that they complete as `Unsupported`. GEN2D export should follow this pattern for clip, gradient and dash instead of dropping them.
- **U2. Kernel input checks for text.** `text()` refuses non-finite coordinates, size ≤ 0 and content over 4096 bytes (FLOW-DRAW kernel-impl 111–114).
- **U3. Stroke engine input validation** (`🛤️path/🖊️stroke/🦀️.rs:84–86`): explicit errors for bad transform, tolerance, width, miter limit, dash length and negative dash values.
- **U4. Degenerate gradients** are handled in the preview (`constantGradientColor`, 2D ~92–100).
- **U5. Opacity** is applied in both preview (2D 149) and export (io 202, 223, folded into alpha).

---

## 6. Third-party oracles and coverage, briefly

- Stroke: tiny-skia (`🛤️path/🖊️stroke/🧪️tests/🎟️work/🦀️.rs:11`) and sharp (`🧪️tests/🔮️oracle/🟦️.ts:2`). Neither runs against a product output, because the engine is unwired (M1).
- Text: ttf-parser and rustybuzz for shaping and kerning, opentype for fonts (font `🧪️tests/`). Strong for the font layer, but the layer is not on the product path.
- Text placement: Chromium native canvas via Playwright (`📝️text/🧪️tests/⚓️alignment/*.feature`). Passes because it injects `font` (W3).
- PDF: lopdf opens the file, no pixel or content comparison.

---

## 7. What I did not verify

- The full body of `FontCatalogAdmissionJob::new` (weight handling).
- Whether `store.export_pdf` calls `serialize_pdf` (W7).
- The `text` variant in `📐️drawing-contract/🟦️.ts` beyond the lines I read.
- Generation2d's own editor mutations for style (`✏️editor`, `🧬️mutations`). They may expose style fields I did not trace.
- Canvas default miter limit and fill-rule behaviour are from browser defaults, not from a run.
- No cargo build or test was run, per instruction.
