# 📤️ Export route, phase B edit plan: JPEG, WebP, GIF, several scales, ZIP bundle (agent `export-plan`, 2026-12-23)

**The edits that count are in `🧾️edits/export-route.json`** (2026-12-23); this text gives the reasons. They apply after `eps-export` only: edits 8.1 and 8.3 expect the counts EPS leaves behind. Check with `python3 -I -B check-all-plans.py --only export-route`.

`D` = `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing`, `S` = `D/🏅️standards/🔖️1/🪆️subsets/✳️any`, `E` = `S/✏️editor`, `PX` = `🧰️framework/🔨️modules/🔲️pixels`.

## Failures, gaps, unverified

- **No Rust compiled or run, no `bun test`, no `tsc`.** All new Rust (export runs, codec, bundle, three serializers) and every Rust edit below was only written and re-read.
- "✔️ checked" means the find text occurred exactly once on 2026-12-23, applying the edits in the listed order. It says nothing about compiling. Re-run (changes nothing): `python3 -I -B check-all-plans.py --only export-route` in the ticket folder.
- **Order with the EPS batch** (not applied when checked): apply EPS first. Its allow-list anchors (`["png","svg","pdf"…`) stop matching after this plan, while mine for `📦️owned/🦀️.rs` still match after EPS. Two places need a hand merge then: the `drawing.export.format` notice row if EPS touched it, and the counts in `serializer-ids.test.ts` (use 11).
- **Retained-funding risk, most likely place to fail.** (a) WebP/GIF working memory is in no receipt. (b) **The painter's image is one allocation (31.6 MiB at 4K), above the 16 MiB per-turn capacity of `MountedOwnerPolicyV1::INTERACTIVE_COMPONENT`; which grant the export command gets was not read** (`🏔️plan-large-raster-export.md`). (c) `cx.with_original_retirement(…)` in a normal command step (job close, retiring a filed file) is assumed to be allowed. (d) The new job paths have no allocation-observed test.
- **Progress says "Export 2 of 3", not "2x, 2 of 3".** `ArtifactCommandWorkStep` takes `preview: &'static [u8]`; a typed scale cannot be put into it. Needs an owned preview in the framework (open decision 1). Whether a shell shows the preview at all is not checked.
- The per-format size check uses the artboard (or 1024²). A selection export is only checked when its run is admitted.
- `serializer_entry` for `s.stdio.webp@1.0`: no such stdio artifact exists. `io_register` does not check the target (read); other registry or manifest tests were not searched.
- `EXECUTION_CONTRACT` (512 work units per step, 7.5 ms) was not re-checked against up to eight runs. JPEG moves 1024 px per turn; WebP predict on noise took up to 180 ms per 65536 px in TS, so about 45 ms at 16384 px.
- TS twin of the command: types of `driveDrawingSceneWork` with a `Uint8Array` output not checked.
- Inspector file (section 7) is written here only, never parsed. Properties panel fixtures or closed lists that count sections of the no-selection inspector were not searched. Manifest snapshot tests and `E/🚪️io-commands` tests were not searched.
- `drawing.export.png-size` keeps its PNG wording; it is still raised by `extent()` for selections and pixel counts above 16384.

## Open decisions (my choice first)

1. Progress label: keep "i of n" now; an owned preview later.
2. ZIP writer: **move** stdio's `StoredZipStream` to the framework (stored entries, 4 KiB steps). The framework `ZipWriter` deflates a whole entry in one blocking call; depending on `semio-s-artifact-stdio-zip` would pull an editor-carrying artifact crate into draw. Cost: two edits in layout.
3. Raster limits (replaced by `🏔️plan-large-raster-export.md`): PNG and JPEG are limited by the 24 MiB actually written and by the painter's canvas (`EXPORT_CANVAS_PIXELS`, 16.7 Mpx until it paints bands); WebP (about 9.9 Mpx) and GIF (16.7 Mpx) by their working memory. A size that does not fit is refused before any work, naming the largest scale that fits.
4. Options on the wrong format are refused (`quality` outside JPEG, `dither: true` outside GIF), not ignored. Manifest `quality` therefore has no default.
5. JPEG flattens on white; the drawing model has no artboard background yet. When artboard backgrounds land, pass it as the matte of `RasterCodec`.
6. Names `DrawingPngExportJob`/`exportDrawingPng` now cover raster formats; renaming is a separate pass.
7. Artboards: one file per artboard can feed the same `names`/`files` lists and `BundleWriter`; `unique_name` handles equal artboard names.

## New crates and dependency edges (for `📦️new-crates-colour-export-view.md`)

No new crate. New edges, both change the lock:
- `semio-s-artifact-draw-drawing-editor-io-commands` → `semio-framework-deflate`
- layout `🚪️io` crate → `semio-framework-deflate` (stream moved)

Already listed by the raster plan and required first: `semio-framework-pixels-gif-encoding`.

## New files (all created, unmounted)

- `S/🧬️schema/🧮️geometry/🧾️export-runs/{🦀️.rs, 🟦️.ts, 🧪️tests/🔬️unit/{🦀️.rs,🟦️.ts}, 🧪️tests/🧫️fixtures/🔣️.json}`
- `S/🚪️io/📤️export/📦️owned/🖼️codec/{same layout}`
- `🧰️framework/🔨️modules/🗜️deflate/🎒️zip/📚️bundle/{same layout}` (compiles only after the stream move)
- `S/🚪️io/📤️export/🧵️serializers/🗿️artifacts/{📸️jpg/🔖️jfif-1.01, 🌐️webp/🔖️1.0, 🎞️gif/🔖️89a}/✳️any/{🦀️.rs,🟦️.ts}`

`export-scales` is not mounted today either; edit 1 mounts it.

## Checks really run

Node with a stand-in for `bun:test` (hand checks, not passed tests): export-runs TS 5/5; bundle TS 2/2 (archives read back by fflate) on a scratch copy of the stdio stream; codec TS 3/3 (WebP, GIF exact, JPEG within 6, a noisy JPEG past one page, through sharp); Python `zipfile` read an archive of the TS bundle writer (`testzip` None, stored, 1980-01-01). Fixture expectations were derived by a separate Python script.

## To run after applying

Rust: deflate (`bundle`), geometry (`export_runs`, `export_scales`), export crate (`codec`, owned), layout export, editor `canvas-laws`, `args-bridge`, `command-laws`, `📢️fault-notices`, export command tests. TS: the three new test files, `serializer-ids.test.ts`, the moved `stream.test.ts`, `📤️export-document` tests. Worth adding: a Rust case in the owned tests that `raster_fits("png", w, h)` equals `PngEncodeJob::birth_demand(..).is_ok()` at the limit.

## 1. Mounts and the ZIP stream move
Prerequisite: apply `🗜️raster-encoders.md` edit plan 0 to 5 (mounts `jpeg_encoding` neighbours `webp_encoding`, `gif_quantize`, `gif_encoding`).

Move (plain `mv`, no git command) the whole folder `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎒️zip/🏅️standards/🔖️2.0/🪆️subsets/🧱️base/🚪️io/🧵️stream` to `🧰️framework/🔨️modules/🗜️deflate/🎒️zip/🧵️stream` (Rust, TS, fixtures, oracle, schema; all its imports are inside the folder). Then:
**1.1** `🧰️framework/🔨️modules/🗜️deflate/🎒️zip/🦀️.rs` ✔️ checked (1 match)
Find:
````
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
````
Replace with:
````
#[path = "🧵️stream/🦀️.rs"]
pub mod stream;
#[path = "📚️bundle/🦀️.rs"]
pub mod bundle;

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
````
**1.2** `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎒️zip/🏅️standards/🔖️2.0/🪆️subsets/🧱️base/🚪️io/🦀️.rs` ✔️ checked (1 match)
Find:
````
#[path = "🧵️stream/🦀️.rs"]
pub mod stream;

````
Replace with:
````

````
**1.3** `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎒️zip/🏅️standards/🔖️2.0/🪆️subsets/🧱️base/🚪️io/🟦️.ts` ✔️ checked (1 match) — no TypeScript importer of it was found under `✏️s` and `🧰️framework`
Find:
````
export {StoredZipStream} from "./🧵️stream/🟦️.ts";

````
Replace with:
````

````
**1.4** `✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🔀️interchange/🧵️export/🦀️.rs` ✔️ checked (1 match)
Find:
````
use semio_s_artifact_stdio_zip::standards::v2_0::subsets::base::io::stream::StoredZipStream;
````
Replace with:
````
use semio_framework_deflate::zip_archive::stream::StoredZipStream;
````
**1.5** `✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📦️packages/🦀️rust/Cargo.toml` ✔️ checked (1 match) — count the `../` against the neighbouring framework lines of that manifest; keep the zip line if other code of the crate uses it
Find:
````
semio-s-artifact-stdio-zip = { path = "../../../../../../../../../../🗄️stdio/🗿️artifacts/🎒️zip/📦️packages/🦀️rust" }

````
Replace with:
````
semio-s-artifact-stdio-zip = { path = "../../../../../../../../../../🗄️stdio/🗿️artifacts/🎒️zip/📦️packages/🦀️rust" }
semio-framework-deflate = { path = "../../../../../../../../../../../../🧰️framework/🔨️modules/🗜️deflate/📦️packages/🦀️rust" }

````
**1.6** `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧮️geometry/🦀️.rs` ✔️ checked (1 match)
Find:
````
#[path = "🖊️pen/🦀️.rs"]
pub mod pen;

````
Replace with:
````
#[path = "🖊️pen/🦀️.rs"]
pub mod pen;
#[path = "🗜️export-scales/🦀️.rs"]
pub mod export_scales;
#[path = "🧾️export-runs/🦀️.rs"]
pub mod export_runs;

