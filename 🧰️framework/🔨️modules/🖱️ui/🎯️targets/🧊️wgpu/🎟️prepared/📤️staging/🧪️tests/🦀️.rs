use super::*;

/// 🧫️ Drives one original staging turn under the independently authored fixed test authority.
fn close_original_staging(close: impl FnOnce(RetainedCloneGrant) -> Result<CloseStep, ValueError>) -> bool {
    let law: serde_json::Value = serde_json::from_str(include_str!("../../../../../🧪️tests/🧫️fixtures/🧷️prepared-staging/🎟️close-grant.json")).unwrap();
    let n = |key: &str| law["grant"][key].as_u64().unwrap() as usize;
    let grant = RetainedCloneGrant { maximum_items: n("maximumItems"), maximum_copy_bytes: n("maximumCopyBytes"), maximum_capacity_bytes: n("maximumCapacityBytes"), maximum_release_bytes: n("maximumReleaseBytes"), maximum_depth: n("maximumDepth") };
    let (result, heap) = semio_framework_trace::observe_heap_allocations_on_this_thread(|| close(grant));
    let (complete, progress) = match result.unwrap() { CloseStep::Complete { progress } => (true, progress), CloseStep::Pending { progress } => (false, progress), CloseStep::Blocked => (false, Default::default()) };
    assert!(!heap.overflowed);
    assert!(progress.fits(grant));
    assert_eq!((heap.requested_bytes, heap.released_bytes), (progress.retained_capacity_bytes, progress.released_bytes));
    complete
}

pub(super) fn atlas_fixture_authority() -> PreparedAtlasAuthority {
    let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 65536, maximum_capacity_bytes: 65536, maximum_release_bytes: 16777216, maximum_depth: 64 };
    PreparedAtlasAuthority { normal: grant, retirement: grant }
}

pub(super) fn atlas_fixture_owner(width: u32, height: u32, channels: u8, bytes: usize) -> Result<PreparedAtlasPages, ValueError> {
    let authority = atlas_fixture_authority();
    let (mut owner, progress) = PreparedAtlasPages::try_new(width, height, channels, bytes, authority)?;
    assert!(progress.fits(authority.normal));
    let progress = owner.admit_original_slots(authority.normal)?;
    assert!(progress.fits(authority.normal));
    Ok(owner)
}

pub(super) fn atlas_fixture_page(owner: &mut PreparedAtlasPages, source: &[u8], row: u32) -> Result<bool, ValueError> {
    let grant = atlas_fixture_authority().normal;
    let (complete, progress) = owner.push_page(source, row, grant)?;
    assert!(progress.fits(grant));
    Ok(complete)
}

fn close_abandoned_atlas_step() -> bool {
    use semio_framework_job::InteractiveJobCloseStep as Close;
    let grant = atlas_fixture_authority().retirement;
    match PreparedAtlasPages::close_abandoned_step(grant).unwrap() {
        Close::Complete { progress } => { assert!(progress.fits(grant)); true },
        Close::Pending { progress } => { assert!(progress.fits(grant)); false },
        Close::Blocked => false,
    }
}


static PREPARED_PROCESS_TEST_LOCK: Mutex<()> = Mutex::new(());
pub(super) fn prepared_process_guard() -> std::sync::MutexGuard<'static, ()> {
    let guard = PREPARED_PROCESS_TEST_LOCK.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    drain_abandoned_atlases();
    guard
}

fn retire_raster_upload(mut upload: PreparedRenderUpload) {
    let PreparedRenderUpload::RasterPages { key, pixels } = &mut upload else { panic!("paged raster upload") };
    while !pixels.retire_with_key_step(key) {}
    assert!(pixels.terminal_is_empty());
}

#[test]
fn exact_raster_upload_attempt_follows_the_producer_into_its_packet() {
    let _guard = prepared_process_guard();
    let cases: serde_json::Value = serde_json::from_str(include_str!("🔣️raster-upload-handoff.json")).unwrap();
    for row in cases.as_array().unwrap() {
        let (receipt, attempt) = RasterUploadReceipt::new(|| {});
        let (mut producer, _) = PreparedRasterProducer::try_admit("handoff".into(), vec![7; 4], 1, 1).unwrap();
        producer.pages.as_mut().unwrap().upload_attempt = Some(attempt);
        assert_eq!(receipt.disposition(), RasterUploadDisposition::Pending);
        let end = row["end"].as_str().unwrap();
        if end == "producer-close" {
            producer.begin_close();
            assert!((0..64).any(|_| close_original_staging(|grant| producer.close_step(grant))));
        } else {
            assert!(producer.bind_frame_generation(19));
            let upload = (0..8).find_map(|_| match producer.step(19) {
                PreparedRasterProducerStep::Complete(upload) => Some(upload),
                PreparedRasterProducerStep::Pending => None,
                PreparedRasterProducerStep::Fault(fault) => panic!("raster producer failed: {fault}"),
            }).expect("bounded prepared-page handoff");
            let PreparedRenderUpload::RasterPages { mut key, mut pixels } = upload else { panic!("expected raster pages") };
            assert_eq!(receipt.disposition(), RasterUploadDisposition::Pending);
            if end == "packet-commit" {
                pixels.upload_attempt().unwrap().commit();
            }
            assert!((0..64).any(|_| close_original_staging(|grant| pixels.close_with_key_granted(&mut key, grant))));
        }
        let expected = match row["disposition"].as_str().unwrap() {
            "retry" => RasterUploadDisposition::Retry,
            "presented" => RasterUploadDisposition::Presented,
            disposition => panic!("unknown upload disposition {disposition}"),
        };
        assert_eq!(receipt.disposition(), expected);
    }
}

