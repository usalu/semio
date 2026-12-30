
use semio_framework_job::{OriginalTurnFailure, StepContext};
use semio_framework_value::{RetainedCloneProgress, RetirementDemand, ValueError, ValueRefusalKind, paged::PagedBytes, retirement::controlled::ControlledRetirement};
type OriginalDonor = ControlledRetirement<PagedBytes<{64 * 1024 * 1024}>>;
pub(crate) mod faithful_primitives { pub(crate) use crate::image_filter::{ForwardSheet, rect_in_trim}; }

pub(crate) const MAX_LAYOUT_EXPORT_IMAGE_PIXELS: u64 = 67_108_864;
const OUTPUT_BODY_BYTES: usize = 8192;
pub(crate) const MAX_LAYOUT_EXPORT_PIXELS: u64 = 4_194_304;
use std::mem::size_of;
use png_forward::PngForwardOriginal;
use direct_png::DirectPngWitness;
use semio_framework_pixels_raster::{Orientation,PagedRaster};
struct ImageOwners { pdf_png_stream: Option<pdf_stream::PdfPngStream>, png_forward: Option<PngForwardOriginal>, direct_png_witness: Option<DirectPngWitness> }
struct Fidelity { item: usize, owners: ImageOwners, prepared: bool, deferred_pdf_images: usize, direct_png_fallback: Option<usize>, shapes: Vec<PaintShape> }
impl Fidelity { fn shape(&self, index: usize) -> Option<&PaintShape> { self.shapes.get(index) } }
enum PaintShape { Image { source: usize }, Other }
enum PdfItem { Image { link: Option<usize>, raster: Option<PdfRaster>, width: f64, height: f64 }, Other }
enum RasterStorage { PdfPngStream, PngRowReplay, Paged(PagedRaster), Oriented(raster_orientation::UprightRaster) }
struct PdfRaster { reduced: bool, width: u32, height: u32, resource: Option<usize>, rgba: RasterStorage }
#[derive(PartialEq)]
enum PdfSection { ImageBegin, ImageRgb, ImageAlpha, ImageAlphaEnd, Other }
struct PdfItems(Vec<PdfItem>);
impl PdfItems {
    fn get(&self, index: usize) -> Option<&PdfItem> { self.0.get(index) }
    fn get_mut(&mut self, index: usize) -> Option<&mut PdfItem> { self.0.get_mut(index) }
    fn entry_depth(&self, _: usize) -> Result<usize, ValueError> { Ok(1) }
}
pub(crate) mod reduce {
    pub fn pdf_pixel_side(shown: f64) -> u32 { (shown * (300.0 / 72.0) - 1e-6).ceil().max(1.0) as u32 }
    #[derive(Clone, Copy)]
    pub struct ImageBudget;
    impl ImageBudget { pub(super) fn remove_streamed_pdf(&mut self, _: &super::PdfItem) -> Result<(), &'static str> { Ok(()) }
      pub(super) fn remove_streamed(&mut self, _: super::LayoutExportKind, _: f64, _: &super::PdfItem) -> Result<(), &'static str> { Ok(()) } }
}
#[derive(PartialEq)]
enum ExportStage { Encode }
#[derive(PartialEq, Clone, Copy)]
enum LayoutExportKind { Pdf, Png }
#[derive(PartialEq)]
enum PngRowSection { Initialize, Fill, Data }
use crate::zip::PageZipState;
struct Request { kind: LayoutExportKind }
#[derive(Clone, Copy)]
enum PagedRasterFormat { Png }
struct LayoutExportJob {
    fidelity: Option<Fidelity>, pdf_items: PdfItems, pdf_section: PdfSection, pdf_item_cursor: usize,
    image_budget: reduce::ImageBudget, stage: ExportStage, request: Option<Request>,
    raster_scale: f64, png_row_section: PngRowSection, png_shape_cursor: usize, page_zip: PageZipState, encode_cursor: usize,
    active_page: usize, page_dimensions: [(u32, u32); 2], 
}
impl LayoutExportJob {
    fn bundled(&self) -> bool { self.request.as_ref().is_some_and(|request| request.kind==LayoutExportKind::Png) && self.pdf_items.0.len() > 1 }
    fn defers_pdf_originals(&self) -> bool { self.request.as_ref().is_some_and(|request| request.kind==LayoutExportKind::Pdf) && self.pdf_items.0.len() > 1 }
    fn forward_png_target(&self,_:PagedRasterFormat)->Option<faithful_primitives::ForwardSheet> {
        if self.request.as_ref()?.kind!=LayoutExportKind::Png{return None;}
        let (width,height)=self.page_dimensions[self.fidelity.as_ref()?.item];
        faithful_primitives::ForwardSheet::new([width as f64,height as f64],1.0,[width,height])
    }
    fn pdf_png_target(&self,_:PagedRasterFormat)->Option<(u32,u32)> {
        (self.request.as_ref()?.kind==LayoutExportKind::Pdf).then(||self.page_dimensions[self.fidelity.as_ref().unwrap().item])
    }
    fn page_items(&self) -> (usize,usize) { (self.active_page,self.active_page+1) }
    fn raster_page_size(&self) -> Result<(u32,u32), String> { Ok(self.page_dimensions[self.active_page]) }
}

fn read_depth(bytes: &PagedBytes<{64 * 1024 * 1024}>, first: usize, last: usize) -> Result<usize, ValueError> {
    Ok(bytes.byte_read_depth(first)?.max(bytes.byte_read_depth(last)?))
}

pub(crate) fn run() {
    use std::path::PathBuf;
    let folder = PathBuf::from(std::env::args_os().nth(1).unwrap());
    let modes: Vec<_> = std::env::args().skip(3).collect();
    let has = |flag: &str| modes.iter().any(|mode| mode == flag);
    if has("--png-print-color") {
        prove_layout_png_color(&folder);
    } else if has("--direct-png-orientation") {
        prove_direct_png_orientation(&folder);
    } else if has("--png-archive-replay") {
        prove_png_archive_replay(&folder);
    } else if has("--pdf-replay-dispatch") {
        prove_pdf_replay_dispatch(&folder);
    } else if has("--sequential-png") || has("--sequential-pdf") {
        let mut sequence = PrintSheetSequence::new(2);
        let run = |path: &std::path::Path| {
            if has("--sequential-png") { prove_png_forward(path, true) }
            else { prove_pdf(path) }
        };
        while sequence.advance(&folder, &run) {}
        assert_eq!(sequence.completed(), 2);
        println!("Two distinct A4 inputs each retired before the next fixture source opened");
    } else if has("--png-card") || has("--png-forward") {
        prove_png_forward(&folder, has("--png-card"));
    } else {
        prove_pdf(&folder);
    }
}

struct FullyRetiredSheet;

struct PrintSheetSequence {
    count: usize,
    completed: usize,
}

impl PrintSheetSequence {
    fn new(count: usize) -> Self { Self { count, completed: 0 } }

