//! 🧪️ Exercises the complete staged PNG codec with native byte ownership.
use semio_framework_pixels_codecs::{
    PagedRaster, retirement::PagedRasterLease, png_encoding::{PagedPngUriWork, PagedRasterUriWork},
};
use semio_framework_value::{
    OriginalRetirementPoll, PagedList, RetainedAllocationEffect, RetainedCloneGrant, RetainedCloneStep,
    RetainedWorkOutcome, RetainedWorkPoll, ValueError, paged::PagedBytes,
    retirement::controlled::ControlledRetirement,
};
use semio_framework_value_clone_source_testing::drive::drive;
use semio_framework_value_testing_allocator::observe_retirement_allocations;

const LIMIT: usize = 1 << 20;
const BODY: usize = 4096;

fn grant(items: usize) -> RetainedCloneGrant {
    RetainedCloneGrant {
        maximum_items: items, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 20,
        maximum_release_bytes: 1 << 20, maximum_depth: 64,
    }
}

fn advance_poll(effect: &mut RetainedAllocationEffect<'_>,
                next: impl FnOnce(&mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError>)
    -> OriginalRetirementPoll
{
    let before = effect.performed_work();
    let result = next(effect).map_err(Into::into);
    RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: effect.performed_work() - before })
}

fn retire<T: semio_framework_value::retirement::RetireOwned>(value: T) {
    let mut close = ControlledRetirement::retain(value);
    for _ in 0..50_000 {
        if close.terminal_is_empty() { return; }
        drive(grant(32), 2048, |effect| close.step(BODY, effect)).result.unwrap();
    }
    panic!("retirement did not terminate");
}

fn close_uri(worker: &mut PagedPngUriWork) {
    worker.cancel();
    for _ in 0..50_000 {
        if worker.terminal_is_empty() { return; }
        drive(grant(32), 2048, |effect| worker.close_step(BODY, effect)).result.unwrap();
    }
    panic!("URI close did not terminate");
}

fn close_bridge(worker: &mut PagedRasterUriWork<PagedRasterLease>) {
    worker.cancel();
    for _ in 0..50_000 {
        if worker.terminal_is_empty() { return; }
        drive(grant(32), 2048, |effect| worker.close_step(BODY, effect)).result.unwrap();
    }
    panic!("raster bridge close did not terminate");
}

fn deterministic_bytes(length: usize) -> Vec<u8> {
    let mut state = 0x5123_74cbu32;
    (0..length).map(|_| {
        state = state.wrapping_mul(1664525).wrapping_add(1013904223);
        (state >> 24) as u8
    }).collect()
}

fn raster(width: u32, height: u32, pixels: &[u8]) -> PagedRasterLease {
    let samples=PagedList::try_from_iter(pixels.chunks_exact(4).map(|rgba| <[u8;4]>::try_from(rgba).unwrap())).unwrap();
    PagedRasterLease(std::sync::Arc::new(PagedRaster { width, height, samples }))
}

#[test]
fn actual_paged_bytes_complete_and_retire_at_both_widths() {
    let (probe, heap) = observe_retirement_allocations(|| vec![177u8; 64]);
    assert!(heap.0 >= probe.len());
    drop(probe);

    let input = deterministic_bytes(8193);
    let expected = include_str!("NATIVE_PNG_URI_ORACLE").as_bytes();
    let mut previous_work = None;
    for (items, units) in [(1, 1), (1024, 1024)] {
        let grant = grant(items);
        let mut uri = PagedPngUriWork::new(PagedBytes::try_from_slice(&input).unwrap(), LIMIT).ok().unwrap();
        let mut turns = 0;
        let mut total_work = 0;
        while !uri.output_ready() && turns < 100_000 {
            let turn = drive(grant, units, |effect| advance_poll(effect, |effect| uri.advance(BODY, effect)));
            assert!(turn.work > 0 && turn.work <= u128::from(units));
            assert!(turn.result.unwrap().progress().fits(grant));
            total_work += turn.work;
            turns += 1;
        }
        let output = uri.take_output(grant).result.unwrap().unwrap().0;
        assert!(output.bytes().iter().eq(expected.iter().copied()));
        assert!(!uri.output_ready());
        close_uri(&mut uri);
        retire(output);
        if let Some(previous) = previous_work { assert_eq!(total_work, previous); }
        previous_work = Some(total_work);
        eprintln!("URI {items} items, {units} Work per turn: {turns} turns, {total_work} Work");
    }
    for cut in [0, 1, 25, 100, 1000, 5000, 12000] {
        let mut uri = PagedPngUriWork::new(PagedBytes::try_from_slice(&input).unwrap(), LIMIT).ok().unwrap();
        for _ in 0..cut {
            let turn = drive(grant(1), 1, |effect| advance_poll(effect, |effect| uri.advance(BODY, effect)));
            turn.result.unwrap();
        }
        close_uri(&mut uri);
    }
}