````
**1.7** `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🦀️.rs` ✔️ checked (1 match)
Find:
````
        #[path = "."]
        pub mod json {

````
Replace with:
````
        #[path = "."]
        pub mod gif {
            #[path = "."]
            pub mod v89a {
                #[path = "🧵️serializers/🗿️artifacts/🎞️gif/🔖️89a/✳️any/🦀️.rs"]
                pub mod any;
            }
        }
        #[path = "."]
        pub mod jpg {
            #[path = "."]
            pub mod v_jfif_1_01 {
                #[path = "🧵️serializers/🗿️artifacts/📸️jpg/🔖️jfif-1.01/✳️any/🦀️.rs"]
                pub mod any;
            }
        }
        #[path = "."]
        pub mod webp {
            #[path = "."]
            pub mod v1_0 {
                #[path = "🧵️serializers/🗿️artifacts/🌐️webp/🔖️1.0/✳️any/🦀️.rs"]
                pub mod any;
            }
        }
        #[path = "."]
        pub mod json {

````
**1.8** `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🦀️.rs` ✔️ checked (1 match)
Find:
````
                    serializer_entry::<DrawingSnapshot, export::png::v1_2::any::DrawingIntoPng>(DRAWING_DIALECT),

````
Replace with:
````
                    serializer_entry::<DrawingSnapshot, export::png::v1_2::any::DrawingIntoPng>(DRAWING_DIALECT),
                    serializer_entry::<DrawingSnapshot, export::jpg::v_jfif_1_01::any::DrawingIntoJpg>(DRAWING_DIALECT),
                    serializer_entry::<DrawingSnapshot, export::webp::v1_0::any::DrawingIntoWebp>(DRAWING_DIALECT),
                    serializer_entry::<DrawingSnapshot, export::gif::v89a::any::DrawingIntoGif>(DRAWING_DIALECT),

````
**1.9** `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🟦️.ts` ✔️ checked (1 match)
Find:
````
const PNG = parseDialectCoordinate("s.stdio.png@1.2/*");

````
Replace with:
````
const PNG = parseDialectCoordinate("s.stdio.png@1.2/*");
const JPG = parseDialectCoordinate("s.stdio.jpg@jfif-1.01/*");
const WEBP = parseDialectCoordinate("s.stdio.webp@1.0/*");
const GIF = parseDialectCoordinate("s.stdio.gif@89a/*");

````
**1.10** `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🟦️.ts` ✔️ checked (1 match)
Find:
````
  { from: DRAWING, into: PNG, fidelity: "Lossy", sniffs: false },

````
Replace with:
````
  { from: DRAWING, into: PNG, fidelity: "Lossy", sniffs: false },
  { from: DRAWING, into: JPG, fidelity: "Lossy", sniffs: false },
  { from: DRAWING, into: WEBP, fidelity: "Lossy", sniffs: false },
  { from: DRAWING, into: GIF, fidelity: "Lossy", sniffs: false },

````

## 2. Owned serializer job (`📦️owned/🦀️.rs`)
All raster formats run through `RasterCodec`; the draw export no longer uses `PngEncodeJob` (which stays unchanged for its other users). Output is paged: the codec writes a few rows into `staging` (at most 24 576 B), `page_step` moves 3 072 B pages into `raw.pages`, and the 24 MiB limit counts the bytes written. No per-turn allocation or release grows with the image.
Memory and retirement: `staging`, `page` and the pages are admitted and retired normally. The working memory of WebP and GIF is in no receipt (born and freed inside `advance` turns or `begin_close`), bounded before birth by `raster_fits`; no encoder type changes. Turns: PNG one 4 KiB block, JPEG 16 units, WebP and GIF 16 384 px.
**2.1** `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/📦️owned/🦀️.rs` ✔️ checked (1 match)
Find:
````
//! 📤️ One genuine captured document producer supplies original PNG, SVG, PDF, DXF, DWG, TXT and JSON bytes.
````
Replace with:
````
//! 📤️ One genuine captured document producer supplies original PNG, JPEG, WebP, GIF, SVG, PDF, DXF, DWG, TXT and JSON bytes.
````
**2.2** `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/📦️owned/🦀️.rs` ✔️ checked (1 match)
Find:
````
use semio_framework_pixels::{RasterImage, png_encoding::PngEncodeJob};

````
Replace with:
````
use semio_framework_pixels::RasterImage;
use semio_framework_pixels::jpeg_encoding::JpegRowEncoder;
use semio_framework_value_persistent::list::PagedList;
use semio_s_artifact_draw_drawing_geometry::export_runs::{raster_fits, raster_format, EXPORT_DEFAULT_QUALITY};
#[path="🖼️codec/🦀️.rs"]
pub mod codec;
use codec::RasterCodec;
pub const RASTER_PAGE_BYTES:usize=3072;

````
**2.3** `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/📦️owned/🦀️.rs` ✔️ checked (1 match)
Find:
````
pub scale:Option<f64>,pub selection:Vec<String>}
````
Replace with:
````
pub scale:Option<f64>,pub selection:Vec<String>,pub quality:Option<u8>,pub dither:bool}
````
**2.4** `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/📦️owned/🦀️.rs` ✔️ checked (1 match)
Find:
````
raster_close:Option<DocumentRasterRetirement<'static>>,read:
````
Replace with:
````
raster_close:Option<DocumentRasterRetirement<'static>>,codec:Option<RasterCodec>,staged:usize,written:usize,read:
````
**2.5** `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/📦️owned/🦀️.rs` ✔️ checked (1 match)
Find:
````
raster:None,raster_close:None,read:Some(read)
````
Replace with:
````
raster:None,raster_close:None,codec:None,staged:0,written:0,read:Some(read)
````
**2.6** `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/📦️owned/🦀️.rs` ✔️ checked (1 match)
Find:
````
encoder:Option<PngEncodeJob>,
````
Replace with:
````
staging:Vec<u8>,page:Vec<u8>,
````
**2.7** `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/📦️owned/🦀️.rs` ✔️ checked (1 match)
Find:
````
encoder:None,
````
Replace with:
````
staging:Vec::new(),page:Vec::new(),
````
**2.8** `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/📦️owned/🦀️.rs` ✔️ checked (1 match) — replaces `admit_png_encoder` and `advance_png_encoder`
Find:
````
fn admit_png_encoder(cx: &mut StepContext<'_>, image: &mut Option<RasterImage>, encoder: &mut Option<PngEncodeJob>) -> Result<bool, Fault> {
    let demand = PngEncodeJob::<RasterImage>::birth_demand(image.as_ref().ok_or_else(held)?, RAW_OUTPUT_LIMIT)
        .map_err(|error| semio_s_artifact_draw_drawing_model::drawing_fault(error))?;
    if !cx.admit_work_step(demand).map_err(|error| semio_s_artifact_draw_drawing_model::drawing_fault(error))? {
        cx.note_silent_gate("draw:png-encoder-birth", None);
        return Ok(false);
    }
    let candidate = match PngEncodeJob::with_maximum_bytes(image.take().unwrap(), RAW_OUTPUT_LIMIT) {
        Ok(candidate) => candidate,
        Err((error, source)) => {
            *image = Some(source);
            return Err(semio_s_artifact_draw_drawing_model::drawing_fault(error));
        }
    };
    let progress = RetainedCloneProgress {
        copied_items: 1,
        copied_bytes: candidate.bytes.len(),
        retained_capacity_bytes: candidate.bytes.capacity(),
        ..Default::default()
    };
    *encoder = Some(candidate);
    cx.consume_fuel(1);
    cx.consume_retained(progress).map_err(|error| semio_s_artifact_draw_drawing_model::drawing_fault(error))?;
    Ok(true)
}
fn advance_png_encoder(cx: &mut StepContext<'_>, encoder: &mut PngEncodeJob) -> Result<Option<bool>, Fault> {
    let demand = RetirementDemand { copy_bytes: encoder.next_copy_byte_demand(), depth: 1, ..Default::default() };
    if !cx.admit_work_step(demand).map_err(|error| semio_s_artifact_draw_drawing_model::drawing_fault(error))? {
        cx.note_silent_gate("draw:png-encode-copy", None);
        return Ok(None);
    }
    let input_at = encoder.progress().completed;
    let output_at = encoder.bytes.len();
    let progress = encoder.advance().map_err(|error| semio_s_artifact_draw_drawing_model::drawing_fault(error))?;
    cx.consume_fuel(1);
    cx.consume_retained(RetainedCloneProgress {
        copied_items: 1,
        copied_bytes: progress.completed - input_at + encoder.bytes.len() - output_at,
        ..Default::default()
    }).map_err(|error| semio_s_artifact_draw_drawing_model::drawing_fault(error))?;
    Ok(Some(progress.done))
}

````
Replace with:
````
/// 📄️ Moves up to one page of `staging` from `at` into `page`, or a full `page` (with `flush`, any page) onto `pages`: one
/// bounded effect. `None` when nothing is left to move, `Some(false)` when this turn's grant cannot pay the next effect.
pub fn page_step(cx:&mut StepContext<'_>,staging:&[u8],at:&mut usize,page:&mut Vec<u8>,pages:&mut PagedList<Vec<u8>,{usize::MAX}>,flush:bool)->Result<Option<bool>,Fault>{
    let fault=semio_s_artifact_draw_drawing_model::drawing_fault;
    let full=page.len()==RASTER_PAGE_BYTES||flush&&*at==staging.len()&&!page.is_empty();
    if !full&&*at==staging.len(){return Ok(None);}
    let demand=if full{
        if pages.has_reserved_slot(){RetirementDemand{copy_bytes:size_of::<Vec<u8>>(),depth:1,..Default::default()}}
        else{RetirementDemand{capacity_bytes:pages.next_allocation_bytes().map_err(|_|held())?,depth:1,..Default::default()}}
    }else if page.capacity()<RASTER_PAGE_BYTES{RetirementDemand{capacity_bytes:RASTER_PAGE_BYTES,depth:1,..Default::default()}
    }else{RetirementDemand{copy_bytes:(staging.len()-*at).min(RASTER_PAGE_BYTES-page.len()),depth:1,..Default::default()}};
    if !cx.admit_work_step(demand).map_err(|error|fault(error))?{return Ok(Some(false));}
    let mut receipt=RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()};
    if full{
        if pages.has_reserved_slot(){pages.push_reserved(std::mem::take(page)).map_err(|_|held())?;}
        else{receipt.retained_capacity_bytes=pages.reserve_one_cold(demand.capacity_bytes).map_err(|_|held())?.allocated_bytes;}
    }else if demand.capacity_bytes>0{
        page.try_reserve_exact(RASTER_PAGE_BYTES).map_err(|_|held())?;
        receipt.retained_capacity_bytes=page.capacity();
    }else{
        page.extend_from_slice(&staging[*at..*at+demand.copy_bytes]);
        *at+=demand.copy_bytes;
    }
    cx.consume_fuel(1);
    cx.consume_retained(receipt).map_err(|error|fault(error))?;
    Ok(Some(true))
}
/// 🌱️ Admits the codec of the resolved raster and its small staging buffer.
fn admit_raster_codec(cx:&mut StepContext<'_>,owners:&mut OutputOwners,codec:&mut Option<RasterCodec>,options:&ExportOptions)->Result<bool,Fault>{
    let source=owners.image.as_mut().ok_or_else(held)?;
    let(width,height)=(source.width,source.height);
    if !raster_fits(options.format,u64::from(width),u64::from(height)){return Err(Fault::from("drawing.export.raster-size").with_param("scale",options.scale.unwrap_or(1.0).to_string()));}
    let demand=RetirementDemand{capacity_bytes:2*JpegRowEncoder::MAXIMUM_APPEND_BYTES,copy_bytes:size_of::<RasterCodec>(),depth:1,..Default::default()};
    if !cx.admit_work_step(demand).map_err(|error|semio_s_artifact_draw_drawing_model::drawing_fault(error))?{
        cx.note_silent_gate("draw:raster-encoder-birth",None);
        return Ok(false);
    }
    let quality=options.quality.unwrap_or(EXPORT_DEFAULT_QUALITY as u8);
    let candidate=RasterCodec::new(options.format,&mut source.pixels,width,height,quality,options.dither).map_err(|refusal|Fault::from(refusal.code()))?;
    owners.staging.try_reserve_exact(candidate.append_bytes()).map_err(|_|held())?;
    *codec=Some(candidate);
    cx.consume_fuel(1);
    cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,retained_capacity_bytes:owners.staging.capacity()+codec.as_ref().map_or(0,RasterCodec::append_bytes),..Default::default()}).map_err(|error|semio_s_artifact_draw_drawing_model::drawing_fault(error))?;
    Ok(true)
}
/// ▶️ One effect of the raster output: drain into pages, else encode the next rows. `None` when the turn's grant is spent,
/// `Some(true)` once the whole file is in `raw.pages`.
fn advance_raster_codec(cx:&mut StepContext<'_>,owners:&mut OutputOwners,codec:&mut Option<RasterCodec>,staged:&mut usize,written:&mut usize)->Result<Option<bool>,Fault>{
    let raw=owners.raw.as_mut().ok_or_else(held)?;
    if let Some(moved)=page_step(cx,&owners.staging,staged,&mut owners.page,&mut raw.pages,codec.is_none())?{return Ok(moved.then_some(false));}
    let Some(job)=codec.as_mut()else{return Ok(Some(true));};
    let demand=RetirementDemand{copy_bytes:job.append_bytes(),depth:1,..Default::default()};
    if !cx.admit_work_step(demand).map_err(|error|semio_s_artifact_draw_drawing_model::drawing_fault(error))?{
        cx.note_silent_gate("draw:raster-encode",None);
        return Ok(None);
    }
    owners.staging.clear();
    *staged=0;
    let pixels=owners.image.as_ref().map_or(&[][..],|image|image.pixels.as_slice());
    let done=job.advance(pixels,0,&mut owners.staging,RAW_OUTPUT_LIMIT).map_err(|refusal|Fault::from(refusal.code()))?;
    *written+=owners.staging.len();
    if *written>RAW_OUTPUT_LIMIT{return Err(Fault::from("drawing.export.download-size"));}
    if done{*codec=None;}
    cx.consume_fuel(1);
    cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:owners.staging.len().min(demand.copy_bytes),..Default::default()}).map_err(|error|semio_s_artifact_draw_drawing_model::drawing_fault(error))?;
    Ok(Some(false))
}