#[test]
fn paged_raster_producer_advances_one_page_and_moves_page_identity() {
    let _guard = prepared_process_guard();
    let source = vec![7; PREPARED_RASTER_PAGE_BYTES * 2];
    let source_pointer = source.as_ptr();
    let (mut producer, published_key) = PreparedRasterProducer::try_admit("two-pages".into(), source, 4_096, 2).expect("exact two-page admission");
    assert_eq!(published_key, "two-pages");
    assert!(producer.bind_frame_generation(9));
    assert!(matches!(producer.step(9), PreparedRasterProducerStep::Pending));
    assert_eq!(producer.pages.as_ref().expect("retained pages").slots.len(), 1);
    assert!(matches!(producer.step(9), PreparedRasterProducerStep::Pending));
    assert_eq!(producer.pages.as_ref().expect("retained pages").slots.len(), 2);
    assert!(matches!(producer.step(9), PreparedRasterProducerStep::Pending), "source backing retires on its own grant");
    let first = producer.pages.as_ref().and_then(|pages| pages.page_pointer(0)).expect("first page identity");
    let upload = match producer.step(9) {
        PreparedRasterProducerStep::Complete(upload) => upload,
        _ => panic!("completed page handoff"),
    };
    assert_eq!(first, source_pointer, "page view borrows the exact decoder backing");
    assert!(matches!(&upload, PreparedRenderUpload::RasterPages { pixels, .. } if pixels.page_pointer(0) == Some(first) && pixels.frame_generation() == 9));
    retire_raster_upload(upload);
}

#[test]
fn paged_raster_content_identity_is_stable_and_changes_with_one_pixel_byte() {
    fn complete(mut producer: PreparedRasterProducer, generation: u64) -> PreparedRenderUpload {
        assert!(producer.bind_frame_generation(generation));
        for _ in 0..8 {
            if let PreparedRasterProducerStep::Complete(upload) = producer.step(generation) {
                return upload;
            }
        }
        panic!("bounded two-page producer did not complete");
    }

    let _guard = prepared_process_guard();
    let first = vec![7; PREPARED_RASTER_PAGE_BYTES * 2];
    let same = first.clone();
    let mut changed = first.clone();
    *changed.last_mut().expect("changed byte") = 8;
    let (first, _) = PreparedRasterProducer::try_admit("first".into(), first, 4_096, 2).expect("first producer");
    let (same, _) = PreparedRasterProducer::try_admit("same".into(), same, 4_096, 2).expect("same producer");
    let (changed, _) = PreparedRasterProducer::try_admit("changed".into(), changed, 4_096, 2).expect("changed producer");
    let first = complete(first, 31);
    let same = complete(same, 32);
    let changed = complete(changed, 33);
    let PreparedRenderUpload::RasterPages { pixels: first_pixels, .. } = &first else { panic!("first pages") };
    let PreparedRenderUpload::RasterPages { pixels: same_pixels, .. } = &same else { panic!("same pages") };
    let PreparedRenderUpload::RasterPages { pixels: changed_pixels, .. } = &changed else { panic!("changed pages") };
    assert_eq!(first_pixels.content_identity(), same_pixels.content_identity());
    assert_ne!(first_pixels.content_identity(), changed_pixels.content_identity());
    retire_raster_upload(first);
    retire_raster_upload(same);
    retire_raster_upload(changed);
}

#[test]
fn stale_generation_does_not_consume_a_prepared_raster_page() {
    let _guard = prepared_process_guard();
    let (mut producer, _) = PreparedRasterProducer::try_admit("stale".into(), vec![3; PREPARED_RASTER_PAGE_BYTES], 4_096, 1).expect("one-page admission");
    assert!(producer.bind_frame_generation(11));
    let retained = producer.source.len();
    assert!(matches!(producer.step(12), PreparedRasterProducerStep::Fault(_)));
    assert_eq!(producer.source.len(), retained);
    assert!(producer.pages.as_ref().expect("retained pages").slots.is_empty());
    producer.begin_close();
    while !close_original_staging(|grant| producer.close_step(grant)) {}
    assert!(producer.terminal_is_empty());
}

#[test]
fn raster_cap_plus_one_rejects_the_exact_source_before_page_allocation() {
    let _guard = prepared_process_guard();
    let source = vec![5; PREPARED_RASTER_PAGE_BYTES + 4];
    let pointer = source.as_ptr();
    let mut rejected = PreparedRasterProducer::try_admit("wide".into(), source, 4_097, 1).expect_err("row cap plus one");
    assert_eq!(rejected.source.as_ptr(), pointer);
    assert!(rejected.fault().contains("fixed item or byte credits"));
    assert!(!close_original_staging(|grant| rejected.close_step(grant)), "one rejection grant retires one source page only");
    while !close_original_staging(|grant| rejected.close_step(grant)) {}
}

