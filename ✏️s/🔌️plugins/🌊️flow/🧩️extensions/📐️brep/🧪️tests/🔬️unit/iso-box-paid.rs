//! 📐 A paid native session constructs and retires the ISO rectangular-box witness.
use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller};
use semio_framework_value::{RetainedCloneGrant, RetainedCloneProgress};
use semio_s_spatial_kernel_semio_session::{SessionConstructionCursor, SolidPrimitive};

#[test]
fn iso_box_paid_session_construction_and_retirement() {
    exercise_box(RetainedCloneGrant {
        maximum_items: 65_536,
        maximum_copy_bytes: 1 << 23,
        maximum_capacity_bytes: 1 << 26,
        maximum_release_bytes: 1 << 26,
        maximum_depth: 4096,
    }, true);
}

#[test]
fn iso_box_fits_mounted_policy_turn_limits() {
    exercise_box(RetainedCloneGrant {
        maximum_items: 64,
        maximum_copy_bytes: 1 << 20,
        maximum_capacity_bytes: 1 << 24,
        maximum_release_bytes: 1 << 19,
        maximum_depth: 4096,
    }, false);
}

fn exercise_box(grant: RetainedCloneGrant, write_witness: bool) {
    let dimensions: Vec<f64> = include_str!("iso-box.tsv")
        .split_whitespace().map(|value| value.parse().unwrap()).collect();
    assert_eq!(dimensions.len(), 3);
    let stock = RetainedCloneGrant { maximum_items: 65_536, maximum_copy_bytes: 1 << 23, maximum_capacity_bytes: 1 << 26, maximum_release_bytes: 1 << 26, maximum_depth: 4096 };
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(9412), Generation(1), stock, || Some(1000), 1500, 50_000_000);
    let mut constructor = SessionConstructionCursor::new(&());
    let before = caller.cumulative_receipt();
    let denied = RetainedCloneGrant { maximum_items: 0, ..grant };
    let (step, heap) = semio_framework_trace::observe_heap_allocations_on_this_thread(|| caller.turn(denied, |cx| constructor.step(cx)));
    assert_eq!(step.unwrap().progress, RetainedCloneProgress::default());
    assert_eq!((heap.requested_bytes, heap.released_bytes), (0, 0));
    assert_eq!(caller.cumulative_receipt(), before);
    let mut capture = None;
    for _ in 0..100_000 {
        let (step, heap) = semio_framework_trace::observe_heap_allocations_on_this_thread(|| caller.turn(grant, |cx| constructor.step(cx)));
        let step = step.unwrap();
        assert_eq!(step.progress, caller.receipt());
        assert_eq!((heap.requested_bytes, heap.released_bytes), (step.progress.retained_capacity_bytes, step.progress.released_bytes));
        if step.ready.is_some() { capture = step.ready; break; }
        assert_ne!(step.progress, RetainedCloneProgress::default());
    }
    let mut capture = capture.expect("paid session must be born");
    assert!(constructor.terminal_is_empty());
    let mut plan = capture.plan_solid_primitive(SolidPrimitive::axis_box(dimensions[0], dimensions[2], dimensions[1])).unwrap();
    assert_eq!(plan.handle().len(), 64);
    for _ in 0..100_000 {
        if plan.topology_ready() { break; }
        let (step, heap) = semio_framework_trace::observe_heap_allocations_on_this_thread(|| caller.turn(grant, |cx| {
            let (step, work) = cx.with_original_effect(cx.retained_grant(), |_, effect| capture.step_solid_primitive_topology(&mut plan, effect))?.unwrap();
            let progress = step?;
            cx.consume_work(work);
            cx.consume_retained(progress)?;
            Ok(progress)
        }));
        let progress = step.unwrap();
        assert_eq!(progress, caller.receipt());
        assert!(progress.fits(grant));
        assert_eq!((heap.requested_bytes, heap.released_bytes), (progress.retained_capacity_bytes, progress.released_bytes));
        assert_ne!(progress, RetainedCloneProgress::default(), "topology demand {:?}; grant {:?}", capture.session().unwrap().solid_primitive_demand(&plan, false, grant.maximum_copy_bytes).unwrap(), grant);
    }
    assert!(plan.topology_ready());
    let mut keys = [String::new(), String::new(), String::new()];
    for key in &mut keys {
        for allocate in [true, false] {
            let (step, heap) = semio_framework_trace::observe_heap_allocations_on_this_thread(|| caller.turn(grant, |cx| {
                let (step, work) = cx.with_original_effect(cx.retained_grant(), |_, effect| {
                    assert!(effect.performed(1)?);
                    let mut progress = RetainedCloneProgress { copied_items: 1, ..Default::default() };
                    if allocate {
                        key.try_reserve_exact(plan.handle().len()).unwrap();
                        progress.retained_capacity_bytes = key.capacity();
                    } else {
                        key.push_str(plan.handle());
                        progress.copied_bytes = key.len();
                    }
                    Ok::<_, semio_framework_value::ValueError>(progress)
                })?.unwrap();
                let progress = step?;
                cx.consume_work(work);
                cx.consume_retained(progress)?;
                Ok(progress)
            }));
            let progress = step.unwrap();
            assert_eq!(progress, caller.receipt());
        assert!(progress.fits(grant));
            assert_eq!((heap.requested_bytes, heap.released_bytes), (progress.retained_capacity_bytes, progress.released_bytes));
        }
    }
    let [mut live_key, mut claim_key, mut writer_key] = keys;
    let mut staged = false;
    let mut published = false;
    for _ in 0..100_000 {
        if published { break; }
        let (step, heap) = semio_framework_trace::observe_heap_allocations_on_this_thread(|| caller.turn(grant, |cx| {
            let (step, work) = cx.with_original_effect(cx.retained_grant(), |_, effect| capture.step_solid_primitive(&mut plan, &mut live_key, &mut claim_key, &mut staged, effect))?.unwrap();
            let (done, progress) = step?;
            cx.consume_work(work);
            cx.consume_retained(progress)?;
            Ok((done, progress))
        }));
        let (done, progress) = step.unwrap();
        assert_eq!(progress, caller.receipt());
        assert!(progress.fits(grant));
        assert_eq!((heap.requested_bytes, heap.released_bytes), (progress.retained_capacity_bytes, progress.released_bytes));
        assert_ne!(progress, RetainedCloneProgress::default());
        published = done;
    }
    assert!(published);
    for _ in 0..100_000 {
        if plan.terminal_is_empty() { break; }
        let (step, heap) = semio_framework_trace::observe_heap_allocations_on_this_thread(|| caller.turn(grant, |cx| {
            let (step, work) = cx.with_original_effect(cx.retained_grant(), |_, effect| capture.close_solid_primitive(&mut plan, effect))?.unwrap();
            let progress = step?.progress();
            cx.consume_work(work);
            cx.consume_retained(progress)?;
            Ok(progress)
        }));
        let progress = step.unwrap();
        assert_eq!(progress, caller.receipt());
        assert!(progress.fits(grant));
        assert_eq!((heap.requested_bytes, heap.released_bytes), (progress.retained_capacity_bytes, progress.released_bytes));
        assert_ne!(progress, RetainedCloneProgress::default());
    }
    assert!(plan.terminal_is_empty());
    drop(plan);
    use semio_s_artifact_stdio_step_geometry::geometry::{StepLengthUnit, StepWrite, StepWriteSource};
    let close_cases = include_str!("iso-step-close.tsv").lines().map(|line| line.split_once('\t').unwrap()).collect::<Vec<_>>();
    assert_eq!(close_cases, [("before-allocation", "0"), ("allocated-before-ready", "owned"), ("transferred", "0"), ("repeated-close", "0")]);
    let make_writer = || capture.with_original_certified_solid(&writer_key, |body, solid, revision, depth| {
        Ok(StepWrite::new(StepWriteSource { body, solids: &[solid], revision, handle: &writer_key, depth }, StepLengthUnit::Metres))
    }).unwrap();
    let mut before = make_writer();
    assert_eq!(before.output_capacity(), 0);
    before.begin_close();
    assert_eq!(paid_writer_close(&mut before, &mut caller, grant).released_bytes, 0);
    assert!(before.terminal_is_empty());
    assert_eq!(paid_writer_close(&mut before, &mut caller, grant), RetainedCloneProgress::default());
    drop(before);

    let mut partial = make_writer();
    for _ in 0..1_000_000 {
        if partial.output_capacity() > 0 { break; }
        let step = caller.turn(grant, |cx| {
            let (step, work) = cx.with_original_effect(cx.retained_grant(), |_, effect| {
                capture.with_original_certified_solid(&writer_key, |body, solid, revision, depth| {
                    partial.step(StepWriteSource { body, solids: &[solid], revision, handle: &writer_key, depth }, effect)
                })
            })?.unwrap();
            let progress = step?;
            cx.consume_work(work);
            cx.consume_retained(progress)?;
            Ok(progress)
        }).unwrap();
        assert_ne!(step, RetainedCloneProgress::default());
    }
    let partial_capacity = partial.output_capacity();
    assert!(partial_capacity > 0 && !partial.ready());
    partial.begin_close();
    let denied = RetainedCloneGrant { maximum_release_bytes: 0, ..grant };
    assert_eq!(paid_writer_close(&mut partial, &mut caller, denied), RetainedCloneProgress::default());
    assert_eq!(partial.output_capacity(), partial_capacity);
    assert!(!partial.terminal_is_empty());
    assert_eq!(paid_writer_close(&mut partial, &mut caller, grant).released_bytes, partial_capacity);
    assert!(partial.terminal_is_empty());
    assert_eq!(paid_writer_close(&mut partial, &mut caller, grant), RetainedCloneProgress::default());
    drop(partial);
    use semio_s_artifact_stdio_step_geometry::geometry::{StepDelivery, StepDeliveryStep};
    let mut delivery = capture.with_original_certified_solid(&writer_key, |body, solid, revision, depth| Ok(StepDelivery::new(StepWriteSource { body, solids: &[solid], revision, handle: &writer_key, depth }, StepLengthUnit::Metres, 1 << 19))).unwrap();
    let mut saw_denied = false;
    let mut measured = 0;
    for _ in 0..1_000_000 {
        let demand = capture.with_original_certified_solid(&writer_key, |body, solid, revision, depth| delivery.demand(StepWriteSource { body, solids: &[solid], revision, handle: &writer_key, depth })).unwrap();
        if demand.capacity_bytes > 0 && !saw_denied {
            measured = demand.capacity_bytes;
            let loan = RetainedCloneGrant { maximum_release_bytes: 0, ..grant };
            let denied = caller.turn(loan, |cx| { let (result, work) = cx.with_original_effect(loan, |_, effect| capture.with_original_certified_solid(&writer_key, |body, solid, revision, depth| delivery.step(StepWriteSource { body, solids: &[solid], revision, handle: &writer_key, depth }, effect)))?.unwrap(); cx.consume_work(work); let result = result?; cx.consume_retained(result.progress())?; Ok(result) }).unwrap();
            assert_eq!(denied.progress(), RetainedCloneProgress::default());
            assert_eq!(delivery.output_capacity(), 0);
            saw_denied = true;
        }
        let (turn, heap) = semio_framework_trace::observe_heap_allocations_on_this_thread(|| caller.turn(grant, |cx| { let (result, work) = cx.with_original_effect(grant, |_, effect| capture.with_original_certified_solid(&writer_key, |body, solid, revision, depth| delivery.step(StepWriteSource { body, solids: &[solid], revision, handle: &writer_key, depth }, effect)))?.unwrap(); cx.consume_work(work); let result = result?; cx.consume_retained(result.progress())?; Ok(result) }));
        let turn = turn.unwrap(); assert_eq!((heap.requested_bytes, heap.released_bytes), (turn.progress().retained_capacity_bytes, turn.progress().released_bytes));
        match turn { StepDeliveryStep::Ready(_) => break, StepDeliveryStep::Refused(_) => panic!("box must fit"), _ => {} }
    }
    assert!(saw_denied && delivery.ready());
    let delivery_capacity = delivery.output_capacity();
    assert!(delivery_capacity > 0 && delivery_capacity <= 1 << 19);
    assert_eq!(delivery_capacity, measured);
    let mut bridge_output = None;
    let denied = RetainedCloneGrant { maximum_copy_bytes: 0, ..grant };
    let progress = caller.turn(denied, |cx| { let (result, work) = cx.with_original_effect(denied, |_, effect| capture.with_original_certified_solid(&writer_key, |body, solid, revision, depth| delivery.transfer(StepWriteSource { body, solids: &[solid], revision, handle: &writer_key, depth }, &mut bridge_output, effect)))?.unwrap(); cx.consume_work(work); let progress = result?; cx.consume_retained(progress)?; Ok(progress) }).unwrap();
    assert_eq!(progress, RetainedCloneProgress::default()); assert!(bridge_output.is_none()); assert_eq!(delivery.output_capacity(), delivery_capacity);
    let progress = caller.turn(grant, |cx| { let (result, work) = cx.with_original_effect(grant, |_, effect| capture.with_original_certified_solid(&writer_key, |body, solid, revision, depth| delivery.transfer(StepWriteSource { body, solids: &[solid], revision, handle: &writer_key, depth }, &mut bridge_output, effect)))?.unwrap(); cx.consume_work(work); let progress = result?; cx.consume_retained(progress)?; Ok(progress) }).unwrap();
    assert_eq!(progress.copied_items, 1);
    assert_eq!(bridge_output.as_ref().unwrap().capacity(), delivery_capacity);
    assert_eq!(delivery.output_capacity(), 0);
    delivery.begin_close();
    caller.turn(grant, |cx| { let (result, work) = cx.with_original_effect(grant, |_, effect| delivery.close_step(effect))?.unwrap(); cx.consume_work(work); let progress = result?.progress(); cx.consume_retained(progress)?; Ok(progress) }).unwrap();
    assert!(delivery.terminal_is_empty());
    drop(delivery);
    let mut cancelled = capture.with_original_certified_solid(&writer_key, |body, solid, revision, depth| Ok(StepDelivery::new(StepWriteSource { body, solids: &[solid], revision, handle: &writer_key, depth }, StepLengthUnit::Metres, 1 << 19))).unwrap();
    for _ in 0..1_000_000 {
        if cancelled.output_capacity() > 0 { break; }
        caller.turn(grant, |cx| { let (result, work) = cx.with_original_effect(grant, |_, effect| capture.with_original_certified_solid(&writer_key, |body, solid, revision, depth| cancelled.step(StepWriteSource { body, solids: &[solid], revision, handle: &writer_key, depth }, effect)))?.unwrap(); cx.consume_work(work); let result = result?; cx.consume_retained(result.progress())?; Ok(result) }).unwrap();
    }
    let cancelled_capacity = cancelled.output_capacity(); assert!(cancelled_capacity > 0 && !cancelled.ready());
    cancelled.begin_close();
    let denied = RetainedCloneGrant { maximum_release_bytes: 0, ..grant };
    let progress = caller.turn(denied, |cx| { let (result, work) = cx.with_original_effect(denied, |_, effect| cancelled.close_step(effect))?.unwrap(); cx.consume_work(work); let progress = result?.progress(); cx.consume_retained(progress)?; Ok(progress) }).unwrap();
    assert_eq!(progress, RetainedCloneProgress::default()); assert_eq!(cancelled.output_capacity(), cancelled_capacity);
    let progress = caller.turn(grant, |cx| { let (result, work) = cx.with_original_effect(grant, |_, effect| cancelled.close_step(effect))?.unwrap(); cx.consume_work(work); let progress = result?.progress(); cx.consume_retained(progress)?; Ok(progress) }).unwrap();
    assert_eq!(progress.released_bytes, cancelled_capacity); assert!(cancelled.terminal_is_empty());
    let progress = caller.turn(grant, |cx| { let (result, work) = cx.with_original_effect(grant, |_, effect| cancelled.close_step(effect))?.unwrap(); cx.consume_work(work); let progress = result?.progress(); cx.consume_retained(progress)?; Ok(progress) }).unwrap();
    assert_eq!(progress, RetainedCloneProgress::default()); drop(cancelled);
    let cases = include_str!("iso-step-delivery.tsv").lines().map(|line| line.split_once('\t').unwrap()).collect::<Vec<_>>();
    assert_eq!(cases, [("release-denied", "pending"), ("limit-exceeded", "refused"), ("complete", "transferred"), ("cancel", "closed")]);
    let mut limited = capture.with_original_certified_solid(&writer_key, |body, solid, revision, depth| Ok(StepDelivery::new(StepWriteSource { body, solids: &[solid], revision, handle: &writer_key, depth }, StepLengthUnit::Metres, 1))).unwrap();
    let mut refused = false;
    for _ in 0..1_000_000 {
        let demand = capture.with_original_certified_solid(&writer_key, |body, solid, revision, depth| limited.demand(StepWriteSource { body, solids: &[solid], revision, handle: &writer_key, depth })).unwrap();
        let result = caller.turn(grant, |cx| { let (result, work) = cx.with_original_effect(grant, |_, effect| capture.with_original_certified_solid(&writer_key, |body, solid, revision, depth| limited.step(StepWriteSource { body, solids: &[solid], revision, handle: &writer_key, depth }, effect)))?.unwrap(); cx.consume_work(work); let result = result?; cx.consume_retained(result.progress())?; Ok(result) }).unwrap();
        if matches!(result, StepDeliveryStep::Refused(_)) { assert_eq!((demand.capacity_bytes, demand.release_bytes), (0, 0)); refused = true; break; }
    }
    assert!(refused); assert_eq!(limited.output_capacity(), 0);
    caller.turn(grant, |cx| { let (result, work) = cx.with_original_effect(grant, |_, effect| limited.close_step(effect))?.unwrap(); cx.consume_work(work); let progress = result?.progress(); cx.consume_retained(progress)?; Ok(progress) }).unwrap();
    assert!(limited.terminal_is_empty()); drop(limited);
    let mut writer = make_writer();
    for _ in 0..1_000_000 {
        if writer.ready() { break; }
        let (step, heap) = semio_framework_trace::observe_heap_allocations_on_this_thread(|| caller.turn(grant, |cx| {
            let (step, work) = cx.with_original_effect(cx.retained_grant(), |_, effect| {
                capture.with_original_certified_solid(&writer_key, |body, solid, revision, depth| {
                    writer.step(StepWriteSource { body, solids: &[solid], revision, handle: &writer_key, depth }, effect)
                })
            })?.unwrap();
            let progress = step?;
            cx.consume_work(work);
            cx.consume_retained(progress)?;
            Ok(progress)
        }));
        let progress = step.unwrap();
        assert_eq!(progress, caller.receipt());
        assert!(progress.fits(grant));
        assert_eq!((heap.requested_bytes, heap.released_bytes), (progress.retained_capacity_bytes, progress.released_bytes));
        assert_ne!(progress, RetainedCloneProgress::default());
    }
    assert!(writer.ready());
    let mut output = capture.with_original_certified_solid(&writer_key, |body, solid, revision, depth| {
        writer.take_output(StepWriteSource { body, solids: &[solid], revision, handle: &writer_key, depth })
    }).unwrap();
    assert_eq!(bridge_output.as_ref().unwrap(), &output);
    assert!(output.contains("FILE_SCHEMA(('CONFIG_CONTROL_DESIGN'))"));
    assert!(output.contains("SI_UNIT($,.METRE.)"));
    let reconstructed = semio_s_artifact_stdio_step_geometry::geometry::read_step(&output).unwrap();
    assert_eq!(reconstructed.solids.len(), 1);
    assert!(!reconstructed.vertices.is_empty());
    let mut actual = [f64::INFINITY, f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY];
    for (_, vertex) in reconstructed.vertices.iter() {
        for (axis, coordinate) in [vertex.position.x, vertex.position.y, vertex.position.z].into_iter().enumerate() {
            actual[axis] = actual[axis].min(coordinate);
            actual[axis + 3] = actual[axis + 3].max(coordinate);
        }
    }
    let expected = [0.0, 0.0, 0.0, dimensions[0], dimensions[2], dimensions[1]];
    for (got, want) in actual.into_iter().zip(expected) { assert!((got - want).abs() < 1e-8, "vertex bounds {actual:?}"); }
    if write_witness {
        if let Some(path) = std::env::var_os("SEMIO_ISO_STEP_WITNESS_OUTPUT") {
            std::fs::write(path, output.as_bytes()).unwrap();
        }
    }
    writer.begin_close();
    assert_eq!(paid_writer_close(&mut writer, &mut caller, grant).released_bytes, 0);
    assert!(writer.terminal_is_empty());
    assert_eq!(paid_writer_close(&mut writer, &mut caller, grant), RetainedCloneProgress::default());
    drop(writer);
    for text in [&mut output, bridge_output.as_mut().unwrap(), &mut writer_key] {
        let (step, heap) = semio_framework_trace::observe_heap_allocations_on_this_thread(|| caller.turn(grant, |cx| {
            let (step, work) = cx.with_original_effect(cx.retained_grant(), |_, effect| {
                assert!(effect.performed(1)?);
                let released_bytes = text.capacity();
                drop(std::mem::take(text));
                Ok::<_, semio_framework_value::ValueError>(RetainedCloneProgress { copied_items: 1, released_bytes, ..Default::default() })
            })?.unwrap();
            let progress = step?;
            cx.consume_work(work);
            cx.consume_retained(progress)?;
            Ok(progress)
        }));
        let progress = step.unwrap();
        assert_eq!(progress, caller.receipt());
        assert!(progress.fits(grant));
        assert_eq!((heap.requested_bytes, heap.released_bytes), (progress.retained_capacity_bytes, progress.released_bytes));
    }
    for _ in 0..100_000 {
        if capture.terminal_is_empty() { break; }
        let (step, heap) = semio_framework_trace::observe_heap_allocations_on_this_thread(|| caller.turn(grant, |cx| {
            let (step, work) = cx.with_original_effect(cx.retained_grant(), |_, effect| capture.close_step(effect))?.unwrap();
            let progress = step?.progress();
            cx.consume_work(work);
            cx.consume_retained(progress)?;
            Ok(progress)
        }));
        let progress = step.unwrap();
        assert_eq!(progress, caller.receipt());
        assert!(progress.fits(grant));
        assert_eq!((heap.requested_bytes, heap.released_bytes), (progress.retained_capacity_bytes, progress.released_bytes));
        assert_ne!(progress, RetainedCloneProgress::default());
    }
    assert!(capture.terminal_is_empty());
    drop(capture);
    drop(constructor);
    eprintln!("STEP lifetime stock {stock:?}; cumulative before caller retirement {:?}", caller.cumulative_receipt());
    caller.retire(grant);
}

