use super::{CanvasRasterRequests, conversion::{CanvasSourceWorker, CanvasSourceWorkerStep, FrameCanvasPreallocatedStep, FrameCanvasRasterConversion, FrameCanvasRasterStep}, semio_ui_prepared};
use semio_framework_job::{Generation, OperationId, OriginalTurnFailure};
use semio_framework_job_park::OriginalParkExt;
use semio_framework_job_testing_caller::OriginalJobFixtureCaller;
use semio_framework_value::RetainedCloneGrant;

fn grant() -> RetainedCloneGrant {
    RetainedCloneGrant { maximum_items: 1024, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 128 }
}

#[test]
fn packed_png_reaches_private_input_after_parked_source_install() {
    let witness = std::env::var("DRAW_VIEWER_RASTER_KEY").ok().zip(std::env::var("DRAW_VIEWER_RASTER_URL").ok());
    let (key, data_url) = witness.unwrap_or_else(|| {
        ("layer".to_string(), "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR4nGP4z8DwHwAFAAH/iZk9HQAAAABJRU5ErkJggg==".to_string())
    });
    let source = data_url.strip_prefix("data:image/png;base64,").unwrap();
    let mut requests = CanvasRasterRequests::new(1, 1024);
    requests.collect("surface", &key, &data_url).unwrap();
    let mut child = FrameCanvasRasterConversion::new(requests, 42);
    let mut input = semio_ui_prepared::PreparedRenderInput {
        raster_producers: Default::default(), uploads: Vec::new(), limits: semio_ui_prepared::Limits { max_upload_items: 4 }, preview_generation: 42,
    };
    let stock = RetainedCloneGrant { maximum_items: 1 << 24, maximum_copy_bytes: 1 << 32, maximum_capacity_bytes: 1 << 30, maximum_release_bytes: 1 << 30, maximum_depth: 1024 };
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(1057), Generation(9), stock, || Some(0), u64::MAX, 1 << 30);
    caller.retain_dispatch().unwrap();
    caller.bind_source_epoch(19);
    caller.renew_each_turn(1024, 1 << 30);
    caller.birth_returns(grant());

    let mut waiting = false;
    for _ in 0..1024 {
        waiting = caller.turn(grant(), |cx| {
            let (step, work) = cx.with_original_source_effect(grant(), |_, e| child.step_preallocated(&mut input, e))?.unwrap();
            cx.consume_fuel(work as u64);
            match step {
                FrameCanvasPreallocatedStep::NeedSourceStorage(_, _) => Ok::<_, OriginalTurnFailure>(true),
                FrameCanvasPreallocatedStep::Step(FrameCanvasRasterStep::Pending(progress)) => {
                    cx.consume_retained(progress)?;
                    Ok(false)
                }
                _ => panic!("frame did not reach source storage"),
            }
        }).unwrap();
        if waiting { break; }
    }
    assert!(waiting);
    assert_eq!(input.raster_producers.len(), 0);

    let mut owner = Some(CanvasSourceWorker { child, input, storage: None });
    let worker_input = caller.turn(grant(), |cx| CanvasSourceWorker::take_funded(&mut owner, cx)).unwrap().unwrap();
    let mut parked = None;
    caller.turn(grant(), |cx| {
        let parent = cx.original_source_parent()?;
        assert!(!parent.park_owned_turn(&mut parked, cx)?);
        assert!(parent.park_owned_turn(&mut parked, cx)?);
        Ok::<_, OriginalTurnFailure>(())
    }).unwrap();
    let turn = parked.take().unwrap();
    let mut returned = std::thread::spawn(move || turn.execute_owned(worker_input, |state, cx, _| {
        assert!(matches!(state.allocate_and_install(cx, grant())?, CanvasSourceWorkerStep::Installed));
        Ok(())
    })).join().unwrap();
    let (state, status) = caller.turn(grant(), |cx| {
        Ok::<_, OriginalTurnFailure>(returned.take_original_funded_on_caller(cx)?.unwrap().original.unwrap())
    }).unwrap();
    status.unwrap();
    for _ in 0..128 {
        if returned.terminal_is_empty() { break; }
        caller.turn(grant(), |cx| {
            let parent = cx.original_source_parent()?;
            returned.close_source(parent, cx)?;
            Ok::<_, OriginalTurnFailure>(())
        }).unwrap();
    }
    assert!(returned.terminal_is_empty());
    assert!(state.storage.is_none());
    let CanvasSourceWorker { mut child, mut input, .. } = state;

    let mut complete = false;
    for _ in 0..16384 {
        complete = caller.turn(grant(), |cx| {
            let (step, work) = cx.with_original_source_effect(grant(), |_, e| child.step_preallocated(&mut input, e))?.unwrap();
            cx.consume_fuel(work as u64);
            match step {
                FrameCanvasPreallocatedStep::Step(FrameCanvasRasterStep::Pending(progress)) => {
                    cx.consume_retained(progress)?;
                    Ok::<_, OriginalTurnFailure>(false)
                }
                FrameCanvasPreallocatedStep::Step(FrameCanvasRasterStep::Complete) => Ok(true),
                FrameCanvasPreallocatedStep::Step(FrameCanvasRasterStep::Fault(fault, _)) => panic!("private raster refused: {fault}"),
                _ => panic!("private raster did not advance"),
            }
        }).unwrap();
        if complete { break; }
    }
    assert!(complete);
    assert_eq!(input.raster_producers.len(), 1);
    let mut producer = input.raster_producers.pop().unwrap();
    let encoded = semio_framework_io_base64::base64_standard_decode(source).unwrap();
    let mut decoder = png::Decoder::new(std::io::Cursor::new(encoded)).read_info().unwrap();
    let mut pixels = vec![0; decoder.output_buffer_size()];
    let info = decoder.next_frame(&mut pixels).unwrap();
    assert_eq!((info.width, info.height), (1, 1));
    assert_eq!(producer.original_source(), &pixels[..info.buffer_size()]);
    assert!(!producer.can_bind_frame_generation(43));
    producer.begin_close();
    for _ in 0..1024 {
        if producer.terminal_is_empty() { break; }
        producer.close_step(producer.next_close_demands(1 << 20).unwrap()).unwrap();
    }
    assert!(producer.terminal_is_empty());
    assert!(input.raster_producers.next_close_release_byte_demand().unwrap() > 0);
    assert!(!input.raster_producers.release_backing_step());
    assert!(input.raster_producers.release_backing_step());
    assert!(input.raster_producers.terminal_is_empty());

    child.begin_close();
    for _ in 0..16384 {
        if child.terminal_is_empty() { break; }
        caller.turn(grant(), |cx| {
            let (step, work) = cx.with_original_source_effect(grant(), |_, e| child.close_step(e))?.unwrap();
            cx.consume_fuel(work as u64);
            if let FrameCanvasRasterStep::Pending(progress) = step { cx.consume_retained(progress)?; }
            Ok::<_, OriginalTurnFailure>(())
        }).unwrap();
    }
    assert!(child.terminal_is_empty());
    caller.retire_exact();
}