    fn completed(&self) -> usize { self.completed }

    fn advance(&mut self, root: &std::path::Path, render: &impl Fn(&std::path::Path) -> FullyRetiredSheet) -> bool {
        if self.completed == self.count { return false; }
        let folder = root.join(format!("sheet-{}", self.completed + 1));
        let FullyRetiredSheet = render(&folder);
        self.completed += 1;
        true
    }
}

fn prove_pdf(folder: &std::path::Path) -> FullyRetiredSheet {
    use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller};
    use semio_framework_value::{ByteReadSource, RetainedCloneGrant};
    use std::{fs, path::PathBuf};

    let mut bytes = fs::read(folder.join("owner-input.png")).unwrap();
    let expected = fs::read(folder.join("owner-expected.rgba")).unwrap();
    let width = u32::from_be_bytes(bytes[16..20].try_into().unwrap());
    let height = u32::from_be_bytes(bytes[20..24].try_into().unwrap());
    let stock = RetainedCloneGrant { maximum_items: usize::MAX / 4, maximum_copy_bytes: usize::MAX / 4, maximum_capacity_bytes: usize::MAX / 4, maximum_release_bytes: usize::MAX / 4, maximum_depth: 64 };
    let grant = RetainedCloneGrant { maximum_items: 64, maximum_copy_bytes: 1 << 28, maximum_capacity_bytes: 1 << 28, maximum_release_bytes: 1 << 28, maximum_depth: 32 };
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(7311), Generation(1), stock, semio_framework_job::default_now_us, u64::MAX, u64::MAX);
    let mut donor = ControlledRetirement::retain(PagedBytes::try_from_slice(&bytes).unwrap());
    assert!(pdf_stream::PdfPngStream::matches_source(donor.original().unwrap(), (width, height)));
    bytes[28] = 1;
    let interlaced = PagedBytes::try_from_slice(&bytes).unwrap();
    assert!(!pdf_stream::PdfPngStream::matches_source(&interlaced, (width, height)));
    assert!(caller.turn(RetainedCloneGrant { maximum_copy_bytes: 0, ..grant }, |cx| pdf_stream::PdfPngStream::admit(0, &mut donor, cx)).unwrap().is_none());
    let mut stream = caller.turn(grant, |cx| pdf_stream::PdfPngStream::admit(0, &mut donor, cx)).unwrap().unwrap();
    assert!(donor.terminal_is_empty());
    assert!(stream.dimensions().is_none());
    for _ in 0..10_000 {
        if stream.dimensions().is_some() { break; }
        caller.turn(grant, |cx| stream.plan_one(cx)).unwrap();
    }
    assert_eq!(stream.dimensions(), Some((width, height)));
    for alpha in [false, true] {
        let mut body = Vec::new();
        for _ in 0..2_000_000 {
            if stream.plane_complete(alpha) { break; }
            if stream.chunk().is_empty() {
                caller.turn(grant, |cx| stream.advance(alpha, cx)).unwrap();
            } else {
                body.extend_from_slice(stream.chunk());
                stream.consume_chunk();
            }
        }
        assert!(stream.plane_complete(alpha));
        let stride = if alpha { 1 } else { 3 };
        assert_eq!(body.len(), width as usize * height as usize * stride);
        for (reference, observed) in expected.chunks_exact(4).zip(body.chunks_exact(stride)) {
            assert_eq!(observed, if alpha { &reference[3..] } else { &reference[..3] });
        }
        fs::write(folder.join(if alpha { "owner-alpha.raw" } else { "owner-rgb.raw" }), body).unwrap();
    }
    close_stream(stream, &mut caller, grant);

    let page = [595.2755905511812, 841.8897637795276];
    let card = [0.0, 0.0, page[0], page[1], 0.0];
    let contained_height = page[0] * 3508.0 / 2481.0;
    let image = [0.0, (page[1] - contained_height) / 2.0, page[0], contained_height];
    let geometry = PlacedPdfPng::from_full_sheet(page, card, image, image, [2481, 3508]).unwrap();
    assert!(image[1] > 0.0 && geometry.pdf_clip(page[1])[1] > 0.0);
    assert!(PlacedPdfPng::from_full_sheet(page, [0.0, 0.0, page[0], page[1], 1.0], image, image, [2481, 3508]).is_none());
    assert!(PlacedPdfPng::from_full_sheet(page, card, image, image, [2481, 3507]).is_none());
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert!(PlacedPdfPng::from_full_sheet([page[0], bad], card, image, image, [2481, 3508]).is_none());
        assert!(PlacedPdfPng::from_full_sheet(page, [0.0, 0.0, page[0], bad, 0.0], image, image, [2481, 3508]).is_none());
        assert!(PlacedPdfPng::from_full_sheet(page, card, image, [bad, 0.0, image[2], image[3]], [2481, 3508]).is_none());
    }
    assert!(PlacedPdfPng::from_full_sheet(page, card, image, [0.0, 0.0, page[0] + 1.0, page[1]], [2481, 3508]).is_none());

    let neutral = fs::read(folder.join("owner-input.png")).unwrap();
    let dimensions = (width, height);
    let placed = PlacedPdfPng { image: [3.0, 5.0, 100.0, 60.0], clip: [3.0, 5.0, 100.0, 60.0], dimensions };
    assert_eq!(placed.pdf_clip(90.0), [3.0, 25.0, 100.0, 60.0]);
    let mut donor = ControlledRetirement::retain(PagedBytes::try_from_slice(&neutral).unwrap());
    let mut stream = caller.turn(grant, |cx| pdf_stream::PdfPngStream::admit_with_placement(0, Some(placed), &mut donor, cx)).unwrap().unwrap();
    assert!(matches!(caller.turn(RetainedCloneGrant { maximum_copy_bytes: 0, ..grant }, |cx| stream.advance_card(&mut donor, cx)).unwrap(), card_witness::CardWitnessTurn::Pending));
    let mut resumed = false;
    for _ in 0..200_000 {
        if matches!(caller.turn(grant, |cx| stream.advance_card(&mut donor, cx)).unwrap(), card_witness::CardWitnessTurn::Ready) {
            resumed = true;
            break;
        }
    }
    assert!(resumed && donor.terminal_is_empty());
    assert_eq!(stream.dimensions(), Some(dimensions));
    for alpha in [false, true] {
        let mut body = Vec::new();
        for _ in 0..2_000_000 {
            if stream.plane_complete(alpha) { break; }
            if stream.chunk().is_empty() {
                caller.turn(grant, |cx| stream.advance(alpha, cx)).unwrap();
            } else {
                body.extend_from_slice(stream.chunk());
                stream.consume_chunk();
            }
        }
        let stride = if alpha { 1 } else { 3 };
        assert_eq!(body, expected.chunks_exact(4).flat_map(|pixel| if alpha { &pixel[3..] } else { &pixel[..3] }).copied().collect::<Vec<_>>());
        assert_eq!(body.len(), width as usize * height as usize * stride);
        assert!(stream.plane_complete(alpha));
        fs::write(folder.join(if alpha { "owner-alpha.raw" } else { "owner-rgb.raw" }), body).unwrap();
    }
    close_stream(stream, &mut caller, grant);

    if let Some(inputs) = std::env::args_os().nth(2) {
        let inputs = PathBuf::from(inputs);
        for name in ["before-idat", "after-idat", "bad-exif-crc"] {
            let encoded = fs::read(inputs.join(format!("{name}.png"))).unwrap();
            let placed = PlacedPdfPng { dimensions: (3, 2), ..placed };
            let mut donor = ControlledRetirement::retain(PagedBytes::try_from_slice(&encoded).unwrap());
            let first = donor.original().unwrap().contiguous_at(0).unwrap().as_ptr();
            let mut stream = caller.turn(grant, |cx| pdf_stream::PdfPngStream::admit_with_placement(0, Some(placed), &mut donor, cx)).unwrap().unwrap();
            let mut returned = false;
            for _ in 0..10_000 {
                if matches!(caller.turn(grant, |cx| stream.advance_card(&mut donor, cx)).unwrap(), card_witness::CardWitnessTurn::Fallback) {
                    returned = true;
                    break;
                }
            }
            assert!(returned, "{name}");
            let source = donor.original().unwrap();
            assert_eq!(first, source.contiguous_at(0).unwrap().as_ptr());
            assert!(encoded.iter().enumerate().all(|(index, byte)| source.byte_at(index) == Some(*byte)));
            close_stream(stream, &mut caller, grant);
            while !donor.terminal_is_empty() {
                caller.turn(grant, |cx| {
                    let body = cx.retained_grant().maximum_copy_bytes;
                    let demand = donor.next_demand(body)?;
                    semio_framework_job::close_original_effect_step(cx, demand, |effect| donor.step(body, effect))
                }).unwrap();
            }
        }
    }

    if let Ok(corrupt) = fs::read(folder.join("owner-corrupt.png")) {
        let mut donor = ControlledRetirement::retain(PagedBytes::try_from_slice(&corrupt).unwrap());
        let mut rejected = caller.turn(grant, |cx| pdf_stream::PdfPngStream::admit(0, &mut donor, cx)).unwrap().unwrap();
        let mut provisional = 0;
        let mut failure = None;
        for _ in 0..10_000 {
            if rejected.chunk().is_empty() {
                if let Err(error) = caller.turn(grant, |cx| rejected.advance(false, cx)) {
                    failure = Some(error);
                    break;
                }
            } else {
                provisional += rejected.chunk().len();
                rejected.consume_chunk();
            }
        }
        let failure = format!("{:?}", failure.expect("corrupt source must refuse before RGB completion"));
        assert!(failure.contains("PNG stream size or Adler mismatch"), "{failure}");
        assert_eq!(provisional, width as usize * height as usize * 3);
        assert!(!rejected.plane_complete(false));
        close_stream(rejected, &mut caller, grant);

        let verified = fs::read(folder.join("owner-input.png")).unwrap();
        let mut donor = ControlledRetirement::retain(PagedBytes::try_from_slice(&verified).unwrap());
        let mut cancelled = caller.turn(grant, |cx| pdf_stream::PdfPngStream::admit(0, &mut donor, cx)).unwrap().unwrap();
        for _ in 0..10_000 {
            if cancelled.plane_complete(false) { break; }
            if cancelled.chunk().is_empty() {
                caller.turn(grant, |cx| cancelled.advance(false, cx)).unwrap();
            } else {
                cancelled.consume_chunk();
            }
        }
        assert!(cancelled.plane_complete(false));
        caller.cancel().cancel_now();
        assert!(!caller.turn(grant, |cx| cancelled.advance(true, cx)).unwrap());
        assert!(cancelled.chunk().is_empty() && !cancelled.plane_complete(true));
        close_stream(cancelled, &mut caller, grant);
        println!("Late PNG corruption and cancellation between planes refused further output and retired all custody");
    }
    caller.retire(stock);
    println!("Actual live PDF row owner completed RGB, replay release, alpha, and terminal retirement for {width}×{height}");
    FullyRetiredSheet
}

