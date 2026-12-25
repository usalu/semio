//! 🧪️ Laws of the pending raster surface: a full upload queue, stale ready retirement and the authority close.

use super::*;
use semio_framework_job::OriginalJobFixtureCaller;
use semio_framework_value::{serde_json::{self, Value}, SharedUtf8};

#[path = "📚️registry/🦀️.rs"]
mod registry;

fn law(text: &str) -> Value {
    serde_json::from_str(text).expect("law fixture")
}

fn close_producer(mut producer: PreparedRasterProducer) {
    producer.begin_close();
    while !producer.terminal_is_empty() {
        producer.close_step(RASTER_FIXTURE_GRANT).expect("funded producer close");
    }
}

fn surface_with_uploads(uploads: usize) -> (PendingRasterSurface, Vec<semio_ui_prepared::PreparedRasterGeneration>) {
    let mut surface = PendingRasterSurface::default();
    surface.queue.slots = Some(Box::new(std::array::from_fn(|_| None)));
    let generations = (0..uploads)
        .map(|index| {
            let (producer, _) = PreparedRasterProducer::try_admit(format!("queued-{index}"), vec![index as u8; 4], 1, 1).expect("queued producer admission");
            let generation = producer.source_generation();
            assert!(surface.queue.push_back(producer).is_ok());
            generation
        })
        .collect();
    (surface, generations)
}

fn offer(caller: &mut OriginalJobFixtureCaller, surface: &mut PendingRasterSurface, upload: &Value, layer: &str, source: &SharedUtf8) -> PendingRasterDecodeStatus {
    let range = upload["prefix"].as_str().unwrap().len()..source.as_str().len();
    let (host, generation) = (upload["host"].as_str().unwrap(), upload["generation"].as_u64().unwrap());
    caller
        .with_source_effect(RASTER_FIXTURE_GRANT, |effect| surface.offer_canvas_raster(host, layer, source, range, RasterDecodeMime::Png, generation, effect))
        .ok()
        .expect("funded source effect")
        .ok()
        .expect("raster offer")
        .0
}

fn decode_until_ready(caller: &mut OriginalJobFixtureCaller, surface: &mut PendingRasterSurface, upload: &Value, layer: &str, source: &SharedUtf8) {
    for _ in 0..10_000 {
        if let Some(decode) = surface.decode.as_mut().filter(|decode| decode.needs_worker_turn()) {
            caller.with_effect(RASTER_FIXTURE_GRANT, |effect| decode.advance_worker(effect)).ok().expect("funded worker effect").ok().expect("raster worker turn");
        } else {
            match offer(caller, surface, upload, layer, source) {
                PendingRasterDecodeStatus::Ready => return,
                PendingRasterDecodeStatus::Pending => {}
                PendingRasterDecodeStatus::Refused => panic!("the fixture image was refused"),
            }
        }
    }
    panic!("the fixture image never became ready");
}

fn retire(mut caller: OriginalJobFixtureCaller, surface: PendingRasterSurface) {
    let mut retirement = PendingRasterSurfaceRetirement::new(AdmittedSurfaceCloseOwner { id: "law".to_string(), value: surface });
    let mut turns = 0;
    while !caller.refreshed_turn(RASTER_FIXTURE_GRANT, |cx| retirement.close_step(cx)).expect("surface retirement turn") {
        turns += 1;
        assert!(turns < 200_000);
    }
    assert!(retirement.terminal_is_empty());
    caller.retire(RASTER_FIXTURE_GRANT);
}

