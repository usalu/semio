/// 🧪️ Drives actual job row selection, replay owners, and production ZIP page framing for two independent sheets.
fn prove_png_archive_replay(folder: &std::path::Path) {
    use crate::image_filter::{paper_coverage, pixel_region, source_over};
    use crate::output::{ChunkRope, OutputWork};
    use crate::zip::{PAGE_RECORD_BYTES, page_begin, page_central, page_end, page_finish};
    use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller};
    use semio_framework_pixels::png_encoding::PngRowEncoder;
    use semio_framework_value::RetainedCloneGrant;
    use std::{fs, io::Read, num::NonZeroU32};

    let full_size = folder.join("sheet-1/owner-input.png").is_file();
    let paths = if full_size { [folder.join("sheet-1/owner-input.png"), folder.join("sheet-2/owner-input.png")] }
        else { [folder.join("owner-input.png"), folder.join("before-idat.png")] };
    let dimensions = paths.each_ref().map(|path| {
        let mut header = [0; 24];
        fs::File::open(path).unwrap().read_exact(&mut header).unwrap();
        (u32::from_be_bytes(header[16..20].try_into().unwrap()), u32::from_be_bytes(header[20..24].try_into().unwrap()))
    });
    let scale = 300.0 / 72.0;
    let sheets = dimensions.map(|(width, height)| if full_size { [595.2755905511812, 841.8897637795276] }
        else { [f64::from(width) / scale, f64::from(height) / scale] });
    let grant = RetainedCloneGrant { maximum_items: 64, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 32 };
    let denied = RetainedCloneGrant { maximum_copy_bytes: 0, ..grant };
    let stock = RetainedCloneGrant { maximum_items: usize::MAX/4, maximum_copy_bytes: usize::MAX/4, maximum_capacity_bytes: usize::MAX/4, maximum_release_bytes: usize::MAX/4, maximum_depth: 64 };
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(7311), Generation(1), stock, semio_framework_job::default_now_us, u64::MAX, u64::MAX);
    let mut job = LayoutExportJob {
        fidelity: Some(Fidelity {item: 0, owners: ImageOwners {pdf_png_stream: None, png_forward: None, direct_png_witness: None}, prepared: false,
            deferred_pdf_images: 0, direct_png_fallback: None, shapes: vec![PaintShape::Image {source: 0}, PaintShape::Image {source: 1}]}),
        pdf_items: PdfItems(sheets.into_iter().enumerate().map(|(link, [width, height])| PdfItem::Image {link: Some(link), raster: None, width, height}).collect()),
        pdf_section: PdfSection::Other, pdf_item_cursor: 0, image_budget: reduce::ImageBudget,
        stage: ExportStage::Encode, request: Some(Request {kind: LayoutExportKind::Png}), raster_scale: scale,
        png_row_section: PngRowSection::Initialize, png_shape_cursor: 0, page_zip: PageZipState::default(),
        encode_cursor: 0, active_page: 0, page_dimensions: dimensions,
    };
    let open = |path| OriginalDonor::retain(PagedBytes::try_from_slice(&fs::read(path).unwrap()).unwrap());
    let mut source_order = Vec::new();
    for (index, path) in paths.iter().enumerate() {
        let mut donor = open(path);
        source_order.push(index);
        job.fidelity.as_mut().unwrap().item = index;
        assert!(pdf_stream::PdfPngStream::matches_source(donor.original().unwrap(), dimensions[index]));
        assert!(!caller.turn(denied, |cx| job.record_deferred_raster(dimensions[index], LayoutExportKind::Png, cx)).unwrap());
        assert!(caller.turn(grant, |cx| job.record_deferred_raster(dimensions[index], LayoutExportKind::Png, cx)).unwrap());
        assert!(donor.original_is_untouched());
        assert!(job.fidelity.as_ref().unwrap().owners.png_forward.is_none());
        retire(&mut caller, &mut donor, grant);
    }
    job.fidelity.as_mut().unwrap().prepared = true;
    let destination = folder.join("isolated-png-replay.zip");
    let mut archive = ChunkRope::new(fs::File::create(destination).unwrap());
    let mut records = Vec::with_capacity(PAGE_RECORD_BYTES * 2);
    let names = ["Druckbogen-1.png", "Druckbögen-2.png"];
    let mut out = Vec::with_capacity(PngRowEncoder::MAXIMUM_APPEND_BYTES);
    for (index, path) in paths.iter().enumerate() {
        job.active_page = index;
        job.encode_cursor = 0;
        job.png_shape_cursor = index;
        job.png_row_section = PngRowSection::Initialize;
        assert!(!job.requires_streamed_original_replay(index));
        assert!(page_begin(&mut job.page_zip, &mut archive, index as u16 + 1, names[index], &mut OutputWork(grant)).unwrap());
        job.png_row_section = PngRowSection::Fill;
        job.png_shape_cursor += 1;
        assert!(job.png_original_replay().is_none());
        job.png_shape_cursor = index;
        assert!(job.requires_streamed_original_replay(index));
        if index == 1 {
            let mut changed_header = fs::read(path).unwrap();
            changed_header[28] = 1;
            let mut changed = OriginalDonor::retain(PagedBytes::try_from_slice(&changed_header).unwrap());
            let rejected = caller.turn(grant, |cx| job.begin_png_original_replay(job.png_original_replay().unwrap(), PagedRasterFormat::Png, &mut changed, cx)).unwrap_err();
            assert!(format!("{rejected:?}").contains("changed before archive replay"));
            assert!(changed.original_is_untouched());
            retire(&mut caller, &mut changed, grant);
        }
        let mut donor = open(path);
        source_order.push(index);
        assert!(!caller.turn(denied, |cx| job.begin_png_original_replay(job.png_original_replay().unwrap(), PagedRasterFormat::Png, &mut donor, cx)).unwrap());
        assert!(donor.original_is_untouched());
        assert!(caller.turn(grant, |cx| job.begin_png_original_replay(job.png_original_replay().unwrap(), PagedRasterFormat::Png, &mut donor, cx)).unwrap());
        assert!(donor.terminal_is_empty());
        assert!(!job.requires_streamed_original_replay(index));
        assert!(job.forward_png_demand().unwrap().is_some());
        let (width, height) = dimensions[index];
        let mut encoder = PngRowEncoder::new(width, height).unwrap().with_pixels_per_metre(NonZeroU32::new(11811).unwrap());
        let mut row = vec![255; width as usize * 4];
        for y in 0..height {
            job.encode_cursor = y as usize;
            job.png_row_section = PngRowSection::Fill;
            for _ in 0..20_000 {
                if caller.turn(grant, |cx| job.advance_forward_png(cx)).unwrap().is_none() { break; }
            }
            row.fill(255);
            let owner = job.fidelity.as_ref().unwrap().owners.png_forward.as_ref().unwrap();
            let trim = sheets[index].map(|extent| extent * scale);
            for x in 0..width {
                let [_, _, dx, dy] = pixel_region(trim, x, y);
                let pixel = &mut row[x as usize * 4..x as usize * 4 + 4];
                source_over(pixel, owner.sample(x, y).unwrap());
                paper_coverage(pixel, dx, dy);
            }
            if y + 1 == height {
                job.png_row_section = PngRowSection::Data;
                for _ in 0..20_000 {
                    let Some(owner) = job.fidelity.as_ref().unwrap().owners.png_forward.as_ref() else { break; };
                    if owner.is_retired() {
                        assert_eq!(caller.turn(denied, |cx| job.advance_forward_png(cx)).unwrap(), Some(false));
                        assert!(job.fidelity.as_ref().unwrap().owners.png_forward.is_some());
                    }
                    caller.turn(grant, |cx| job.advance_forward_png(cx)).unwrap();
                }
                assert!(job.fidelity.as_ref().unwrap().owners.png_forward.is_none());
                assert!(job.forward_png_demand().unwrap().is_none());
            }
            loop {
                let consumed = encoder.encode(&row, y, &mut out).unwrap();
                archive.append(&out, &mut OutputWork(grant)).unwrap();
                out.clear();
                if consumed == 0 || encoder.done() { break; }
            }
        }
        assert!(encoder.done());
        assert!(page_finish(&mut job.page_zip, &mut records, &mut archive, &mut OutputWork(grant)).unwrap());
        assert!(!job.requires_streamed_original_replay(index));
    }
    for name in names {
        assert!(page_central(&mut job.page_zip, &records, &mut archive, name, &mut OutputWork(grant)).unwrap());
    }
    assert!(page_end(&job.page_zip, &mut archive, &mut OutputWork(grant)).unwrap());
    archive.finish();
    assert_eq!(source_order, vec![0,1,0,1]);
    caller.retire(stock);
    println!("Actual PNG dispatch and ZIP page framing passed: exact order {:?}; first row owners retire before each IEND", source_order);
}