fn close_stream(stream: pdf_stream::PdfPngStream, caller: &mut semio_framework_job::OriginalJobFixtureCaller, grant: semio_framework_value::RetainedCloneGrant) {
    use semio_framework_value::retirement::controlled::ControlledRetirement;
    let mut close = ControlledRetirement::new(stream).ok().unwrap();
    for _ in 0..2_000_000 {
        if close.terminal_is_empty() { break; }
        let demand = close.next_demand(OUTPUT_BODY_BYTES).unwrap();
        caller.retirement_turn(grant, |cx| semio_framework_job::close_original_effect_step(cx, demand, |effect| close.step(OUTPUT_BODY_BYTES, effect))).unwrap();
    }
    assert!(close.terminal_is_empty());
}

fn prove_png_forward(folder: &std::path::Path, card: bool) -> FullyRetiredSheet {
    use crate::image_filter::{ForwardSheet, paper_coverage, pixel_region, source_over};
    use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller};
    use semio_framework_pixels::png_encoding::PngRowEncoder;
    use semio_framework_value::RetainedCloneGrant;
    use std::{fs, num::NonZeroU32};

    let input = fs::read(folder.join("owner-input.png")).unwrap();
    let corrupt = fs::read(folder.join("owner-corrupt.png")).ok();
    let dimensions = [16, 20].map(|offset| u32::from_be_bytes(input[offset..offset+4].try_into().unwrap()));
    let scale = 300.0 / 72.0;
    let trim = if dimensions == [6, 5] {
        if card { [5.98, 4.69] } else { [5.65, 4.7] }
    } else { [595.2755905511812, 841.8897637795276].map(|length| length * scale) };
    let sheet = trim.map(|edge| edge / scale);
    let geometry = if card {
        let factor = (sheet[0] / f64::from(dimensions[0])).min(sheet[1] / f64::from(dimensions[1]));
        let span = dimensions.map(|side| f64::from(side) * factor);
        let image = [(sheet[0] - span[0]) / 2.0, (sheet[1] - span[1]) / 2.0, span[0], span[1]];
        ForwardSheet::placed(sheet, scale, dimensions, image, image).unwrap()
    } else { ForwardSheet::new(sheet, scale, dimensions).unwrap() };
    let stock = RetainedCloneGrant { maximum_items: usize::MAX / 4, maximum_copy_bytes: usize::MAX / 4, maximum_capacity_bytes: usize::MAX / 4, maximum_release_bytes: usize::MAX / 4, maximum_depth: 64 };
    let grant = RetainedCloneGrant { maximum_items: 64, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 32 };

    let mut cases = vec![(&input, 0)];
    if let Some(corrupt) = corrupt.as_ref() { cases.extend([(corrupt, 1), (&input, 2)]); }
    for (bytes, mode) in cases {
        let mut caller = OriginalJobFixtureCaller::admit(OperationId(7311 + mode), Generation(1), stock, semio_framework_job::default_now_us, u64::MAX, u64::MAX);
        let mut donor = OriginalDonor::retain(PagedBytes::try_from_slice(bytes).unwrap());
        let mut stream = caller.turn(grant, |cx| {
            if card { png_forward::PngForwardOriginal::admit_card(0, geometry, &mut donor, cx) }
            else { png_forward::PngForwardOriginal::admit(0, geometry, &mut donor, cx) }
        }).unwrap().unwrap();
        assert!(donor.terminal_is_empty());
        if card {
            let mut witnessed = false;
            for _ in 0..200_000 {
                if matches!(caller.turn(grant, |cx| stream.advance_card(&mut donor, cx)).unwrap(), card_witness::CardWitnessTurn::Ready) {
                    witnessed = true;
                    break;
                }
            }
            assert!(witnessed && donor.terminal_is_empty());
        }
        assert_eq!(caller.turn(RetainedCloneGrant { maximum_items: 0, ..grant }, |cx| stream.advance(0, false, cx)).unwrap(), Some(false));
        let mut encoder = PngRowEncoder::new(dimensions[0], dimensions[1]).unwrap().with_pixels_per_metre(NonZeroU32::new(11811).unwrap());
        let mut png = Vec::new();
        let mut failure = None;
        for y in 0..dimensions[1] {
            for _ in 0..20_000 {
                if caller.turn(grant, |cx| stream.advance(y, false, cx)).unwrap().is_none() { break; }
            }
            let mut row = vec![255; dimensions[0] as usize * 4];
            for x in 0..dimensions[0] {
                let [_, _, dx, dy] = pixel_region(trim, x, y);
                let pixel = &mut row[x as usize * 4..x as usize * 4 + 4];
                source_over(pixel, stream.sample(x, y).unwrap());
                paper_coverage(pixel, dx, dy);
            }
            if mode == 2 {
                caller.cancel().cancel_now();
                assert_eq!(caller.turn(grant, |cx| stream.advance(y + 1, false, cx)).unwrap(), Some(false));
                break;
            }
            if y + 1 == dimensions[1] {
                for _ in 0..20_000 {
                    match caller.turn(grant, |cx| stream.advance(y, true, cx)) {
                        Ok(None) => break,
                        Ok(Some(_)) => {},
                        Err(error) => { failure = Some(format!("{error:?}")); break; }
                    }
                }
                if failure.is_some() { break; }
                assert!(stream.is_retired());
            }
            let mut out = Vec::with_capacity(PngRowEncoder::MAXIMUM_APPEND_BYTES);
            loop {
                let consumed = encoder.encode(&row, y, &mut out).unwrap();
                png.extend_from_slice(&out);
                out.clear();
                if consumed == 0 || encoder.done() { break; }
            }
        }
        if mode == 0 {
            assert!(encoder.done() && stream.is_retired());
            fs::write(folder.join(if card { "placed-gated-output.png" } else { "forward-gated-output.png" }), png).unwrap();
        } else {
            assert!(!png.ends_with(b"IEND\xaeB\x60\x82"));
            if mode == 1 { assert!(failure.unwrap().contains("Adler")); }
            let mut owner = ControlledRetirement::retain(stream);
            for _ in 0..20_000 {
                if owner.terminal_is_empty() { break; }
                caller.turn(grant, |cx| {
                    let body = cx.retained_grant().maximum_copy_bytes;
                    let demand = owner.next_demand(body)?;
                    semio_framework_job::close_original_effect_step(cx, demand, |effect| owner.step(body, effect))
                }).unwrap();
            }
            assert!(owner.terminal_is_empty());
        }
        caller.retire(stock);
    }
    if dimensions == [6, 5] {
        let mut caller = OriginalJobFixtureCaller::admit(OperationId(7311), Generation(1), stock, semio_framework_job::default_now_us, u64::MAX, u64::MAX);
        let mut donor = OriginalDonor::retain(PagedBytes::try_from_slice(&input).unwrap());
        let mut stream = caller.turn(grant, |cx| png_forward::PngForwardOriginal::admit(0, geometry, &mut donor, cx)).unwrap().unwrap();
        let refused = caller.turn(grant, |cx| stream.advance(dimensions[1] - 1, true, cx))
            .expect_err("a premature PNG finish must never admit IEND");
        assert!(format!("{refused:?}").contains("lost its source window"));
        caller.cancel().cancel_now();
        assert_eq!(caller.turn(grant, |cx| stream.advance(dimensions[1] - 1, true, cx)).unwrap(), Some(false));
        retire(&mut caller, &mut ControlledRetirement::retain(stream), grant);
        caller.retire(stock);
    }
    if card {
        for name in ["before-idat", "after-idat", "bad-exif-crc"] {
            use semio_framework_value::ByteReadSource;
            let encoded = fs::read(folder.join(format!("{name}.png"))).unwrap();
            let geom = ForwardSheet::new([3.0, 2.0], 1.0, [3, 2]).unwrap();
            let mut caller = OriginalJobFixtureCaller::admit(OperationId(7311), Generation(1), stock, semio_framework_job::default_now_us, u64::MAX, u64::MAX);
            let mut donor = OriginalDonor::retain(PagedBytes::try_from_slice(&encoded).unwrap());
            let first = donor.original().unwrap().contiguous_at(0).unwrap().as_ptr();
            let mut stream = caller.turn(grant, |cx| png_forward::PngForwardOriginal::admit_card(0, geom, &mut donor, cx)).unwrap().unwrap();
            let mut returned = false;
            for _ in 0..10_000 {
                if matches!(caller.turn(grant, |cx| stream.advance_card(&mut donor, cx)).unwrap(), card_witness::CardWitnessTurn::Fallback) {
                    returned = true;
                    break;
                }
            }
            assert!(returned, "{name}");
            let source = donor.original().unwrap();
            assert_eq!(first, source.contiguous_at(0).unwrap().as_ptr());
            assert!(encoded.iter().enumerate().all(|(index, byte)| source.byte_at(index) == Some(*byte)));
            assert!(stream.is_retired());
            retire(&mut caller, &mut donor, grant);
            retire(&mut caller, &mut ControlledRetirement::retain(stream), grant);
            caller.retire(stock);
        }
    }
    println!("Actual live forward owner and row encoder passed paid row gating and clipped paint for {}×{}", dimensions[0], dimensions[1]);
    FullyRetiredSheet
}