#[test]
fn actual_raster_bridge_decodes_and_retires_at_both_widths() {
    let (width, height) = (79, 43);
    let pixels = deterministic_bytes(width as usize * height as usize * 4);
    let mut previous = None;
    for (items, units) in [(1, 1), (1024, 1024)] {
        let source = raster(width, height, &pixels);
        let observer = source.0.clone();
        let pointer = std::ptr::from_ref(observer.samples.get(0).unwrap());
        let mut bridge = PagedRasterUriWork::new(source, LIMIT, LIMIT).ok().unwrap();
        let mut turns = 0;
        let mut total_work = 0;
        let grant = grant(items);
        while !bridge.output_ready() && turns < 100_000 {
            let turn = drive(grant, units, |effect| advance_poll(effect, |effect| bridge.advance(BODY, effect)));
            assert!(turn.work > 0 && turn.work <= u128::from(units), "bridge stopped at {turns} turns");
            assert!(turn.result.unwrap().progress().fits(grant));
            total_work += turn.work;
            turns += 1;
        }
        let output = bridge.take_output(grant).result.unwrap().unwrap().0;
        let text = String::from_utf8(output.bytes().iter().collect()).unwrap();
        let payload = text.strip_prefix("data:image/png;base64,").unwrap();
        let png_bytes = semio_framework_value::base64_standard_decode(payload).unwrap();
        assert!(png_bytes.len() > BODY);
        let mut reader = png::Decoder::new(std::io::Cursor::new(&png_bytes)).read_info().unwrap();
        let mut decoded = vec![0; reader.output_buffer_size()];
        let frame = reader.next_frame(&mut decoded).unwrap();
        assert_eq!((frame.width, frame.height), (width, height));
        assert_eq!(&decoded[..frame.buffer_size()], &pixels);
        if let Some((bytes, work)) = previous.as_ref() {
            assert_eq!(bytes, &png_bytes);
            assert_eq!(*work, total_work);
        }
        previous = Some((png_bytes.clone(), total_work));
        if let Some(path) = std::env::var_os("DRAW_PNG_CODEC_WITNESS") {
            std::fs::write(path, &png_bytes).unwrap();
        }
        close_bridge(&mut bridge);
        retire(output);
        assert_eq!(std::sync::Arc::strong_count(&observer), 1);
        assert_eq!(std::ptr::from_ref(observer.samples.get(0).unwrap()), pointer);
        retire(PagedRasterLease(observer));
        eprintln!("raster bridge {units} Work/turn: {turns} turns, {total_work} Work, {} PNG bytes", png_bytes.len());
    }
}

#[test]
fn production_cancellation_releases_both_cursors_and_shared_raster() {
    let (width, height) = (79, 43);
    let pixels = deterministic_bytes(width as usize * height as usize * 4);
    for cut in [0, 1, 5, 65, 700, 5000, 14000, 32000] {
        let source = raster(width, height, &pixels);
        let observer = source.0.clone();
        let pointer = std::ptr::from_ref(observer.samples.get(0).unwrap());
        let mut bridge = PagedRasterUriWork::new(source, LIMIT, LIMIT).ok().unwrap();
        for _ in 0..cut {
            let turn = drive(grant(1), 1, |effect| advance_poll(effect, |effect| bridge.advance(BODY, effect)));
            assert_eq!(turn.work, 1);
            turn.result.unwrap();
        }
        close_bridge(&mut bridge);
        assert_eq!(std::sync::Arc::strong_count(&observer), 1);
        assert_eq!(std::ptr::from_ref(observer.samples.get(0).unwrap()), pointer);
        assert!(observer.samples.iter().flatten().copied().eq(pixels.iter().copied()));
        retire(PagedRasterLease(observer));
    }
}

#[test]
fn raster_uri_worker_requires_its_complete_construction_quote() {
    let source = raster(2, 1, &deterministic_bytes(8));
    let observer = source.0.clone();
    let mut bridge = PagedRasterUriWork::new(source, LIMIT, LIMIT).ok().unwrap();
    let bytes = std::mem::size_of::<Option<PagedBytes<{ usize::MAX }>>>();
    let quote = bytes + std::mem::size_of::<Option<PagedPngUriWork>>();
    let mut reached = false;
    for _ in 0..400 {
        if bridge.demands(BODY).unwrap().copy_bytes == quote {
            reached = true;
            break;
        }
        let turn = drive(grant(32), 1024, |effect| advance_poll(effect, |effect| bridge.advance(BODY, effect)));
        assert!(turn.work > 0);
        turn.result.unwrap();
    }
    assert!(reached);
    let request = bridge.demands(BODY).unwrap();
    let denied = RetainedCloneGrant { maximum_copy_bytes: quote-1, ..grant(1) };
    let turn = drive(denied, 1, |effect| advance_poll(effect, |effect| bridge.advance(BODY, effect)));
    assert_eq!(turn.work, 0);
    assert_eq!(turn.result.unwrap().progress(), Default::default());
    assert_eq!(bridge.demands(BODY).unwrap(), request);
    assert!(!bridge.output_ready());
    let exact = RetainedCloneGrant { maximum_copy_bytes: quote, ..grant(1) };
    let turn = drive(exact, 1, |effect| advance_poll(effect, |effect| bridge.advance(BODY, effect)));
    assert_eq!(turn.work, 1);
    assert_eq!(turn.result.unwrap().progress().copied_bytes, quote);
    assert_ne!(bridge.demands(BODY).unwrap(), request);
    close_bridge(&mut bridge);
    assert_eq!(std::sync::Arc::strong_count(&observer), 1);
    retire(PagedRasterLease(observer));
    eprintln!("URI construction denied below {quote} copy bytes and advanced at the exact quote");
}

#[test]
fn refused_uri_retires_the_original_pending_png() {
    let source = raster(2, 1, &deterministic_bytes(8));
    let observer = source.0.clone();
    let mut bridge = PagedRasterUriWork::new(source, LIMIT, 0).ok().unwrap();
    let mut refused = None;
    for _ in 0..400 {
        let turn = drive(grant(32), 1024, |effect| advance_poll(effect, |effect| bridge.advance(BODY, effect)));
        assert!(turn.work > 0);
        if let Err(error) = turn.result {
            assert!(error.to_string().contains("png.paged-uri-output-limit"));
            refused = Some(error);
            break;
        }
    }
    retire(refused.expect("invalid URI extent did not refuse"));
    close_bridge(&mut bridge);
    assert_eq!(std::sync::Arc::strong_count(&observer), 1);
    retire(PagedRasterLease(observer));
}