#[test]
fn atlas_page_cap_plus_one_faults_before_process_credit_transfer() {
    let _guard = prepared_process_guard();
    drain_abandoned_atlases();
    let height = 33_554_433_u32;
    let byte_len = 33_554_433_usize;
    assert!(matches!(atlas_fixture_owner(1, height, 1, byte_len), Err(ref error) if error.message.as_ref() == "atlas page or byte credits exceeded"));
    let mut admitted = match atlas_fixture_owner(4, 2, 4, 32) {
        Ok(admitted) => admitted,
        Err(fault) => panic!("fixed atlas admission faulted: {fault}"),
    };
    let mut turns = 0;
    while !matches!(admitted.close_original_step(atlas_fixture_authority().retirement).unwrap(), CloseStep::Complete { .. }) {
        turns += 1;
    }
    assert!(turns >= 6, "fixed backing and four permit scalars close independently");
    assert!(admitted.terminal_is_empty());
}

#[test]
fn atlas_close_releases_one_fixed_page_then_its_exact_credit() {
    let _guard = prepared_process_guard();
    drain_abandoned_atlases();
    let source = [9_u8; 32];
    let mut pages = match atlas_fixture_owner(4, 2, 4, source.len()) {
        Ok(pages) => pages,
        Err(fault) => panic!("fixed atlas admission faulted: {fault}"),
    };
    assert!(matches!(atlas_fixture_page(&mut pages, &source, 0), Ok(true)));
    assert_eq!(pages.page(0), Some((&source[..], 0, 2)));
    assert!(!matches!(pages.close_original_step(atlas_fixture_authority().retirement).unwrap(), CloseStep::Complete { .. }));
    assert_eq!(pages.len(), 0);
    assert!(!pages.terminal_is_empty());
    let mut turns = 0;
    while !matches!(pages.close_original_step(atlas_fixture_authority().retirement).unwrap(), CloseStep::Complete { .. }) {
        turns += 1;
    }
    assert!(turns >= 6, "slot backing and permit fields each consume a distinct grant");
    assert!(pages.terminal_is_empty());
}

#[test]
fn atlas_process_item_max_plus_one_is_nonblocking_and_recovers_every_permit() {
    let _guard = prepared_process_guard();
    drain_abandoned_atlases();
    let mut owners: [Option<PreparedAtlasPages>; PREPARED_ATLAS_PROCESS_ITEMS] = std::array::from_fn(|_| None);
    for owner in &mut owners {
        *owner = Some(match atlas_fixture_owner(1, 1, 1, 1) {
            Ok(owner) => owner,
            Err(fault) => panic!("one exact process item: {fault}"),
        });
    }
    assert!(matches!(atlas_fixture_owner(1, 1, 1, 1), Err(ref error) if error.message.as_ref() == "atlas process permit credits exhausted"));
    for owner in owners.iter_mut().filter_map(Option::as_mut) {
        while !matches!(owner.close_original_step(atlas_fixture_authority().retirement).unwrap(), CloseStep::Complete { .. }) {}
        assert!(owner.terminal_is_empty());
    }
    assert_eq!(PREPARED_ATLAS_PROCESS_PERMITS.load(Ordering::Acquire), 0);
}

#[test]
fn abandoned_atlas_schedules_the_same_incremental_close_authority() {
    let _guard = prepared_process_guard();
    drain_abandoned_atlases();
    let mut owner = match atlas_fixture_owner(4, 2, 4, 32) {
        Ok(owner) => owner,
        Err(fault) => panic!("abandonment owner: {fault}"),
    };
    assert!(atlas_fixture_page(&mut owner, &[7; 32], 0).is_ok());
    drop(owner);
    let mut turns = 0;
    while !close_abandoned_atlas_step() {
        turns += 1;
        assert!(turns < 16, "one page, backing owner, and four permit fields must converge");
    }
    assert!(turns >= 7);
    assert_eq!(PREPARED_ATLAS_PROCESS_PERMITS.load(Ordering::Acquire), 0);
}

#[test]
fn interrupted_atlas_close_rejoins_the_same_abandonment_authority() {
    let _guard = prepared_process_guard();
    drain_abandoned_atlases();
    let source = vec![3_u8; PREPARED_ATLAS_PAGE_BYTES + 1];
    let mut owner = match atlas_fixture_owner(1, u32::try_from(source.len()).unwrap_or(u32::MAX), 1, source.len()) {
        Ok(owner) => owner,
        Err(fault) => panic!("two-page abandonment owner: {fault}"),
    };
    assert!(matches!(atlas_fixture_page(&mut owner, &source, 0), Ok(false)));
    assert!(matches!({ let row = owner.next_row(); atlas_fixture_page(&mut owner, &source, row) }, Ok(true)));
    assert!(!matches!(owner.close_original_step(atlas_fixture_authority().retirement).unwrap(), CloseStep::Complete { .. }));
    assert_eq!(owner.len(), 1);
    drop(owner);
    let mut turns = 0;
    while !close_abandoned_atlas_step() {
        turns += 1;
        assert!(turns < 16);
    }
    assert!(turns >= 7);
    assert_eq!(PREPARED_ATLAS_PROCESS_PERMITS.load(Ordering::Acquire), 0);
}

#[test]
fn atlas_allocation_refusal_preserves_the_packed_permit_ledger() {
    let _guard = prepared_process_guard();
    drain_abandoned_atlases();
    let before = PREPARED_ATLAS_PROCESS_PERMITS.load(Ordering::Acquire);
    assert!(matches!(atlas_fixture_owner(0, 1, 4, 4), Err(ref error) if error.message.as_ref() == "atlas dimensions do not fit fixed page credits"));
    assert_eq!(PREPARED_ATLAS_PROCESS_PERMITS.load(Ordering::Acquire), before);
}

