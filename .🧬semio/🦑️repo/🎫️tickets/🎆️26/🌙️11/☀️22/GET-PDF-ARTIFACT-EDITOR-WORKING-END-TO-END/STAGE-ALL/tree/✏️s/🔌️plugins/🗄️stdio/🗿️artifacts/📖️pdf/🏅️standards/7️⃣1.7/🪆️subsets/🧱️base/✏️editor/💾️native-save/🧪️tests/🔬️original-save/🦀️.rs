//! 🧪️ Drives the registered native Save program on the large original-image PDF through paid output pages and reopens the result.

use crate::standards::v1_7::subsets::base::{io::import::decode_pdf, modules::fonts::{direction::painted, embedding::{embed_subset, embedded_characters}}, schema::snapshot::{ObjRef, PdfIndirectObject, PdfObject, PdfOp, PdfSnapshot, PdfTextString}};
use crate::{close::ProgramClose, increment::{OriginalBase, objects_digest}, page::{admit_pdf_save_page, admit_pdf_save_page_batch, donate_pdf_save_page_batch},
    producer::{PdfNativeSaveProgram, PlanDecision}, program::{ClassicPdfSaveProgram, admit_retained_candidate},
    window::write_pdf_original_turn};
use semio_framework_job::{Generation, OperationId, OriginalJobDecodeOwner, OriginalJobFixtureCaller, close_original_effect_step};
use semio_framework_value::{retained_clone::{RetainedCloneClose, RetainedCloneGrant}, retirement::RetireOwned};
use semio_plugin::{ArtifactOutputChunks, MediaConstruction};
use semio_plugin::__job::InteractiveJobCloseStep;

/// 🔁️ Turn ceiling sized for a 9.44 MB stream written in 4 KiB paid pages.
const TURN_LIMIT: usize = 1 << 22;

const SMALL_TURN: RetainedCloneGrant = RetainedCloneGrant {
    maximum_items: 16, maximum_copy_bytes: 16_384, maximum_capacity_bytes: 1 << 18,
    maximum_release_bytes: 1 << 18, maximum_depth: 4096,
};

const TURN: RetainedCloneGrant = RetainedCloneGrant {
    maximum_items: 64, maximum_copy_bytes: 1 << 25, maximum_capacity_bytes: 1 << 26,
    maximum_release_bytes: 1 << 20, maximum_depth: 4096,
};

fn caller() -> OriginalJobFixtureCaller {
    OriginalJobFixtureCaller::admit(OperationId(884), Generation(7), RetainedCloneGrant {
        maximum_items: 1 << 22, maximum_copy_bytes: 1 << 28,
        maximum_capacity_bytes: 1 << 27, maximum_release_bytes: 1 << 27, maximum_depth: 4096,
    }, semio_framework_job::default_now_us, u64::MAX, 1 << 40)
}

fn retire<T: RetireOwned>(caller: &mut OriginalJobFixtureCaller, decoder: &mut OriginalJobDecodeOwner, value: T) {
    let (mut value, mut close) = (Some(value), RetainedCloneClose::default());
    while value.is_some() || !close.is_empty() {
        caller.turn_with_decoder(TURN, decoder, |cx| {
            let demand = close.next_owner_demands::<T>(value.is_some(), &None, TURN.maximum_copy_bytes)?;
            close_original_effect_step(cx, demand, |effect| semio_plugin_job_receiving::original_steps::begin(&mut close, &mut value, effect))?;
            Ok(())
        }).unwrap();
    }
}

fn close_construction(caller: &mut OriginalJobFixtureCaller, decoder: &mut OriginalJobDecodeOwner, construction: &mut MediaConstruction) {
    for _ in 0..64 {
        if construction.terminal_is_empty() { return; }
        caller.turn_with_decoder(TURN, decoder, |cx| cx.with_original_retirement(|cx| {
            construction.close_step(cx)?;
            Ok(())
        })).unwrap();
    }
    panic!("PDF output construction did not reach terminal");
}

fn finish(mut caller: OriginalJobFixtureCaller, decoder: &mut OriginalJobDecodeOwner) {
    for _ in 0..semio_framework_job::ORIGINAL_DECODER_TEARDOWN_STEPS {
        let (quote, _) = semio_framework_job::original_decoder_teardown_quote(decoder).unwrap();
        caller.turn(quote, |cx| { decoder.close_on_source(cx)?; Ok(()) }).unwrap();
    }
    assert!(decoder.terminal_is_empty());
    caller.retire(TURN);
}

/// 🪜️ Page construction settles in one funded callback and remains resumable when the grant cannot fund a phase.
#[test]
fn page_admission_batches_only_funded_progress() {
    let mut source = caller();
    let mut decoder = source.admitted_decoder();
    source.retain_dispatch().unwrap();
    let mut page = None;
    let mut construction = MediaConstruction::default();
    let empty = RetainedCloneGrant { maximum_items: 0, ..BROWSER_TURN };
    assert!(!source.turn_with_decoder(empty, &mut decoder, |cx|
        admit_pdf_save_page_batch(&mut page, &mut construction, cx)).unwrap());
    assert!(page.is_none());
    assert!(source.turn_with_decoder(BROWSER_TURN, &mut decoder, |cx|
        admit_pdf_save_page_batch(&mut page, &mut construction, cx)).unwrap());
    assert!(construction.terminal_is_empty());
    assert!(page.as_ref().unwrap().capacity() >= ArtifactOutputChunks::CHUNK_BYTES);
    retire(&mut source, &mut decoder, page.take().unwrap());
    close_construction(&mut source, &mut decoder, &mut construction);
    finish(source, &mut decoder);
}

/// 📦️ A funded donation transfers one exact page and an unfunded attempt preserves it.
#[test]
fn page_donation_batches_without_skipping_ownership() {
    let mut source = caller();
    let mut decoder = source.admitted_decoder();
    source.retain_dispatch().unwrap();
    let chunks = ArtifactOutputChunks::new(ArtifactOutputChunks::CHUNK_BYTES * 2);
    let mut page = Some(vec![7; ArtifactOutputChunks::CHUNK_BYTES]);
    let empty = RetainedCloneGrant { maximum_items: 0, ..BROWSER_TURN };
    assert!(!source.turn_with_decoder(empty, &mut decoder, |cx|
        donate_pdf_save_page_batch(&mut page, false, &chunks, None, cx)).unwrap());
    assert_eq!(page.as_ref().unwrap().len(), ArtifactOutputChunks::CHUNK_BYTES);
    assert_eq!(chunks.bytes(), 0);
    assert!(source.turn_with_decoder(BROWSER_TURN, &mut decoder, |cx|
        donate_pdf_save_page_batch(&mut page, false, &chunks, None, cx)).unwrap());
    assert!(page.is_none());
    assert_eq!(chunks.bytes(), ArtifactOutputChunks::CHUNK_BYTES);
    retire(&mut source, &mut decoder, chunks);
    finish(source, &mut decoder);
}

fn largest_stream(snapshot: &PdfSnapshot) -> Vec<u8> {
    snapshot.objects.iter().filter_map(|object| match &object.value { PdfObject::Stream { data, .. } => Some(data.to_vec_owner()), _ => None }).max_by_key(Vec::len).unwrap()
}

/// 🏞️ Builds the neutral large one-image PDF and its exact decoded image samples from the schema-first law.
fn large_original_image_pdf(law: &serde_json::Value) -> (Vec<u8>, Vec<u8>) {
    let side = law["imageSide"].as_u64().unwrap() as usize;
    let media = law["mediaSide"].as_u64().unwrap();
    let gray = |index: usize| law["grayscale"][index].as_u64().unwrap() as u8;
    let half = side / 2;
    let rows = |left: u8, right: u8| [vec![left; half], vec![right; half]].concat();
    let (top, bottom) = (rows(gray(0), gray(1)), rows(gray(2), gray(3)));
    let image: Vec<u8> = (0..half).flat_map(|_| top.iter()).chain((0..half).flat_map(|_| bottom.iter())).copied().collect();
    let framed = |dictionary: &str, data: &[u8]| [format!("<< {dictionary} /Length {} >>\nstream\n", data.len()).as_bytes(), data, b"\nendstream"].concat();
    let objects = [
        b"<< /Type /Catalog /Pages 2 0 R >>".to_vec(),
        b"<< /Type /Pages /Count 1 /Kids [3 0 R] >>".to_vec(),
        format!("<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {media} {media}] /Contents 4 0 R /Resources << /XObject << /FixtureImage 5 0 R >> >> >>").into_bytes(),
        framed("", format!("q {media} 0 0 {media} 0 0 cm /FixtureImage Do Q\n").as_bytes()),
        framed(&format!("/Type /XObject /Subtype /Image /Width {side} /Height {side} /ColorSpace /DeviceGray /BitsPerComponent 8"), &image),
    ];
    let mut out = b"%PDF-1.7\n%\xe2\xe3\xcf\xd3\n".to_vec();
    let mut offsets = Vec::new();
    for (index, object) in objects.iter().enumerate() {
        offsets.push(out.len());
        out.extend_from_slice(format!("{} 0 obj\n", index + 1).as_bytes());
        out.extend_from_slice(object);
        out.extend_from_slice(b"\nendobj\n");
    }
    let xref = out.len();
    out.extend_from_slice(format!("xref\n0 {}\n0000000000 65535 f \n", offsets.len() + 1).as_bytes());
    for offset in &offsets { out.extend_from_slice(format!("{offset:010} 00000 n \n").as_bytes()); }
    out.extend_from_slice(format!("trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n", offsets.len() + 1).as_bytes());
    (out, image)
}

/// 💾️ The outcome of one driven Save: the bytes written before it ended, whether the writer finished and how many funded turns it spent.
struct SaveRun { bytes: Vec<u8>, done: bool, turns: usize }

/// 💾️ Drives the registered native Save program over one snapshot through paid output pages and returns every written byte.
fn native_save(snapshot: &PdfSnapshot) -> Vec<u8> {
    let run = native_save_with(snapshot, false, None);
    assert!(run.done);
    run.bytes
}

/// 💾️ The same drive with an optional per-turn fuel (small turns) and an optional cancellation after a number of funded turns.
fn native_save_with(snapshot: &PdfSnapshot, small: bool, cancel_after: Option<usize>) -> SaveRun {
    drive_save(snapshot, if small { SMALL_TURN } else { TURN }, cancel_after, None)
}

/// 🌐️ The browser host's per-turn grant: 64 items, 512 KiB of copy, 16 MiB of capacity, 1 MiB of release.
const BROWSER_TURN: RetainedCloneGrant = RetainedCloneGrant {
    maximum_items: 64, maximum_copy_bytes: 524_288, maximum_capacity_bytes: 16_777_216,
    maximum_release_bytes: 1_048_576, maximum_depth: 4096,
};

/// 📎️ The retained original bytes of an imported document and the digest of its retained graph as it was opened.
fn base_of(bytes: &[u8], opened: &PdfSnapshot) -> OriginalBase {
    OriginalBase { source: std::sync::Arc::new(bytes.to_vec()), objects: objects_digest(&opened.objects) }
}

fn drive_save(snapshot: &PdfSnapshot, turn: RetainedCloneGrant, cancel_after: Option<usize>, original: Option<OriginalBase>) -> SaveRun {
    drive_save_batched(snapshot, turn, cancel_after, original, false)
}