````
**2.9** `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/📦️owned/🦀️.rs` ✔️ checked (1 match) — works before or after the EPS edit
Find:
````
if selected&&!["png",
````
Replace with:
````
if selected&&!["png","jpg","webp","gif",
````
**2.10** `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/📦️owned/🦀️.rs` ✔️ checked (1 match) — works before or after the EPS edit
Find:
````
if !["png",
````
Replace with:
````
if !["png","jpg","webp","gif",
````
**2.11** `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/📦️owned/🦀️.rs` ✔️ checked (1 match)
Find:
````
}else if self.options.format=="png"{let(width,height,x,y)=
````
Replace with:
````
}else if raster_format(self.options.format){let(width,height,x,y)=
````
**2.12** `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/📦️owned/🦀️.rs` ✔️ checked (1 match)
Find:
````
if !admit_png_encoder(cx,&mut owners.image,&mut owners.encoder)?{return Ok(false);}self.phase="encode";},
````
Replace with:
````
if !admit_raster_codec(cx,owners,&mut self.codec,&self.options)?{return Ok(false);}self.phase="encode";},
````
**2.13** `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/📦️owned/🦀️.rs` ✔️ checked (1 match)
Find:
````
"encode"=>{let encoder=owners.encoder.as_mut().unwrap();let Some(done)=advance_png_encoder(cx,encoder)? else{return Ok(false);};if done{owners.raw.as_mut().unwrap().contiguous=encoder.take_result().map_err(|error|semio_s_artifact_draw_drawing_model::drawing_fault(error))?.data;self.phase="output";}},

````
Replace with:
````
"encode"=>{let Some(done)=advance_raster_codec(cx,owners,&mut self.codec,&mut self.staged,&mut self.written)?else{return Ok(false);};if done{self.phase="output";}},

````
**2.14** `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/📦️owned/🦀️.rs` ✔️ checked (1 match)
Find:
````
pub fn begin_close(&mut self){self.closing=true;
````
Replace with:
````
pub fn begin_close(&mut self){self.closing=true;self.codec=None;
````
**2.15** `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/📦️owned/🦀️.rs` ✔️ checked (1 match)
Find:
````
Drawing serializer options must be bounded width, height, transparency, scale and selection
````
Replace with:
````
Drawing serializer options must be bounded width, height, transparency, scale, selection, quality and dithering
````
**2.16** `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/📦️owned/🦀️.rs` ✔️ checked (1 match)
Find:
````
scale:None,selection:Vec::new()};if matches!(request.options
````
Replace with:
````
scale:None,selection:Vec::new(),quality:None,dither:false};if matches!(request.options
````
**2.17** `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/📦️owned/🦀️.rs` ✔️ checked (1 match)
Find:
````
entries.len()<=5
````
Replace with:
````
entries.len()<=7
````
**2.18** `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/📦️owned/🦀️.rs` ✔️ checked (1 match)
Find:
````
"selection"=>16,_=>return Err(invalid())
````
Replace with:
````
"selection"=>16,"quality"=>32,"dither"=>64,_=>return Err(invalid())
````
**2.19** `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/📦️owned/🦀️.rs` ✔️ checked (1 match)
Find:
````
_=>result.transparent=value.as_bool().ok_or_else(invalid)?}}Ok(result)}
````
Replace with:
````
"quality"=>result.quality=Some(value.as_u64().filter(|n|(1..=100).contains(n)).ok_or_else(invalid)?as u8),"dither"=>result.dither=value.as_bool().ok_or_else(invalid)?,_=>result.transparent=value.as_bool().ok_or_else(invalid)?}}Ok(result)}
````
**2.20** `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/📦️owned/🦀️.rs` ✔️ checked (1 match)
Find:
````
"png"=>("s.stdio.png","1.2"),"svg"
````
Replace with:
````
"png"=>("s.stdio.png","1.2"),"jpg"=>("s.stdio.jpg","jfif-1.01"),"webp"=>("s.stdio.webp","1.0"),"gif"=>("s.stdio.gif","89a"),"svg"
````
**2.21** `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/📦️owned/🦀️.rs` ✔️ checked (1 match)
Find:
````
fn png_demand(request:&OwnedSerializerRequest)->Result<RetainedCloneBirthDemand,ValueError>{serializer_demand(request,"png")}

````
Replace with:
````
fn png_demand(request:&OwnedSerializerRequest)->Result<RetainedCloneBirthDemand,ValueError>{serializer_demand(request,"png")}
fn jpg_demand(request:&OwnedSerializerRequest)->Result<RetainedCloneBirthDemand,ValueError>{serializer_demand(request,"jpg")}
fn webp_demand(request:&OwnedSerializerRequest)->Result<RetainedCloneBirthDemand,ValueError>{serializer_demand(request,"webp")}
fn gif_demand(request:&OwnedSerializerRequest)->Result<RetainedCloneBirthDemand,ValueError>{serializer_demand(request,"gif")}

````
**2.22** `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/📦️owned/🦀️.rs` ✔️ checked (1 match)
Find:
````
fn png_admit(request:OwnedSerializerRequest,grant:RetainedCloneGrant)->Result<OwnedSerializerAdmission,OwnedSerializerRefusal>{serializer_admit(request,grant,"png")}

````
Replace with:
````
fn png_admit(request:OwnedSerializerRequest,grant:RetainedCloneGrant)->Result<OwnedSerializerAdmission,OwnedSerializerRefusal>{serializer_admit(request,grant,"png")}
fn jpg_admit(request:OwnedSerializerRequest,grant:RetainedCloneGrant)->Result<OwnedSerializerAdmission,OwnedSerializerRefusal>{serializer_admit(request,grant,"jpg")}
fn webp_admit(request:OwnedSerializerRequest,grant:RetainedCloneGrant)->Result<OwnedSerializerAdmission,OwnedSerializerRefusal>{serializer_admit(request,grant,"webp")}
fn gif_admit(request:OwnedSerializerRequest,grant:RetainedCloneGrant)->Result<OwnedSerializerAdmission,OwnedSerializerRefusal>{serializer_admit(request,grant,"gif")}

````
**2.23** `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/📦️owned/🦀️.rs` ✔️ checked (1 match)
Find:
````
pub const PNG_FACTORY:OwnedSerializerFactory=OwnedSerializerFactory{demand:png_demand,admit:png_admit};

````
Replace with:
````
pub const PNG_FACTORY:OwnedSerializerFactory=OwnedSerializerFactory{demand:png_demand,admit:png_admit};
pub const JPG_FACTORY:OwnedSerializerFactory=OwnedSerializerFactory{demand:jpg_demand,admit:jpg_admit};
pub const WEBP_FACTORY:OwnedSerializerFactory=OwnedSerializerFactory{demand:webp_demand,admit:webp_admit};
pub const GIF_FACTORY:OwnedSerializerFactory=OwnedSerializerFactory{demand:gif_demand,admit:gif_admit};

````

## 3. Command struct, schema and the renderer extent
The renderer rounds `world × scale` up without the `1e-9` guard of `scaled_pixel_size`; both must agree, or the size check and the file differ by one pixel (100 units at 1.1×).
**3.1** `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📤️export-document/🦀️.rs` ✔️ checked (1 match)
Find:
````
//! 📤️ Declares owned PNG, SVG,
````
Replace with:
````
//! 📤️ Declares owned PNG, JPEG, WebP, GIF, SVG,
````
**3.2** `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📤️export-document/🦀️.rs` ✔️ checked (1 match)
Find:
````
    pub clipboard: Option<bool>,

````
Replace with:
````
    pub clipboard: Option<bool>,
    /// 🗜️ Typed scales such as `1 2x`; raster formats only, more than one gives one ZIP.
    pub scales: Option<String>,
    /// 🎚️ JPEG quality from 1 to 100.
    pub quality: Option<u32>,
    /// 🔀️ GIF error diffusion.
    pub dither: Option<bool>,

````
**3.3** `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📤️export-document/🦀️.rs` ✔️ checked (1 match)
Find:
````
selection:None,clipboard:None}}}
````
Replace with:
````
selection:None,clipboard:None,scales:None,quality:None,dither:None}}}
````
**3.4** `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📤️export-document/🧬️schema/🔣️.json` ✔️ checked (1 match)
Find:
````
"format":{"enum":["png",
````
Replace with:
````
"format":{"enum":["png","jpg","webp","gif",
````
**3.5** `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📤️export-document/🧬️schema/🔣️.json` ✔️ checked (1 match)
Find:
````
  "clipboard":{"type":["boolean","null"]}
````
Replace with:
````
  "clipboard":{"type":["boolean","null"]},
  "scales":{"type":["string","null"],"maxLength":256},
  "quality":{"type":["integer","null"],"minimum":1,"maximum":100},
  "dither":{"type":["boolean","null"]}
````
**3.6** `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🎬️scene/📋️prepare/🦀️.rs` ✔️ checked (1 match)
Find:
````
let width=width.unwrap_or((world[0]*scale).ceil()as u32);let height=height.unwrap_or((world[1]*scale).ceil()as u32);
````
Replace with:
````
let width=width.unwrap_or((world[0]*scale-1e-9).ceil()as u32);let height=height.unwrap_or((world[1]*scale-1e-9).ceil()as u32);
````
**3.7** `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🎬️scene/📋️prepare/🟦️.ts` ✔️ checked (1 match)
Find:
````
const w=width??Math.ceil(world[0]*scale),h=height??Math.ceil(world[1]*scale);
````
Replace with:
````
const w=width??Math.ceil(world[0]*scale-1e-9),h=height??Math.ceil(world[1]*scale-1e-9);
````

## 4. Command work: several runs, one download (`🧵️export/🦀️.rs`)
Flow for n > 1: `header` (planning turn) → per run `header → admit → produce → handoff-output → collect → append → release` → `bundle` (central directory) → `output → publish`. Each finished file is written into a paged archive at once and then retired page by page, so only the archive and one file are ever held. With n > 1 each run reads the same captured snapshot through `ErasedSnapshotRead::try_duplicate` (no allocation) and the original stays with the command, so the source authority check keeps holding while no job exists. The finished job is closed and dropped before the next starts. n = 1 keeps today's path (a typed scale only changes the name).
**4.1** `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📤️export-document/🧵️export/🦀️.rs` ✔️ checked (1 match)
Find:
````
use semio_s_artifact_draw_drawing_editor_commands::export_document;

````
Replace with:
````
use semio_s_artifact_draw_drawing_editor_commands::export_document;
use semio_s_artifact_draw_drawing_geometry::export_runs::{self, ExportPlan, ExportRequest, EXPORT_DOWNLOAD_BYTES};
use semio_s_artifact_draw_drawing_geometry::export_scales::scaled_file_name;
use semio_framework_deflate::zip_archive::bundle::{BundleBudget, BundleWriter};
use semio_s_artifact_draw_drawing_write::owned::{page_step, RASTER_PAGE_BYTES};

````
**4.2** `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📤️export-document/🧵️export/🦀️.rs` ✔️ checked (1 match)
Find:
````
const ENCODING:&str="base64";

````
Replace with:
````
const ENCODING:&str="base64";
const BUNDLE_STEM_BYTES:usize=200;
const BUNDLE_STAGING_BYTES:usize=8_192;

fn refused(code: &'static str) -> ValueError { ValueError::literal(ValueRefusalKind::InvalidValue, code) }

/// 📐️ The refusal of a size no encoder takes, naming the largest scale that fits.
fn size_refusal(format: &str, world: [f64; 2]) -> Fault {
 Fault::from("drawing.export.raster-size").with_param("scale", export_runs::largest_fitting_scale(format, world).unwrap_or(0.01).to_string())
}

fn request(payload: &export_document::ExportDocument) -> ExportRequest<'_> {
 ExportRequest { format: &payload.format, width: payload.width, height: payload.height, scale: payload.scale, scales: payload.scales.as_deref(), quality: payload.quality, dither: payload.dither == Some(true), clipboard: payload.clipboard == Some(true) }
}

/// 🏷️ `@2x` for a typed scale other than 1, written into `buffer`.
fn scale_suffix(scale: Option<f64>, buffer: &mut [u8; 32]) -> &str {
 use std::io::Write;
 let free = { let mut rest = &mut buffer[..]; if let Some(scale) = scale.filter(|scale| *scale != 1.0) { let _ = write!(rest, "@{scale}x"); } rest.len() };
 std::str::from_utf8(&buffer[..32 - free]).unwrap_or_default()
}

````
**4.3** `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📤️export-document/🧵️export/🦀️.rs` ✔️ checked (1 match)
Find:
````
 scale: Option<f64>,
}

````
Replace with:
````
 scale: Option<f64>,
 quality: Option<u32>,
 dither: bool,
 name_scale: Option<f64>,
 publishes: bool,
}

````
**4.4** `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📤️export-document/🧵️export/🦀️.rs` ✔️ checked (1 match)
Find:
````
fn new(payload: &'a export_document::ExportDocument, stem: &'a str) -> Result<Self, ValueError> {
````
Replace with:
````
fn new(payload: &'a export_document::ExportDocument, stem: &'a str, plan: ExportPlan, run: usize) -> Result<Self, ValueError> {
````
**4.5** `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📤️export-document/🧵️export/🦀️.rs` ✔️ checked (1 match)
Find:
````
   "png" => ("s.stdio.png", "1.2", "image/png"),

````
Replace with:
````
   "png" => ("s.stdio.png", "1.2", "image/png"),
   "jpg" => ("s.stdio.jpg", "jfif-1.01", "image/jpeg"),
   "webp" => ("s.stdio.webp", "1.0", "image/webp"),
   "gif" => ("s.stdio.gif", "89a", "image/gif"),

````
**4.6** `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📤️export-document/🧵️export/🦀️.rs` ✔️ checked (1 match)
Find:
````
transparent: payload.transparent.unwrap_or(true), scale: payload.scale })
````
Replace with:
````
transparent: payload.transparent.unwrap_or(true), scale: plan.scale(run), quality: payload.quality, dither: payload.dither == Some(true), name_scale: plan.name_scale(run), publishes: plan.runs() == 1 })
````
**4.7** `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📤️export-document/🧵️export/🦀️.rs` ✔️ checked (1 match)
Find:
````
   self.scale.map(|scale| ("scale", DslValue::float(scale))),

