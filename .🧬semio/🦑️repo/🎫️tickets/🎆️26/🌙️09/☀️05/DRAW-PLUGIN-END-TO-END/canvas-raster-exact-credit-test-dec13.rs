use semio_framework_value::{RetainedCloneGrant, RetainedWorkPoll};
use semio_framework_value::retirement::{RetireOwned, controlled::ControlledRetirement};
use semio_ui_prepared::{PreparedRasterClaimStep, PreparedRasterRejected, PreparedRasterReserveStep};

const SMALL: &str = "{{SMALL}}";
const LARGE: &str = "{{LARGE}}";
const CORRUPT: &str = "{{CORRUPT}}";

fn grant() -> RetainedCloneGrant {
    RetainedCloneGrant {
        maximum_items: 1, maximum_copy_bytes: 32 << 20, maximum_capacity_bytes: 32 << 20,
        maximum_release_bytes: 32 << 20, maximum_depth: 64,
    }
}

fn open(source: &str) -> CanvasRasterConversion {
    let mut requests = CanvasRasterRequests::new(1, 16 << 20);
    requests.collect("canvas", "image", source).unwrap();
    let mut marker = None;
    effect::with_effect(grant(), 1 << 40, &mut marker, |effect| {
        CanvasRasterConversion::new(requests.take_next_owned().unwrap(), 42, effect)
    }).ok().expect("conversion admission").0
}

fn retire<T: RetireOwned>(owner: &mut ControlledRetirement<T>) {
    for _ in 0..100_000 {
        if owner.terminal_is_empty() { return }
        let demand = owner.next_demand(1 << 20).unwrap();
        let quota = RetainedCloneGrant {
            maximum_items: 1, maximum_copy_bytes: demand.copy_bytes.max(1 << 20),
            maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes,
            maximum_depth: demand.depth,
        };
        let mut marker = None;
        match effect::with_effect(quota, 1 << 40, &mut marker, |effect| owner.step(1 << 20, effect)) {
            RetainedWorkPoll::Complete(turn) => { turn.result.unwrap(); }
            RetainedWorkPoll::Pending {..} => {}
        }
    }
    panic!("retained owner did not close");
}

fn close_rejection(rejected: &mut PreparedRasterRejected) {
    for _ in 0..10_000 {
        if rejected.terminal_is_empty() { return }
        let next = rejected.next_close_demands(1 << 20).unwrap();
        rejected.close_step(next).unwrap();
    }
    panic!("rejected owner did not close");
}

fn close_owner(mut owner: CanvasRasterConversion) {
    owner.begin_close();
    if let Some(decoder) = owner.decoder_retirement() { retire(decoder); }
    if let Some(request) = owner.request_retirement() { retire(request); }
    if let Some(image) = owner.image_retirement() { retire(image); }
    if let Some(rejected) = owner.rejected() { close_rejection(rejected); }
    if let Some(finalizer) = owner.finalizer() {
        for _ in 0..10_000 {
            if finalizer.terminal_is_empty() { break }
            let quota = finalizer.next_close_demands(1 << 20).unwrap();
            finalizer.close_step(quota).unwrap();
        }
        assert!(finalizer.terminal_is_empty());
    }
    assert!(owner.terminal_is_empty());
}

fn next(owner: &mut CanvasRasterConversion) -> (CanvasRasterConversionStep, Option<usize>) {
    let mut marker = None;
    let step = effect::with_effect(grant(), 1 << 40, &mut marker, |effect| owner.step(effect));
    (step, marker)
}

fn oracle(source: &str) -> (u32, u32, Vec<u8>) {
    let encoded = semio_framework_io_base64::base64_standard_decode(source.split_once(',').unwrap().1).unwrap();
    let mut oracle = png::Decoder::new(std::io::Cursor::new(encoded)).read_info().unwrap();
    let mut pixels = vec![0; oracle.output_buffer_size()];
    let info = oracle.next_frame(&mut pixels).unwrap();
    pixels.truncate(info.buffer_size());
    (info.width, info.height, pixels)
}

#[test]
fn no_output_allocation_without_exact_raster_credit() {
    let (width, height, pixels) = oracle(LARGE);
    assert_eq!((width, height, pixels.len()), (1024, 512, 2_097_152));
    let reserve = |key: &str| {
        let reservation = match semio_ui_prepared::PreparedRasterReservation::try_reserve_source_step(key.to_owned(), 0) {
            PreparedRasterReserveStep::Ready(value) => value,
            _ => panic!("pressure reservation refused"),
        };
        match reservation.try_claim_step(4000, 1000) {
            PreparedRasterClaimStep::Ready(value) => value,
            _ => panic!("pressure claim refused"),
        }
    };
    let a = reserve("pressure-a");
    let b = reserve("pressure-b");
    let mut owner = open(LARGE);
    let mut refused = false;
    let mut output_allocated = false;
    for _ in 0..100_000 {
        let (step, marker) = next(&mut owner);
        if marker.unwrap_or(0) >= pixels.len() {
            output_allocated = true;
            break;
        }
        match step {
            CanvasRasterConversionStep::Fault("raster extent claim refused", _) => {
                assert!(!owner.extent_claimed);
                refused = true;
                break;
            }
            CanvasRasterConversionStep::Pending(_) => {}
            _ => panic!("unexpected turn during pressured admission"),
        }
    }
    close_owner(owner);
    close_rejection(&mut a.reject("test pressure complete", Vec::new()));
    close_rejection(&mut b.reject("test pressure complete", Vec::new()));
    assert!(!output_allocated, "unreserved raster allocation");
    assert!(refused, "exact claim never refused");
}