#[test]
fn atlas_contended_permit_attempts_are_nonblocking_and_poison_free() {
    let _guard = prepared_process_guard();
    drain_abandoned_atlases();
    let handles = std::array::from_fn::<_, 8, _>(|_| {
        std::thread::spawn(|| match atlas_fixture_owner(1, 1, 1, 1) {
            Ok(mut owner) => {
                while !matches!(owner.close_original_step(atlas_fixture_authority().retirement).unwrap(), CloseStep::Complete { .. }) {}
                owner.terminal_is_empty()
            }
            Err(ref error) if error.message.as_ref() == "atlas process permit credits exhausted" => true,
            Err(_) => false,
        })
    });
    for handle in handles {
        assert!(match handle.join() {
            Ok(closed_or_refused) => closed_or_refused,
            Err(_) => false,
        });
    }
    assert_eq!(PREPARED_ATLAS_PROCESS_PERMITS.load(Ordering::Acquire), 0);
}

#[test]
fn raster_item_bytes_exact_and_plus_one_are_claimed_before_materialization() {
    let _guard = prepared_process_guard();
    let reservation = PreparedRasterReservation::try_reserve("item-exact".into()).expect("initial exact reservation");
    let reservation = reservation.claim(4_096, 1_024).expect("sixteen MiB operation claim");
    let mut rejected = reservation.reject("test retirement", Vec::new());
    while !close_original_staging(|grant| rejected.close_step(grant)) {}
    assert!(rejected.terminal_is_empty());

    let reservation = PreparedRasterReservation::try_reserve("item-plus-one".into()).expect("initial plus-one reservation");
    let mut rejected = reservation.claim(4_096, 1_025).expect_err("sixteen MiB plus one row");
    assert_eq!(rejected.fault(), "raster producer exceeded fixed item or byte credits");
    while !close_original_staging(|grant| rejected.close_step(grant)) {}
    assert!(rejected.terminal_is_empty());
}

#[test]
fn raster_simultaneous_source_decode_peak_exact_and_plus_one() {
    let _guard = prepared_process_guard();
    let height = 1_023usize;
    let decoded_bytes = PREPARED_RASTER_PAGE_BYTES * height;
    let page_slot_bytes = size_of::<PreparedRasterPage>() * height;
    let source_peak_bytes = PREPARED_RASTER_PRODUCER_BYTES - decoded_bytes - page_slot_bytes;
    assert_eq!(source_peak_bytes % 2, 0, "exact source workspace boundary");
    let source_bytes = source_peak_bytes / 2;

    let reservation = PreparedRasterReservation::try_reserve_source(String::new(), source_bytes).expect("exact simultaneous source reservation");
    let reservation = reservation.claim(4_096, height as u32).expect("source plus retained parse plus decoded backing and page slots exactly fit");
    assert_eq!(reservation.credit.as_ref().unwrap().bytes, PREPARED_RASTER_PRODUCER_BYTES);
    let mut rejected = reservation.reject("exact peak retirement", Vec::new());
    while !close_original_staging(|grant| rejected.close_step(grant)) {}

    let reservation = PreparedRasterReservation::try_reserve_source(String::new(), source_bytes + 1).expect("plus one source is initially retained");
    let mut rejected = reservation.claim(4_096, height as u32).expect_err("simultaneous source and decoded peak plus one must fail before decode");
    assert_eq!(rejected.fault(), "raster producer exact credit resize failed");
    while !close_original_staging(|grant| rejected.close_step(grant)) {}
}


#[test]
fn raster_finalizer_funds_each_stage_and_retires_every_partial_owner() {
    let _guard = prepared_process_guard();
    let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 4096, maximum_capacity_bytes: 65536, maximum_release_bytes: 65536, maximum_depth: 1 };
    for row in include_str!("🔣️finalizer.tsv").lines().filter(|line| !line.starts_with('#') && !line.is_empty()) {
        let fields: Vec<_> = row.split('\t').collect();
        let width: u32 = fields[0].parse().unwrap();
        let height: u32 = fields[1].parse().unwrap();
        let key = fields[2];
        let rgba: Vec<u8> = fields[3].split(',').map(|byte| byte.parse().unwrap()).collect();
        for cut in 0..=key.chars().count() + 3 {
            let reservation = PreparedRasterReservation::try_reserve(key.to_owned()).unwrap().claim(width, height).unwrap();
            let mut finalizer = reservation.begin_finalization(rgba.clone(), Vec::new(), width, height).unwrap();
            let denied = RetainedCloneGrant { maximum_items: 0, ..grant };
            let step = prepared_close_authored(denied, |effect| Ok(CloseStep::Pending { progress: finalizer.advance(effect)? })).unwrap();
            assert_eq!(step.progress().copied_items, 0);
            for _ in 0..cut {
                if finalizer.is_ready() { break; }
                prepared_close_authored(grant, |effect| Ok(CloseStep::Pending { progress: finalizer.advance(effect)? })).unwrap();
            }
            while !close_original_staging(|credit| finalizer.close_step(credit)) {}
            assert!(finalizer.terminal_is_empty());
        }
        let reservation = PreparedRasterReservation::try_reserve(key.to_owned()).unwrap().claim(width, height).unwrap();
        let mut finalizer = reservation.begin_finalization(rgba.clone(), Vec::new(), width, height).unwrap();
        while !finalizer.is_ready() {
            prepared_close_authored(grant, |effect| Ok(CloseStep::Pending { progress: finalizer.advance(effect)? })).unwrap();
        }
        let mut output = None;
        prepared_close_authored(grant, |effect| {
            let (producer, key, progress) = finalizer.take(effect)?.unwrap();
            output = Some((producer, key));
            Ok(CloseStep::Pending { progress })
        }).unwrap();
        let (mut producer, actual_key) = output.unwrap();
        assert_eq!(actual_key, key);
        assert_eq!(producer.source, rgba);
        assert!(finalizer.terminal_is_empty());
        drop(actual_key);
        producer.begin_close();
        while !close_original_staging(|credit| producer.close_step(credit)) {}
    }
}