````
Replace with:
````
   self.scale.map(|scale| ("scale", DslValue::float(scale))),
   self.quality.map(|quality| ("quality", DslValue::uint(u64::from(quality)))),
   self.dither.then_some(("dither", DslValue::Bool(true))),

````
**4.8** `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📤️export-document/🧵️export/🦀️.rs` ✔️ checked (1 match)
Find:
````
  let text_bytes = self.stem.len() + 1 + self.format.len() + self.media.2.len()
   + self.route_text()
````
Replace with:
````
  let mut suffix = [0; 32];
  let name_bytes = if self.publishes { self.stem.len() + scale_suffix(self.name_scale, &mut suffix).len() + 1 + self.format.len() + self.media.2.len() } else { 0 };
  let text_bytes = name_bytes
   + self.route_text()
````
**4.9** `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📤️export-document/🧵️export/🦀️.rs` ✔️ checked (1 match)
Find:
````
  Self::copy_text(&mut owners.filename, &[self.stem, ".", self.format], receipt)?;
  Self::copy_text(&mut owners.mime, &[self.media.2], receipt)?;

````
Replace with:
````
  if self.publishes {
   let mut suffix = [0; 32];
   Self::copy_text(&mut owners.filename, &[self.stem, scale_suffix(self.name_scale, &mut suffix), ".", self.format], receipt)?;
   Self::copy_text(&mut owners.mime, &[self.media.2], receipt)?;
  }

````
**4.10** `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📤️export-document/🧵️export/🦀️.rs` ✔️ checked (1 match)
Find:
````
refusal:Option<ValueError>}
pub struct Work
````
Replace with:
````
refusal:Option<ValueError>,name:String,archive:Option<OwnedSerializerOutput>,staging:Vec<u8>,page:Vec<u8>}
pub struct Work
````
**4.11** `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📤️export-document/🧵️export/🦀️.rs` ✔️ checked (1 match)
Find:
````
complete:bool,closing:bool,clipboard:bool}
impl Work{
````
Replace with:
````
complete:bool,closing:bool,clipboard:bool,plan:Option<ExportPlan>,run:usize,stem:[u8;BUNDLE_STEM_BYTES],stem_length:usize,budget:BundleBudget,bundle:Option<BundleWriter>,spent:Option<ControlledRetirement<OwnedSerializerOutput>>,staged:usize,length:usize,entry_closed:bool}
impl Work{
````
**4.12** `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📤️export-document/🧵️export/🦀️.rs` ✔️ checked (1 match)
Find:
````
metadata:None,refusal:None})
````
Replace with:
````
metadata:None,refusal:None,name:String::new(),archive:None,staging:Vec::new(),page:Vec::new()})
````
**4.13** `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📤️export-document/🧵️export/🦀️.rs` ✔️ checked (1 match)
Find:
````
complete:false,closing:false,clipboard:false}}
````
Replace with:
````
complete:false,closing:false,clipboard:false,plan:None,run:0,stem:[0;BUNDLE_STEM_BYTES],stem_length:0,budget:BundleBudget::default(),bundle:None,spent:None,staged:0,length:0,entry_closed:false}}
````
**4.14** `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📤️export-document/🧵️export/🦀️.rs` ✔️ checked (1 match)
Find:
````
  Header::new(payload, export_document::export_stem_in(source.get(), buffer))
 }

````
Replace with:
````
  let plan = match self.plan {
   Some(plan) => plan,
   None => export_runs::plan_export(&ExportRequest { scales: None, ..request(payload) }).map_err(|refusal| refused(refusal.code()))?,
  };
  Header::new(payload, export_document::export_stem_in(source.get(), buffer), plan, self.run)
 }
 fn runs(&self) -> usize { self.plan.map_or(1, |plan| plan.runs()) }
 fn planning_demands() -> RetirementDemand {
  let bytes = BUNDLE_STEM_BYTES + 32;
  RetirementDemand { copy_bytes: bytes, capacity_bytes: bytes, depth: 1, ..Default::default() }
 }
 /// 🧾️ Plans the runs once, checks every pixel size before the first one and, for several files, names the bundle.
 fn prepare_plan(&mut self, payload: &export_document::ExportDocument, cx: &mut StepContext<'_>) -> Result<(), OriginalTurnFailure> {
  let planning = Self::planning_demands();
  if !cx.retained_work_can_enter(planning) { return Ok(()); }
  let request = request(payload);
  let plan = export_runs::plan_export(&request).map_err(|refusal| Fault::from(refusal.code()))?;
  let read = self.read.as_ref().ok_or_else(|| ValueError::literal(ValueRefusalKind::InvariantViolated, "Drawing export source read missing"))?;
  if self.selected == 0 {
   let world = read.get().artboard.as_ref().map_or([1024.0, 1024.0], |board| [board.width, board.height]);
   export_runs::check_sizes(&request, &plan, world).map_err(|_| size_refusal(&payload.format, world))?;
  }
  let mut receipt = RetainedCloneProgress { copied_items: 1, ..Default::default() };
  if plan.runs() > 1 {
   let mut buffer = [0; export_document::EXPORT_STEM_BYTES];
   let stem = export_document::export_stem_in(read.get(), &mut buffer);
   self.stem_length = stem.len().min(BUNDLE_STEM_BYTES);
   self.stem[..self.stem_length].copy_from_slice(&stem.as_bytes()[..self.stem_length]);
   let owners = self.download.original_mut().unwrap();
   let stem = std::str::from_utf8(&self.stem[..self.stem_length]).unwrap_or_default();
   Header::copy_text(&mut owners.filename, &[stem, ".zip"], &mut receipt)?;
   Header::copy_text(&mut owners.mime, &["application/zip"], &mut receipt)?;
  }
  self.plan = Some(plan);
  cx.consume_retained(receipt)?;
  cx.consume_fuel(1);
  Ok(())
 }
 fn bundle_demands(&self) -> Result<RetirementDemand, ValueError> {
  if let Some(spent) = &self.spent {
   return Ok(RetirementDemand { copy_bytes: spent.next_copy_byte_demand()?, release_bytes: spent.next_release_byte_demand()?, depth: spent.next_depth_demand()?, ..Default::default() });
  }
  Ok(match self.phase {
   "release" => RetirementDemand { release_bytes: self.job.as_ref().and_then(|job| job.terminal_frame_release_bytes()).unwrap_or(0), depth: 1, ..Default::default() },
   _ => RetirementDemand { copy_bytes: BUNDLE_STAGING_BYTES, capacity_bytes: BUNDLE_STAGING_BYTES, depth: 1, ..Default::default() },
  })
 }
 /// 📚️ Writes each finished file into the paged archive as it arrives, closes its job and retires its pages, and after the
 /// last run appends the central directory; one bounded effect per step.
 fn advance_bundle(&mut self, format: &str, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
  if let Some(spent) = &mut self.spent {
   let demand = RetirementDemand { copy_bytes: spent.next_copy_byte_demand()?, release_bytes: spent.next_release_byte_demand()?, depth: spent.next_depth_demand()?, ..Default::default() };
   let step = cx.with_original_retirement(|cx| semio_framework_job::close_original_effect_step(cx, demand, |effect| spent.step(effect.grant().maximum_copy_bytes, effect)))?;
   if spent.terminal_is_empty() { self.spent = None; }
   cx.consume_fuel(1);
   return Ok(step.progress() != Default::default());
  }
  if self.phase == "release" {
   if let Some(job) = self.job.as_mut() {
    job.begin_close();
    if job.terminal_frame_release_bytes().is_none() {
     let step = cx.with_original_retirement(|cx| job.close_step(cx))?;
     cx.consume_fuel(1);
     return Ok(step.progress() != Default::default());
    }
    let demand = self.bundle_demands()?;
    if !cx.retained_work_can_enter(demand) { return Ok(false); }
    drop(self.job.take());
    cx.consume_retained(RetainedCloneProgress { copied_items: 1, released_bytes: demand.release_bytes, ..Default::default() })?;
    cx.consume_fuel(1);
    return Ok(true);
   }
   self.run += 1;
   self.selected = 0;
   if self.run < self.runs() { self.phase = "header"; } else { self.bundle = Some(BundleWriter::new()); self.phase = "bundle"; }
   cx.consume_fuel(1);
   return Ok(true);
  }
  let owners = self.download.original_mut().unwrap();
  if matches!(self.phase, "append" | "bundle") {
   let archive = owners.archive.as_mut().ok_or_else(|| ValueError::literal(ValueRefusalKind::InvariantViolated, "Drawing export archive missing"))?;
   let flush = self.phase == "bundle" && self.bundle.is_none();
   if let Some(moved) = page_step(cx, &owners.staging, &mut self.staged, &mut owners.page, &mut archive.pages, flush)? { return Ok(moved); }
  }
  let demand = RetirementDemand { copy_bytes: BUNDLE_STAGING_BYTES, capacity_bytes: BUNDLE_STAGING_BYTES, depth: 1, ..Default::default() };
  if !cx.retained_work_can_enter(demand) { return Ok(false); }
  let mut receipt = RetainedCloneProgress { copied_items: 1, ..Default::default() };
  match self.phase {
   "collect" => {
    let stem = std::str::from_utf8(&self.stem[..self.stem_length]).unwrap_or_default();
    owners.name = scaled_file_name(stem, self.plan.unwrap_or_default().name_scale(self.run).unwrap_or(1.0), format);
    let pages = &owners.raw.as_ref().ok_or_else(|| ValueError::literal(ValueRefusalKind::InvariantViolated, "Drawing export output ownership missing"))?.pages;
    self.length = pages.iter().map(Vec::len).sum();
    self.budget.admit(owners.name.len(), self.length, EXPORT_DOWNLOAD_BYTES).map_err(|_| Fault::from("drawing.export.bundle-size"))?;
    if owners.archive.is_none() {
     owners.archive = Some(OwnedSerializerOutput::empty());
     owners.staging.try_reserve_exact(BUNDLE_STAGING_BYTES).map_err(|_| ValueError::literal(ValueRefusalKind::AllocationFailed, "Drawing export archive buffer refused"))?;
     receipt.retained_capacity_bytes += owners.staging.capacity();
     self.bundle = Some(BundleWriter::new());
    }
    receipt.retained_capacity_bytes += owners.name.capacity();
    self.phase = "append";
   }
   "append" => {
    owners.staging.clear();
    self.staged = 0;
    let DownloadOwners { name, raw, staging, .. } = owners;
    if !self.entry_closed {
     let pages = &raw.as_ref().unwrap().pages;
     let writer = self.bundle.as_mut().ok_or_else(|| ValueError::literal(ValueRefusalKind::InvariantViolated, "Drawing export archive writer missing"))?;
     self.entry_closed = writer.entry(name, self.length, |at| pages.get(at / RASTER_PAGE_BYTES).map_or(&[][..], |page| &page[at % RASTER_PAGE_BYTES..]), staging, 1).map_err(|_| Fault::from("drawing.export.bundle-size"))?;
     receipt.copied_bytes = staging.len();
    } else {
     self.entry_closed = false;
     self.spent = raw.take().map(|output| ControlledRetirement::new(output).unwrap_or_else(|_| unreachable!()));
     self.phase = "release";
    }
   }
   _ => {
    if let Some(writer) = self.bundle.as_mut() {
     owners.staging.clear();
     self.staged = 0;
     if writer.finish(&mut owners.staging, 1).map_err(|_| Fault::from("drawing.export.bundle-size"))? { self.bundle = None; }
     receipt.copied_bytes = owners.staging.len();
    } else {
     owners.raw = owners.archive.take();
     self.phase = "output";
    }
   }
  }
  cx.consume_retained(receipt)?;
  cx.consume_fuel(1);
  Ok(true)
 }

