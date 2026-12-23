//! 🧪️ Pending raster laws over the real registry: offer, admission, decode, cancel, ready cache, refusals and authority close.

use super::super::*;
use semio_framework_job::OriginalJobFixtureCaller;
use semio_framework_value::{serde_json::{self, Value}, RetainedAllocationEffect, RetainedWorkPoll, RetirementPollExit, SharedUtf8};
use std::sync::{Mutex, MutexGuard, PoisonError};

const HOST: &str = "raster-law";
const GENERATION: u64 = 7;
const TURNS: usize = 65_536;

static SERIAL: Mutex<()> = Mutex::new(());

fn fixture() -> Value {
    serde_json::from_str(include_str!("🔣️.json")).unwrap()
}

fn rows<'a>(fixture: &'a Value, name: &str) -> &'a [Value] {
    fixture[name].as_array().unwrap()
}

fn text<'a>(row: &'a Value, name: &str) -> &'a str {
    row[name].as_str().unwrap()
}

fn number(row: &Value, name: &str) -> usize {
    usize::try_from(row[name].as_u64().unwrap()).unwrap()
}

fn turn<R>(caller: &mut OriginalJobFixtureCaller, run: impl FnOnce(&mut StepContext<'_>) -> Result<R, OriginalTurnFailure>) -> R {
    caller.refreshed_turn(RASTER_FIXTURE_GRANT, run).ok().expect("funded raster turn")
}

fn effect<R>(caller: &mut OriginalJobFixtureCaller, run: impl FnOnce(&mut RetainedAllocationEffect<'_>) -> R) -> R {
    turn(caller, |cx| {
        let grant = cx.retained_grant();
        let (value, performed) = cx.with_original_source_effect(grant, |_, effect| run(effect))?.expect("admitted original work");
        cx.consume_fuel(u64::try_from(performed).expect("bounded original work"));
        Ok(value)
    })
}

fn with_surface<R>(host: &str, run: impl FnOnce(&mut PendingRasterSurface) -> R) -> R {
    PENDING_RASTER_STATE.with(|cell| {
        let mut state = cell.borrow_mut();
        let surface = state.as_mut().and_then(|map| map.get_mut(host)).expect("admitted raster surface");
        run(surface)
    })
}

struct Image {
    host: &'static str,
    layer: &'static str,
    source: SharedUtf8,
    mime: RasterDecodeMime,
    generation: u64,
}

impl Image {
    fn new(layer: &'static str, row: &Value) -> Self {
        let mime = if row["mime"] == "jpeg" { RasterDecodeMime::Jpeg } else { RasterDecodeMime::Png };
        Self { host: HOST, layer, source: SharedUtf8::from(text(row, "uri")), mime, generation: GENERATION }
    }

    fn offer(&self, caller: &mut OriginalJobFixtureCaller) -> Result<Option<PendingRasterDecodeStatus>, ()> {
        effect(caller, |effect| {
            with_surface(self.host, |surface| {
                let mut status = None;
                match surface.offer_canvas_raster_poll(self.host, self.layer, &self.source, 0..self.source.len(), self.mime, self.generation, &mut status, effect) {
                    RetainedWorkPoll::Pending { .. } => Ok(None),
                    RetainedWorkPoll::Complete(turn) => turn.result.map(|_| status).map_err(|_| ()),
                }
            })
        })
    }

    fn ready(&self, caller: &mut OriginalJobFixtureCaller) -> Option<(String, (u32, u32))> {
        effect(caller, |effect| {
            with_surface(self.host, |surface| {
                let found = surface.ready_key(self.host, self.layer, &self.source, 0..self.source.len(), self.mime, self.generation, effect).expect("funded key lookup");
                found.map(|(key, dimensions, _)| (key.to_owned(), dimensions))
            })
        })
    }

    fn drive(&self, caller: &mut OriginalJobFixtureCaller, done: impl Fn(&PendingRasterSurface, Option<PendingRasterDecodeStatus>) -> bool) {
        let mut status = None;
        for _ in 0..TURNS {
            if with_surface(self.host, |surface| done(surface, status)) { return; }
            if has_pending_canvas_raster_decode() {
                turn(caller, advance_canvas_raster_decode);
                continue;
            }
            status = self.offer(caller).expect("admissible raster offer");
            assert_ne!(status, Some(PendingRasterDecodeStatus::Refused), "admissible raster was refused");
        }
        panic!("raster offer did not converge");
    }

    fn drive_ready(&self, caller: &mut OriginalJobFixtureCaller) {
        self.drive(caller, |surface, status| status == Some(PendingRasterDecodeStatus::Ready) && surface.decode.is_none());
    }
}

struct Registry {
    caller: OriginalJobFixtureCaller,
    _serial: MutexGuard<'static, ()>,
}

impl Registry {
    fn open() -> Self {
        let serial = SERIAL.lock().unwrap_or_else(PoisonError::into_inner);
        let mut registry = Self { caller: pending_raster_fixture_caller(), _serial: serial };
        registry.close_authority();
        registry
    }

    fn admit(&mut self, host: &str) {
        let born = (0..TURNS).any(|_| effect(&mut self.caller, |effect| advance_pending_raster_map(effect).expect("funded raster map").0));
        assert!(born, "raster map bootstrap did not publish");
        let published = (0..64).any(|_| effect(&mut self.caller, |effect| advance_owned_raster_admission(host, effect).expect("funded raster surface").0) == RasterSurfaceAdmission::Ready);
        assert!(published, "raster surface was not published");
    }

    fn close_authority(&mut self) {
        let mut close = begin_pending_raster_authority_close();
        for _ in 0..200_000 {
            if turn(&mut self.caller, |cx| close.close_step(cx)) {
                assert!(close.terminal_is_empty());
                return;
            }
        }
        panic!("raster authority did not close");
    }

    fn upload(&mut self) -> PreparedRasterProducer {
        let mut cursor = PendingRasterUploadCursor::default();
        for _ in 0..TURNS {
            match turn(&mut self.caller, |cx| cursor.step(cx)) {
                PendingRasterUploadStep::Pending => {}
                PendingRasterUploadStep::Upload(checked) => return checked.take().ok().expect("checked out producer"),
                PendingRasterUploadStep::Complete => panic!("nothing was published for upload"),
                PendingRasterUploadStep::Fault(fault) => panic!("upload cursor faulted: {fault}"),
            }
        }
        panic!("upload cursor did not reach a producer");
    }

    fn sweep(&mut self) {
        let mut cursor = PendingRasterUploadCursor::default();
        for _ in 0..TURNS {
            match turn(&mut self.caller, |cx| cursor.step(cx)) {
                PendingRasterUploadStep::Pending => {}
                PendingRasterUploadStep::Complete => return,
                PendingRasterUploadStep::Upload(_) => panic!("nothing was published for upload"),
                PendingRasterUploadStep::Fault(fault) => panic!("upload cursor faulted: {fault}"),
            }
        }
        panic!("upload cursor did not complete its pass");
    }

    fn finish(mut self) {
        self.close_authority();
        let Self { caller, _serial } = self;
        caller.retire(RASTER_FIXTURE_GRANT);
    }
}

fn retire_producer(mut producer: PreparedRasterProducer) {
    producer.begin_close();
    while !producer.terminal_is_empty() { producer.close_step(RASTER_FIXTURE_GRANT).unwrap(); }
}

fn publish_placeholder(surface: &mut PendingRasterSurface, key: String) {
    let (producer, _) = PreparedRasterProducer::try_admit(key, vec![0; 4], 1, 1).expect("ledger credit for one texel");
    surface.queue.push_back(producer).ok().expect("free FIFO slot");
}

fn refusal(row: &Value, key: String) -> PreparedRasterRejected {
    match number(row, "sourceBytes") {
        0 => PreparedRasterReservation::try_reserve(key).expect("ledger credit").reject("law refusal", Vec::new()),
        bytes => PreparedRasterReservation::try_reserve_source(key, bytes).expect_err("oversized source is refused"),
    }
}

#[test]
fn offered_rasters_publish_the_fixture_texels_under_a_ready_key() {
    let fixture = fixture();
    let mut registry = Registry::open();
    for row in rows(&fixture, "images") {
        registry.close_authority();
        registry.admit(HOST);
        let image = Image::new("cover", row);
        assert!(!has_pending_canvas_raster_decode());
        assert!(!turn(&mut registry.caller, advance_canvas_raster_decode), "an idle registry has no decode turn");
        image.drive(&mut registry.caller, |surface, _| surface.decode.as_ref().is_some_and(PendingRasterDecodeSlot::needs_worker_turn));
        assert_eq!(image.ready(&mut registry.caller), None);
        assert!(turn(&mut registry.caller, advance_canvas_raster_decode));
        image.drive_ready(&mut registry.caller);
        assert!(!has_pending_canvas_raster_decode());
        let (width, height) = (number(row, "width"), number(row, "height"));
        let (key, dimensions) = image.ready(&mut registry.caller).expect("ready key");
        assert_eq!(dimensions, (width as u32, height as u32), "{}", row["name"]);
        assert!(raster_key_matches_parts(&key, HOST, "cover"), "{key}");
        let producer = registry.upload();
        let texels: Vec<u8> = serde_json::from_value(row["texels"].clone()).unwrap();
        let pixels = producer.original_source();
        assert_eq!(pixels.len(), width * height * 4, "{}", row["name"]);
        assert!(pixels.chunks_exact(texels.len()).all(|chunk| chunk == texels.as_slice()), "{}", row["name"]);
        retire_producer(producer);
    }
    registry.finish();
}

#[test]
fn reoffering_the_same_key_reuses_the_ready_raster_and_another_layer_decodes_its_own() {
    let fixture = fixture();
    let mut registry = Registry::open();
    registry.admit(HOST);
    let first = Image::new("first", &rows(&fixture, "images")[0]);
    let mut second = Image::new("second", &rows(&fixture, "images")[0]);
    second.source = first.source.clone();
    first.drive_ready(&mut registry.caller);
    let held = first.ready(&mut registry.caller).expect("first key");
    for _ in 0..3 {
        assert_eq!(first.offer(&mut registry.caller), Ok(Some(PendingRasterDecodeStatus::Ready)));
        with_surface(HOST, |surface| {
            assert!(surface.offer.is_none() && surface.decode.is_none());
            assert_eq!(surface.queue.len(), 1);
        });
    }
    assert_eq!(first.ready(&mut registry.caller), Some(held.clone()));
    let mut foreign = pending_raster_fixture_caller();
    assert_eq!(first.offer(&mut foreign), Ok(Some(PendingRasterDecodeStatus::Pending)), "an unpresented upload belongs to its issuer");
    assert_eq!(first.ready(&mut foreign), None);
    foreign.retire(RASTER_FIXTURE_GRANT);
    second.drive_ready(&mut registry.caller);
    assert_ne!(second.ready(&mut registry.caller).expect("second key").0, held.0);
    assert_eq!(first.ready(&mut registry.caller), Some(held));
    assert_eq!(with_surface(HOST, |surface| surface.queue.len()), 2);
    registry.finish();
}

#[test]
fn an_upload_withdrawn_before_presentation_is_decoded_again_under_a_new_key() {
    let fixture = fixture();
    let mut registry = Registry::open();
    registry.admit(HOST);
    let image = Image::new("cover", &rows(&fixture, "images")[0]);
    image.drive_ready(&mut registry.caller);
    let (withdrawn, _) = image.ready(&mut registry.caller).expect("first key");
    let producer = registry.upload();
    retire_producer(producer);
    assert_eq!(image.ready(&mut registry.caller), None);
    assert_eq!(image.offer(&mut registry.caller), Ok(Some(PendingRasterDecodeStatus::Pending)));
    image.drive_ready(&mut registry.caller);
    let (renewed, _) = image.ready(&mut registry.caller).expect("renewed key");
    assert_ne!(renewed, withdrawn);
    registry.finish();
}

#[test]
fn a_published_raster_is_taken_into_the_ready_cache_exactly_once() {
    let fixture = fixture();
    let row = &rows(&fixture, "images")[0];
    let mut registry = Registry::open();
    registry.admit(HOST);
    let image = Image::new("cover", row);
    let take = |caller: &mut OriginalJobFixtureCaller| effect(caller, |effect| with_surface(HOST, |surface| {
        surface.take_ready(HOST, "cover", &image.source, 0..image.source.len(), image.mime, GENERATION, effect).expect("funded transfer").map(|(dimensions, _)| dimensions)
    }));
    image.drive(&mut registry.caller, |surface, _| surface.decode.is_some());
    effect(&mut registry.caller, |effect| with_surface(HOST, |surface| { surface.ready.birth_step(effect).expect("funded ready page"); }));
    assert_eq!(take(&mut registry.caller), None, "an undecoded raster cannot be taken");
    image.drive(&mut registry.caller, |surface, _| surface.decode.as_ref().is_some_and(PendingRasterDecodeSlot::is_enqueued));
    assert_eq!(take(&mut registry.caller), Some((number(row, "width") as u32, number(row, "height") as u32)));
    assert_eq!(take(&mut registry.caller), None);
    assert!(image.ready(&mut registry.caller).is_some());
    registry.finish();
}

#[test]
fn offers_outside_the_source_and_name_limits_are_refused_before_admission() {
    let fixture = fixture();
    let mut registry = Registry::open();
    registry.admit(HOST);
    let demand = |source: &SharedUtf8, range: std::ops::Range<usize>, layer: &str| with_surface(HOST, |surface| {
        surface.next_canvas_raster_demand(HOST, layer, source, &range, RasterDecodeMime::Png, GENERATION, usize::MAX).is_ok()
    });
    for row in rows(&fixture, "offers") {
        let source = SharedUtf8::from("x".repeat(number(row, "bytes")));
        let layer = "l".repeat(number(row, "layerBytes"));
        assert_eq!(demand(&source, number(row, "start")..number(row, "end"), &layer), row["accepted"].as_bool().unwrap(), "{}", row["name"]);
    }
    assert!(!demand(&SharedUtf8::default(), 0..1, "layer"), "a source without an owner is refused");
    with_surface(HOST, |surface| assert!(surface.admits_upload() && surface.offer.is_none()));
    registry.finish();
}

#[test]
fn upload_admission_requires_a_fifo_no_work_in_flight_and_refusal_room() {
    let fixture = fixture();
    let mut registry = Registry::open();
    assert!(!PendingRasterSurface::default().admits_upload(), "a surface without its funded FIFO admits nothing");
    registry.admit(HOST);
    assert!(with_surface(HOST, |surface| surface.admits_upload()));
    let image = Image::new("cover", &rows(&fixture, "images")[0]);
    image.drive(&mut registry.caller, |surface, _| surface.offer.is_some());
    assert!(!with_surface(HOST, |surface| surface.admits_upload()));

    registry.close_authority();
    registry.admit(HOST);
    with_surface(HOST, |surface| {
        for index in 0..RASTER_UPLOADS_PER_SURFACE_CAPACITY { publish_placeholder(surface, format!("held-{index}")); }
        assert!(!surface.admits_upload());
    });
    assert_eq!(turn(&mut registry.caller, take_prepaint_raster_upload_pressure), Some(false));
    assert_eq!(image.offer(&mut registry.caller), Ok(Some(PendingRasterDecodeStatus::Pending)));
    with_surface(HOST, |surface| assert!(surface.offer.is_none() && surface.decode.is_none()));
    assert_eq!(turn(&mut registry.caller, take_prepaint_raster_upload_pressure), Some(true));
    assert_eq!(turn(&mut registry.caller, take_prepaint_raster_upload_pressure), Some(false));
    registry.finish();
}

#[test]
fn parked_refusals_answer_typed_outcomes_fill_admission_and_retire() {
    let fixture = fixture();
    let cases = rows(&fixture, "refusals");
    let mut registry = Registry::open();
    registry.admit(HOST);
    for (index, row) in cases.iter().enumerate() {
        let rejected = refusal(row, format!("parked-{index}"));
        let expected = match text(row, "outcome") {
            "busy" => RasterUploadRefusal::Busy,
            "invalid" => RasterUploadRefusal::Invalid(rejected.fault()),
            other => panic!("unknown outcome {other}"),
        };
        assert_eq!(with_surface(HOST, |surface| surface.park_refusal(rejected)), expected, "{}", row["name"]);
    }
    with_surface(HOST, |surface| {
        for index in cases.len()..RASTER_REFUSALS_PER_SURFACE {
            assert!(surface.admits_upload());
            surface.park_refusal(refusal(&cases[0], format!("filler-{index}")));
        }
        assert!(!surface.admits_upload(), "a full refusal ring blocks admission");
        assert!(surface.rejected.is_none());
        surface.park_refusal(refusal(&cases[0], "overflow".to_owned()));
        assert!(surface.rejected.is_some(), "the refusal past the ring keeps its owner");
    });
    let mut steps = 0;
    while turn(&mut registry.caller, |cx| with_surface(HOST, |surface| surface.retire_refusal_step(cx))) {
        steps += 1;
        assert!(steps < TURNS);
    }
    with_surface(HOST, |surface| {
        assert!(surface.refused.iter().all(Option::is_none));
        assert!(!surface.admits_upload(), "the overflow owner still awaits the upload cursor");
    });
    let mut cursor = PendingRasterUploadCursor::default();
    let fault = (0..TURNS).find_map(|_| match turn(&mut registry.caller, |cx| cursor.step(cx)) {
        PendingRasterUploadStep::Fault(fault) => Some(fault),
        PendingRasterUploadStep::Pending => None,
        _ => panic!("the overflow refusal reports its fault"),
    });
    assert_eq!(fault, Some("law refusal"));
    assert!(with_surface(HOST, |surface| surface.admits_upload()));
    registry.finish();
}

#[test]
fn an_undecodable_source_is_refused_retired_and_never_blocks_the_next_image() {
    let fixture = fixture();
    let mut registry = Registry::open();
    for row in rows(&fixture, "undecodable") {
        registry.close_authority();
        registry.admit(HOST);
        let broken = Image::new("broken", row);
        let refused = (0..TURNS).any(|_| {
            if has_pending_canvas_raster_decode() {
                turn(&mut registry.caller, advance_canvas_raster_decode);
                return false;
            }
            broken.offer(&mut registry.caller).expect("typed refusal") == Some(PendingRasterDecodeStatus::Refused)
        });
        assert!(refused, "{}", row["name"]);
        assert_eq!(broken.ready(&mut registry.caller), None);
        registry.sweep();
        with_surface(HOST, |surface| assert!(surface.admits_upload() && surface.queue.len() == 0, "{}", row["name"]));
        let valid = Image::new("valid", &rows(&fixture, "images")[0]);
        valid.drive_ready(&mut registry.caller);
    }
    registry.finish();
}

#[test]
fn cancelling_a_decode_at_any_stage_frees_admission() {
    let fixture = fixture();
    let mut registry = Registry::open();
    for row in rows(&fixture, "cancellations") {
        registry.close_authority();
        registry.admit(HOST);
        let image = Image::new("cover", &rows(&fixture, "images")[0]);
        match text(row, "stage") {
            "idle" => {}
            "offer" => image.drive(&mut registry.caller, |surface, _| surface.offer.is_some()),
            "decode" => image.drive(&mut registry.caller, |surface, _| surface.decode.is_some()),
            "decoding" => {
                image.drive(&mut registry.caller, |surface, _| surface.decode.as_ref().is_some_and(PendingRasterDecodeSlot::needs_worker_turn));
                for _ in 0..3 { turn(&mut registry.caller, advance_canvas_raster_decode); }
            }
            "queued" => image.drive(&mut registry.caller, |surface, _| surface.decode.as_ref().is_some_and(PendingRasterDecodeSlot::is_enqueued)),
            other => panic!("unknown stage {other}"),
        }
        let cancelled = (0..TURNS).any(|_| {
            let step = turn(&mut registry.caller, |cx| with_surface(HOST, |surface| surface.cancel_decode(cx)));
            matches!(step, InteractiveJobCloseStep::Complete { .. }) && with_surface(HOST, |surface| surface.offer.is_none() && surface.decode.is_none())
        });
        assert!(cancelled, "{}", row["stage"]);
        assert!(!has_pending_canvas_raster_decode());
        with_surface(HOST, |surface| {
            assert!(surface.admits_upload(), "{}", row["stage"]);
            assert_eq!(surface.queue.len(), number(row, "published"), "{}", row["stage"]);
        });
        image.drive_ready(&mut registry.caller);
    }
    registry.finish();
}

#[test]
fn stale_ready_rows_retire_by_generation_and_source_allocation() {
    let fixture = fixture();
    let mut registry = Registry::open();
    for row in rows(&fixture, "retirements") {
        registry.close_authority();
        registry.admit(HOST);
        let image = Image::new("cover", &rows(&fixture, "images")[0]);
        image.drive_ready(&mut registry.caller);
        let generation = row["generation"].as_u64().unwrap();
        let source = match text(row, "source") {
            "same" => Some(image.source.clone()),
            "replaced" => Some(SharedUtf8::from(image.source.as_str())),
            "none" => None,
            other => panic!("unknown source {other}"),
        };
        let retired = row["retired"].as_bool().unwrap();
        let (quote, _) = with_surface(HOST, |surface| surface.next_stale_ready_demand(generation, source.as_ref(), usize::MAX)).unwrap();
        assert_eq!(quote.copy_bytes > 0, retired, "{}", row["name"]);
        let settled = (0..TURNS).any(|_| effect(&mut registry.caller, |effect| with_surface(HOST, |surface| {
            match surface.retire_stale_ready(generation, source.as_ref(), effect) {
                Ok((active, _)) => !active,
                Err(RetirementPollExit::Pending(_)) => false,
                Err(RetirementPollExit::Failed(_)) => panic!("stale raster retirement failed"),
            }
        })));
        assert!(settled, "{}", row["name"]);
        with_surface(HOST, |surface| {
            assert_eq!(surface.ready.iter().all(Option::is_none), retired, "{}", row["name"]);
            assert!(surface.retiring_ready.is_none());
        });
        assert_eq!(image.ready(&mut registry.caller).is_none(), retired, "{}", row["name"]);
    }
    registry.finish();
}

#[test]
fn authority_close_retires_every_owner_refuses_admission_and_then_reopens() {
    let fixture = fixture();
    let row = &rows(&fixture, "images")[0];
    let mut registry = Registry::open();
    let hosts = ["cached", "offering", "decoding", "refused"];
    for host in hosts { registry.admit(host); }
    for (host, stage) in [("cached", 0), ("offering", 1), ("decoding", 2)] {
        let mut image = Image::new("cover", row);
        image.host = host;
        match stage {
            0 => image.drive_ready(&mut registry.caller),
            1 => image.drive(&mut registry.caller, |surface, _| surface.offer.is_some()),
            _ => image.drive(&mut registry.caller, |surface, _| surface.decode.as_ref().is_some_and(PendingRasterDecodeSlot::needs_worker_turn)),
        }
    }
    with_surface("refused", |surface| {
        surface.park_refusal(refusal(&rows(&fixture, "refusals")[0], "parked".to_owned()));
        publish_placeholder(surface, "unsent".to_owned());
    });
    let mut close = begin_pending_raster_authority_close();
    assert!(!close.terminal_is_empty());
    assert!(!has_pending_canvas_raster_decode(), "a closing registry offers no worker turns");
    assert!(effect(&mut registry.caller, |effect| advance_pending_raster_map(effect).is_err()));
    assert!(effect(&mut registry.caller, |effect| advance_owned_raster_admission("late", effect).is_err()));
    let mut turns = 1usize;
    while !turn(&mut registry.caller, |cx| close.close_step(cx)) {
        turns += 1;
        assert!(turns < 200_000);
    }
    assert!(turns > hosts.len(), "close advances one retained owner per turn");
    assert!(close.terminal_is_empty());
    assert!(PENDING_RASTER_STATE.with(|cell| cell.borrow().is_none()));
    assert!(turn(&mut registry.caller, |cx| close.close_step(cx)), "a completed close stays complete");
    registry.admit("late");
    registry.finish();
}