#[cfg(not(exact_credit_baseline))]
#[test]
fn validated_png_reaches_producer_with_exact_pixels() {
    let (width, height, pixels) = oracle(SMALL);
    let mut owner = open(SMALL);
    let mut saw_extent_claim = false;
    let mut saw_source_preallocation = false;
    for _ in 0..20_000 {
        if owner.needs_preallocated_source() {
            assert!(!owner.extent_claimed);
            saw_source_preallocation = true;
        }
        let (step, _marker) = next(&mut owner);
        if owner.extent_claimed && !saw_extent_claim {
            assert_eq!(owner.decoder.as_ref().and_then(|owner| owner.original()).and_then(|image| image.decoded_extent()), Some((width, height)));
            saw_extent_claim = true;
        }
        match step {
            CanvasRasterConversionStep::Cleanup => break,
            CanvasRasterConversionStep::Pending(_) => {}
            CanvasRasterConversionStep::Fault(fault, _) => panic!("conversion fault: {fault}"),
            CanvasRasterConversionStep::Unreconciled(_, _) => panic!("unreconciled conversion"),
        }
    }
    if let Some(decoder) = owner.decoder_retirement() { retire(decoder); }
    if let Some(request) = owner.request_retirement() { retire(request); }
    if let Some(image) = owner.image_retirement() { retire(image); }
    #[cfg(workspace_credit)]
    {
        assert!(owner.workspace_release_demand().is_some());
        assert!(owner.take_ready(42, grant()).is_none());
        let mut marker = None;
        let progress = effect::with_effect(grant(), 1 << 40, &mut marker, |effect| owner.release_retired_workspace_step(effect)).unwrap().unwrap();
        assert_eq!(progress.retained_capacity_bytes, 0);
        assert!(owner.workspace_release_demand().is_none());
    }
    let (mut producer, _) = owner.take_ready(42, grant()).expect("validated producer");
    assert_eq!(producer.original_source(), pixels);
    producer.begin_close();
    for _ in 0..10_000 {
        if producer.terminal_is_empty() { break }
        let next = producer.next_close_demands(1 << 20).unwrap();
        producer.close_step(next).unwrap();
    }
    assert!(producer.terminal_is_empty());
    assert!(saw_extent_claim);
    assert!(saw_source_preallocation);
    close_owner(owner);
}

#[cfg(not(exact_credit_baseline))]
#[test]
fn corrupt_header_never_receives_an_extent_claim() {
    let mut owner = open(CORRUPT);
    let mut refused = false;
    for _ in 0..100_000 {
        let (step, marker) = next(&mut owner);
        assert!(!owner.extent_claimed);
        assert!(marker.unwrap_or(0) < 2_097_152);
        match step {
            CanvasRasterConversionStep::Fault("raster decode failed", _) => { refused = true; break }
            CanvasRasterConversionStep::Pending(_) => {}
            _ => panic!("unexpected turn with corrupt header"),
        }
    }
    close_owner(owner);
    assert!(refused);
}

#[cfg(workspace_credit)]
#[test]
fn workspace_credit_returns_to_ledger_before_producer_transfer() {
    let claim = match semio_ui_prepared::PreparedRasterReservation::try_reserve_source_step("workspace".into(), 0) {
        PreparedRasterReserveStep::Ready(value) => value,
        _ => panic!("initial reservation"),
    };
    let claim = match claim.try_claim_with_workspace_step(1, 1, 2 << 20) {
        PreparedRasterClaimStep::Ready(value) => value,
        _ => panic!("workspace claim"),
    };
    let mut finalizer = semio_ui_prepared::PreparedRasterFinalize::new(claim, vec![8, 9, 10, 255], Vec::new(), 1, 1);
    let mut marker = None;
    effect::with_effect(grant(), 1 << 40, &mut marker, |effect| finalizer.step(effect));
    let mut marker = None;
    effect::with_effect(grant(), 1 << 40, &mut marker, |effect| finalizer.step(effect));
    let demand = finalizer.workspace_release_demand().expect("workspace release demand");
    let identity = finalizer.identity().expect("credit identity");
    assert!(finalizer.take_result(identity, grant()).is_none());

    let demand_short = RetainedCloneGrant { maximum_copy_bytes: demand.copy_bytes - 1, ..grant() };
    let mut marker = None;
    assert!(effect::with_effect(demand_short, 1 << 40, &mut marker, |effect| {
        finalizer.release_retired_workspace_step(effect)
    }).unwrap().is_none());
    let pressure = || semio_ui_prepared::PreparedRasterReservation::try_reserve_source_step("pressure".into(), (16 << 20) - (128 << 10));
    let mut denied = match pressure() {
        PreparedRasterReserveStep::Rejected(value) => value,
        _ => panic!("workspace must be reserved"),
    };
    close_rejection(&mut denied);

    let mut marker = None;
    assert!(effect::with_effect(grant(), 1 << 40, &mut marker, |effect| {
        finalizer.release_retired_workspace_step(effect)
    }).unwrap().is_some());
    assert_eq!(marker, None);
    assert!(finalizer.workspace_release_demand().is_none());
    let pressure_claim = match pressure() {
        PreparedRasterReserveStep::Ready(value) => value,
        _ => panic!("retired workspace should be available"),
    };
    let (mut output, _) = finalizer.take_result(identity, grant()).expect("producer ready");
    assert_eq!(output.original_source(), &[8, 9, 10, 255]);
    output.begin_close();
    for _ in 0..100_000 {
        if output.terminal_is_empty() { break }
        let demand = output.next_close_demands(1 << 20).unwrap();
        output.close_step(demand).unwrap();
    }
    assert!(output.terminal_is_empty());
    assert!(finalizer.terminal_is_empty());
    close_rejection(&mut pressure_claim.reject("pressure complete", Vec::new()));
}