fn drive_save_batched(snapshot: &PdfSnapshot, turn: RetainedCloneGrant, cancel_after: Option<usize>, original: Option<OriginalBase>, batch: bool) -> SaveRun {
    let revision = [42; 32];
    let mut source = caller();
    let mut turns = 0usize;
    let mut cancelled = false;
    let mut idle_after_cancel = 0usize;
    let mut refused = None;
    let mut decoder = source.admitted_decoder();
    source.retain_dispatch().unwrap();
    let mut candidate = None;
    let mut birth = MediaConstruction::default();
    assert!((0..64).any(|_| source.turn_with_decoder(turn, &mut decoder, |cx|
        admit_retained_candidate(&snapshot, revision, &mut candidate, &mut birth, cx)).unwrap()));
    let mut program = ClassicPdfSaveProgram::new(candidate.unwrap(), ArtifactOutputChunks::MAXIMUM_TOTAL_BYTES);
    if let Some(original) = original { program = program.with_original(original); }
    let ready = (0..TURN_LIMIT).find_map(|_| {
        turns += 1;
        if cancel_after == Some(turns) { source.cancel().cancel_now(); cancelled = true; }
        if cancelled { idle_after_cancel += 1; if idle_after_cancel > 64 { return Some(false); } }
        match source.turn_with_decoder(turn, &mut decoder, |cx| program.prepare_original(&snapshot, revision, cx)) {
            Ok(PlanDecision::Pending) | Err(_) => None,
            Ok(PlanDecision::Ready) => Some(true),
            Ok(PlanDecision::ReferenceRequired(c)) => { refused = Some(c); Some(false) }
        }
    });
    assert!(ready == Some(true) || cancelled, "the Save plan settles or is cancelled: {ready:?}, refused for {refused:?}");
    let mut actual = Vec::new();
    let mut page = None;
    let mut construction = MediaConstruction::default();
    let mut page_ready = false;
    let mut done = false;
    for _ in 0..TURN_LIMIT {
        if ready != Some(true) { break; }
        turns += 1;
        if cancel_after == Some(turns) { source.cancel().cancel_now(); cancelled = true; }
        if cancelled { idle_after_cancel += 1; if idle_after_cancel > 64 { break; } }
        let mut batched = None;
        if !page_ready {
            if batch {
                if let Ok(result) = source.turn_with_decoder(turn, &mut decoder, |cx| {
                    page_ready = admit_pdf_save_page_batch(&mut page, &mut construction, cx)?;
                    if !page_ready || cx.should_yield() || cx.is_cancelled() { return Ok(None); }
                    let buffer = page.as_mut().unwrap();
                    let result = write_pdf_original_turn(buffer, cx, |sink, copy| {
                        let turn = program.emit_original(&snapshot, sink, copy);
                        let read = turn.read;
                        (turn, read)
                    })?;
                    let Some(result) = result else { return Ok(None); };
                    cx.consume_fuel(result.work as u64);
                    Ok(Some(result.result?))
                }) { batched = result; }
            } else {
                match source.turn_with_decoder(turn, &mut decoder, |cx| admit_pdf_save_page(&mut page, &mut construction, cx)) {
                    Ok(ready) => page_ready = ready,
                    Err(_) => {}
                }
            }
            if !page_ready { continue; }
        }
        let buffer = page.as_mut().unwrap();
        if let Some(ready) = batched {
            done = ready;
        } else if let Ok(Some(ready)) = source.turn_with_decoder(turn, &mut decoder, |cx| {
            let result = write_pdf_original_turn(buffer, cx, |sink, copy| {
                let turn = program.emit_original(&snapshot, sink, copy);
                let read = turn.read;
                (turn, read)
            })?;
            let Some(result) = result else { return Ok(None); };
            cx.consume_fuel(result.work as u64);
            Ok(Some(result.result?))
        }) {
            done = ready;
        }
        if done || buffer.len() == ArtifactOutputChunks::CHUNK_BYTES {
            let original = page.take().unwrap();
            actual.extend_from_slice(&original);
            retire(&mut source, &mut decoder, original);
            page_ready = false;
        }
        if done { break; }
    }
    assert!(done || cancelled, "the Save finishes or is cancelled");
    if let Some(original) = page.take() { if cancelled { drop(original); } else { actual.extend_from_slice(&original); retire(&mut source, &mut decoder, original); } }
    let mut close = ProgramClose::new(program.retire());
    let mut last = None;
    for _ in 0..TURN_LIMIT {
        last = Some(source.turn_with_decoder(TURN, &mut decoder, |cx|
            cx.with_original_retirement(|cx| close.close_step(cx))).unwrap());
        if close.terminal_is_empty() { break; }
    }
    assert!(close.terminal_is_empty(), "Original graph close did not settle: {:?}", last);
    close_construction(&mut source, &mut decoder, &mut construction);
    close_construction(&mut source, &mut decoder, &mut birth);
    finish(source, &mut decoder);
    SaveRun { bytes: actual, done, turns }
}

#[test]
fn registered_segmented_save_writes_the_large_original_image_and_reopens_exactly() {
    let law: serde_json::Value = serde_json::from_str(include_str!("../../../../🧪️tests/🧫️fixtures/🏞️large-original-image/🔣️.json")).unwrap();
    let (input, image) = large_original_image_pdf(&law);
    let snapshot = decode_pdf(&input).unwrap();
    let actual = native_save(&snapshot);
    if let Some(path) = std::env::var_os("SEMIO_PDF_ORIGINAL_SAVE_OUTPUT") {
        std::fs::write(path, &actual).unwrap();
    }
    assert!(actual.len() > image.len(), "the saved PDF carries the whole image");
    let reopened = decode_pdf(&actual).unwrap();
    assert!(largest_stream(&reopened) == image, "the segmented save keeps exactly the original image samples");
    assert_eq!(reopened.pages, snapshot.pages);
}

/// 📸️ Adds one JPEG kept in graph parts, `bytes` long after comment padding, and paints it on the first page.
fn add_photo(snapshot: &mut PdfSnapshot, name: &str, mut jpeg: Vec<u8>, length: usize) -> Vec<u8> {
    use crate::standards::v1_7::subsets::base::schema::snapshot::{stream_bytes, PdfColorSpace, PdfImage, PdfImageBody, PdfOp};
    use semio_s_artifact_stdio_pdf_inferences::standards::v1_7::subsets::base::io::foreign_artifacts::image_source::{ImageGraphExtent, ImagePlane, IMAGE_GRAPH_CHUNK_BYTES};
    while jpeg.len() + 4 < length {
        let body = (length - jpeg.len() - 4).min(65_533);
        let comment = [&[0xFF, 0xFE][..], &((body + 2) as u16).to_be_bytes(), &vec![b' '; body]].concat();
        let at = jpeg.len() - 2;
        jpeg.splice(at..at, comment);
    }
    let extent = ImageGraphExtent { digest: semio_framework_hash::Sha256::digest(&jpeg), length: jpeg.len() };
    let base = snapshot.objects.iter().map(|object| object.id.num).max().unwrap_or(0);
    for (ordinal, window) in jpeg.chunks(IMAGE_GRAPH_CHUNK_BYTES).enumerate() {
        snapshot.objects.push(PdfIndirectObject { id: ObjRef { num: base + 1 + ordinal as u32, gen: 0 }, value: extent.part(ordinal, stream_bytes(window)).unwrap() });
    }
    let mut image = PdfImage::packed(name, 16, 8, PdfColorSpace::DeviceRgb, 8, Vec::new());
    image.body = PdfImageBody::Artifact { reference: ImagePlane::Jpeg.reference(extent.digest) };
    snapshot.images.push(image);
    let mut content: Vec<PdfOp> = snapshot.pages[0].content.iter().cloned().collect();
    content.extend([PdfOp::Save, PdfOp::Transform { matrix: [80.0, 0.0, 0.0, 40.0, 10.0, 10.0] }, PdfOp::PaintXObject { name: name.into() }, PdfOp::Restore]);
    snapshot.pages[0].content = content.into();
    jpeg
}

/// 🏋️ A document whose two photos together pass the 8 MiB that one command or result may hold still leaves through paid pages, both files byte for byte.
#[test]
fn two_large_photos_leave_through_paged_output_unchanged() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../🧪️tests/🧫️fixtures/🖼️photo-passthrough/🔣️.json")).unwrap();
    let source = |name: &str| {
        let case = fixture["cases"].as_array().unwrap().iter().find(|case| case["name"] == name).unwrap();
        semio_framework_io_base64::base64_standard_decode(case["bytes"].as_str().unwrap()).unwrap()
    };
    let mut snapshot = decode_pdf(TWO_PAGES).unwrap();
    let photos = [add_photo(&mut snapshot, "SemioImage1", source("baseline"), 7_500_000), add_photo(&mut snapshot, "SemioImage2", source("progressive"), 7_500_000)];
    let actual = native_save(&snapshot);
    assert!(actual.len() > 2 * 8 * 1024 * 1024 * 7 / 8, "{} bytes", actual.len());
    if let Some(directory) = std::env::var_os("SEMIO_PDF_PHOTO_OUTPUT") {
        let directory = std::path::PathBuf::from(directory);
        std::fs::write(directory.join("two-photos.pdf"), &actual).unwrap();
        for (index, photo) in photos.iter().enumerate() {
            std::fs::write(directory.join(format!("two-photos.{index}.jpg")), photo).unwrap();
        }
    }
    let streams = semio_s_artifact_stdio_pdf_test_oracle::standards::v1_7::subsets::base::reference_encoded_stream_bodies(&actual).unwrap();
    for photo in &photos {
        assert_eq!(streams.iter().filter(|(_, body)| body == photo).count(), 1, "one DCT stream per photo, the file itself");
    }
}

const TWO_PAGES: &[u8] = include_bytes!("../../../../🧪️tests/🧫️fixtures/✏️edit-existing-pdf/2️⃣two-pages.pdf");

#[test]
fn reconciled_graph_quotes_shared_full_font_programs() {
    use crate::graph::PinnedPdfGraph;
    use crate::standards::v1_7::subsets::base::schema::snapshot::PdfFontKind;
    let mut snapshot = decode_pdf(include_bytes!("../../../../🧪️tests/🧫️fixtures/🔤️fonts/embedded-reference.pdf")).unwrap();
    let source = snapshot.fonts.iter().find(|font| font.id == "SourceTT").unwrap();
    let PdfFontKind::TrueType { descriptor: Some(descriptor), program: Some(program), .. } = &source.kind else { panic!("missing source font") };
    let (mut descriptor, program) = (descriptor.clone(), program.clone());
    let target = snapshot.fonts.iter_mut().find(|font| font.id == "helv").unwrap();
    let PdfFontKind::Type1 { base_font, encoding, first_char, widths, .. } = &target.kind else { panic!("missing target font") };
    descriptor.font_name = base_font.clone();
    target.kind = PdfFontKind::TrueType { base_font: base_font.clone(), encoding: encoding.clone(), first_char: *first_char, widths: widths.clone(), descriptor: Some(descriptor), program: Some(program) };
    let quoted = PinnedPdfGraph::reference_extent(&snapshot).unwrap();
    let graph = PinnedPdfGraph::prepare_reference(&snapshot, [0; 32]).unwrap();
    let actual = graph.reference_capacity();
    assert!(actual <= quoted, "retained graph needs {actual} bytes, quoted {quoted}");
}

fn by_number(snapshot: &PdfSnapshot) -> Vec<crate::standards::v1_7::subsets::base::schema::snapshot::PdfIndirectObject> {
    let mut objects = snapshot.objects.clone();
    objects.sort_by_key(|object| object.id.num);
    objects
}

/// 🧭️ An imported roster keeps its file order; the Save writes it ascending, rotates one page and carries every other retained object unchanged.
#[test]
fn imported_file_order_roster_saves_a_rotation_and_carries_every_other_object() {
    let mut snapshot = decode_pdf(TWO_PAGES).unwrap();
    let numbers: Vec<u32> = snapshot.objects.iter().map(|object| object.id.num).collect();
    assert!(numbers.windows(2).any(|pair| pair[0] > pair[1]), "an imported roster keeps its file order: {numbers:?}");
    snapshot.pages[1].rotate = 90;
    let saved = native_save(&snapshot);
    let reopened = decode_pdf(&saved).unwrap();
    assert_eq!(reopened.pages.len(), 2);
    assert_eq!(reopened.pages[1].rotate, 90);
    assert_eq!(reopened.pages[0], snapshot.pages[0]);
    assert_eq!(reopened.info, snapshot.info);
    let (before, after) = (by_number(&snapshot), by_number(&reopened));
    assert_eq!(before.iter().map(|object| object.id).collect::<Vec<_>>(), after.iter().map(|object| object.id).collect::<Vec<_>>());
    for (original, written) in before.iter().zip(&after) {
        if original.id.num != 7 { assert_eq!(original, written, "object {} is carried over unchanged", original.id.num); }
    }
}

/// 🪂️ A typed edit the ordinary graft cannot spell (new page text) reconciles the whole document once and still writes every untouched retained object unchanged.
#[test]
fn imported_text_edit_falls_back_to_the_reference_reconciliation_and_keeps_retained_objects() {
    let mut snapshot = decode_pdf(TWO_PAGES).unwrap();
    snapshot.info.title = Some("Edited Title".into());
    let font = snapshot.fonts[0].id.clone();
    snapshot.pages[0].content.extend([
        PdfOp::BeginText, PdfOp::SetFont { name: font, size: 12.0 },
        PdfOp::SetTextMatrix { matrix: [1.0, 0.0, 0.0, 1.0, 72.0, 700.0] },
        PdfOp::ShowText { text: PdfTextString::text("Hello") }, PdfOp::EndText,
    ]);
    let saved = native_save(&snapshot);
    let reopened = decode_pdf(&saved).unwrap();
    assert_eq!(reopened.pages.len(), 2);
    assert_eq!(reopened.pages[0].content, snapshot.pages[0].content);
    assert_eq!(reopened.pages[1], snapshot.pages[1]);
    assert_eq!(reopened.info.title.as_deref(), Some("Edited Title"));
    assert_eq!(reopened.info.author, snapshot.info.author);
    assert_eq!(reopened.fonts, snapshot.fonts);
    let (before, after) = (by_number(&snapshot), by_number(&reopened));
    let font_number = before.iter().find(|object| object.value.dict_get("Type").and_then(PdfObject::as_name) == Some("Font")).unwrap().id.num;
    assert_eq!(after.iter().find(|object| object.id.num == font_number), before.iter().find(|object| object.id.num == font_number));
}