#[test]
fn raster_scratch_credit_covers_actual_capacity_until_retirement() {
    let _guard = prepared_process_guard();
    for row in include_str!("🔣️scratch.tsv").lines().filter(|line| !line.starts_with('#') && !line.is_empty()) {
        let fields: Vec<_> = row.split('\t').collect();
        let quote: usize = fields[0].parse().unwrap();
        let requested: usize = fields[1].parse().unwrap();
        let expected: bool = fields[2].parse().unwrap();
        let mut reservation = PreparedRasterReservation::try_reserve(String::new()).unwrap();
        let (admission, heap) = semio_framework_trace::observe_heap_allocations_on_this_thread(|| reservation.with_scratch_turn(quote, || {
            let scratch = Vec::<u8>::with_capacity(requested);
            let actual = scratch.capacity();
            let result: Result<_, Vec<u8>> = if expected { Ok(scratch) } else { Err(scratch) };
            (result, actual, 0)
        }));
        let (result, within_quote) = admission.unwrap();
        assert_eq!(result.is_ok(), expected);
        let scratch = result.unwrap_or_else(|scratch| scratch);
        let actual = scratch.capacity();
        assert!(!heap.overflowed);
        assert_eq!((heap.requested_bytes, heap.released_bytes), (actual, 0));
        assert_eq!(within_quote, expected);
        assert_eq!(reservation.credit.as_ref().unwrap().bytes, actual);
        let mut refused = reservation.reject("test scratch custody", Vec::new());
        for _ in 0..6 { assert!(!close_original_staging(|grant| refused.close_step(grant))); }
        assert!(!refused.terminal_is_empty());
        drop(scratch);
        assert!(!refused.trim_scratch(actual + 1));
        assert!(refused.trim_scratch(actual));
        while !close_original_staging(|grant| refused.close_step(grant)) {}
        assert!(refused.terminal_is_empty());
    }
}

#[test]
fn raster_scratch_checkout_preserves_one_yielded_original_receipt() {
    let _guard = prepared_process_guard();
    let row = include_str!("🔣️checkout.tsv").lines().find(|line| !line.starts_with('#')).unwrap();
    let fields: Vec<_> = row.split('\t').map(|value| value.parse::<usize>().unwrap()).collect();
    let (quote, requested, minimum_release) = (fields[0], fields[1], fields[2]);
    let mut reservation = PreparedRasterReservation::try_reserve(String::new()).unwrap();
    let blocker = PREPARED_RASTER_LEDGER.lock().unwrap().reserve(1, PREPARED_RASTER_PRODUCER_BYTES - quote).unwrap();
    assert!(reservation.begin_scratch_turn(quote));
    let scratch = Vec::<u8>::with_capacity(requested);
    let actual = scratch.capacity();
    assert!(actual >= requested && actual >= minimum_release);
    assert!(reservation.book_scratch_actual(actual));
    assert_eq!(PREPARED_RASTER_LEDGER.lock().unwrap().bytes, PREPARED_RASTER_PRODUCER_BYTES - quote + actual);
    assert!(reservation.scratch_turn_pending());
    assert!(!reservation.begin_scratch_turn(0));
    assert!(reservation.book_scratch_actual(actual));
    assert_eq!(PREPARED_RASTER_LEDGER.lock().unwrap().bytes, PREPARED_RASTER_PRODUCER_BYTES - quote + actual);
    assert_eq!(reservation.settle_scratch_turn(actual - 1, 0), None);
    assert_eq!(reservation.settle_scratch_turn(actual, 0), Some(false));
    assert!(!reservation.scratch_turn_pending());
    assert_eq!(reservation.scratch_bytes(), actual);
    assert!(reservation.begin_scratch_turn(0));
    drop(scratch);
    assert!(reservation.book_scratch_actual(0));
    assert_eq!(reservation.settle_scratch_turn(0, actual), Some(true));
    assert_eq!(reservation.scratch_bytes(), 0);
    assert!(PREPARED_RASTER_LEDGER.lock().unwrap().release(&blocker));
    let mut refused = reservation.reject("test settled checkout", Vec::new());
    while !close_original_staging(|grant| refused.close_step(grant)) {}
}