fn paid_writer_close(writer: &mut semio_s_artifact_stdio_step_geometry::geometry::StepWrite, caller: &mut OriginalJobFixtureCaller, grant: RetainedCloneGrant) -> RetainedCloneProgress {
    let (step, heap) = semio_framework_trace::observe_heap_allocations_on_this_thread(|| caller.turn(grant, |cx| {
        let (step, work) = cx.with_original_effect(cx.retained_grant(), |_, effect| writer.close_step(effect))?.unwrap();
        let progress = step?.progress();
        cx.consume_work(work);
        cx.consume_retained(progress)?;
        Ok(progress)
    }));
    let progress = step.unwrap();
    assert_eq!(progress, caller.receipt());
        assert!(progress.fits(grant));
    assert_eq!((heap.requested_bytes, heap.released_bytes), (progress.retained_capacity_bytes, progress.released_bytes));
    progress
}

#[test]
fn paid_box_publication_original_cancellation_phases() {
    use semio_s_spatial_kernel_semio_session::{BoxSessionPublication, BoxSessionTopology};
    let values: Vec<f64> = include_str!("iso-box.tsv").split_whitespace().map(|value| value.parse().unwrap()).collect();
    let xyz = [values[0], values[1], values[2]];
    let stock = RetainedCloneGrant { maximum_items: 65_536, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 24, maximum_release_bytes: 1 << 19, maximum_depth: 4096 };
    for phase in ["keys", "key-allocated", "staged", "published", "ready"] {
        let mut caller = OriginalJobFixtureCaller::admit(OperationId(9413), Generation(1), stock, || Some(1000), 1500, 50_000_000);
        let mut topology = caller.turn(stock, |cx| BoxSessionTopology::admit(&(), xyz, cx)).unwrap().unwrap();
        for _ in 0..100_000 { if caller.turn(stock, |cx| topology.step(cx)).unwrap() { break; } }
        assert_eq!(topology.phase(), "ready");
        let (mut capture, mut solid, mut source) = (None, None, None);
        assert!(caller.turn(stock, |cx| topology.take(&mut capture, &mut solid, &mut source, cx)).unwrap());
        assert!(topology.terminal_is_empty()); drop(topology);
        let mut publication = caller.turn(stock, |cx| BoxSessionPublication::admit(&mut capture, &mut solid, &mut source, cx)).unwrap().unwrap();
        for _ in 0..100_000 { if publication.phase() == phase { break; } caller.turn(stock, |cx| publication.step(cx)).unwrap(); }
        assert_eq!(publication.phase(), phase);
        caller.cancel().cancel_now(); publication.begin_close();
        for _ in 0..100_000 { if publication.terminal_is_empty() { break; } caller.turn(stock, |cx| publication.close_step(cx)).unwrap(); }
        assert!(publication.terminal_is_empty()); drop(publication); caller.retire(stock);
    }
}