/// 🧱️ A neutral flat-tree PDF of `pages` pages with `streams` content streams each, laid out in descending object order so the roster is file-ordered; objects: catalog 1, pages 2, font 3, info 4, then `1 + streams` per page.
fn many_pages_pdf(pages: usize, streams: usize) -> Vec<u8> {
    let per = 1 + streams;
    let first = |page: usize| 5 + page * per;
    let kids = (0..pages).map(|page| format!("{} 0 R", first(page))).collect::<Vec<_>>().join(" ");
    let mut rows: Vec<(usize, Vec<u8>)> = vec![
        (1, b"<< /Type /Catalog /Pages 2 0 R >>".to_vec()),
        (2, format!("<< /Type /Pages /Kids [{kids}] /Count {pages} >>").into_bytes()),
        (3, b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>".to_vec()),
        (4, b"<< /Title (Generated) /Author (Fixture) >>".to_vec()),
    ];
    for page in 0..pages {
        let contents = (1..=streams).map(|stream| format!("{} 0 R", first(page) + stream)).collect::<Vec<_>>().join(" ");
        rows.push((first(page), format!("<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Resources << /Font << /F1 3 0 R >> >> /Contents [{contents}] >>").into_bytes()));
        for stream in 1..=streams {
            let body = if stream == 1 { format!("BT /F1 12 Tf 72 720 Td (Page {}) Tj ET\n", page + 1) } else { format!("0.5 w {} 40 m {} 60 l S\n", 20 + stream, 200 + page % 50) };
            rows.push((first(page) + stream, [format!("<< /Length {} >>\nstream\n", body.len()).as_bytes(), body.as_bytes(), b"endstream"].concat()));
        }
    }
    rows.reverse();
    let mut out = b"%PDF-1.7\n%\xe2\xe3\xcf\xd3\n".to_vec();
    let mut offsets = std::collections::BTreeMap::new();
    for (number, body) in &rows {
        offsets.insert(*number, out.len());
        out.extend_from_slice(format!("{number} 0 obj\n").as_bytes());
        out.extend_from_slice(body);
        out.extend_from_slice(b"\nendobj\n");
    }
    let size = rows.len() + 1;
    let xref = out.len();
    out.extend_from_slice(format!("xref\n0 {size}\n0000000000 65535 f \n").as_bytes());
    for offset in offsets.values() { out.extend_from_slice(format!("{offset:010} 00000 n \n").as_bytes()); }
    out.extend_from_slice(format!("trailer\n<< /Size {size} /Root 1 0 R /Info 4 0 R >>\nstartxref\n{xref}\n%%EOF\n").as_bytes());
    out
}

fn typed_hello(snapshot: &mut PdfSnapshot, page: usize) {
    let font = snapshot.fonts[0].id.clone();
    snapshot.pages[page].content.extend([
        PdfOp::BeginText, PdfOp::SetFont { name: font, size: 12.0 },
        PdfOp::SetTextMatrix { matrix: [1.0, 0.0, 0.0, 1.0, 72.0, 700.0] },
        PdfOp::ShowText { text: PdfTextString::text("Hello") }, PdfOp::EndText,
    ]);
}

/// 🧪️ lopdf (the independent reader) must agree with what the Save wrote: page count, per-page rotation and the text operators of the edited page.
fn assert_independent_reader(bytes: &[u8], pages: usize, rotated: Option<(usize, i64)>, text_on: Option<usize>) {
    use semio_s_artifact_stdio_pdf_test_oracle::standards::v1_7::subsets::base as oracle;
    assert_eq!(oracle::reference_page_count(bytes).unwrap(), pages);
    if let Some((page, rotate)) = rotated {
        let projected: serde_json::Value = serde_json::from_str(&oracle::project_pdf_1_7(bytes).unwrap().to_string()).unwrap();
        assert_eq!(projected["pages"][page]["rotate"], rotate);
        assert_eq!(projected["pages"][0]["rotate"], if page == 0 { rotate } else { 0 });
    }
    if let Some(page) = text_on {
        let operators = oracle::reference_page_operator_names(bytes).unwrap();
        assert!(operators[page].iter().filter(|operator| *operator == "Tj").count() >= 2, "lopdf reads both the original and the inserted text on page {page}");
    }
}

fn dump(name: &str, bytes: &[u8]) {
    if let Some(dir) = std::env::var_os("SEMIO_PDF_LARGE_OUTPUT_DIR") { std::fs::write(std::path::Path::new(&dir).join(name), bytes).unwrap(); }
}

/// 📚️ A flat document of thousands of objects in file order opens, rotates a page on the bounded graft, takes inserted text on the reference route and reopens; lopdf agrees.
#[test]
fn thousands_of_objects_rotate_insert_text_and_reopen() {
    const PAGES: usize = 1600;
    let input = many_pages_pdf(PAGES, 1);
    dump("large-input.pdf", &input);
    let mut snapshot = decode_pdf(&input).unwrap();
    assert!(snapshot.objects.len() > 3000 && snapshot.pages.len() == PAGES);
    assert!(snapshot.objects.windows(2).any(|pair| pair[0].id.num > pair[1].id.num), "the roster is file-ordered");
    snapshot.pages[1000].rotate = 90;
    let rotated = native_save(&snapshot);
    dump("large-rotation.pdf", &rotated);
    assert_independent_reader(&rotated, PAGES, Some((1000, 90)), None);
    let reopened = decode_pdf(&rotated).unwrap();
    assert_eq!(reopened.pages, snapshot.pages);
    assert_eq!(reopened.objects.len(), snapshot.objects.len());
    typed_hello(&mut snapshot, 0);
    let texted = native_save(&snapshot);
    dump("large-text.pdf", &texted);
    assert_independent_reader(&texted, PAGES, Some((1000, 90)), Some(0));
    let reopened = decode_pdf(&texted).unwrap();
    assert_eq!(reopened.pages, snapshot.pages);
    assert_eq!(reopened.pages[1].content, snapshot.pages[1].content);
}

/// 🔤️ Stages an embedded subset showing `text` on the first page, as text insertion does, growing font `FU` when the document has it.
fn show_unicode(snapshot: &mut PdfSnapshot, text: &str) {
    let mut characters = snapshot.font("FU").and_then(embedded_characters).map(|(_, characters)| characters).unwrap_or_default();
    for character in painted(text).unwrap() { if !characters.contains(&character) { characters.push(character); } }
    let subset = embed_subset("FU", "Helvetica", &characters).unwrap();
    let number = snapshot.objects.iter().map(|object| object.id.num).max().unwrap() + 1;
    snapshot.objects.push(PdfIndirectObject { id: ObjRef { num: number, gen: 0 }, value: subset.program });
    match snapshot.fonts.iter_mut().find(|font| font.id == "FU") {
        Some(font) => *font = subset.font,
        None => snapshot.fonts.push(subset.font),
    }
    snapshot.pages[0].content.extend([
        PdfOp::BeginText, PdfOp::SetFont { name: "FU".into(), size: 12.0 },
        PdfOp::SetTextMatrix { matrix: [1.0, 0.0, 0.0, 1.0, 72.0, 600.0] },
        PdfOp::ShowText { text: PdfTextString::text(text) }, PdfOp::EndText,
    ]);
}

/// 🔤️ An incremental save of inserted Unicode text only appends, and a later insert that grows the subset appends again and keeps one font.
#[test]
fn an_incremental_save_appends_the_embedded_subset_and_grows_it_in_place() {
    let original = many_pages_pdf(2, 1);
    let mut snapshot = decode_pdf(&original).unwrap();
    let base = base_of(&original, &snapshot);
    show_unicode(&mut snapshot, "Żółć");
    let saved = drive_save(&snapshot, TURN, None, Some(base)).bytes;
    assert!(saved.starts_with(&original), "appended");
    let mut reopened = decode_pdf(&saved).unwrap();
    assert_eq!(reopened.pages[0].content, snapshot.pages[0].content);
    assert_eq!(reopened.font("FU").and_then(embedded_characters), snapshot.font("FU").and_then(embedded_characters));
    let base = base_of(&saved, &reopened);
    show_unicode(&mut reopened, "Ωμέγα 漢字 שלום abc");
    let grown = drive_save(&reopened, TURN, None, Some(base)).bytes;
    assert!(grown.starts_with(&saved), "appended again");
    let last = decode_pdf(&grown).unwrap();
    assert_eq!(last.pages[0].content, reopened.pages[0].content);
    assert_eq!(last.fonts.iter().filter(|font| embedded_characters(font).is_some()).count(), 1);
}

/// 📚️ The existing large Type1 fixture law (48 pages, two streams per page) rotates, takes text and reopens.
#[test]
fn the_large_type1_fixture_rotates_inserts_text_and_reopens() {
    let law: serde_json::Value = serde_json::from_str(include_str!("../../../../🧪️tests/🧫️fixtures/📄️natural-file-edit/🔣️.json")).unwrap();
    let pages = law["largeType1"]["pageCount"].as_u64().unwrap() as usize;
    let input = many_pages_pdf(pages, 2);
    let mut snapshot = decode_pdf(&input).unwrap();
    snapshot.pages[10].rotate = 270;
    typed_hello(&mut snapshot, 3);
    let saved = native_save(&snapshot);
    assert_independent_reader(&saved, pages, Some((10, 270)), Some(3));
    assert_eq!(decode_pdf(&saved).unwrap().pages, snapshot.pages);
}

/// 🪜️ Small turn grants (16 KiB of copy instead of 1 MiB) still finish the same Save byte for byte, over many more funded turns.
#[test]
fn a_save_over_many_small_turns_writes_the_same_bytes_as_one_over_large_turns() {
    let mut snapshot = decode_pdf(&many_pages_pdf(40, 1)).unwrap();
    snapshot.pages[7].rotate = 180;
    let large = native_save_with(&snapshot, false, None);
    let small = native_save_with(&snapshot, true, None);
    assert!(large.done && small.done);
    assert_eq!(small.bytes, large.bytes);
    assert!(small.turns >= large.turns, "small turns ({}) never spend fewer turns than large ({})", small.turns, large.turns);
    assert!(small.turns > 200, "a 40 page Save needs many funded turns, took {}", small.turns);
}

/// 🛑️ Cancelling while the plan is being built and while the file is being written ends the Save: it never completes, never writes a closing xref, and every owner retires.
#[test]
fn cancelling_a_large_save_midway_leaves_no_complete_file() {
    let mut snapshot = decode_pdf(&many_pages_pdf(300, 1)).unwrap();
    snapshot.pages[5].rotate = 90;
    let full = native_save_with(&snapshot, false, None);
    assert!(full.done && full.bytes.ends_with(b"%%EOF\n"));
    let during_plan = native_save_with(&snapshot, false, Some(full.turns / 8));
    assert!(!during_plan.done && during_plan.bytes.is_empty(), "no byte is written before the plan is ready");
    let during_write = native_save_with(&snapshot, false, Some(full.turns - 60));
    assert!(!during_write.done && !during_write.bytes.is_empty(), "the cancel lands while pages are being written");
    assert!(during_write.bytes.len() < full.bytes.len());
    assert!(!during_write.bytes.windows(5).any(|window| window == b"%%EOF"), "a cancelled Save never writes its closing trailer");
}


fn lopdf_operators(bytes: &[u8], page: usize) -> Vec<String> {
    use semio_s_artifact_stdio_pdf_test_oracle::standards::v1_7::subsets::base as oracle;
    oracle::reference_page_operator_names(bytes).unwrap()[page].clone()
}

fn lopdf_pages(bytes: &[u8]) -> usize {
    use semio_s_artifact_stdio_pdf_test_oracle::standards::v1_7::subsets::base as oracle;
    oracle::reference_page_count(bytes).unwrap()
}

/// 🔢️ The object number of the `index`-th kid of a flat page tree.
fn kid_number(snapshot: &PdfSnapshot, index: usize) -> u32 {
    let find = |number: u32| snapshot.objects.iter().find(|object| object.id.num == number).unwrap();
    let root = snapshot.trailer.iter().find(|entry| entry.key == "Root").and_then(|entry| entry.value.as_ref()).unwrap();
    let pages = find(root.num).value.dict_get("Pages").and_then(PdfObject::as_ref).unwrap();
    match find(pages.num).value.dict_get("Kids") {
        Some(PdfObject::Array(kids)) => kids[index].as_ref().unwrap().num,
        _ => panic!("a flat page tree"),
    }
}

/// 🧪️ Every object of `before` except the `changed` numbers is value-identical in `after`; `after` may add objects.
fn assert_objects_unchanged(before: &PdfSnapshot, after: &PdfSnapshot, changed: &[u32]) {
    let (before, after) = (by_number(before), by_number(after));
    for object in &before {
        if changed.contains(&object.id.num) { continue; }
        assert_eq!(after.iter().find(|candidate| candidate.id == object.id), Some(object), "object {} is carried over unchanged", object.id.num);
    }
}

/// 📎️ A title edit plus inserted text on a two page file append to the original: the original bytes stay an exact prefix, lopdf reads the edit, no other page or object moves.
#[test]
fn incremental_two_pages_title_and_text_append_to_the_original() {
    let opened = decode_pdf(TWO_PAGES).unwrap();
    let mut snapshot = opened.clone();
    snapshot.info.title = Some("Edited Title".into());
    typed_hello(&mut snapshot, 0);
    let run = drive_save(&snapshot, BROWSER_TURN, None, Some(base_of(TWO_PAGES, &opened)));
    assert!(run.done);
    let saved = run.bytes;
    dump("incremental-two-pages.pdf", &saved);
    assert!(saved.starts_with(TWO_PAGES), "the original bytes are an exact prefix of the saved file");
    assert!(saved.len() > TWO_PAGES.len() && saved.len() - TWO_PAGES.len() < 4096, "only the edit is appended, {} bytes", saved.len() - TWO_PAGES.len());
    assert_eq!(lopdf_pages(&saved), 2);
    let before = lopdf_operators(TWO_PAGES, 0).iter().filter(|operator| *operator == "Tj").count();
    assert_eq!(lopdf_operators(&saved, 0).iter().filter(|operator| *operator == "Tj").count(), before + 1);
    assert_eq!(lopdf_operators(&saved, 1), lopdf_operators(TWO_PAGES, 1));
    let reopened = decode_pdf(&saved).unwrap();
    assert_eq!(reopened.info.title.as_deref(), Some("Edited Title"));
    assert_eq!(reopened.info.author, opened.info.author);
    assert_eq!(reopened.pages[0].content, snapshot.pages[0].content);
    assert_eq!(reopened.pages[1], opened.pages[1]);
    assert_eq!(reopened.fonts, opened.fonts);
    let page = kid_number(&opened, 0);
    let info = opened.trailer.iter().find(|entry| entry.key == "Info").and_then(|entry| entry.value.as_ref()).map_or(0, |reference| reference.num);
    assert_objects_unchanged(&opened, &reopened, &[page, info]);
}

#[test]
fn incremental_navigation_keeps_outlines_names_labels_and_links() {
    use crate::{graph::PinnedPdfGraph, increment::{IncrementPlan, IncrementRoom}};
    use semio_s_artifact_stdio_pdf_test_oracle::standards::v1_7::subsets::base::reference_navigation;
    let input = include_bytes!("../../../../🧪️tests/🧫️fixtures/🧭️navigation/navigation.pdf");
    let opened = decode_pdf(input).unwrap();
    let mut edited = opened.clone();
    edited.info.title = Some("Edited navigation".into());
    let original = std::mem::take(&mut edited.pages[0].content);
    edited.pages[0].content.push(PdfOp::Save);
    edited.pages[0].content.extend(original.iter().cloned());
    edited.pages[0].content.extend([
        PdfOp::Restore, PdfOp::Save, PdfOp::BeginText,
        PdfOp::SetFont { name: opened.fonts[0].id.clone(), size: 12.0 },
        PdfOp::SetFillRgb { r: 0.0, g: 0.0, b: 0.0 },
        PdfOp::SetTextMatrix { matrix: [1.0, 0.0, 0.0, 1.0, 72.0, 72.0] },
        PdfOp::ShowText { text: PdfTextString::text("Hello") }, PdfOp::EndText, PdfOp::Restore,
    ]);
    let base = base_of(input, &opened);
    let graph = PinnedPdfGraph::retained_candidate(&edited, [42; 32]).unwrap();
    let mut plan = IncrementPlan::new(base.clone());
    assert!((0..32).any(|turn| {
        let loan = graph.loan(&edited, [42; 32]).unwrap();
        let room = IncrementRoom { copy: BROWSER_TURN.maximum_copy_bytes, capacity: BROWSER_TURN.maximum_capacity_bytes };
        plan.step(loan, &edited, room).unwrap_or_else(|error| panic!("incremental navigation planning declined at turn {turn}: {error:?}")).ready
    }));
    let output = drive_save(&edited, BROWSER_TURN, None, Some(base)).bytes;
    assert!(output.starts_with(input));
    assert_eq!(reference_navigation(&output).unwrap(), reference_navigation(input).unwrap());
    let reopened = decode_pdf(&output).unwrap();
    assert_eq!(reopened.pages[0].content, edited.pages[0].content);
    let page = kid_number(&opened, 0);
    let retained = reopened.objects.iter().find(|row| row.id.num == page).unwrap();
    assert!(retained.value.dict_get("Resources").is_none(), "the edited page still inherits its resources");
    let info = opened.trailer.iter().find(|entry| entry.key == "Info").and_then(|entry| entry.value.as_ref()).unwrap();
    assert_objects_unchanged(&opened, &reopened, &[page, info.num]);
}

/// 🎓️ Saves a text edit on the nested thesis page tree with its original navigation intact.
#[test]
fn incremental_thesis_text_edit_retains_navigation_and_untouched_pages() {
    use crate::standards::v1_7::subsets::base::{io::foreign_artifacts::NativePdfArtifactResources, modules::fonts::FontCodec};
    use semio_s_artifact_stdio_pdf_test_oracle::standards::v1_7::subsets::base::{reference_navigation, reference_page_operator_names};
    let input = semio_framework_test_fixtures::fixture_bytes!("../../../../../../🖼️assets/🎓️bachelor-thesis/🎓️bachelor-thesis.pdf");
    let opened = decode_pdf(input).unwrap();
    let mut snapshot = opened.clone();
    snapshot.info.title = Some("Edited bachelor thesis".into());
    let assets = NativePdfArtifactResources::from_objects(&opened.objects);
    let text = "Hello";
    let font = opened.fonts.iter().find(|font| FontCodec::new(font, &assets).is_ok_and(|codec| codec.shows_text(text))).unwrap();
    let original = std::mem::take(&mut snapshot.pages[0].content);
    snapshot.pages[0].content.push(PdfOp::Save);
    snapshot.pages[0].content.extend(original.iter().cloned());
    snapshot.pages[0].content.extend([
        PdfOp::Restore,
        PdfOp::Save,
        PdfOp::BeginText,
        PdfOp::SetFont { name: font.id.clone(), size: 12.0 },
        PdfOp::SetFillRgb { r: 0.0, g: 0.0, b: 0.0 },
        PdfOp::SetTextMatrix { matrix: [1.0, 0.0, 0.0, 1.0, 72.0, 700.0] },
        PdfOp::ShowText { text: PdfTextString::text(text) },
        PdfOp::EndText,
        PdfOp::Restore,
    ]);
    let saved = drive_save(&snapshot, BROWSER_TURN, None, Some(base_of(input, &opened))).bytes;
    assert!(saved.starts_with(input));
    assert!((input.len() + 1..input.len() + 256 * 1024).contains(&saved.len()));
    assert_eq!(reference_navigation(&saved).unwrap(), reference_navigation(input).unwrap());
    let before = reference_page_operator_names(input).unwrap();
    let after = reference_page_operator_names(&saved).unwrap();
    assert_eq!(after.len(), 65);
    let text_shows = |operators: &[String]| operators.iter().filter(|operator| operator.as_str() == "Tj").count();
    assert_eq!(after[0].first().unwrap(), "q");
    assert_eq!(&after[0][1..before[0].len() + 1], &before[0]);
    assert_eq!(after[0][before[0].len() + 1], "Q");
    assert_eq!(text_shows(&after[0]), text_shows(&before[0]) + 1);
    assert_eq!(after[1..], before[1..]);
    let reopened = decode_pdf(&saved).unwrap();
    let cover_contents = |document: &PdfSnapshot| {
        document.objects.iter().find(|row| row.id.num == 146).unwrap().value.dict_get("Contents").unwrap().clone()
    };
    let contents = cover_contents(&reopened);
    let streams = contents.as_array().unwrap();
    assert_eq!(streams.len(), 3);
    assert_eq!(streams[1], cover_contents(&opened));
    assert_eq!(reopened.info.title, snapshot.info.title);
    dump("incremental-thesis-positioned.pdf", &saved);
}

/// 🔄️ A rotation is a geometry edit of one page and appends too.
#[test]
fn incremental_rotation_appends_one_page_row() {
    let opened = decode_pdf(TWO_PAGES).unwrap();
    let mut snapshot = opened.clone();
    snapshot.pages[1].rotate = 90;
    let saved = drive_save(&snapshot, BROWSER_TURN, None, Some(base_of(TWO_PAGES, &opened))).bytes;
    assert!(saved.starts_with(TWO_PAGES));
    assert_independent_reader(&saved, 2, None, None);
    let reopened = decode_pdf(&saved).unwrap();
    assert_eq!(reopened.pages[1].rotate, 90);
    assert_eq!(reopened.pages[0], opened.pages[0]);
}

/// 🚪️ A document nothing changed in is saved as the original bytes alone.
#[test]
fn incremental_without_edits_writes_the_original_bytes() {
    let opened = decode_pdf(TWO_PAGES).unwrap();
    let saved = drive_save(&opened, BROWSER_TURN, None, Some(base_of(TWO_PAGES, &opened))).bytes;
    assert_eq!(saved, TWO_PAGES);
}

/// 🧱️ A raw object edit the typed lanes do not carry changes the retained graph's digest, so the Save is written compactly instead of silently losing it.
#[test]
fn a_raw_object_edit_falls_back_to_the_compact_route() {
    let opened = decode_pdf(TWO_PAGES).unwrap();
    let mut snapshot = opened.clone();
    snapshot.objects.push(crate::standards::v1_7::subsets::base::schema::snapshot::PdfIndirectObject { id: crate::standards::v1_7::subsets::base::schema::snapshot::ObjRef { num: 99, gen: 0 }, value: PdfObject::Int(7) });
    let cause = |document| refusal(&snapshot, Some(base_of(TWO_PAGES, &opened)), document).map(|cause| cause.code());
    assert_eq!(cause(Some("raw-object-edit")), Some("stdio.pdf.save-rewrites-document"), "the first Save names why it would rewrite the opened file");
    assert_eq!(cause(Some("raw-object-edit")), None, "saving the same state again is the user's choice");
    refusal(&snapshot, Some(base_of(TWO_PAGES, &opened)), None);
    let saved = drive_save(&snapshot, BROWSER_TURN, None, Some(base_of(TWO_PAGES, &opened))).bytes;
    assert!(!saved.starts_with(TWO_PAGES), "a compact write does not append");
    assert_eq!(decode_pdf(&saved).unwrap().pages.len(), 2);
}

/// 🗜️ An original that spells its table as a stream gets a stream section appended.
#[test]
fn incremental_over_an_xref_stream_original_appends_a_stream_section() {
    use crate::standards::v1_7::subsets::base::{io::export::{EncodeOptions, encode_pdf_with}, modules::writer::WriteOptions};
    let seed = decode_pdf(TWO_PAGES).unwrap();
    let original = encode_pdf_with(&seed, &EncodeOptions { write: WriteOptions { xref_stream: true, encryption: None }, ..Default::default() }).unwrap();
    assert!(original.windows(5).any(|window| window == b"/XRef"));
    let opened = decode_pdf(&original).unwrap();
    let mut snapshot = opened.clone();
    typed_hello(&mut snapshot, 1);
    let saved = drive_save(&snapshot, BROWSER_TURN, None, Some(base_of(&original, &opened))).bytes;
    dump("incremental-xref-stream.pdf", &saved);
    assert!(saved.starts_with(&original));
    assert!(saved[original.len()..].windows(5).any(|window| window == b"/XRef"), "a stream original continues with a stream section");
    assert_eq!(lopdf_pages(&saved), 2);
    assert!(lopdf_operators(&saved, 1).iter().filter(|operator| *operator == "Tj").count() > lopdf_operators(&original, 1).iter().filter(|operator| *operator == "Tj").count());
    assert_eq!(decode_pdf(&saved).unwrap().pages[1].content, snapshot.pages[1].content);
}

/// 📚️ 1,600 pages under the browser's 512 KiB copy grant: a text insert appends a few hundred bytes after the unchanged original over many turns.
#[test]
fn incremental_text_insert_on_1600_pages_completes_under_the_browser_grant() {
    const PAGES: usize = 1600;
    let input = many_pages_pdf(PAGES, 1);
    let opened = decode_pdf(&input).unwrap();
    let mut snapshot = opened.clone();
    typed_hello(&mut snapshot, 0);
    let run = drive_save(&snapshot, BROWSER_TURN, None, Some(base_of(&input, &opened)));
    assert!(run.done);
    dump("incremental-large.pdf", &run.bytes);
    assert!(run.bytes.starts_with(&input));
    assert!(run.bytes.len() - input.len() < 4096, "appended {} bytes", run.bytes.len() - input.len());
    assert!(run.turns > 1600, "one funded turn per page at least, took {}", run.turns);
    assert_independent_reader(&run.bytes, PAGES, None, Some(0));
    let reopened = decode_pdf(&run.bytes).unwrap();
    assert_eq!(reopened.pages, snapshot.pages);
}

/// 🔁️ Resumed batched pages preserve the exact incremental file and independent reader result.
#[test]
fn batched_page_write_matches_unbatched_incremental_save() {
    let input = many_pages_pdf(40, 1);
    let opened = decode_pdf(&input).unwrap();
    let mut snapshot = opened.clone();
    typed_hello(&mut snapshot, 0);
    let plain = drive_save(&snapshot, BROWSER_TURN, None, Some(base_of(&input, &opened)));
    let batched = drive_save_batched(&snapshot, BROWSER_TURN, None, Some(base_of(&input, &opened)), true);
    assert!(plain.done && batched.done);
    assert_eq!(batched.bytes, plain.bytes);
    assert_independent_reader(&batched.bytes, 40, None, Some(0));
    let cancelled = drive_save_batched(&snapshot, BROWSER_TURN, Some(batched.turns - 20), Some(base_of(&input, &opened)), true);
    assert!(!cancelled.done && cancelled.bytes.len() < batched.bytes.len());
}

/// 🛑️ Cancelling during the page plan or the write publishes nothing: the run never completes and never reaches the final byte.
#[test]
fn cancelling_an_incremental_save_midway_publishes_nothing() {
    let input = many_pages_pdf(300, 1);
    let opened = decode_pdf(&input).unwrap();
    let mut snapshot = opened.clone();
    typed_hello(&mut snapshot, 2);
    let full = drive_save(&snapshot, BROWSER_TURN, None, Some(base_of(&input, &opened)));
    assert!(full.done && full.bytes.starts_with(&input));
    let during_plan = drive_save(&snapshot, BROWSER_TURN, Some(full.turns / 4), Some(base_of(&input, &opened)));
    assert!(!during_plan.done && during_plan.bytes.is_empty(), "no byte is written while pages are still being planned");
    let during_write = drive_save(&snapshot, BROWSER_TURN, Some(full.turns - 20), Some(base_of(&input, &opened)));
    assert!(!during_write.done && during_write.bytes.len() < full.bytes.len());
}

/// 🔁️ A second incremental Save on top of the first appends a second section; both edits survive and the first file is an exact prefix of the second.
#[test]
fn a_second_incremental_save_stacks_on_the_first() {
    let opened = decode_pdf(TWO_PAGES).unwrap();
    let mut first = opened.clone();
    typed_hello(&mut first, 0);
    let one = drive_save(&first, BROWSER_TURN, None, Some(base_of(TWO_PAGES, &opened))).bytes;
    assert!(one.starts_with(TWO_PAGES));
    let reopened = decode_pdf(&one).unwrap();
    let mut second = reopened.clone();
    second.info.title = Some("Second".into());
    typed_hello(&mut second, 1);
    let two = drive_save(&second, BROWSER_TURN, None, Some(base_of(&one, &reopened))).bytes;
    dump("incremental-stacked.pdf", &two);
    assert!(two.starts_with(&one) && two.len() > one.len());
    assert_eq!(lopdf_pages(&two), 2);
    let tj = |bytes: &[u8], page| lopdf_operators(bytes, page).iter().filter(|operator| *operator == "Tj").count();
    assert_eq!(tj(&two, 0), tj(&one, 0));
    assert_eq!(tj(&two, 1), tj(TWO_PAGES, 1) + 1);
    let last = decode_pdf(&two).unwrap();
    assert_eq!(last.info.title.as_deref(), Some("Second"));
    assert_eq!(last.pages[0].content, first.pages[0].content);
    assert_eq!(last.pages[1].content, second.pages[1].content);
}

/// 🔐️ A two-page document with typed text on page one and the standard security handler under `algorithm`, user password `u`, owner password `o`.
fn sealed_snapshot(algorithm: crate::standards::v1_7::subsets::base::schema::snapshot::PdfEncryptionAlgorithm) -> PdfSnapshot {
    use crate::standards::v1_7::subsets::base::schema::snapshot::PdfEncryption;
    let mut snapshot = decode_pdf(TWO_PAGES).unwrap();
    typed_hello(&mut snapshot, 0);
    snapshot.encryption = Some(PdfEncryption { algorithm, permissions: -3904, custody: crate::standards::v1_7::subsets::base::modules::encryption::custody::hold_passwords("u", "o").unwrap(), encrypt_metadata: true });
    snapshot
}

const SEALED_ALGORITHMS: [crate::standards::v1_7::subsets::base::schema::snapshot::PdfEncryptionAlgorithm; 4] = {
    use crate::standards::v1_7::subsets::base::schema::snapshot::PdfEncryptionAlgorithm::*;
    [Rc4_40, Rc4_128, Aes128, Aes256]
};

fn dump_sealed(name: &str, bytes: &[u8]) {
    if let Some(dir) = std::env::var_os("SEMIO_PDF_ENCRYPTED_SAVE_DIR") { std::fs::write(std::path::Path::new(&dir).join(name), bytes).unwrap(); }
}

/// 🔐️ The registered Save writes an encrypted document every algorithm reads back: our own opener and the independent reader both decrypt it with the user password, neither with a wrong one.
#[test]
fn an_encrypted_document_saves_and_both_readers_decrypt_it() {
    use crate::standards::v1_7::subsets::base::{io::{error::PdfEngineError, import::{decode_pdf_with_password, page_text}}};
    use semio_s_artifact_stdio_pdf_test_oracle::standards::v1_7::subsets::base as oracle;
    for algorithm in SEALED_ALGORITHMS {
        let snapshot = sealed_snapshot(algorithm);
        let run = drive_save(&snapshot, BROWSER_TURN, None, None);
        assert!(run.done, "{algorithm:?} Save finishes");
        let bytes = run.bytes;
        dump_sealed(&format!("{algorithm:?}.pdf"), &bytes);
        assert!(bytes.windows(8).any(|window| window == b"/Encrypt") && bytes.windows(3).any(|window| window == b"/ID"));
        assert!(!bytes.windows(5).any(|window| window == b"Hello"), "{algorithm:?}: the page content is sealed");
        assert!(matches!(decode_pdf(&bytes), Err(PdfEngineError::Unsupported(_))), "{algorithm:?}: a password is required");
        assert!(decode_pdf_with_password(&bytes, "wrong").is_err());
        for password in ["u", "o"] {
            let opened = decode_pdf_with_password(&bytes, password).unwrap_or_else(|error| panic!("{algorithm:?} opens with {password}: {error}"));
            assert_eq!(opened.pages.len(), 2);
            assert_eq!(opened.encryption.as_ref().map(|encryption| encryption.algorithm), Some(algorithm));
            assert!(page_text(&opened, 0).unwrap().contains("Hello"), "{algorithm:?}: the typed text survives");
            assert_eq!(opened.pages[1], snapshot.pages[1]);
        }
        let pages = oracle::reference_encrypted_page_text(&bytes, "u").unwrap_or_else(|error| panic!("{algorithm:?} independent reader: {error}"));
        assert_eq!(pages.len(), 2);
        assert!(pages[0].contains("Hello"), "{algorithm:?}: the independent reader decrypts the text: {pages:?}");
        assert!(oracle::reference_encrypted_page_text(&bytes, "wrong").is_err(), "{algorithm:?}: a wrong password never authenticates");
    }
}

/// 🔐️ Every grant size preserves the same document with fresh ciphertext. Cancellation leaves no closing trailer.
#[test]
fn an_encrypted_save_is_turn_size_independent_and_cancellable() {
    use semio_s_artifact_stdio_pdf_test_oracle::standards::v1_7::subsets::base::reference_encrypted_page_text;
    let snapshot = sealed_snapshot(crate::standards::v1_7::subsets::base::schema::snapshot::PdfEncryptionAlgorithm::Aes128);
    let large = native_save_with(&snapshot, false, None);
    let browser = drive_save(&snapshot, BROWSER_TURN, None, None);
    assert!(large.done && browser.done);
    assert_ne!(large.bytes, browser.bytes);
    let expected = reference_encrypted_page_text(&large.bytes, "u").unwrap();
    assert_eq!(expected.len(), snapshot.pages.len());
    assert!(expected[0].contains("Hello"));
    assert_eq!(reference_encrypted_page_text(&browser.bytes, "u").unwrap(), expected);
    let cancelled = drive_save(&snapshot, BROWSER_TURN, Some(browser.turns - 4), None);
    assert!(!cancelled.done);
    assert!(!cancelled.bytes.windows(5).any(|window| window == b"%%EOF"));
}

/// 🔓️ An encrypted file opened with its password re-saves under the same handler, and clearing the encryption saves a plain file.
#[test]
fn an_opened_encrypted_file_resaves_encrypted_and_plain_after_removal() {
    use crate::standards::v1_7::subsets::base::io::{error::PdfEngineError, import::{decode_pdf_with_password, page_text}};
    use crate::standards::v1_7::subsets::base::schema::snapshot::PdfEncryptionAlgorithm;
    let first = drive_save(&sealed_snapshot(PdfEncryptionAlgorithm::Aes256), BROWSER_TURN, None, None).bytes;
    let mut opened = decode_pdf_with_password(&first, "u").unwrap();
    opened.info.title = Some("Second".into());
    let second = drive_save(&opened, BROWSER_TURN, None, Some(base_of(&first, &opened))).bytes;
    let reopened = decode_pdf_with_password(&second, "u").unwrap();
    assert_eq!(reopened.info.title.as_deref(), Some("Second"));
    assert!(page_text(&reopened, 0).unwrap().contains("Hello"));
    assert!(matches!(decode_pdf(&second), Err(PdfEngineError::Unsupported(_))));
    let mut plain = opened.clone();
    plain.encryption = None;
    let third = drive_save(&plain, BROWSER_TURN, None, Some(base_of(&first, &opened))).bytes;
    dump_sealed("removed.pdf", &third);
    assert!(!third.windows(8).any(|window| window == b"/Encrypt"));
    let clear = decode_pdf(&third).unwrap();
    assert!(clear.encryption.is_none() && page_text(&clear, 0).unwrap().contains("Hello"));
}

/// 🧠️ An encrypted document whose largest object exceeds the per-turn copy grant declines with the memory cause instead of stalling.
#[test]
fn an_encrypted_save_over_the_copy_grant_declines_instead_of_stalling() {
    use crate::standards::v1_7::subsets::base::schema::snapshot::{PdfEncryptionAlgorithm, PdfObject, stream_bytes};
    let mut snapshot = sealed_snapshot(PdfEncryptionAlgorithm::Aes128);
    let number = snapshot.objects.iter().map(|object| object.id.num).max().unwrap() + 1;
    snapshot.objects.push(crate::standards::v1_7::subsets::base::schema::snapshot::PdfIndirectObject {
        id: crate::standards::v1_7::subsets::base::schema::snapshot::ObjRef { num: number, gen: 0 },
        value: PdfObject::Stream { dict: Vec::new(), data: stream_bytes(&vec![7u8; 2 * BROWSER_TURN.maximum_copy_bytes]), filters: Vec::new() },
    });
    let revision = [42; 32];
    let mut source = caller();
    let mut decoder = source.admitted_decoder();
    source.retain_dispatch().unwrap();
    let mut candidate = None;
    let mut birth = MediaConstruction::default();
    assert!((0..64).any(|_| source.turn_with_decoder(BROWSER_TURN, &mut decoder, |cx| admit_retained_candidate(&snapshot, revision, &mut candidate, &mut birth, cx)).unwrap()));
    let mut program = ClassicPdfSaveProgram::new(candidate.unwrap(), ArtifactOutputChunks::MAXIMUM_TOTAL_BYTES);
    let refused = (0..TURN_LIMIT).find_map(|_| match source.turn_with_decoder(BROWSER_TURN, &mut decoder, |cx| program.prepare_original(&snapshot, revision, cx)) {
        Ok(PlanDecision::ReferenceRequired(cause)) => Some(cause),
        Ok(PlanDecision::Ready) => panic!("an oversized sealed object must not be admitted"),
        _ => None,
    });
    assert_eq!(refused, Some(crate::producer::SaveCause::Memory));
    let mut close = ProgramClose::new(program.retire());
    for _ in 0..TURN_LIMIT {
        source.turn_with_decoder(TURN, &mut decoder, |cx| cx.with_original_retirement(|cx| close.close_step(cx))).unwrap();
        if close.terminal_is_empty() { break; }
    }
    assert!(close.terminal_is_empty());
    close_construction(&mut source, &mut decoder, &mut birth);
    finish(source, &mut decoder);
}

/// 🎛️ Appending operators leaves the original content's scoped resource names and aliases intact.
#[test]
fn appending_graphics_operators_keeps_original_scoped_resources() {
    let input = include_bytes!("../../../../🧪️tests/🧫️fixtures/🎨️page-resources/scoped-states.pdf");
    let opened = decode_pdf(input).unwrap();
    let mut edited = opened.clone();
    edited.pages[0].content.extend([PdfOp::Save, PdfOp::Restore]);
    let saved = drive_save(&edited, BROWSER_TURN, None, Some(base_of(input, &opened))).bytes;
    assert!(saved.starts_with(input));
    let mut operators = lopdf_operators(input, 0);
    operators.extend(["q".to_owned(), "Q".to_owned()]);
    assert_eq!(lopdf_operators(&saved, 0), operators);
    let reopened = decode_pdf(&saved).unwrap();
    assert_eq!(reopened.ext_g_states, opened.ext_g_states);
    assert_eq!(reopened.pages[0].content, edited.pages[0].content);
}

/// 🗜️ LAW: a whole-document rewrite passes CCITT and JBIG2 payloads and their parameters through unchanged.
#[test]
fn a_full_rewrite_passes_fax_and_jbig2_images_through() {
    for input in [
        include_bytes!("../../../../🧪️tests/🧫️fixtures/🛟️reliability/ccitt-direct.pdf").as_slice(),
        include_bytes!("../../../../🧪️tests/🧫️fixtures/🛟️reliability/ccitt-indirect.pdf").as_slice(),
        include_bytes!("../../../../🧪️tests/🧫️fixtures/🛟️reliability/jbig2-globals.pdf").as_slice(),
        include_bytes!("../../../../🧪️tests/🧫️fixtures/🛟️reliability/jbig2-parameters-indirect.pdf").as_slice(),
    ] {
        let mut snapshot = decode_pdf(input).unwrap();
        snapshot.pages[0].rotate = 90;
        let saved = native_save(&snapshot);
        assert_independent_reader(&saved, 1, None, None);
        let reopened = decode_pdf(&saved).unwrap();
        assert_eq!(reopened.pages[0].rotate, 90);
        for (before, after) in by_number(&snapshot).iter().zip(&by_number(&reopened)).filter(|(before, _)| before.id.num >= 5) {
            assert_eq!(before, after, "object {} is carried over unchanged", before.id.num);
        }
    }
}

/// 📍️ LAW: behind a preamble the appended section counts its offsets from `%PDF-`, for a classic table and for an xref stream.
#[test]
fn an_appended_save_behind_a_preamble_counts_offsets_from_the_header() {
    for input in [
        include_bytes!("../../../../🧪️tests/🧫️fixtures/🛟️reliability/preamble-classic.pdf").as_slice(),
        include_bytes!("../../../../🧪️tests/🧫️fixtures/🛟️reliability/preamble-xref-stream.pdf").as_slice(),
    ] {
        let opened = decode_pdf(input).unwrap();
        let mut snapshot = opened.clone();
        snapshot.pages[0].rotate = 90;
        let saved = drive_save(&snapshot, BROWSER_TURN, None, Some(base_of(input, &opened))).bytes;
        assert!(saved.starts_with(input));
        let origin = saved.windows(5).position(|window| window == b"%PDF-").unwrap();
        let marker = saved.windows(9).rposition(|window| window == b"startxref").unwrap();
        let offset: usize = std::str::from_utf8(&saved[marker + 9..]).unwrap().split_whitespace().next().unwrap().parse().unwrap();
        let section = &saved[origin + offset..];
        assert!(section.starts_with(b"xref") || std::str::from_utf8(&section[..16]).unwrap().contains(" 0 obj"), "startxref reaches the appended section");
        assert_eq!(lopdf_pages(&saved), 1);
        assert_eq!(decode_pdf(&saved).unwrap().pages[0].rotate, 90);
    }
}

/// 🗝️ A file another writer encrypted with distinct passwords, opened with either, saves and rewrites under its original `/Encrypt` and first `/ID`, so both passwords keep working.
#[test]
fn an_opened_encrypted_file_keeps_both_passwords_through_save_and_rewrite() {
    use crate::standards::v1_7::subsets::base::io::{export::encode_pdf, import::{decode_pdf_with_password, page_text}};
    use semio_s_artifact_stdio_pdf_test_oracle::standards::v1_7::subsets::base as oracle;
    let law: serde_json::Value = serde_json::from_str(include_str!("../../../../🧪️tests/🧫️fixtures/🔐️original-security/🔣️.json")).unwrap();
    for case in law["cases"].as_array().unwrap() {
        let text = |key: &str| case[key].as_str().unwrap();
        let (name, user, owner) = (text("name"), text("userPassword"), text("ownerPassword"));
        let clear_metadata = !case["encryptMetadata"].as_bool().unwrap();
        let original = oracle::reference_encrypt(TWO_PAGES, text("algorithm"), user, owner, !clear_metadata).unwrap();
        dump_sealed(&format!("{name}-original.pdf"), &original);
        let security = oracle::reference_security(&original).unwrap();
        let old = oracle::reference_encrypted_page_text(&original, user).unwrap();
        for (role, typed) in [("user", text("userTyped")), ("owner", text("ownerTyped"))] {
            let mut opened = decode_pdf_with_password(&original, typed).unwrap_or_else(|error| panic!("{name} opens with the {role} password: {error}"));
            let carried = format!("{:?}", opened.encryption);
            assert!(!carried.contains(user) && !carried.contains(owner), "{name}: {carried}");
            typed_hello(&mut opened, 0);
            let saved = drive_save(&opened, BROWSER_TURN, None, Some(base_of(&original, &opened))).bytes;
            for (route, bytes) in [("save", saved), ("rewrite", encode_pdf(&opened).unwrap())] {
                dump_sealed(&format!("{name}-{role}-{route}.pdf"), &bytes);
                assert_eq!(oracle::reference_security(&bytes).unwrap(), security, "{name} {role} {route}");
                assert_eq!(oracle::reference_authentication(&bytes, user).unwrap(), (true, false), "{name} {role} {route}");
                assert_eq!(oracle::reference_authentication(&bytes, owner).unwrap(), (false, true), "{name} {role} {route}");
                assert_eq!(oracle::reference_authentication(&bytes, "").unwrap(), (false, false), "{name} {role} {route}: opens without a password");
                assert!(decode_pdf_with_password(&bytes, "").is_err(), "{name} {role} {route}: opens without a password");
                let wrong = format!("{user}x");
                assert_eq!(oracle::reference_authentication(&bytes, &wrong).unwrap(), (false, false), "{name} {role} {route}: a wrong password opens the file");
                assert!(decode_pdf_with_password(&bytes, &wrong).is_err(), "{name} {role} {route}: a wrong password opens the file");
                assert_eq!(bytes.windows(7).any(|window| window == b"xmpmeta"), clear_metadata, "{name} {role} {route}");
                for password in [user, owner] {
                    let reopened = decode_pdf_with_password(&bytes, password).unwrap();
                    assert!(page_text(&reopened, 0).unwrap().contains("Hello"));
                    assert_eq!(reopened.pages[1], opened.pages[1]);
                }
                let new = oracle::reference_encrypted_page_text(&bytes, user).unwrap();
                assert!(new[0].contains("Hello") && new[0].contains(old[0].trim()), "{name} {role} {route}: {new:?}");
                assert_eq!(new[1], old[1]);
            }
        }
    }
}

/// 🚫️ Changed permissions without new passwords are refused; explicitly set passwords replace the original ones.
#[test]
fn an_opened_encrypted_file_never_changes_a_password_silently() {
    use crate::standards::v1_7::subsets::base::io::{export::encode_pdf, import::decode_pdf_with_password};
    use semio_s_artifact_stdio_pdf_test_oracle::standards::v1_7::subsets::base::reference_encrypt;
    let original = reference_encrypt(TWO_PAGES, "aes128", "reader", "author", true).unwrap();
    let mut opened = decode_pdf_with_password(&original, "reader").unwrap();
    opened.encryption.as_mut().unwrap().permissions = -1;
    assert!(encode_pdf(&opened).unwrap_err().to_string().contains("stdio.pdf.save-declined-security"));
    opened.encryption.as_mut().unwrap().custody = crate::standards::v1_7::subsets::base::modules::encryption::custody::hold_passwords("next", "chief").unwrap();
    let bytes = encode_pdf(&opened).unwrap();
    assert!(decode_pdf_with_password(&bytes, "next").is_ok() && decode_pdf_with_password(&bytes, "chief").is_ok());
    assert!(decode_pdf_with_password(&bytes, "reader").is_err() && decode_pdf_with_password(&bytes, "author").is_err());
}

/// 🧭️ A protection set or opened elsewhere (another machine, or this one before a restart) names passwords this process does not hold: Save and rewrite refuse with the security cause and write nothing, never a plain file.
#[test]
fn a_protection_held_elsewhere_is_refused_and_never_written_unprotected() {
    use crate::standards::v1_7::subsets::base::{io::export::encode_pdf, modules::encryption::custody::hold_passwords, schema::snapshot::{PdfEncryption, PdfEncryptionAlgorithm}};
    for algorithm in SEALED_ALGORITHMS {
        let mut snapshot = decode_pdf(TWO_PAGES).unwrap();
        snapshot.encryption = Some(PdfEncryption { algorithm, permissions: -3904, custody: hold_passwords("elsewhere-user", "elsewhere-owner").unwrap(), encrypt_metadata: true });
        assert!(encode_pdf(&snapshot).is_ok());
        let carried = format!("{:?}", snapshot.encryption);
        assert!(!carried.contains("elsewhere"), "{carried}");
        snapshot.encryption.as_mut().unwrap().custody = "0".repeat(64);
        assert!(encode_pdf(&snapshot).unwrap_err().to_string().contains("stdio.pdf.save-declined-security"), "{algorithm:?}");
        let revision = [42; 32];
        let mut source = caller();
        let mut decoder = source.admitted_decoder();
        source.retain_dispatch().unwrap();
        let mut candidate = None;
        let mut birth = MediaConstruction::default();
        assert!((0..64).any(|_| source.turn_with_decoder(BROWSER_TURN, &mut decoder, |cx| admit_retained_candidate(&snapshot, revision, &mut candidate, &mut birth, cx)).unwrap()));
        let mut program = ClassicPdfSaveProgram::new(candidate.unwrap(), ArtifactOutputChunks::MAXIMUM_TOTAL_BYTES);
        let refused = (0..TURN_LIMIT).find_map(|_| match source.turn_with_decoder(BROWSER_TURN, &mut decoder, |cx| program.prepare_original(&snapshot, revision, cx)) {
            Ok(PlanDecision::ReferenceRequired(cause)) => Some(cause),
            Ok(PlanDecision::Ready) => panic!("{algorithm:?}: a Save without the passwords must not be admitted"),
            _ => None,
        });
        assert_eq!(refused, Some(crate::producer::SaveCause::Security), "{algorithm:?}");
        let mut close = ProgramClose::new(program.retire());
        for _ in 0..TURN_LIMIT {
            source.turn_with_decoder(TURN, &mut decoder, |cx| cx.with_original_retirement(|cx| close.close_step(cx))).unwrap();
            if close.terminal_is_empty() { break; }
        }
        assert!(close.terminal_is_empty());
        close_construction(&mut source, &mut decoder, &mut birth);
        finish(source, &mut decoder);
    }
}

/// 🔏️ Plans one Save over `original` (or the named document's custody) and returns the cause it refuses with.
fn refusal(snapshot: &PdfSnapshot, original: Option<OriginalBase>, document: Option<&str>) -> Option<crate::producer::SaveCause> {
    let revision = [42; 32];
    let mut source = caller();
    let mut decoder = source.admitted_decoder();
    source.retain_dispatch().unwrap();
    let mut candidate = None;
    let mut birth = MediaConstruction::default();
    assert!((0..64).any(|_| source.turn_with_decoder(BROWSER_TURN, &mut decoder, |cx| admit_retained_candidate(&snapshot, revision, &mut candidate, &mut birth, cx)).unwrap()));
    let mut program = ClassicPdfSaveProgram::new(candidate.unwrap(), ArtifactOutputChunks::MAXIMUM_TOTAL_BYTES)
;
    if let Some(document) = document { program = program.with_document(document.to_owned()); }
    if let Some(original) = original { program = program.with_original(original); }
    let outcome = (0..TURN_LIMIT).find_map(|_| match source.turn_with_decoder(BROWSER_TURN, &mut decoder, |cx| program.prepare_original(&snapshot, revision, cx)) {
        Ok(PlanDecision::ReferenceRequired(cause)) => Some(Some(cause)),
        Ok(PlanDecision::Ready) => Some(None),
        _ => None,
    }).expect("the Save plan settles");
    let mut close = ProgramClose::new(program.retire());
    for _ in 0..TURN_LIMIT {
        source.turn_with_decoder(TURN, &mut decoder, |cx| cx.with_original_retirement(|cx| close.close_step(cx))).unwrap();
        if close.terminal_is_empty() { break; }
    }
    assert!(close.terminal_is_empty());
    close_construction(&mut source, &mut decoder, &mut birth);
    finish(source, &mut decoder);
    outcome
}

/// 🔏️ A signed file is only ever appended to: its signed bytes survive an edit and Save, and a certification or a lost original refuses with its own code.
#[test]
fn a_signed_file_is_appended_to_or_the_save_is_refused() {
    use crate::standards::v1_7::subsets::base::schema::snapshot::{ObjRef, PdfIndirectObject, signature};
    use semio_s_artifact_stdio_pdf_test_oracle::standards::v1_7::subsets::base as oracle;
    let law: serde_json::Value = serde_json::from_str(include_str!("../../../../🧪️tests/🧫️fixtures/🔏️signed-save/🔣️.json")).unwrap();
    let files: [&[u8]; 3] = [
        include_bytes!("../../../../🧪️tests/🧫️fixtures/🔏️signed-save/approval.pdf"),
        include_bytes!("../../../../🧪️tests/🧫️fixtures/🔏️signed-save/certified-no-changes.pdf"),
        include_bytes!("../../../../🧪️tests/🧫️fixtures/🔏️signed-save/certified-form-filling.pdf"),
    ];
    for (case, input) in law["cases"].as_array().unwrap().iter().zip(files) {
        let name = case["file"].as_str().unwrap();
        let opened = decode_pdf(input).unwrap();
        let found = signature::inspect(&opened.objects).unwrap_or_else(|| panic!("{name} is signed"));
        assert_eq!(found.certification.map(u64::from), case["certification"].as_u64(), "{name}");
        let mut removed: Vec<(u64, String)> = signature::unsigned_entries(&opened.objects).into_iter().map(|entry| (u64::from(entry.object.num), entry.key)).collect();
        removed.sort();
        let expected: Vec<(u64, String)> = case["unsignedRemoves"].as_array().unwrap().iter()
            .map(|row| (row[0].as_u64().unwrap(), row[1].as_str().unwrap().to_owned())).collect();
        assert_eq!(removed, expected, "{name}");
        let mut edited = opened.clone();
        edited.info.title = Some("Edited after signing".to_owned());
        match case["infoEdit"].as_str().unwrap() {
            "appended" => {
                let saved = drive_save(&edited, BROWSER_TURN, None, Some(base_of(input, &opened))).bytes;
                assert!(saved.len() > input.len() && saved.starts_with(input), "{name}: the signed bytes are unchanged");
                assert_eq!(oracle::reference_page_count(&saved).unwrap(), 1, "{name}");
                assert_eq!(decode_pdf(&saved).unwrap().info.title, edited.info.title, "{name}");
            }
            code => assert_eq!(refusal(&edited, Some(base_of(input, &opened)), None).map(|cause| cause.code()), Some(code), "{name}"),
        }
        edited.objects.push(PdfIndirectObject { id: ObjRef { num: 99, gen: 0 }, value: PdfObject::Null });
        assert_eq!(refusal(&edited, None, Some("signed-lost")).map(|cause| cause.code()), law["lostOriginal"].as_str(), "{name}");
    }
}

fn custody_directory(name: &str) -> std::path::PathBuf {
    let directory = std::env::temp_dir().join(format!("semio-pdf-custody-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&directory);
    directory
}

fn retained(bytes: &[u8], objects: [u8; 32]) -> crate::standards::v1_7::subsets::base::io::import::original_custody::RetainedOriginal {
    let mut file = crate::standards::v1_7::subsets::base::io::import::original_custody::FilePages::default();
    file.push_slice(bytes);
    crate::standards::v1_7::subsets::base::io::import::original_custody::RetainedOriginal { file, objects, touched: vec![3, 5] }
}

fn held_bytes(held: &crate::standards::v1_7::subsets::base::io::import::original_custody::RetainedOriginal) -> Vec<u8> {
    let mut bytes = vec![0; semio_framework_value::ByteReadSource::byte_len(&held.file)];
    semio_framework_value::ByteReadSource::read_bytes(&held.file, 0, &mut bytes);
    bytes
}

fn entries(directory: &std::path::Path) -> Vec<std::path::PathBuf> {
    std::fs::read_dir(directory).map(|listing| listing.map(|entry| entry.unwrap().path()).collect()).unwrap_or_default()
}

/// 💽️ A file kept in a granted directory is found again by a fresh process, byte for byte, and a Save still appends to it.
#[test]
fn custody_on_disk_outlives_the_process_and_save_still_appends() {
    use crate::standards::v1_7::subsets::base::io::import::original_custody::{Custody, DiskCustody};
    let directory = custody_directory("restart");
    let mut opened = decode_pdf(TWO_PAGES).unwrap();
    let objects = objects_digest(&opened.objects);
    Custody::over(Some(DiskCustody::at(&directory))).keep("", retained(TWO_PAGES, objects), false);
    let held = Custody::over(Some(DiskCustody::at(&directory))).find(&objects, "another-document").expect("custody after a restart");
    assert_eq!((held_bytes(&held), held.touched.clone()), (TWO_PAGES.to_vec(), vec![3, 5]));
    assert!(Custody::over(None).find(&objects, "another-document").is_none(), "without a directory nothing survives");
    opened.pages[0].rotate = 90;
    let saved = drive_save(&opened, BROWSER_TURN, None, Some(base_of(&held_bytes(&held), &decode_pdf(TWO_PAGES).unwrap()))).bytes;
    assert!(saved.len() > TWO_PAGES.len() && saved.starts_with(TWO_PAGES));
    assert_eq!(lopdf_pages(&saved), 2);
    std::fs::remove_dir_all(directory).unwrap();
}

/// 🔎️ Bytes that no longer match their digest are never served and are removed.
#[test]
fn custody_on_disk_refuses_altered_bytes() {
    use crate::standards::v1_7::subsets::base::io::import::original_custody::{Custody, DiskCustody};
    let directory = custody_directory("altered");
    Custody::over(Some(DiskCustody::at(&directory))).keep("document", retained(TWO_PAGES, [1; 32]), true);
    let blob = entries(&directory.join("blobs")).pop().expect("one blob");
    let mut altered = TWO_PAGES.to_vec();
    altered[20] ^= 1;
    std::fs::write(&blob, altered).unwrap();
    assert!(Custody::over(Some(DiskCustody::at(&directory))).find(&[1; 32], "document").is_none());
    assert!(!blob.exists() && entries(&directory.join("refs")).is_empty());
    std::fs::remove_dir_all(directory).unwrap();
}

/// 🤫️ An encrypted file is never written to the directory.
#[test]
fn custody_on_disk_never_writes_an_encrypted_file() {
    use crate::standards::v1_7::subsets::base::io::import::original_custody::DiskCustody;
    use semio_s_artifact_stdio_pdf_test_oracle::standards::v1_7::subsets::base::reference_encrypt;
    let directory = custody_directory("encrypted");
    let sealed = reference_encrypt(TWO_PAGES, "aes256", "reader", "author", true).unwrap();
    DiskCustody::at(&directory).store("", &retained(&sealed, [2; 32]), false).unwrap();
    assert!(entries(&directory.join("blobs")).is_empty() && entries(&directory.join("refs")).is_empty());
}

/// 🧹️ The directory stays within its bounds, drops unsigned files before signed ones, and keeps no unreferenced bytes.
#[test]
fn custody_on_disk_is_bounded_and_collects_unreferenced_bytes() {
    use crate::standards::v1_7::subsets::base::io::import::original_custody::DiskCustody;
    let directory = custody_directory("bounded");
    let disk = DiskCustody::at(&directory).bounded(2, 1 << 20);
    for (key, signed) in [(1u8, true), (2, false), (3, false)] {
        disk.store("", &retained(&[key; 100], [key; 32]), signed).unwrap();
    }
    assert!(disk.load("", &[1; 32]).is_some() && disk.load("", &[2; 32]).is_none() && disk.load("", &[3; 32]).is_some());
    assert_eq!((entries(&directory.join("blobs")).len(), entries(&directory.join("refs")).len()), (2, 2));
    disk.store("", &retained(&[4; 100], [3; 32]), false).unwrap();
    assert_eq!(entries(&directory.join("blobs")).len(), 2, "the replaced file's bytes are collected");
    let small = DiskCustody::at(&directory).bounded(16, 150);
    small.store("", &retained(&[5; 100], [5; 32]), false).unwrap();
    assert_eq!((entries(&directory.join("blobs")).len(), entries(&directory.join("refs")).len()), (1, 1), "the newest survives the byte bound");
    std::fs::remove_dir_all(directory).unwrap();
}

/// 🏷️ A one page file whose header says `header` while its catalog raises the version to `catalog`; `xmp` gives it a metadata stream, `packed` keeps the catalog and page tree in an object stream behind a cross-reference stream.
fn versioned_pdf(header: &str, catalog: &str, xmp: Option<&str>, packed: bool) -> Vec<u8> {
    let metadata = if xmp.is_some() { " /Metadata 6 0 R" } else { "" };
    let mut objects = vec![
        format!("<< /Type /Catalog /Version /{catalog} /Pages 2 0 R{metadata} >>"),
        "<< /Type /Pages /Count 1 /Kids [3 0 R] >>".to_string(),
        "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 595 842] /Contents 4 0 R /Resources << /Font << /F1 5 0 R >> >> >>".to_string(),
        "<< /Length 0 >>\nstream\n\nendstream".to_string(),
        "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>".to_string(),
    ];
    if let Some(xmp) = xmp { objects.push(format!("<< /Type /Metadata /Subtype /XML /Length {} >>\nstream\n{xmp}\nendstream", xmp.len())); }
    let mut out = format!("%PDF-{header}\n").into_bytes();
    let mut offsets = std::collections::BTreeMap::new();
    let inside: &[usize] = if packed { &[1, 2] } else { &[] };
    for (index, object) in objects.iter().enumerate().filter(|(index, _)| !inside.contains(&(index + 1))) {
        offsets.insert(index + 1, out.len());
        out.extend_from_slice(format!("{} 0 obj\n{object}\nendobj\n", index + 1).as_bytes());
    }
    if !packed {
        let xref = out.len();
        out.extend_from_slice(format!("xref\n0 {}\n0000000000 65535 f \n", objects.len() + 1).as_bytes());
        for offset in offsets.values() { out.extend_from_slice(format!("{offset:010} 00000 n \n").as_bytes()); }
        out.extend_from_slice(format!("trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n", objects.len() + 1).as_bytes());
        return out;
    }
    let (container, table) = (objects.len() + 1, objects.len() + 2);
    let (mut index, mut body) = (String::new(), String::new());
    for number in inside {
        index.push_str(&format!("{number} {} ", body.len()));
        body.push_str(&objects[number - 1]);
        body.push('\n');
    }
    offsets.insert(container, out.len());
    out.extend_from_slice(format!("{container} 0 obj\n<< /Type /ObjStm /N {} /First {} /Length {} >>\nstream\n{index}{body}\nendstream\nendobj\n", inside.len(), index.len(), index.len() + body.len()).as_bytes());
    let xref = out.len();
    offsets.insert(table, xref);
    let mut rows = Vec::new();
    for number in 0..=table {
        let (kind, second, third) = match (inside.iter().position(|inner| *inner == number), offsets.get(&number)) {
            (Some(position), _) => (2u8, container, position),
            (None, Some(offset)) => (1, *offset, 0),
            (None, None) => (0, 0, 65_535),
        };
        rows.push(kind);
        rows.extend_from_slice(&(second as u32).to_be_bytes());
        rows.extend_from_slice(&(third as u16).to_be_bytes());
    }
    out.extend_from_slice(format!("{table} 0 obj\n<< /Type /XRef /Size {} /W [1 4 2] /Root 1 0 R /Length {} >>\nstream\n", table + 1, rows.len()).as_bytes());
    out.extend_from_slice(&rows);
    out.extend_from_slice(format!("\nendstream\nendobj\nstartxref\n{xref}\n%%EOF\n").as_bytes());
    out
}

/// 🗂️ Changed catalog entries and a new or changed metadata stream are appended: without XMP, with XMP and with the catalog in an object stream, on a file whose catalog version is later than its header. The original stays an exact prefix, the version is not regenerated and lopdf reads the page.
#[test]
fn catalog_edits_append_to_the_opened_file() {
    let packet = |title: &str| format!("<?xpacket begin=\"\"?><x:xmpmeta xmlns:x=\"adobe:ns:meta/\"><title>{title}</title></x:xmpmeta><?xpacket end=\"w\"?>");
    for (name, xmp, packed) in [("without XMP", None, false), ("with XMP", Some(packet("Before")), false), ("catalog in an object stream", Some(packet("Before")), true)] {
        let input = versioned_pdf("1.3", "1.4", xmp.as_deref(), packed);
        assert_eq!(lopdf_pages(&input), 1, "{name}: the independent reader reads the original");
        let opened = decode_pdf(&input).unwrap();
        assert_eq!(opened.declared_version, "1.4", "{name}");
        assert_eq!(opened.metadata, xmp, "{name}");
        let mut edited = opened.clone();
        edited.language = Some("de-CH".into());
        edited.info.title = Some("Versioned".into());
        edited.metadata = Some(packet("Versioned"));
        let saved = drive_save(&edited, BROWSER_TURN, None, Some(base_of(&input, &opened))).bytes;
        assert!(saved.starts_with(&input), "{name}: the original bytes stay an exact prefix");
        assert!(saved.len() < input.len() + 4096, "{name}: only the restated entries are appended: {}", saved.len() - input.len());
        assert_eq!(lopdf_pages(&saved), 1, "{name}");
        let reopened = decode_pdf(&saved).unwrap();
        assert_eq!(reopened.declared_version, "1.4", "{name}");
        assert_eq!(reopened.language, edited.language, "{name}");
        assert_eq!(reopened.metadata, edited.metadata, "{name}");
        assert_eq!(reopened.info.title, edited.info.title, "{name}");
        assert_eq!(reopened.pages, opened.pages, "{name}");
    }
}

/// 🌍️ The JBIG2 fixture with its image stream carrying globals inside its retained filter, as no file can spell it.
fn inline_globals() -> (&'static [u8], PdfSnapshot, PdfSnapshot) {
    use crate::standards::v1_7::subsets::base::schema::snapshot::PdfStreamFilter;
    let input = include_bytes!("../../../../🧪️tests/🧫️fixtures/🛟️reliability/jbig2-globals.pdf").as_slice();
    let opened = decode_pdf(input).unwrap();
    let mut snapshot = opened.clone();
    let image = snapshot.objects.iter_mut().find_map(|object| match &mut object.value {
        PdfObject::Stream { dict, filters, .. } if dict.iter().any(|entry| entry.key == "DecodeParms") => Some((dict, filters)),
        _ => None,
    }).expect("the JBIG2 image stream");
    image.0.retain(|entry| !matches!(entry.key.as_str(), "Filter" | "DecodeParms"));
    *image.1 = vec![PdfStreamFilter::Jbig2 { globals: Some(vec![1, 2, 3]) }];
    (input, opened, snapshot)
}

/// 🌍️ LAW: a whole-document Save writes inline JBIG2 globals as their own object, and lopdf finds it.
#[test]
fn a_full_save_spells_inline_jbig2_globals_as_an_indirect_object() {
    let (_, _, snapshot) = inline_globals();
    let saved = native_save(&snapshot);
    assert_independent_reader(&saved, 1, None, None);
    assert!(saved.windows(14).any(|window| window == b"/JBIG2Globals "));
    assert_eq!(decode_pdf(&saved).unwrap().objects.len(), snapshot.objects.len() + 1);
}

/// 🌍️ LAW: an appended section never spells inline JBIG2 globals; the first Save asks for a whole rewrite instead.
#[test]
fn an_appended_save_refuses_inline_jbig2_globals() {
    let (input, opened, snapshot) = inline_globals();
    assert_eq!(refusal(&snapshot, Some(base_of(input, &opened)), None), Some(crate::producer::SaveCause::RewriteDocument));
}

#[path = "📄️page-append.rs"]
mod page_append;
#[path = "📄️cleaned-save.rs"]
mod cleaned_save;

/// 🧾️ Drives one browser-granted Save to its bytes or its stated refusal; an error fails the law at once.
fn browser_save(snapshot: &PdfSnapshot, original: Option<OriginalBase>, revision: [u8; 32]) -> Result<Vec<u8>, crate::producer::SaveCause> {
    let mut source = caller();
    let mut decoder = source.admitted_decoder();
    source.retain_dispatch().unwrap();
    let mut candidate = None;
    let mut birth = MediaConstruction::default();
    assert!((0..64).any(|_| source.turn_with_decoder(BROWSER_TURN, &mut decoder, |cx| admit_retained_candidate(snapshot, revision, &mut candidate, &mut birth, cx)).unwrap()));
    let mut program = ClassicPdfSaveProgram::new(candidate.unwrap(), ArtifactOutputChunks::MAXIMUM_TOTAL_BYTES);
    if let Some(original) = original { program = program.with_original(original); }
    let refused = (0..TURN_LIMIT).find_map(|_| match source.turn_with_decoder(BROWSER_TURN, &mut decoder, |cx| program.prepare_original(snapshot, revision, cx)) {
        Ok(PlanDecision::Pending) => None,
        Ok(PlanDecision::Ready) => Some(None),
        Ok(PlanDecision::ReferenceRequired(cause)) => Some(Some(cause)),
        Err(error) => panic!("the Save plan failed instead of saving or refusing: {error:?}"),
    }).expect("the Save plan settles");
    let mut actual = Vec::new();
    let mut page = None;
    let mut construction = MediaConstruction::default();
    let mut done = refused.is_some();
    for _ in 0..TURN_LIMIT {
        if done { break; }
        if !source.turn_with_decoder(BROWSER_TURN, &mut decoder, |cx| admit_pdf_save_page(&mut page, &mut construction, cx)).unwrap() { continue; }
        let buffer = page.as_mut().unwrap();
        done = source.turn_with_decoder(BROWSER_TURN, &mut decoder, |cx| {
            let Some(result) = write_pdf_original_turn(buffer, cx, |sink, copy| {
                let turn = program.emit_original(snapshot, sink, copy);
                let read = turn.read;
                (turn, read)
            })? else { return Ok(false) };
            cx.consume_fuel(result.work as u64);
            Ok(result.result?)
        }).unwrap();
        if done || page.as_ref().unwrap().len() == ArtifactOutputChunks::CHUNK_BYTES {
            let full = page.take().unwrap();
            actual.extend_from_slice(&full);
            retire(&mut source, &mut decoder, full);
        }
    }
    assert!(done, "the Save finishes");
    if let Some(rest) = page.take() { retire(&mut source, &mut decoder, rest); }
    let mut close = ProgramClose::new(program.retire());
    for _ in 0..TURN_LIMIT {
        source.turn_with_decoder(TURN, &mut decoder, |cx| cx.with_original_retirement(|cx| close.close_step(cx))).unwrap();
        if close.terminal_is_empty() { break; }
    }
    assert!(close.terminal_is_empty());
    close_construction(&mut source, &mut decoder, &mut construction);
    close_construction(&mut source, &mut decoder, &mut birth);
    finish(source, &mut decoder);
    refused.map_or(Ok(actual), Err)
}

const REPORT: &[u8] = include_bytes!("../../../../🧪️tests/🧫️fixtures/🧾️report-edits/report.pdf");

fn edited_report(opened: &PdfSnapshot, edit: &serde_json::Value) -> PdfSnapshot {
    use crate::standards::v1_7::subsets::base::schema::snapshot::{PdfAnnotationKind, PdfFormFieldKind, PdfPage};
    let mut snapshot = opened.clone();
    match edit["name"].as_str().unwrap() {
        "unchanged" => {}
        "insertPage" => snapshot.pages.insert(1, PdfPage::new(595.0, 842.0)),
        "removePage" => { snapshot.pages.remove(1); }
        "movePage" => snapshot.pages.swap(0, 1),
        "addNote" => {
            let note = snapshot.pages[0].annotations.iter().find(|annotation| matches!(annotation.kind, PdfAnnotationKind::Text { .. })).unwrap().clone();
            snapshot.pages[1].annotations.push(note);
        }
        "fillField" => {
            let field = snapshot.acro_form.as_mut().unwrap().fields.iter_mut().find(|field| field.name == edit["field"].as_str().unwrap()).unwrap();
            let PdfFormFieldKind::Text { value, .. } = &mut field.kind else { panic!("the filled field is a text field") };
            *value = Some(edit["value"].as_str().unwrap().to_owned());
        }
        other => panic!("unknown edit {other}"),
    }
    snapshot
}

/// 🧾️ Every edit of the report (forms, annotations, link, outline, image, embedded subset) saves, appended to the opened file or rewritten without it, and an independent reader counts the pages.
#[test]
fn every_report_edit_saves_appended_or_rewritten() {
    use semio_s_artifact_stdio_pdf_test_oracle::standards::v1_7::subsets::base as oracle;
    let law: serde_json::Value = serde_json::from_str(include_str!("../../../../🧪️tests/🧫️fixtures/🧾️report-edits/🔣️.json")).unwrap();
    let opened = decode_pdf(REPORT).unwrap();
    let mut failures = Vec::new();
    for (index, edit) in law["edits"].as_array().unwrap().iter().enumerate() {
        let snapshot = edited_report(&opened, edit);
        for (route, original) in [("appended", Some(base_of(REPORT, &opened))), ("rewritten", None)] {
            let mut revision = [index as u8; 32];
            revision[0] = if original.is_some() { 201 } else { 202 };
            let mut saved = browser_save(&snapshot, original.clone(), revision);
            if matches!(saved, Err(crate::producer::SaveCause::RewritePages | crate::producer::SaveCause::RewriteDocument | crate::producer::SaveCause::RewriteOriginal)) {
                saved = browser_save(&snapshot, original, revision);
            }
            match saved {
                Ok(bytes) => {
                    assert_eq!(oracle::reference_page_count(&bytes).unwrap() as u64, edit["pages"].as_u64().unwrap(), "{route} {edit}");
                    assert_eq!(decode_pdf(&bytes).unwrap().pages.len() as u64, edit["pages"].as_u64().unwrap(), "{route} {edit}");
                    eprintln!("{route} {}: {} bytes", edit["name"], bytes.len());
                }
                Err(cause) => failures.push(format!("{route} {}: {}", edit["name"], cause.code())),
            }
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

/// 🗜️ A rewrite spells Flate bodies compressed, the independent reader decodes each to the opened bytes, and an unchanged append keeps the opened file byte for byte.
#[test]
fn a_save_compresses_new_streams_and_keeps_opened_bytes() {
    use semio_s_artifact_stdio_pdf_test_oracle::standards::v1_7::subsets::base as oracle;
    let opened = decode_pdf(REPORT).unwrap();
    let decoded: usize = opened.objects.iter().filter_map(|object| match &object.value { PdfObject::Stream { data, .. } => Some(data.len()), _ => None }).sum();
    let rewritten = browser_save(&opened, None, [203; 32]).unwrap();
    assert!(rewritten.len() < decoded / 2, "{} bytes for {decoded} decoded stream bytes", rewritten.len());
    let encoded: usize = oracle::reference_encoded_stream_bodies(&rewritten).unwrap().iter().map(|(_, body)| body.len()).sum();
    assert!(encoded < decoded / 2, "{encoded} encoded of {decoded}");
    let bodies = |snapshot: &PdfSnapshot| {
        let mut bodies: Vec<Vec<u8>> = snapshot.objects.iter().filter_map(|object| match &object.value { PdfObject::Stream { data, .. } => Some(data.to_vec_owner()), _ => None }).collect();
        bodies.sort();
        bodies
    };
    assert_eq!(bodies(&decode_pdf(&rewritten).unwrap()), bodies(&opened));
    let appended = browser_save(&opened, Some(base_of(REPORT, &opened)), [204; 32]).unwrap();
    assert!(appended.starts_with(REPORT));
}