#[test]
fn raster_refusal_keeps_unsettled_checkout_until_its_receipt() {
    let _guard = prepared_process_guard();
    let mut reservation = PreparedRasterReservation::try_reserve(String::new()).unwrap();
    assert!(reservation.begin_scratch_turn(1));
    let scratch = Vec::<u8>::with_capacity(2);
    let actual = scratch.capacity();
    assert!(reservation.book_scratch_actual(actual));
    let mut refused = reservation.reject("test yielded refusal", Vec::new());
    for _ in 0..6 { assert!(!close_original_staging(|grant| refused.close_step(grant))); }
    assert!(refused.book_scratch_actual(actual));
    assert_eq!(refused.settle_scratch_turn(actual, 0), Some(false));
    drop(scratch);
    assert!(refused.trim_scratch(actual));
    while !close_original_staging(|grant| refused.close_step(grant)) {}
    assert!(refused.terminal_is_empty());
}

#[test]
fn raster_scratch_turn_reconciles_actual_release() {
    let _guard = prepared_process_guard();
    let mut reservation = PreparedRasterReservation::try_reserve(String::new()).unwrap();
    let (scratch, _) = reservation.with_scratch_turn(4, || {
        let scratch = vec![0u8; 4];
        let capacity = scratch.capacity();
        (scratch, capacity, 0)
    }).unwrap();
    let bytes = scratch.capacity();
    let (_, admitted) = reservation.with_scratch_turn(0, || { drop(scratch); ((), 0, bytes) }).unwrap();
    assert!(admitted);
    assert_eq!(reservation.scratch_bytes(), 0);
    assert_eq!(reservation.credit.as_ref().unwrap().bytes, 0);
    let mut refused = reservation.reject("test released scratch", Vec::new());
    while !close_original_staging(|grant| refused.close_step(grant)) {}
}

#[test]
fn raster_scratch_output_is_reclassified_without_a_release_gap() {
    let _guard = prepared_process_guard();
    let mut reservation = PreparedRasterReservation::try_reserve(String::new()).unwrap();
    let (pixels, admitted) = reservation.with_scratch_turn(4, || {
        let pixels = vec![255, 0, 0, 255];
        let capacity = pixels.capacity();
        (pixels, capacity, 0)
    }).unwrap();
    assert!(admitted);
    assert_eq!(reservation.scratch_bytes(), pixels.capacity());
    assert!(reservation.try_claim_scratch_output(1, 1, pixels.capacity()).unwrap());
    assert_eq!(reservation.scratch_bytes(), 0);
    assert!(reservation.credit.as_ref().unwrap().bytes >= pixels.capacity());
    let mut finalizer = reservation.begin_finalization(pixels, Vec::new(), 1, 1).unwrap();
    while !close_original_staging(|grant| finalizer.close_step(grant)) {}
}

#[test]
fn raster_scratch_overallocation_stays_charged_beyond_the_process_limit() {
    let _guard = prepared_process_guard();
    let mut reservation = PreparedRasterReservation::try_reserve(String::new()).unwrap();
    let blocker = PREPARED_RASTER_LEDGER.lock().unwrap().reserve(1, PREPARED_RASTER_PRODUCER_BYTES - 1).unwrap();
    let (scratch, within_quote) = reservation.with_scratch_turn(1, || {
        let scratch = Vec::<u8>::with_capacity(2);
        let actual = scratch.capacity();
        (scratch, actual, 0)
    }).unwrap();
    assert!(!within_quote);
    assert_eq!(PREPARED_RASTER_LEDGER.lock().unwrap().bytes, PREPARED_RASTER_PRODUCER_BYTES + 1);
    let mut ran = false;
    assert!(reservation.with_scratch_turn(1, || { ran = true; ((), 0, 0) }).is_none());
    assert!(!ran);
    let actual = scratch.capacity();
    assert!(reservation.with_scratch_turn(0, || { drop(scratch); ((), 0, actual) }).is_some());
    assert!(PREPARED_RASTER_LEDGER.lock().unwrap().release(&blocker));
    let mut refused = reservation.reject("test scratch retirement", Vec::new());
    while !close_original_staging(|grant| refused.close_step(grant)) {}
}

#[test]
fn raster_ledger_exact_item_and_generation_slot_caps_reject_plus_one() {
    let _guard = prepared_process_guard();
    let mut ledger = PreparedRasterLedger::default();
    let item = ledger.reserve(PREPARED_RASTER_PRODUCER_ITEMS, 1).expect("exact aggregate items");
    assert!(ledger.reserve(1, 0).is_none(), "aggregate item cap plus one");
    assert!(ledger.release(&item));

    let bytes = ledger.reserve(1, PREPARED_RASTER_PRODUCER_BYTES).expect("exact aggregate bytes");
    assert!(ledger.reserve(0, 1).is_none(), "aggregate byte cap plus one");
    assert!(ledger.release(&bytes));

    let mut credits = Vec::with_capacity(PREPARED_RASTER_PRODUCER_CAPACITY);
    for _ in 0..PREPARED_RASTER_PRODUCER_CAPACITY {
        credits.push(ledger.reserve(1, 1).expect("exact fixed generation slot"));
    }
    assert!(ledger.reserve(1, 1).is_none(), "generation slot cap plus one");
    for credit in credits {
        assert!(ledger.release(&credit));
    }
    assert_eq!((ledger.items, ledger.bytes), (0, 0));
}