````
**4.15** `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📤️export-document/🧵️export/🦀️.rs` ✔️ checked (1 match) — a `?` inside this `if result.is_ok()` block is allowed: `prepare_header` returns `Result<bool, OriginalTurnFailure>`
Find:
````
   self.request = Some(OwnedSerializerRequest { source: self.read.take().unwrap().into_erased(), route, generation, revision, options, children: None });

````
Replace with:
````
   let read = self.read.take().unwrap().into_erased();
   let source = if self.plan.map_or(1, |plan| plan.runs()) > 1 {
    let duplicate = read.try_duplicate();
    self.read = read.try_into_typed::<DrawingSnapshot>().ok();
    duplicate?
   } else { read };
   self.request = Some(OwnedSerializerRequest { source, route, generation, revision, options, children: None });

````
**4.16** `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📤️export-document/🧵️export/🦀️.rs` ✔️ checked (1 match) — the line that stores `handoff.output` stays unchanged, so the insertion of `📢️plan-export-notices.md` still applies; that plan must also carry notices over in `collect`
Find:
````
  self.download.original_mut().unwrap().raw = Some(handoff.output);
  self.phase = "output";

````
Replace with:
````
  self.download.original_mut().unwrap().raw = Some(handoff.output);
  self.phase = if self.runs() > 1 { "collect" } else { "output" };

````
**4.17** `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📤️export-document/🧵️export/🦀️.rs` ✔️ checked (1 match)
Find:
````
    if let Ok(Some(next)) = self.pending_selection(payload, input.interaction) { return Ok(Self::selection_demands(next)); }

````
Replace with:
````
    if let Ok(Some(next)) = self.pending_selection(payload, input.interaction) { return Ok(Self::selection_demands(next)); }
    if self.plan.is_none() && payload.scales.is_some() { return Ok(Self::planning_demands()); }

````
**4.18** `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📤️export-document/🧵️export/🦀️.rs` ✔️ checked (1 match)
Find:
````
   "output" => self.output_demands(),

````
Replace with:
````
   "output" => self.output_demands(),
   "collect" | "append" | "release" | "bundle" => self.bundle_demands(),

````
**4.19** `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📤️export-document/🧵️export/🦀️.rs` ✔️ checked (1 match) — a plan without typed scales allocates nothing; the size is refused here, before any work
Find:
````
            let mut stem = [0; export_document::EXPORT_STEM_BYTES];
            let header = self.header(payload, &mut stem)?;

````
Replace with:
````
            if self.plan.is_none() {
                if payload.scales.is_some() {
                    self.prepare_plan(payload, cx)?;
                    return Ok(if self.plan.is_some() {
                        ArtifactCommandWorkStep::Progress { stage: self.phase, preview: b"" }
                    } else {
                        cx.note_silent_gate(self.phase, None);
                        ArtifactCommandWorkStep::Pending { stage: self.phase, preview: b"" }
                    });
                }
                let request = request(payload);
                let plan = export_runs::plan_export(&request).map_err(|refusal| Fault::from(refusal.code()))?;
                if self.selected == 0 {
                    let world = self.read.as_ref().and_then(|read| read.get().artboard.as_ref()).map_or([1024.0, 1024.0], |board| [board.width, board.height]);
                    export_runs::check_sizes(&request, &plan, world).map_err(|_| size_refusal(&payload.format, world))?;
                }
                self.plan = Some(plan);
            }
            let mut stem = [0; export_document::EXPORT_STEM_BYTES];
            let header = self.header(payload, &mut stem)?;