fn retire<T: semio_framework_value::RetireOwned>(
    caller: &mut semio_framework_job::OriginalJobFixtureCaller,
    owner: &mut ControlledRetirement<T>,
    grant: semio_framework_value::RetainedCloneGrant,
) {
    for _ in 0..20_000 {
        if owner.terminal_is_empty() { break; }
        caller.turn(grant, |cx| {
            let body = cx.retained_grant().maximum_copy_bytes;
            let demand = owner.next_demand(body)?;
            semio_framework_job::close_original_effect_step(cx, demand, |effect| owner.step(body, effect))
        }).unwrap();
    }
    assert!(owner.terminal_is_empty());
}

fn prove_pdf_replay_dispatch(folder: &std::path::Path) {
    use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller};
    use semio_framework_value::RetainedCloneGrant;
    use std::io::{BufWriter, Read, Write};
    let full_size = folder.join("sheet-1/owner-input.png").is_file();
    let paths = if full_size { [folder.join("sheet-1/owner-input.png"), folder.join("sheet-2/owner-input.png")] }
        else { [folder.join("owner-input.png"), folder.join("before-idat.png")] };
    let dimensions = paths.each_ref().map(|path| {
        let mut header = [0; 24];
        std::fs::File::open(path).unwrap().read_exact(&mut header).unwrap();
        (u32::from_be_bytes(header[16..20].try_into().unwrap()), u32::from_be_bytes(header[20..24].try_into().unwrap()))
    });
    let grant = RetainedCloneGrant { maximum_items: 64, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 32 };
    let stock = RetainedCloneGrant { maximum_items: usize::MAX/4, maximum_copy_bytes: usize::MAX/4, maximum_capacity_bytes: usize::MAX/4, maximum_release_bytes: usize::MAX/4, maximum_depth: 64 };
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(7311), Generation(1), stock, semio_framework_job::default_now_us, u64::MAX, u64::MAX);
    let mut job = LayoutExportJob {
        fidelity: Some(Fidelity {item: 0, owners: ImageOwners {pdf_png_stream: None, png_forward: None, direct_png_witness: None}, prepared: false, deferred_pdf_images: 0, direct_png_fallback: None, shapes: vec![]}),
        pdf_items: PdfItems([0,1].into_iter().map(|link| PdfItem::Image {link: Some(link), raster: None, width: f64::from(dimensions[link].0), height: f64::from(dimensions[link].1)}).collect()),
        pdf_section: PdfSection::Other, pdf_item_cursor: 0, image_budget: reduce::ImageBudget,
        stage: ExportStage::Encode, request: Some(Request {kind: LayoutExportKind::Pdf}), raster_scale: 1.0,
         png_row_section: PngRowSection::Initialize, png_shape_cursor: 0, page_zip: PageZipState::default(), encode_cursor: 0,
         active_page: 0, page_dimensions: dimensions,
    };
    let denied = RetainedCloneGrant { maximum_copy_bytes: 0, ..grant };
    let mut source_order = Vec::new();
    for (index, path) in paths.iter().enumerate() {
        let mut donor = OriginalDonor::retain(PagedBytes::try_from_slice(&std::fs::read(path).unwrap()).unwrap());
        source_order.push(index);
        job.fidelity.as_mut().unwrap().item = index;
        assert!(pdf_stream::PdfPngStream::matches_source(donor.original().unwrap(), dimensions[index]));
        assert!(!caller.turn(denied, |cx| job.record_deferred_raster(dimensions[index], LayoutExportKind::Pdf, cx)).unwrap());
        assert!(!job.requires_pdf_original_replay(index));
        assert!(caller.turn(grant, |cx| job.record_deferred_raster(dimensions[index], LayoutExportKind::Pdf, cx)).unwrap());
        assert!(donor.original_is_untouched());
        assert!(job.fidelity.as_ref().unwrap().owners.pdf_png_stream.is_none());
        retire(&mut caller, &mut donor, grant);
    }
    job.fidelity.as_mut().unwrap().prepared = true;
    for (index, path) in paths.iter().enumerate() {
        job.pdf_item_cursor = index;
        job.pdf_section = PdfSection::ImageBegin;
        assert!(job.requires_pdf_original_replay(index));
        if index == 1 {
            let mut changed_header = std::fs::read(path).unwrap();
            changed_header[28] = 1;
            let mut changed = OriginalDonor::retain(PagedBytes::try_from_slice(&changed_header).unwrap());
            let rejected = caller.turn(grant, |cx| {
                let replay = job.pdf_original_replay().unwrap();
                job.begin_pdf_original_replay(replay, PagedRasterFormat::Png, &mut changed, cx)
            }).unwrap_err();
            assert!(format!("{rejected:?}").contains("changed before resource replay"));
            assert!(changed.original_is_untouched());
            retire(&mut caller, &mut changed, grant);
        }
        let mut donor = OriginalDonor::retain(PagedBytes::try_from_slice(&std::fs::read(path).unwrap()).unwrap());
        source_order.push(index);
        assert!(caller.turn(grant, |cx| {
            let replay = job.pdf_original_replay().unwrap();
            job.begin_pdf_original_replay(replay, PagedRasterFormat::Png, &mut donor, cx)
        }).unwrap());
        assert!(donor.terminal_is_empty());
        assert!(!job.requires_pdf_original_replay(index));
        for alpha in [false, true] {
            job.pdf_section = if alpha { PdfSection::ImageAlpha } else { PdfSection::ImageRgb };
            let mut output = full_size.then(|| {
                let name = if alpha { "owner-alpha.raw" } else { "owner-rgb.raw" };
                BufWriter::new(std::fs::File::create(path.parent().unwrap().join(name)).unwrap())
            });
            let mut count = 0;
            let mut done = false;
            for _ in 0..2_000_000 {
                caller.turn(grant, |cx| job.advance_pdf_png(cx)).unwrap();
                let stream = job.fidelity.as_mut().unwrap().owners.pdf_png_stream.as_mut().unwrap();
                let (item, chunk, complete) = crate::writer_access::chunk(stream, alpha);
                assert_eq!(item, index);
                count += chunk.len();
                if let Some(output) = output.as_mut() { output.write_all(&chunk).unwrap(); }
                if complete { done = true; break; }
            }
            assert!(done);
            if let Some(output) = output.as_mut() { output.flush().unwrap(); }
            assert_eq!(count, dimensions[index].0 as usize * dimensions[index].1 as usize * if alpha { 1 } else { 3 });
        }
        job.pdf_section = PdfSection::ImageAlphaEnd;
        assert_eq!(caller.turn(denied, |cx| job.advance_pdf_png(cx)).unwrap(), Some(false));
        assert_eq!(caller.turn(grant, |cx| job.advance_pdf_png(cx)).unwrap(), Some(true));
        assert!(job.fidelity.as_ref().unwrap().owners.pdf_png_stream.is_none());
    }
    assert_eq!(source_order, vec![0,1,0,1]);
    caller.retire(stock);
    println!("Actual deferred PDF owner verified, released, replayed and closed two distinct sources under one original caller.");
}