#[test]
fn raster_credit_epoch_rejects_aba_and_cancel_retires_one_owner_per_grant() {
    let _guard = prepared_process_guard();
    let (mut first, _) = PreparedRasterProducer::try_admit("first".into(), vec![1; PREPARED_RASTER_PAGE_BYTES * 2], 4_096, 2).expect("first admission");
    let first_epoch = first.pages.as_ref().expect("first pages").source_generation();
    assert!(first.bind_frame_generation(3));
    assert!(matches!(first.step(3), PreparedRasterProducerStep::Pending));
    first.begin_close();
    assert!(!close_original_staging(|grant| first.close_step(grant)));
    assert!(first.pages.as_ref().expect("closing pages").slots.is_empty(), "first close grant retires only the built page");
    assert_eq!(first.source.len(), PREPARED_RASTER_PAGE_BYTES * 2, "source remains fully owned after the page grant");
    while !close_original_staging(|grant| first.close_step(grant)) {}
    let (mut second, _) = PreparedRasterProducer::try_admit("second".into(), vec![2; 4], 1, 1).expect("reused slot admission");
    let second_epoch = second.pages.as_ref().expect("second pages").source_generation();
    assert_eq!(second_epoch.slot(), first_epoch.slot(), "released fixed slot is reused");
    assert!(second_epoch.epoch() > first_epoch.epoch(), "reused fixed slot advances its generation");
    second.begin_close();
    while !close_original_staging(|grant| second.close_step(grant)) {}
}

fn drain_abandoned_atlases() { while !close_abandoned_atlas_step() {} }

/// 🖼️ A scene raster upload retires its lease through the effect of each ladder step, to the terminal witness.
#[test]
fn scene_raster_upload_closes_under_one_authored_effect_per_step() {
    use semio_ui_raster_owner::{SceneRasterBegin, SceneRasterDescriptor, SceneRasterPool, SceneRasterPoolLimits, SceneRasterProfile, SceneRasterWriteMode};
    let pool = SceneRasterPool::try_new(SceneRasterPoolLimits { item_bytes: 32, pool_bytes: 64, slot_capacity: 2, lease_capacity_per_slot: 2, transfer_bytes: 8, retire_bytes: 8, gpu_resident_bytes: 96 }).expect("pool");
    let descriptor = SceneRasterDescriptor { width: 2, height: 2, source_digest: [1, 1u64.rotate_left(17)], source_revision: 1, profile: SceneRasterProfile::ReferenceImageMapNoColorSpace, mesh: None };
    let SceneRasterBegin::Writer(mut writer) = pool.begin(descriptor, 1, SceneRasterWriteMode::Streamed) else { panic!("writer") };
    for chunk in [7u8; 16].chunks(8) { writer = pool.push(writer, chunk).expect("push"); }
    let mut upload = PreparedRenderUpload::SceneRaster { key: String::new(), lease: pool.seal(writer).expect("seal") };
    drop(pool);
    let mut turns = 0;
    while !upload.terminal_is_empty() {
        turns += 1;
        assert!(turns < 4096, "scene raster upload must reach its terminal witness");
        let grant = upload.next_close_demands(16 * 1024).unwrap();
        let step = prepared_close_authored(grant, |effect| upload.close_step(effect)).unwrap();
        assert!(step.progress().fits(grant));
    }
    let grant = upload.next_close_demands(0).unwrap();
    assert!(matches!(prepared_close_authored(grant, |effect| upload.close_step(effect)).unwrap(), CloseStep::Complete { .. }));
}

#[test]
fn mesh_preview_pages_preserve_sorted_fixture_and_refuse_invalid_or_full_input() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧩️mesh-preview.json")).unwrap();
    let mut page = PreparedMeshPreviewPage::new();
    for row in fixture["vertices"].as_array().unwrap() {
        let vector = |key: &str| { let a = row[key].as_array().unwrap(); [a[0].as_f64().unwrap() as f32, a[1].as_f64().unwrap() as f32, a[2].as_f64().unwrap() as f32] };
        let patch = PreparedMeshPreviewPatch { vertex: row["vertex"].as_u64().unwrap() as u32, position: vector("position"), normal: vector("normal") };
        assert_eq!(page.try_push(patch), Ok(()));
    }
    assert_eq!(page.as_slice().iter().map(|p| p.vertex).collect::<Vec<_>>(), vec![1, 7]);
    let duplicate = PreparedMeshPreviewPatch { vertex: 7, position: [0.0; 3], normal: [0.0; 3] };
    assert_eq!(page.try_push(duplicate), Err(duplicate));
    let invalid = PreparedMeshPreviewPatch { vertex: 8, position: [f32::NAN, 0.0, 0.0], normal: [0.0; 3] };
    assert!(page.try_push(invalid).is_err());
    for vertex in 8..70 { assert!(page.try_push(PreparedMeshPreviewPatch { vertex, position: [0.0; 3], normal: [0.0; 3] }).is_ok()); }
    assert_eq!(page.as_slice().len(), fixture["capacity"].as_u64().unwrap() as usize);
    let overflow = PreparedMeshPreviewPatch { vertex: 70, position: [0.0; 3], normal: [0.0; 3] };
    assert_eq!(page.try_push(overflow), Err(overflow));
}