````
**4.20** `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📤️export-document/🧵️export/🦀️.rs` ✔️ checked (1 match)
Find:
````
        if self.phase == "output" {
            let before = cx.retained_progress();
````
Replace with:
````
        if matches!(self.phase, "collect" | "append" | "release" | "bundle") {
            let stage = self.phase;
            return Ok(if self.advance_bundle(&payload.format, cx)? {
                ArtifactCommandWorkStep::Progress { stage, preview: b"" }
            } else {
                cx.note_silent_gate(stage, None);
                ArtifactCommandWorkStep::Pending { stage, preview: b"" }
            });
        }
        if self.phase == "output" {
            let before = cx.retained_progress();
````
**4.21** `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📤️export-document/🧵️export/🦀️.rs` ✔️ checked (1 match)
Find:
````
        let original: Result<_, Fault> = (|| {

````
Replace with:
````
        let preview = export_runs::run_preview(self.run, self.runs());
        let original: Result<_, Fault> = (|| {

````
**4.22** `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📤️export-document/🧵️export/🦀️.rs` ✔️ checked (1 match)
Find:
````
                  ArtifactCommandWorkStep::Pending { stage, preview: b"" }
              } else {
                  ArtifactCommandWorkStep::Progress { stage, preview: b"" }
              };
````
Replace with:
````
                  ArtifactCommandWorkStep::Pending { stage, preview }
              } else {
                  ArtifactCommandWorkStep::Progress { stage, preview }
              };
````
**4.23** `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📤️export-document/🧵️export/🦀️.rs` ✔️ checked (1 match)
Find:
````
 fn begin_close(&mut self){self.closing=true;
````
Replace with:
````
 fn begin_close(&mut self){self.closing=true;self.bundle=None;
````
**4.24** `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📤️export-document/🧵️export/🦀️.rs` ✔️ checked (1 match)
Find:
````
pub fn close_demands(&self,body:usize)->Result<semio_framework_value::RetirementDemand,ValueError>{
````
Replace with:
````
pub fn close_demands(&self,body:usize)->Result<semio_framework_value::RetirementDemand,ValueError>{if let Some(spent)=&self.spent{return Ok(RetirementDemand{copy_bytes:spent.next_copy_byte_demand()?,capacity_bytes:spent.next_capacity_byte_demand(body)?,release_bytes:spent.next_release_byte_demand()?,depth:spent.next_depth_demand()?});}
````
**4.25** `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📤️export-document/🧵️export/🦀️.rs` ✔️ checked (1 match)
Find:
````
  semio_framework_job::close_original_effect_step(cx, demand, |effect| {
   if self.request.is_some()
````
Replace with:
````
  semio_framework_job::close_original_effect_step(cx, demand, |effect| {
   if let Some(spent) = &mut self.spent {
    let poll = spent.step(effect.grant().maximum_copy_bytes, effect);
    if spent.terminal_is_empty() { self.spent = None; }
    return poll;
   }
   if self.request.is_some()
````
**4.26** `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📤️export-document/🧵️export/🦀️.rs` ✔️ checked (1 match)
Find:
````
self.closing&&self.download.terminal_is_empty()&&
````
Replace with:
````
self.closing&&self.spent.is_none()&&self.download.terminal_is_empty()&&
````
**4.27** `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🚪️io-commands/📦️packages/🦀️rust/Cargo.toml` ✔️ checked (1 match)
Find:
````
semio-framework-pixels = { workspace = true }

````
Replace with:
````
semio-framework-pixels = { workspace = true }
semio-framework-deflate = { path = "../../../../../../../../../../../../../🧰️framework/🔨️modules/🗜️deflate/📦️packages/🦀️rust" }

````

## 5. TypeScript twin (`📤️export-document/🟦️.ts`)
The TS job keeps its names; its raster formats share the scene producer and hand the pixels to `RasterCodec`. `exportDrawingRasterFiles` is the twin of the multi-run command. Not type-checked: `driveDrawingSceneWork` and `resumeDrawingSceneWorkClose` must accept a `Uint8Array` output.
**5.1** `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📤️export-document/🟦️.ts` ✔️ checked (1 match)
Find:
````
import {loadBuiltinLineBreakSource} from "../../../../../../../../../../../../🧰️framework/🔨️modules/◻️2d/📝️text/🔤️font/🧵️shape/🌐️unicode/↩️line-break/🟦️.ts";

````
Replace with:
````
import {loadBuiltinLineBreakSource} from "../../../../../../../../../../../../🧰️framework/🔨️modules/◻️2d/📝️text/🔤️font/🧵️shape/🌐️unicode/↩️line-break/🟦️.ts";
import {RasterCodec} from "../../../🚪️io/📤️export/📦️owned/🖼️codec/🟦️.ts";
import {planExport,checkSizes,exportRuns,runScale,EXPORT_DOWNLOAD_BYTES,type ExportRequest} from "../../../🧬️schema/🧮️geometry/🧾️export-runs/🟦️.ts";
import {scaledFileName} from "../../../🧬️schema/🧮️geometry/🗜️export-scales/🟦️.ts";
import {BundleBudget,BundleWriter,type BundleFile} from "../../../../../../../../../../../../🧰️framework/🔨️modules/🗜️deflate/🎒️zip/📚️bundle/🟦️.ts";

````
**5.2** `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📤️export-document/🟦️.ts` ✔️ checked (1 match)
Find:
````
scale?:number|null;selection?:readonly string[]|null};
````
Replace with:
````
scale?:number|null;selection?:readonly string[]|null;format?:"png"|"jpg"|"webp"|"gif";quality?:number|null;dither?:boolean|null};
````
**5.3** `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📤️export-document/🟦️.ts` ✔️ checked (1 match)
Find:
````
private output:PngEncodedBytes|null=null;
````
Replace with:
````
private output:PngEncodedBytes|Uint8Array|null=null;private codec:RasterCodec|null=null;
````
**5.4** `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📤️export-document/🟦️.ts` ✔️ checked (1 match)
Find:
````
this.encoder=new PngEncodeJob(this.image!,this.limits.maxEncodedBytes);this.image=null;
````
Replace with:
````
const format=this.options.format??"png";if(format==="png")this.encoder=new PngEncodeJob(this.image!,this.limits.maxEncodedBytes);else this.codec=new RasterCodec(format,this.image!,{quality:this.options.quality??90,dither:this.options.dither===true});this.image=null;
````
**5.5** `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📤️export-document/🟦️.ts` ✔️ checked (1 match)
Find:
````
  if(this.phase==="encode"){this.encodingProgress
````
Replace with:
````
  if(this.phase==="encode"&&this.codec){if(this.codec.advance(this.limits.maxEncodedBytes)){this.output=this.codec.result();this.codec=null;this.phase="complete";}c.commitSemanticWork();return;}
  if(this.phase==="encode"){this.encodingProgress
````
**5.6** `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📤️export-document/🟦️.ts` ✔️ checked (1 match)
Find:
````
result():PngEncodedBytes{
````
Replace with:
````
result():PngEncodedBytes|Uint8Array{
````
**5.7** `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📤️export-document/🟦️.ts` ✔️ checked (1 match)
Find:
````
retireOutput(output:PngEncodedBytes):RetainedWorkRetirementCursor{return output;}
````
Replace with:
````
retireOutput(output:PngEncodedBytes|Uint8Array):RetainedWorkRetirementCursor{return output instanceof Uint8Array?new RetainedWorkRetirement(()=>true):output;}
````
**5.8** `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📤️export-document/🟦️.ts` ✔️ checked (1 match)
Find:
````
intoRetirement():{job:RetainedWorkRetirementCursor;output:PngEncodedBytes|null}{
````
Replace with:
````
intoRetirement():{job:RetainedWorkRetirementCursor;output:PngEncodedBytes|Uint8Array|null}{
````
**5.9** `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📤️export-document/🟦️.ts` ✔️ checked (1 match)
Find:
````
if(!output&&this.output)cursors.push(this.output);this.output=null;
````
Replace with:
````
if(!output&&this.output&&!(this.output instanceof Uint8Array))cursors.push(this.output);this.codec?.cancel();this.codec=null;this.output=null;
````
**5.10** `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📤️export-document/🟦️.ts` ✔️ checked (1 match)
Find:
````
const bytes=Uint8Array.from(owned.bytes);
````
Replace with:
````
const bytes=Uint8Array.from(owned instanceof Uint8Array?owned:owned.bytes);
````
**5.11** `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📤️export-document/🟦️.ts` ✔️ checked (1 match)
Find:
````
Math.ceil(worldWidth*factor),height=options.height??Math.ceil(worldHeight*factor);
````
Replace with:
````
Math.ceil(worldWidth*factor-1e-9),height=options.height??Math.ceil(worldHeight*factor-1e-9);
````
**5.12** `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📤️export-document/🟦️.ts` ✔️ checked (1 match) — the find text is the end of `exportDrawingPng` after the replacement two rows above; if `control.work` allows only one export per operation, take one operation per run
Find:
````
 const bytes=Uint8Array.from(owned instanceof Uint8Array?owned:owned.bytes);await resumeDrawingSceneWorkClose(control.work,control.operation,document,owned);check();return bytes;
}

````
Replace with:
````
 const bytes=Uint8Array.from(owned instanceof Uint8Array?owned:owned.bytes);await resumeDrawingSceneWorkClose(control.work,control.operation,document,owned);check();return bytes;
}
/** 🗜️ One raster file per typed scale; more than one is bundled into a ZIP. */
export async function exportDrawingRasterFiles(document:DrawingArtifact,scene:DocumentSceneLimits,algorithms:DocumentAlgorithmLimits,request:ExportRequest&{readonly format:"png"|"jpg"|"webp"|"gif";readonly stem:string;readonly transparent?:boolean},control:Parameters<typeof exportDrawingPng>[4]):Promise<{readonly name:string;readonly bytes:Uint8Array}>{
 const planned=planExport(request);if(!("plan" in planned))throw RangeError(planned.refusal);const{plan}=planned;
 const world:[number,number]=document.artboard?[binary64Value(document.artboard.width),binary64Value(document.artboard.height)]:[1024,1024];
 const oversize=checkSizes(request,plan,world);if(oversize)throw RangeError(oversize);
 const budget=new BundleBudget(),writer=new BundleWriter(),chunks:Uint8Array[]=[];
 const drain=async(step:()=>{readonly chunks:readonly Uint8Array[];readonly done:boolean}):Promise<void>=>{for(let done=false;!done;){const turn=step();chunks.push(...turn.chunks);done=turn.done;await new Promise(resolve=>setTimeout(resolve,0));}};
 for(let run=0;run<exportRuns(plan);run++){
  const bytes=await exportDrawingPng(document,scene,algorithms,{format:request.format,width:request.width,height:request.height,scale:runScale(plan,run),transparent:request.transparent,quality:request.quality,dither:request.dither},control);
  const name=scaledFileName(request.stem,plan.scales[run]??1,request.format);
  if(exportRuns(plan)===1)return{name,bytes};
  if(budget.admit(new TextEncoder().encode(name).length,bytes.length,EXPORT_DOWNLOAD_BYTES))throw RangeError("drawing.export.bundle-size");
  const file:BundleFile={name,bytes};
  await drain(()=>writer.entry(file,4096));
 }
 await drain(()=>writer.finish(4096));
 const bytes=new Uint8Array(budget.archiveBytes());let at=0;for(const chunk of chunks){bytes.set(chunk,at);at+=chunk.length;}
 return{name:`${request.stem}.zip`,bytes};
}

````

## 6. Manifest, argument bridge and fault notices
Refusals are fault codes; the notice table gives EN and DE.
**6.1** `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🛂️manifest/🦀️.rs` ✔️ checked (1 match)
Find:
````
Renders the drawing to a downloadable PNG image, 
````
Replace with:
````
Renders the drawing to a downloadable PNG, JPEG, WebP or GIF image (several scales as one ZIP), 
````
**6.2** `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🛂️manifest/🦀️.rs` ✔️ checked (1 match)
Find:
````
Rendert die Zeichnung als PNG-Bild, 
````
Replace with:
````
Rendert die Zeichnung als PNG-, JPEG-, WebP- oder GIF-Bild (mehrere Skalierungen als ein ZIP), 
````
**6.3** `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🛂️manifest/🦀️.rs` ✔️ checked (1 match)
Find:
````
.use_when(["export the document as png", 
````
Replace with:
````
.use_when(["export the document as png", "export as jpeg, webp or gif", "export at 1x and 2x", 
````
**6.4** `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🛂️manifest/🦀️.rs` ✔️ checked (1 match)
Find:
````
                            semio_plugin::ActionArgOption::new("png", LocalizedLabel::native("PNG", "PNG")),

````
Replace with:
````
                            semio_plugin::ActionArgOption::new("png", LocalizedLabel::native("PNG", "PNG")),
                            semio_plugin::ActionArgOption::new("jpg", LocalizedLabel::native("JPEG", "JPEG")),
                            semio_plugin::ActionArgOption::new("webp", LocalizedLabel::native("WebP (lossless)", "WebP (verlustfrei)")),
                            semio_plugin::ActionArgOption::new("gif", LocalizedLabel::native("GIF", "GIF")),

````
**6.5** `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🛂️manifest/🦀️.rs` ✔️ checked (1 match)
Find:
````
"PNG Width in Pixels","PNG-Breite in Pixeln"
````
Replace with:
````
"Image Width in Pixels","Bildbreite in Pixeln"
````
**6.6** `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🛂️manifest/🦀️.rs` ✔️ checked (1 match)
Find:
````
"PNG Height in Pixels","PNG-Höhe in Pixeln"
````
Replace with:
````
"Image Height in Pixels","Bildhöhe in Pixeln"
````
**6.7** `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🛂️manifest/🦀️.rs` ✔️ checked (1 match)
Find:
````
"PNG Scale (1, 2, 3 or custom)","PNG-Maßstab (1, 2, 3 oder eigener)"
````
Replace with:
````
"Image Scale (1, 2, 3 or custom)","Bildmaßstab (1, 2, 3 oder eigener)"
````
**6.8** `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🛂️manifest/🦀️.rs` ✔️ checked (1 match)
Find:
````
LocalizedLabel::native("Copy to Clipboard (SVG, PNG)","In die Zwischenablage kopieren (SVG, PNG)")).default_value(&false)
````
Replace with:
````
LocalizedLabel::native("Copy to Clipboard (SVG, PNG)","In die Zwischenablage kopieren (SVG, PNG)")).default_value(&false),
                    semio_plugin::ActionArgDef::text("scales",LocalizedLabel::native("Several Scales, e.g. 1 2x (images)","Mehrere Skalierungen, z. B. 1 2x (Bilder)")),
                    semio_plugin::ActionArgDef {schema:semio_framework::ArgSchema::number(Some(1.0),Some(100.0),Some(1.0),true),..semio_plugin::ActionArgDef::index("quality",LocalizedLabel::native("JPEG Quality (1–100)","JPEG-Qualität (1–100)"))},
                    semio_plugin::ActionArgDef::toggle("dither",LocalizedLabel::native("Dithering (GIF)","Dithering (GIF)")).default_value(&false)
````
**6.9** `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🛂️manifest/🦀️.rs` ✔️ checked (1 match)
Find:
````
"Selection Only (PNG, SVG, PDF)","Nur Auswahl (PNG, SVG, PDF)"
````
Replace with:
````
"Selection Only (images, SVG, PDF)","Nur Auswahl (Bilder, SVG, PDF)"
````
**6.10** `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🛂️manifest/🦀️.rs` ✔️ checked (1 match) — in `editSelection`
Find:
````
                    semio_plugin::ActionArgOption::new("searchLayers", LocalizedLabel::native("Search Layers", "Ebenen suchen")),

````
Replace with:
````
                    semio_plugin::ActionArgOption::new("searchLayers", LocalizedLabel::native("Search Layers", "Ebenen suchen")),
                    semio_plugin::ActionArgOption::new("exportFormat", LocalizedLabel::native("Export Format", "Exportformat")),
                    semio_plugin::ActionArgOption::new("exportScales", LocalizedLabel::native("Export Scales", "Exportskalierungen")),
                    semio_plugin::ActionArgOption::new("exportQuality", LocalizedLabel::native("Export Quality", "Exportqualität")),
                    semio_plugin::ActionArgOption::new("exportDither", LocalizedLabel::native("Export Dithering", "Export-Dithering")),

````
**6.11** `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🌉️args-bridge/🦀️.rs` ✔️ checked (1 match)
Find:
````
"exportDocument" => { entries.entry("format".into()).or_insert_with(|| default_text(super::export_document::DEFAULT_EXPORT_FORMAT)); }
````
Replace with:
````
"exportDocument" => {
            entries.entry("format".into()).or_insert_with(|| default_text(super::export_document::DEFAULT_EXPORT_FORMAT));
            if entries.get("scales").and_then(|value| value.as_str()).is_some_and(|text| text.trim().is_empty()) { entries.remove("scales"); }
            if let Some(value) = entries.get_mut("quality") {
                if let Some(number) = value.as_str().and_then(|text| text.trim().parse::<f64>().ok()).or_else(|| value.as_f64()).filter(|number| number.is_finite()) {
                    *value = normalize_numbers(number.to_value());
                }
            }
        }
````
**6.12** `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📢️fault-notices/🦀️.rs` ✔️ checked (1 match) — drop EPS from the two texts if the EPS batch has not landed; if it has already changed this row, merge by hand
Find:
````
            ("drawing.export.format", LocalizedLabel::native("Drawings export to PNG, PDF, SVG, DXF, DWG, TXT or JSON. Choose one of these formats.", "Zeichnungen werden als PNG, PDF, SVG, DXF, DWG, TXT oder JSON exportiert. Wähle eines dieser Formate.")),

````
Replace with:
````
            ("drawing.export.format", LocalizedLabel::native("Drawings export to PNG, JPEG, WebP, GIF, PDF, SVG, EPS, DXF, DWG, TXT or JSON. Choose one of these formats.", "Zeichnungen werden als PNG, JPEG, WebP, GIF, PDF, SVG, EPS, DXF, DWG, TXT oder JSON exportiert. Wähle eines dieser Formate.")),

````
**6.13** `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📢️fault-notices/🦀️.rs` ✔️ checked (1 match)
Find:
````
            ("drawing.export.selection-formats", LocalizedLabel::native("Only PNG, SVG and PDF export the selection alone. Choose one of them or export everything.", "Nur PNG, SVG und PDF exportieren allein die Auswahl. Wähle eines davon oder exportiere alles.")),

````
Replace with:
````
            ("drawing.export.selection-formats", LocalizedLabel::native("Only images, SVG and PDF export the selection alone. Choose one of them or export everything.", "Nur Bilder, SVG und PDF exportieren allein die Auswahl. Wähle eines davon oder exportiere alles.")),

````
**6.14** `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📢️fault-notices/🦀️.rs` ✔️ checked (1 match)
Find:
````
            ("drawing.export.clipboard-format", LocalizedLabel::native("Only SVG and PNG can be copied. Choose one of the two.", "Nur SVG und PNG lassen sich kopieren. Wähle eines der beiden.")),

````
Replace with:
````
            ("drawing.export.clipboard-format", LocalizedLabel::native("Only SVG and PNG can be copied. Choose one of the two.", "Nur SVG und PNG lassen sich kopieren. Wähle eines der beiden.")),
            ("drawing.export.quality-range", LocalizedLabel::native("The quality must be a whole number from 1 to 100.", "Die Qualität muss eine ganze Zahl von 1 bis 100 sein.")),
            ("drawing.export.quality-format", LocalizedLabel::native("Only JPEG takes a quality. Choose JPEG or clear the quality.", "Nur JPEG kennt eine Qualität. Wähle JPEG oder leere die Qualität.")),
            ("drawing.export.dither-format", LocalizedLabel::native("Only GIF takes dithering. Choose GIF or switch dithering off.", "Nur GIF kennt Dithering. Wähle GIF oder schalte Dithering aus.")),
            ("drawing.export.scales-format", LocalizedLabel::native("Only PNG, JPEG, WebP and GIF export at several scales. Choose one of them or clear the scales.", "Nur PNG, JPEG, WebP und GIF exportieren in mehreren Skalierungen. Wähle eines davon oder leere die Skalierungen.")),
            ("drawing.export.scales-conflict", LocalizedLabel::native("Scales cannot be combined with a single scale, width or height. Clear one of the two.", "Skalierungen lassen sich nicht mit einem einzelnen Maßstab, einer Breite oder Höhe verbinden. Leere eines von beiden.")),
            ("drawing.export.scales-empty", LocalizedLabel::native("Enter at least one scale, such as 1 or 2x.", "Gib mindestens eine Skalierung ein, etwa 1 oder 2x.")),
            ("drawing.export.scales-syntax", LocalizedLabel::native("Write the scales as numbers such as 1, 2x or 0.5, separated by spaces or commas.", "Schreibe die Skalierungen als Zahlen wie 1, 2x oder 0.5, getrennt durch Leerzeichen oder Kommas.")),
            ("drawing.export.scales-range", LocalizedLabel::native("A scale must be above 0 and at most 16.", "Eine Skalierung muss größer als 0 und höchstens 16 sein.")),
            ("drawing.export.scales-many", LocalizedLabel::native("At most 8 scales fit in one export. Enter fewer.", "Höchstens 8 Skalierungen passen in einen Export. Gib weniger ein.")),
            ("drawing.export.scales-clipboard", LocalizedLabel::native("The clipboard takes one image. Enter one scale or export files.", "Die Zwischenablage fasst ein Bild. Gib eine Skalierung ein oder exportiere Dateien.")),
            ("drawing.export.raster-size", LocalizedLabel::native("The image is too large for this format. The largest scale that fits is {scale}.", "Das Bild ist für dieses Format zu groß. Die größte passende Skalierung ist {scale}.")),
            ("drawing.export.download-size", LocalizedLabel::native("The file exceeds the 24 MiB download limit. Choose a smaller scale or another format.", "Die Datei überschreitet die Downloadgrenze von 24 MiB. Wähle eine kleinere Skalierung oder ein anderes Format.")),
            ("drawing.export.bundle-size", LocalizedLabel::native("The files together exceed the 24 MiB download limit. Export fewer or smaller scales.", "Die Dateien zusammen überschreiten die Downloadgrenze von 24 MiB. Exportiere weniger oder kleinere Skalierungen.")),
            ("drawing.export.encoder", LocalizedLabel::native("The image could not be encoded. Choose another format.", "Das Bild liess sich nicht kodieren. Wähle ein anderes Format.")),
            ("drawing.export.setting", LocalizedLabel::native("This export setting is not valid. Check the value.", "Diese Exporteinstellung ist ungültig. Prüfe den Wert.")),

````

## 7. Inspector: an Export section with nothing selected
Smallest consistent place that works without the palette: the no-selection inspector beside Artboard. Settings are kept like the transform panel's (`options` interaction domain, per user). Format select, scales text (raster), quality text (JPEG), dithering select (GIF), then one Export action carrying them.

New file `E/📌️panels/🔍️properties/📤️export/🦀️.rs` (created unmounted on 2026-12-23, same text):
```rust
//! 📤️ The export section of the inspector: format, scales, JPEG quality and GIF dithering, then one export action.

use super::{error, text};
use crate::terminology::DrawingPlayLabels;
use crate::{drawing_play_action, ui_value_map, ui_value_number, ui_value_text};
use semio_plugin::plugin_app_close_prelude::{InputKind, Trigger};
use semio_plugin::{Buildable, BuiltNode, HasBase, HasChildren, PanelTreeBuilder, TreeWindows, UiAssemblyResult};
use semio_s_artifact_draw_drawing_geometry::export_runs::{export_settings, raster_format, ExportSettings, EXPORT_PANEL_FORMATS};
use semio_ui_contract as ui;

const ROOT: &str = "drawing-inspector.export";

#[derive(Clone, Copy)]
enum Row { Format, Scales, Quality, Dither, Run }

fn row(row: Row, settings: ExportSettings<'_>, labels: &DrawingPlayLabels) -> UiAssemblyResult<BuiltNode> {
    let edit = |operation: &str| drawing_play_action("editSelection", Some(ui_value_map([("operation", ui_value_text(operation)?)])?));
    let (id, label, control) = match row {
        Row::Run => {
            let raster = raster_format(settings.format);
            let mut args = vec![("format", ui_value_text(settings.format)?)];
            if raster { args.push(("scales", ui_value_text(settings.scales)?)); }
            if settings.format == "jpg" { args.push(("quality", ui_value_number(f64::from(settings.quality)))); }
            if settings.format == "gif" && settings.dither { args.push(("dither", semio_plugin::UiValue::Bool(true))); }
            return semio_plugin::tree_item_with_action(format!("{ROOT}.run"), ui::Label(text(labels.export_now.as_str())?), None, drawing_play_action("exportDocument", Some(ui_value_map(args)?))?);
        }
        Row::Format => {
            let (action, args) = edit("exportFormat")?;
            let mut select = ui::select(text(settings.format)?).try_id(format!("{ROOT}.format.input")).map_err(|_| error())?.try_label(labels.export_format.as_str()).map_err(|_| error())?;
            for format in EXPORT_PANEL_FORMATS { select = select.try_item(text(format)?, ui::Label(text(&format.to_ascii_uppercase())?)).map_err(|_| error())?; }
            ("format", labels.export_format, select.try_on_with(Trigger::Change, action, args.ok_or_else(error)?).map_err(|_| error())?.try_build().map_err(|_| error())?)
        }
        Row::Dither => {
            let (action, args) = edit("exportDither")?;
            let mut select = ui::select(text(if settings.dither { "true" } else { "false" })?).try_id(format!("{ROOT}.dither.input")).map_err(|_| error())?.try_label(labels.export_dither.as_str()).map_err(|_| error())?;
            for (value, name) in [("false", labels.toggle_off), ("true", labels.toggle_on)] { select = select.try_item(text(value)?, ui::Label(text(name.as_str())?)).map_err(|_| error())?; }
            ("dither", labels.export_dither, select.try_on_with(Trigger::Change, action, args.ok_or_else(error)?).map_err(|_| error())?.try_build().map_err(|_| error())?)
        }
        Row::Scales | Row::Quality => {
            let (id, operation, label, value) = if matches!(row, Row::Scales) { ("scales", "exportScales", labels.export_scales, settings.scales.to_string()) } else { ("quality", "exportQuality", labels.export_quality, settings.quality.to_string()) };
            let (action, args) = edit(operation)?;
            let control = ui::input(InputKind::Text).value(text(&value)?).commit(text("blur")?)
                .try_id(format!("{ROOT}.{id}.input")).map_err(|_| error())?.try_label(label.as_str()).map_err(|_| error())?
                .try_on_with(Trigger::Commit, action, args.ok_or_else(error)?).map_err(|_| error())?.try_build().map_err(|_| error())?;
            (id, label, control)
        }
    };
    ui::tree_item(ui::Label(text(label.as_str())?)).try_id(format!("{ROOT}.{id}")).map_err(|_| error())?.try_child(control).map_err(|_| error())?.try_build().map_err(|_| error())
}

/// 📤️ Appends the export section.
pub(super) fn section(tree: PanelTreeBuilder, options: &[String], labels: &DrawingPlayLabels, windows: &TreeWindows<'_>) -> UiAssemblyResult<PanelTreeBuilder> {
    let settings = export_settings(options.iter().map(String::as_str));
    let mut rows = vec![Row::Format];
    if raster_format(settings.format) { rows.push(Row::Scales); }
    if settings.format == "jpg" { rows.push(Row::Quality); }
    if settings.format == "gif" { rows.push(Row::Dither); }
    rows.push(Row::Run);
    tree.window_section(windows, ROOT, Some(ui::Label(text(labels.export_section.as_str())?)), true, &rows, |kind| row(*kind, settings, labels))
}
```
The imports follow `🎚️transform/🦀️.rs`; `ROOT` is its own, `text` and `error` are the parent's. Then:
**7.1** `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🔍️properties/🦀️.rs` ✔️ checked (1 match) — `transform_section` sits beside it with its own `#[path]` line above; the insertion goes after its `mod` line
Find:
````
pub mod transform_section;

````
Replace with:
````
pub mod transform_section;
#[path = "📤️export/🦀️.rs"]
mod export_section;

````
**7.2** `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🔍️properties/🦀️.rs` ✔️ checked (1 match)
Find:
````
fn artboard_section(document: &DrawingSnapshot, texts: &std::collections::BTreeMap<String,[f64;4]>,
````
Replace with:
````
fn artboard_section(document: &DrawingSnapshot, settings: &[String], texts: &std::collections::BTreeMap<String,[f64;4]>,
````
**7.3** `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🔍️properties/🦀️.rs` ✔️ checked (1 match)
Find:
````
    PanelTreeBuilder::new(ROOT)?.window_section(windows, "drawing-inspector.artboard",
````
Replace with:
````
    let tree = PanelTreeBuilder::new(ROOT)?.window_section(windows, "drawing-inspector.artboard",
````
**7.4** `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🔍️properties/🦀️.rs` ✔️ checked (1 match)
Find:
````
    })?.window_section(windows, "drawing-inspector.find", Some(ui::Label(text(labels.find_layers.as_str())?)), true, &[()], |_| transform_section::find_row(labels))?.build()

````
Replace with:
````
    })?.window_section(windows, "drawing-inspector.find", Some(ui::Label(text(labels.find_layers.as_str())?)), true, &[()], |_| transform_section::find_row(labels))?;
    export_section::section(tree, settings, labels, windows)?.build()

````
**7.5** `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🔍️properties/🦀️.rs` ✔️ checked (1 match)
Find:
````
return artboard_section(document, texts, labels, windows) };
````
Replace with:
````
return artboard_section(document, settings, texts, labels, windows) };
````
**7.6** `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🗣️terminology/🦀️.rs` ✔️ checked (1 match)
Find:
````
        fit_artboard_to_drawing: native_en "Fit Artboard to Drawing", native_de "Zeichenfläche an Zeichnung anpassen", reuse_en "Fit Artboard to Drawing", reuse_de "Zeichenfläche an Zeichnung anpassen";

````
Replace with:
````
        fit_artboard_to_drawing: native_en "Fit Artboard to Drawing", native_de "Zeichenfläche an Zeichnung anpassen", reuse_en "Fit Artboard to Drawing", reuse_de "Zeichenfläche an Zeichnung anpassen";
        export_section: native_en "Export", native_de "Export", reuse_en "Export", reuse_de "Export";
        export_format: native_en "Format", native_de "Format", reuse_en "Format", reuse_de "Format";
        export_scales: native_en "Scales (1 2x)", native_de "Skalierungen (1 2x)", reuse_en "Scales (1 2x)", reuse_de "Skalierungen (1 2x)";
        export_quality: native_en "JPEG Quality (1–100)", native_de "JPEG-Qualität (1–100)", reuse_en "JPEG Quality (1–100)", reuse_de "JPEG-Qualität (1–100)";
        export_dither: native_en "Dithering", native_de "Dithering", reuse_en "Dithering", reuse_de "Dithering";
        export_now: native_en "Export File", native_de "Datei exportieren", reuse_en "Export File", reuse_de "Datei exportieren";

````
**7.7** `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🎛️edit-selection/🎚️panel/🦀️.rs` ✔️ checked (1 match)
Find:
````
| "option" | "find" |
````
Replace with:
````
| "option" | "exportFormat" | "exportScales" | "exportQuality" | "exportDither" | "find" |
````
**7.8** `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🎛️edit-selection/🎚️panel/🦀️.rs` ✔️ checked (1 match)
Find:
````
next.extend(settings.iter().filter(|id| id.starts_with(AGAIN) || id.starts_with(FIND)).cloned());
````
Replace with:
````
next.extend(settings.iter().filter(|id| id.starts_with(AGAIN) || id.starts_with(FIND) || id.starts_with(EXPORT_SETTING_PREFIX)).cloned());
````
**7.9** `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🎛️edit-selection/🎚️panel/🦀️.rs` ✔️ checked (1 match) — the crate already uses the geometry crate (`transform_panel`)
Find:
````
use semio_s_artifact_draw_drawing_editor_interaction::panels::layers::FIND;

````
Replace with:
````
use semio_s_artifact_draw_drawing_editor_interaction::panels::layers::FIND;
use semio_s_artifact_draw_drawing_geometry::export_runs::{choose_export_setting, EXPORT_SETTING_PREFIX};

````
**7.10** `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🎛️edit-selection/🎚️panel/🦀️.rs` ✔️ checked (1 match)
Find:
````
        "searchLayers" => {

````
Replace with:
````
        "exportFormat" | "exportScales" | "exportQuality" | "exportDither" => {
            let next = choose_export_setting(&settings, operation, &payload.value).ok_or_else(|| Fault::from("drawing.export.setting"))?;
            let mut emit = Emit::default();
            emit.effects.push(option_selection_effect(&next));
            Ok(emit)
        }
        "searchLayers" => {

````
**7.11** `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🎛️edit-selection/🧬️schema/🔣️.json` ✔️ checked (1 match)
Find:
````
"searchLayers", "renameLayer",
````
Replace with:
````
"searchLayers", "exportFormat", "exportScales", "exportQuality", "exportDither", "renameLayer",
````

## 8. Closed lists and tests
`serializer-ids.test.ts`: **the test is stale, the struct is right.** `OwnedSerializerFactory::id` was removed on purpose (commit `934560b5ec91`, 2026-12-14, struct and every draw factory); a route is identified by its `IoEntry` dialects. The test was touched in the same commit and still expects `id:`; even before, the factories said `draw.export.png`, not the route text it expects. With EPS also landed the counts below are 11.
**8.1** `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/📦️owned/🧪️tests/serializer-ids.test.ts` ✔️ checked (1 match)
Find:
````
minItems:7,maxItems:7
````
Replace with:
````
minItems:10,maxItems:10
````
**8.2** `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/📦️owned/🧪️tests/serializer-ids.test.ts` ✔️ checked (1 match)
Find:
````
format:{enum:["PNG",
````
Replace with:
````
format:{enum:["PNG","JPG","WEBP","GIF",
````
**8.3** `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/📦️owned/🧪️tests/serializer-ids.test.ts` ✔️ checked (1 match)
Find:
````
new Set(fixtures.map(x=>x.id)).size).toBe(7)
````
Replace with:
````
new Set(fixtures.map(x=>x.id)).size).toBe(10)
````
**8.4** `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/📦️owned/🧪️tests/serializer-ids.test.ts` ✔️ checked (1 match)
Find:
````
for(const {format,id} of fixtures){const name=format.toLowerCase();expect(source).toContain(`pub const ${format}_FACTORY:OwnedSerializerFactory=OwnedSerializerFactory{id:"${id}",demand:${name}_demand,admit:${name}_admit}`);}
````
Replace with:
````
for(const {format,id} of fixtures){const name=format.toLowerCase(),[,artifact,standard]=id.match(/->([^/]+)\/([^/]+)\/\*$/)!;expect(source).toContain(`pub const ${format}_FACTORY:OwnedSerializerFactory=OwnedSerializerFactory{demand:${name}_demand,admit:${name}_admit}`);expect(source).toContain(`("${artifact}","${standard}")`);}
````
**8.5** `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/📦️owned/🧪️tests/serializer-ids.json` ✔️ checked (1 match)
Find:
````
{"format":"SVG",
````
Replace with:
````
{"format":"JPG","id":"s.draw.drawing/1/*->s.stdio.jpg/jfif-1.01/*"},{"format":"WEBP","id":"s.draw.drawing/1/*->s.stdio.webp/1.0/*"},{"format":"GIF","id":"s.draw.drawing/1/*->s.stdio.gif/89a/*"},{"format":"SVG",
````
**8.6** `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/📦️owned/🧪️tests/🦀️.rs` ✔️ checked (1 match)
Find:
````
"png"=>("s.stdio.png","1.2"),"svg"
````
Replace with:
````
"png"=>("s.stdio.png","1.2"),"jpg"=>("s.stdio.jpg","jfif-1.01"),"webp"=>("s.stdio.webp","1.0"),"gif"=>("s.stdio.gif","89a"),"svg"
````
**8.7** `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/🖼️canvas-laws/🦀️.rs` ✔️ checked (1 match)
Find:
````
&b"\x89PNG\r\n\x1a\n"[..]), ("dxf"
````
Replace with:
````
&b"\x89PNG\r\n\x1a\n"[..]), ("jpg", ".jpg", "image/jpeg", &b"\xff\xd8\xff"[..]), ("webp", ".webp", "image/webp", &b"RIFF"[..]), ("gif", ".gif", "image/gif", &b"GIF89a"[..]), ("dxf"
````
**8.8** `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/📦️owned/🧪️tests/🦀️.rs` ✔️ checked (1 match) — replaced by `🏔️large-raster`; the draw export no longer drives `PngEncodeJob`
Find:
````
#[test]
fn drawing_compressed_png_original_funding() {
    let contract = corpus();
    let row = &contract["pngOriginalFunding"];
    let width = row["width"].as_u64().unwrap() as u32;
    let height = row["height"].as_u64().unwrap() as u32;
    let capacity = row["capacity"].as_u64().unwrap() as usize;
    let encoded = row["encodedBytes"].as_u64().unwrap() as usize;
    let mut caller = serializer_caller(27, 1);
    let mut image = Some(semio_framework_pixels::RasterImage::new(width, height));
    let original = image.as_ref().unwrap().pixels.as_ptr();
    let mut encoder = None;
    let exact = RetainedCloneGrant { maximum_capacity_bytes: capacity, ..TURN_GRANT };
    let denied = RetainedCloneGrant { maximum_capacity_bytes: row["deniedCapacity"].as_u64().unwrap() as usize, ..exact };

    caller.bare_turn(denied, |cx| {
        let before = cx.retained_progress();
        let (result, heap) = observe(|| admit_png_encoder(cx, &mut image, &mut encoder));
        assert!(!result.unwrap());
        assert_eq!(cx.retained_progress(), before);
        assert_eq!((heap.requested_bytes, heap.released_bytes), (0, 0));
        Ok(())
    }).unwrap();
    assert_eq!(image.as_ref().unwrap().pixels.as_ptr(), original);
    assert!(encoder.is_none());

    caller.bare_turn(exact, |cx| {
        let before = cx.retained_progress();
        let (result, heap) = observe(|| admit_png_encoder(cx, &mut image, &mut encoder));
        assert!(result.unwrap());
        assert_eq!(cx.retained_progress().retained_capacity_bytes - before.retained_capacity_bytes, capacity);
        assert_eq!((heap.requested_bytes, heap.released_bytes), (capacity, 0));
        Ok(())
    }).unwrap();
    assert!(image.is_none());
    let mut encoder = encoder.unwrap();
    assert_eq!(encoder.image.pixels.as_ptr(), original);
    let before_bytes = encoder.bytes.len();
    let before_input = encoder.progress().completed;
    let denied_copy = RetainedCloneGrant { maximum_copy_bytes: encoder.next_copy_byte_demand() - 1, ..TURN_GRANT };
    caller.bare_turn(denied_copy, |cx| {
        let before = cx.retained_progress();
        let (result, heap) = observe(|| advance_png_encoder(cx, &mut encoder));
        assert!(result.unwrap().is_none());
        assert_eq!(cx.retained_progress(), before);
        assert_eq!((heap.requested_bytes, heap.released_bytes), (0, 0));
        Ok(())
    }).unwrap();
    assert_eq!(encoder.progress().completed, before_input);
    assert_eq!(encoder.bytes.len(), before_bytes);

    let mut finished = false;
    for _ in 0..width as usize * height as usize * 4 / 4096 + 2 {
        finished = caller.bare_turn(TURN_GRANT, |cx| {
            let (result, heap) = observe(|| advance_png_encoder(cx, &mut encoder));
            assert_eq!((heap.requested_bytes, heap.released_bytes), (0, 0));
            Ok(result.unwrap().unwrap())
        }).unwrap();
        if finished { break; }
    }
    assert!(finished);
    let bytes = encoder.result().unwrap();
    assert_eq!(bytes.len(), encoded);
    assert_eq!((bytes[43] >> 1) & 3, 1, "the first IDAT starts with fixed-Huffman DEFLATE");
    {
        let decoder = png::Decoder::new(std::io::Cursor::new(bytes));
        let mut reader = decoder.read_info().unwrap();
        let mut pixels = vec![0; reader.output_buffer_size()];
        let info = reader.next_frame(&mut pixels).unwrap();
        assert_eq!((info.width, info.height), (width, height));
        assert!(pixels[..info.buffer_size()].iter().all(|byte| *byte == 0));
    }
    if let Some(directory) = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR") {
        let directory = std::path::PathBuf::from(directory);
        std::fs::create_dir_all(&directory).unwrap();
        std::fs::write(directory.join("compressed-original-2048.png"), bytes).unwrap();
    }
    close_owned(encoder);
    caller.retire_exact();
}

````
Replace with:
````

````
**8.9** `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/📦️owned/🧪️tests/🧫️fixtures/🔣️.json` ✔️ checked (1 match) — only the removed test read it
Find:
````
  "pngOriginalFunding": {"width": 2048, "height": 2048, "capacity": 19007840, "deniedCapacity": 16777216, "encodedBytes": 167503},

````
Replace with:
````

````
**8.10** `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/🖼️canvas-laws/🦀️.rs` ✔️ checked (1 match)
Find:
````
scale: None, selection: None, clipboard: None };
````
Replace with:
````
scale: None, selection: None, clipboard: None, scales: None, quality: None, dither: None };
````
**8.11** `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/🖼️canvas-laws/🦀️.rs` ✔️ checked (1 match)
Find:
````
/// 📤️ `exportDocument` (palette default `pdf`)
````
Replace with:
````
/// 🗜️ Two typed scales arrive as one ZIP holding both files.
#[semio_framework_async_macros::async_test]
async fn export_document_bundles_several_scales_into_one_zip() {
    let (mut app, meta) = inline_selection_app().await;
    let (_result, receipt) = settled(&mut app, DrawingCommand::ExportDocument(export_document::ExportDocument { format: "png".into(), scales: Some("0.25 0.5".into()), ..Default::default() }), &meta).await;
    let [download] = receipt.downloads.as_slice() else { panic!("one archive required") };
    assert!(download.filename.ends_with(".zip"), "{}", download.filename);
    assert_eq!(download.mime_type, "application/zip");
    let bytes = base64_codec::base64_standard_decode(std::str::from_utf8(&download.data).unwrap()).expect("base64 body");
    assert!(bytes.starts_with(b"PK\x03\x04"));
    let text = String::from_utf8_lossy(&bytes);
    assert!(text.contains("@0.25x.png") && text.contains("@0.5x.png"));
    artifact_laws::close_registered_fixture_app(&mut app.0, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, app.1.cx()).expect("original caller paid app close");
}

/// 📤️ `exportDocument` (palette default `pdf`)
````