#[test]
fn paid_box_cancel_between_topology_and_publication() {
    assert!(include_str!("../../../../../../🔨️modules/🌐️spatial-kernel/⚙️engine/🧠️semio/🌊️session/🏗️box-publication/🧪️tests/🔣️.json").contains("\"handoffCancellation\": \"close-only\""));
    use semio_s_spatial_kernel_semio_session::{BoxSessionPublication, BoxSessionTopology};
    let xyz: Vec<f64> = include_str!("iso-box.tsv").split_whitespace().map(|value| value.parse().unwrap()).collect();
    let stock = RetainedCloneGrant { maximum_items: 65_536, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 24, maximum_release_bytes: 1 << 19, maximum_depth: 4096 };
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(9414), Generation(1), stock, || Some(1000), 1500, 50_000_000);
    let mut topology = caller.turn(stock, |cx| BoxSessionTopology::admit(&(), [xyz[0], xyz[1], xyz[2]], cx)).unwrap().unwrap();
    for _ in 0..100_000 { if caller.turn(stock, |cx| topology.step(cx)).unwrap() { break; } }
    let (mut capture, mut solid, mut source) = (None, None, None);
    assert!(caller.turn(stock, |cx| topology.take(&mut capture, &mut solid, &mut source, cx)).unwrap());
    assert!(topology.terminal_is_empty()); drop(topology); caller.cancel().cancel_now();
    let denied = RetainedCloneGrant { maximum_items: 0, ..stock };
    assert!(caller.turn(denied, |cx| BoxSessionPublication::admit_close(&mut capture, &mut solid, &mut source, cx)).unwrap().is_none());
    assert!(capture.is_some() && solid.is_some() && source.is_some());
    let mut foreign = OriginalJobFixtureCaller::admit(OperationId(9415), Generation(1), stock, || Some(1000), 1500, 50_000_000);
    assert!(foreign.turn(stock, |cx| BoxSessionPublication::admit_close(&mut capture, &mut solid, &mut source, cx)).is_err()); foreign.retire(stock);
    let mut publication = caller.turn(stock, |cx| BoxSessionPublication::admit_close(&mut capture, &mut solid, &mut source, cx)).unwrap().unwrap();
    assert!(capture.is_none() && solid.is_none() && source.is_none());
    for _ in 0..100_000 { if publication.terminal_is_empty() { break; } caller.turn(stock, |cx| publication.close_step(cx)).unwrap(); }
    assert!(publication.terminal_is_empty()); drop(publication); caller.retire(stock);
}