#[test]
fn a_full_upload_queue_refuses_admission_and_keeps_every_entry() {
    let upload = law(include_str!("upload.json"));
    assert_eq!(upload["uploadsPerSurface"].as_u64().unwrap() as usize, RASTER_UPLOADS_PER_SURFACE_CAPACITY);
    let source = SharedUtf8::from(upload["dataUrl"].as_str().unwrap());
    let layer = upload["refused"].as_str().unwrap();
    let mut caller = pending_raster_fixture_caller();
    let (mut surface, generations) = surface_with_uploads(RASTER_UPLOADS_PER_SURFACE_CAPACITY);
    assert!(!surface.admits_upload());
    assert!(offer(&mut caller, &mut surface, &upload, layer, &source) == PendingRasterDecodeStatus::Pending);
    assert!(surface.offer.is_none() && surface.decode.is_none());
    assert_eq!(surface.queue.len(), RASTER_UPLOADS_PER_SURFACE_CAPACITY);
    let mut drained = Vec::new();
    let token = surface.queue.checkout_front().expect("front upload");
    let producer = surface.queue.take_checked_out(token).expect("front producer");
    drained.push(producer.source_generation());
    close_producer(producer);
    decode_until_ready(&mut caller, &mut surface, &upload, layer, &source);
    while let Some(producer) = surface.queue.pop_front_for_close() {
        drained.push(producer.source_generation());
        close_producer(producer);
    }
    assert_eq!(drained.len(), RASTER_UPLOADS_PER_SURFACE_CAPACITY + 1);
    assert_eq!(drained[..RASTER_UPLOADS_PER_SURFACE_CAPACITY], generations[..]);
    retire(caller, surface);
}

#[test]
fn stale_retirement_drops_only_older_generations_and_other_sources() {
    let upload = law(include_str!("upload.json"));
    let retirement = law(include_str!("retirement.json"));
    let layers = retirement["layers"].as_array().unwrap();
    let dimensions = (upload["dimensions"][0].as_u64().unwrap() as u32, upload["dimensions"][1].as_u64().unwrap() as u32);
    for case in retirement["cases"].as_array().unwrap() {
        let source = SharedUtf8::from(upload["dataUrl"].as_str().unwrap());
        let other = SharedUtf8::from(upload["dataUrl"].as_str().unwrap());
        let mut caller = pending_raster_fixture_caller();
        let (mut surface, _) = surface_with_uploads(0);
        for layer in layers {
            decode_until_ready(&mut caller, &mut surface, &upload, layer.as_str().unwrap(), &source);
        }
        assert!(surface.ready.iter().flatten().all(|entry| entry.dimensions == dimensions));
        assert_eq!(surface.ready.iter().flatten().count(), layers.len());
        let generation = case["generation"].as_u64().unwrap();
        let current = match case["source"].as_str().unwrap() {
            "same" => Some(&source),
            "other" => Some(&other),
            _ => None,
        };
        let mut turns = 0;
        while caller
            .with_source_effect(RASTER_FIXTURE_GRANT, |effect| surface.retire_stale_ready(generation, current, effect))
            .ok()
            .expect("funded source effect")
            .ok()
            .expect("stale retirement turn")
            .0
        {
            turns += 1;
            assert!(turns < 10_000);
        }
        assert_eq!(surface.ready.iter().flatten().count() as u64, case["kept"].as_u64().unwrap(), "{}", case["name"]);
        assert_eq!(surface.queue.len(), layers.len(), "{}", case["name"]);
        retire(caller, surface);
    }
}

#[test]
fn authority_close_ends_terminal_and_empty_for_every_surface_count() {
    let close_law = law(include_str!("authority-close.json"));
    let uploads = close_law["uploadsPerSurface"].as_u64().unwrap() as usize;
    for count in close_law["surfaceCounts"].as_array().unwrap() {
        let count = count.as_u64().unwrap() as usize;
        PENDING_RASTER_STATE.with(|cell| {
            let mut state = cell.borrow_mut();
            let map = state.get_or_insert_with(AdmittedSurfaceMap::default);
            for index in 0..count {
                assert!(map.get_or_insert_with(format!("surface-{index}"), || Box::new(surface_with_uploads(uploads).0)).is_some());
            }
        });
        let mut caller = pending_raster_fixture_caller();
        let mut close = begin_pending_raster_authority_close();
        let mut turns = 0;
        while !caller.refreshed_turn(RASTER_FIXTURE_GRANT, |cx| close.close_step(cx)).expect("authority close turn") {
            turns += 1;
            assert!(turns < 200_000);
        }
        assert!(turns >= count, "{count} surfaces");
        assert!(close.terminal_is_empty(), "{count} surfaces");
        assert!(PENDING_RASTER_STATE.with(|cell| cell.borrow().is_none()), "{count} surfaces");
        caller.retire(RASTER_FIXTURE_GRANT);
    }
}