#[test]
fn preview_sequence_accepts_only_the_next_or_byte_exact_latest_page() {
    use PreparedMeshPreviewPageDisposition::{Duplicate, Next, Refused};
    let page = |vertex, x| { let mut p = PreparedMeshPreviewPage::new(); p.try_push(PreparedMeshPreviewPatch { vertex, position: [x, 0.0, 0.0], normal: [0.0, 1.0, 0.0] }).unwrap(); p };
    let mut sequence = PreparedMeshPreviewSequence::default();
    let first = page(1, 0.0);
    assert_eq!(sequence.classify(1, false, &first), Refused);
    assert_eq!(sequence.classify(0, false, &first), Next);
    assert!(sequence.commit(0, false, &first));
    assert_eq!(sequence.classify(0, false, &first), Duplicate);
    assert_ne!(first, page(1, -0.0));
    assert_eq!(sequence.classify(0, false, &page(1, -0.0)), Refused);
    assert_eq!(sequence.classify(1, true, &page(1, 0.0)), Refused);
    let second = page(2, 0.0);
    assert!(sequence.commit(1, true, &second));
    assert!(sequence.sealed());
    assert_eq!(sequence.next_page(), 2);
    assert_eq!(sequence.classify(1, true, &second), Duplicate);
    assert_eq!(sequence.classify(0, false, &first), Refused);
    assert_eq!(sequence.classify(2, false, &page(3, 0.0)), Refused);
}

#[test]
fn preview_receipt_acknowledges_monotone_pages_and_invalidates() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧾️mesh-preview-receipt.json")).unwrap();
    let identity = PreparedMeshPreviewIdentity::new("@world-preview/gesture", 7, "base", 3).unwrap();
    let (receipt, presenter) = PreparedMeshPreviewReceipt::new_test(identity, || {});
    assert_eq!(receipt.identity(), Some(identity));
    assert_eq!(receipt.status(), PreparedMeshPreviewStatus::Pending { next_page: 0 });
    assert_eq!(presenter.acknowledge(fixture["invalidPage"].as_u64().unwrap() as u32, false), PreparedMeshPreviewAcknowledgement::Refused);
    for value in fixture["pages"].as_array().unwrap() {
        let page = value.as_u64().unwrap() as u32;
        assert_eq!(presenter.acknowledge(page, page == fixture["finalPage"].as_u64().unwrap() as u32), PreparedMeshPreviewAcknowledgement::Accepted);
    }
    assert_eq!(receipt.status(), PreparedMeshPreviewStatus::Sealed { next_page: 3 });
    assert_eq!(presenter.acknowledge(3, false), PreparedMeshPreviewAcknowledgement::Refused);
    presenter.invalidate();
    assert_eq!(receipt.status(), PreparedMeshPreviewStatus::Invalid { next_page: 3 });
}

#[test]
fn preview_frame_markers_name_only_presentable_previews() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧾️mesh-preview-receipt.json")).unwrap();
    let identity = PreparedMeshPreviewIdentity::new("@world-preview/gesture", 7, "base", 3).unwrap();
    let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 4096, maximum_capacity_bytes: 4096, maximum_release_bytes: 4096, maximum_depth: 8 };
    for row in fixture["frameMarkers"].as_array().unwrap() {
        let (receipt, presenter) = PreparedMeshPreviewReceipt::new_test(identity, || {});
        let mut presenter = Some(presenter);
        let mut marker = None;
        prepared_close_authored(grant, |effect| {
            let (value, progress) = PreparedMeshPreviewFrameMarker::new_funded(&receipt, effect)?.expect("funded frame marker");
            marker = Some(value);
            Ok(CloseStep::Complete { progress })
        }).unwrap();
        let next_page = || match receipt.status() {
            PreparedMeshPreviewStatus::Pending { next_page } => next_page as u32,
            _ => 0,
        };
        let mut fork = None;
        for step in row["steps"].as_array().unwrap() {
            match step.as_str().unwrap() {
                "page" => { presenter.as_ref().or(fork.as_ref()).unwrap().acknowledge(next_page(), false); }
                "seal" => { presenter.as_ref().or(fork.as_ref()).unwrap().acknowledge(next_page(), true); }
                "present" => { presenter.as_ref().unwrap().acknowledge_presented(); }
                "invalidate" => presenter.as_ref().unwrap().invalidate(),
                "cancel" => receipt.cancel(),
                "drop" => drop(presenter.take()),
                "fork" => { prepared_close_authored(grant, |effect| {
                    let (value, progress) = receipt.fork_funded(effect)?.expect("funded presenter fork");
                    fork = Some(value);
                    Ok(CloseStep::Complete { progress })
                }).unwrap(); }
                other => panic!("unknown frame marker step {other}"),
            }
        }
        let marker = marker.expect("marker born");
        assert_eq!(marker.identity(), row["named"].as_bool().unwrap().then_some(identity), "{row}");
        assert_eq!(receipt.presented(), row["presented"].as_bool().unwrap(), "{row}");
        for held in presenter.iter().chain(&fork) {
            assert_eq!(held.status(), receipt.status(), "{row}");
        }
    }
}

#[test]
fn preview_aliases_and_original_meshes_use_disjoint_keys() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧾️mesh-preview-receipt.json")).unwrap();
    for row in fixture["meshKeys"].as_array().unwrap() {
        let key = row["preview"].as_str().unwrap();
        let base = row["base"].as_str().unwrap();
        let identity = PreparedMeshPreviewIdentity::new(key, 7, base, 3);
        assert_eq!(identity.is_some(), row["valid"].as_bool().unwrap());
        if let Some(identity) = identity {
            assert_eq!((identity.key(), identity.version()), (key, 7));
            assert_eq!((identity.base_key(), identity.base_version()), (base, 3));
        }
    }
}