#[test]
fn paid_box_cancel_between_publication_and_writer() {
    assert!(include_str!("../../../../../../🔨️modules/🌐️spatial-kernel/⚙️engine/🧠️semio/🌊️session/🏗️box-publication/🧪️tests/🔣️.json").contains("\"publishedHandoffCancellation\": \"close-only\""));
    use semio_s_spatial_kernel_semio_session::{BoxSessionPublication, BoxSessionTopology};
    let xyz: Vec<f64> = include_str!("iso-box.tsv").split_whitespace().map(|value| value.parse().unwrap()).collect();
    let stock = RetainedCloneGrant { maximum_items: 65_536, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 24, maximum_release_bytes: 1 << 19, maximum_depth: 4096 };
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(9416), Generation(1), stock, || Some(1000), 1500, 50_000_000);
    let mut topology = caller.turn(stock, |cx| BoxSessionTopology::admit(&(), [xyz[0], xyz[1], xyz[2]], cx)).unwrap().unwrap();
    for _ in 0..100_000 { if caller.turn(stock, |cx| topology.step(cx)).unwrap() { break; } }
    let (mut capture, mut solid, mut source) = (None, None, None);
    assert!(caller.turn(stock, |cx| topology.take(&mut capture, &mut solid, &mut source, cx)).unwrap()); drop(topology);
    let mut publication = caller.turn(stock, |cx| BoxSessionPublication::admit(&mut capture, &mut solid, &mut source, cx)).unwrap().unwrap();
    for _ in 0..100_000 { if caller.turn(stock, |cx| publication.step(cx)).unwrap() { break; } }
    let mut key = None;
    assert!(caller.turn(stock, |cx| publication.take(&mut capture, &mut key, &mut source, cx)).unwrap()); drop(publication);
    caller.cancel().cancel_now();
    let denied = RetainedCloneGrant { maximum_items: 0, ..stock };
    assert!(caller.turn(denied, |cx| BoxSessionPublication::admit_published_close(&mut capture, &mut key, &mut source, cx)).unwrap().is_none());
    assert!(capture.is_some() && key.is_some() && source.is_some());
    let mut foreign = OriginalJobFixtureCaller::admit(OperationId(9417), Generation(1), stock, || Some(1000), 1500, 50_000_000);
    assert!(foreign.turn(stock, |cx| BoxSessionPublication::admit_published_close(&mut capture, &mut key, &mut source, cx)).is_err()); foreign.retire(stock);
    let mut owner = caller.turn(stock, |cx| BoxSessionPublication::admit_published_close(&mut capture, &mut key, &mut source, cx)).unwrap().unwrap();
    assert!(capture.is_none() && key.is_none() && source.is_none());
    for _ in 0..100_000 { if owner.terminal_is_empty() { break; } caller.turn(stock, |cx| owner.close_step(cx)).unwrap(); }
    assert!(owner.terminal_is_empty()); drop(owner); caller.retire(stock);
}

#[test]
fn paid_box_certified_session_writes_and_closes() {
    assert!(include_str!("../../../../../../🔨️modules/🌐️spatial-kernel/⚙️engine/🧠️semio/🌊️session/🏗️box-publication/🧪️tests/🔣️.json").contains("\"writerCancelAfter\""));
    use semio_s_spatial_kernel_semio_session::{BoxSessionPublication, BoxSessionTopology};
    use semio_s_artifact_stdio_step_geometry::geometry::StepSessionDelivery;
    let dimensions: Vec<f64> = include_str!("iso-box.tsv").split_whitespace().map(|value| value.parse().unwrap()).collect();
    let xyz = [dimensions[0], dimensions[2], dimensions[1]];
    let grant = RetainedCloneGrant { maximum_items: 64, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 24, maximum_release_bytes: 1 << 19, maximum_depth: 4096 };
    let stock = RetainedCloneGrant { maximum_items: 65_536, ..grant };
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(9418), Generation(1), stock, || Some(1000), 1500, 50_000_000);
    let mut topology = caller.turn(grant, |cx| BoxSessionTopology::admit(&(), [xyz[0], xyz[1], xyz[2]], cx)).unwrap().unwrap();
    for _ in 0..100_000 { if caller.turn(grant, |cx| topology.step(cx)).unwrap() { break; } }
    let (mut capture, mut solid, mut source) = (None, None, None);
    assert!(caller.turn(grant, |cx| topology.take(&mut capture, &mut solid, &mut source, cx)).unwrap()); drop(topology);
    let mut publication = caller.turn(grant, |cx| BoxSessionPublication::admit(&mut capture, &mut solid, &mut source, cx)).unwrap().unwrap();
    for _ in 0..100_000 { if caller.turn(grant, |cx| publication.step(cx)).unwrap() { break; } }
    let mut key = None;
    assert!(caller.turn(grant, |cx| publication.take(&mut capture, &mut key, &mut source, cx)).unwrap()); drop(publication);
    let denied = RetainedCloneGrant { maximum_items: 0, ..grant };
    assert!(caller.turn(denied, |cx| StepSessionDelivery::admit(&mut capture, &mut key, &mut source, 1 << 18, cx)).unwrap().is_none());
    assert!(capture.is_some() && key.is_some() && source.is_some());
    let mut owner = caller.turn(grant, |cx| StepSessionDelivery::admit(&mut capture, &mut key, &mut source, 1 << 18, cx)).unwrap().unwrap();
    let mut foreign = OriginalJobFixtureCaller::admit(OperationId(9419), Generation(1), stock, || Some(1000), 1500, 50_000_000);
    assert!(foreign.turn(grant, |cx| owner.step(cx)).is_err()); foreign.retire(grant);
    for _ in 0..100_000 { if caller.turn(grant, |cx| owner.step(cx)).unwrap() { break; } }
    let mut output = None;
    assert!(!caller.turn(denied, |cx| owner.take(&mut output, cx)).unwrap());
    assert!(caller.turn(grant, |cx| owner.take(&mut output, cx)).unwrap());
    let mut output = output.unwrap(); assert!(output.contains("FILE_SCHEMA(('CONFIG_CONTROL_DESIGN'))"));
    let body = semio_s_artifact_stdio_step_geometry::geometry::read_step(&output).unwrap();
    assert_eq!(body.solids.len(), 1);
    let mut bounds = [f64::INFINITY, f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY];
    for (_, vertex) in body.vertices.iter() { for (axis, coordinate) in [vertex.position.x, vertex.position.y, vertex.position.z].into_iter().enumerate() { bounds[axis] = bounds[axis].min(coordinate); bounds[axis + 3] = bounds[axis + 3].max(coordinate); } }
    for (got, expected) in bounds.into_iter().zip([0.0, 0.0, 0.0, xyz[0], xyz[1], xyz[2]]) { assert!((got - expected).abs() < 1e-8); }
    if let Some(path) = std::env::var_os("SEMIO_ISO_SESSION_OUTPUT") {
        let mut workspace = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        while !workspace.join(".🧬semio").is_dir() { assert!(workspace.pop()); }
        std::fs::write(workspace.join(path), output.as_bytes()).unwrap();
    }
    owner.begin_close();
    for _ in 0..100_000 { if owner.terminal_is_empty() { break; } caller.turn(grant, |cx| owner.close_step(cx)).unwrap(); }
    assert!(owner.terminal_is_empty()); drop(owner);
    caller.turn(grant, |cx| { let (result, work) = cx.with_original_effect(grant, |_, effect| { if !effect.performed(1)? { return Ok(RetainedCloneProgress::default()); } let released_bytes = output.capacity(); drop(std::mem::take(&mut output)); Ok::<_, semio_framework_value::ValueError>(RetainedCloneProgress { copied_items: 1, released_bytes, ..Default::default() }) })?.unwrap(); cx.consume_work(work); let progress = result?; cx.consume_retained(progress)?; Ok(()) }).unwrap();
    caller.retire(grant);
    for steps in [0, 1, 32, 100_000] {
        let mut caller = OriginalJobFixtureCaller::admit(OperationId(9420 + steps), Generation(1), stock, || Some(1000), 1500, 50_000_000);
        let mut topology = caller.turn(grant, |cx| BoxSessionTopology::admit(&(), [xyz[0], xyz[1], xyz[2]], cx)).unwrap().unwrap();
        for _ in 0..100_000 { if caller.turn(grant, |cx| topology.step(cx)).unwrap() { break; } }
        let (mut capture, mut solid, mut source) = (None, None, None);
        assert!(caller.turn(grant, |cx| topology.take(&mut capture, &mut solid, &mut source, cx)).unwrap()); drop(topology);
        let mut publication = caller.turn(grant, |cx| BoxSessionPublication::admit(&mut capture, &mut solid, &mut source, cx)).unwrap().unwrap();
        for _ in 0..100_000 { if caller.turn(grant, |cx| publication.step(cx)).unwrap() { break; } }
        let mut key = None; assert!(caller.turn(grant, |cx| publication.take(&mut capture, &mut key, &mut source, cx)).unwrap()); drop(publication);
        let mut owner = caller.turn(grant, |cx| StepSessionDelivery::admit(&mut capture, &mut key, &mut source, 1 << 18, cx)).unwrap().unwrap();
        let mut ready = false;
        for _ in 0..steps { if caller.turn(grant, |cx| owner.step(cx)).unwrap() { ready = true; break; } }
        if steps == 100_000 { assert!(ready); }
        caller.cancel().cancel_now(); owner.begin_close();
        assert!(!caller.turn(denied, |cx| owner.close_step(cx)).unwrap());
        for _ in 0..100_000 { if owner.terminal_is_empty() { break; } caller.turn(grant, |cx| owner.close_step(cx)).unwrap(); }
        assert!(owner.terminal_is_empty()); drop(owner); caller.retire(grant);
    }
}
