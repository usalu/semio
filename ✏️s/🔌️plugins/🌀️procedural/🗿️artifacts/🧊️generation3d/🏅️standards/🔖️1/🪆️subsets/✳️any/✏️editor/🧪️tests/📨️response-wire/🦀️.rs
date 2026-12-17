//! 🧪️ Large tessellation response command wire laws.
use semio_s_artifact_procedural_3d_editor::{Generation3dCommand, Generation3dPlayApp};
use semio_framework_value::{RetainedCloneGrant, retained_clone::RetainedCloneStep};
use semio_plugin::ArtifactEditor;
use semio_os_kernel as protocol;

fn cold<R>(run: impl FnOnce(&mut semio_framework_value::RetainedAllocationEffect<'_>) -> R) -> R {
    let grant = RetainedCloneGrant { maximum_items: 1 << 20, maximum_copy_bytes: 1 << 28, maximum_capacity_bytes: 1 << 28, maximum_release_bytes: 1 << 28, maximum_depth: 4096 };
    semio_framework_value::AuthoringWallet::new(grant, 1 << 20).run_invoked(grant, 1 << 16, run).expect("fixture wallet").expect("fixture grant").output
}

#[test]
fn tessellation_response_borrowed_wire_matches_the_typed_command() {
    use semio_framework_dsl_record::{BorrowedDslVariants, native_encoding::{FieldProjectionSource, FieldProjectionView}};
    use semio_framework_value::{DslValue, ValueError};
    use semio_os_store_operation_wire::{ArtifactPreparedOperationCursor, ArtifactPreparedOperationSource};
    use protocol::OpBinary;
    struct Projected<'a>(&'a Generation3dCommand);
    impl FieldProjectionSource for Projected<'_> {
        fn projection_view(&self, path: &[usize]) -> Result<FieldProjectionView<'_>, ValueError> { self.0.projected_borrowed_variant_view(path) }
        fn projection_key(&self, path: &[usize], index: usize) -> Result<&str, ValueError> { self.0.projected_borrowed_variant_key(path, index) }
    }
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧪️response-wire.json")).unwrap();
    let vertices = fixture["triangles"].as_u64().unwrap() as usize * 3;
    assert_eq!(vertices, fixture["vertices"].as_u64().unwrap() as usize);
    assert_eq!(vertices * 3, fixture["positionValues"].as_u64().unwrap() as usize);
    assert_eq!((0..vertices).sum::<usize>(), fixture["indexSum"].as_u64().unwrap() as usize);
    let positions = DslValue::Array((0..vertices * 3).map(|i| DslValue::Number(semio_framework_value::Number::Float(if i % 9 == 3 || i % 9 == 7 { 1.0 } else { 0.0 }))).collect());
    let indices = DslValue::Array((0..vertices).map(|i| DslValue::Number(semio_framework_value::Number::UInt(i as u64))).collect());
    let output = DslValue::Object(vec![("done".into(), DslValue::Bool(true)), ("cancellable".into(), DslValue::Bool(false)), ("phase".into(), DslValue::String("complete".into())), ("handle".into(), DslValue::String("brep:fixture".into())), ("mesh".into(), DslValue::Object(vec![("positions".into(), positions), ("indices".into(), indices)]))]);
    let command = Generation3dCommand::FlowTessellateResolve(semio_s_artifact_procedural_3d_preview_eval::FlowTessellateResolve { window_id: "preview".into(), window_kind_id: "preview".into(), node_hash: 9, handle: "brep:fixture".into(), tolerance: 0.05, output, fault: None, original_input: None, input_valid: true });
    let expected = command.encode_op().unwrap();
    assert!(expected.len() >= fixture["minimumWireBytes"].as_u64().unwrap() as usize);
    assert!(expected.len() <= fixture["maximumWireBytes"].as_u64().unwrap() as usize);
    let (_, ordinal, spec) = command.projected_borrowed_variant_identity();
    let projected = Projected(&command);
    let mut cursor = ArtifactPreparedOperationCursor::default();
    let mut actual = Vec::new();
    let mut scratch = [0; 64];
    for _ in 0..500_000 {
        if cursor.complete { break; }
        let (progress, heap) = semio_framework_trace::observe_heap_allocations_on_this_thread(|| cold(|effect| cursor.advance(ArtifactPreparedOperationSource::Pack { tag: ordinal as u64, body: &projected, spec }, &mut scratch, effect).unwrap()));
        assert_eq!((heap.requested_bytes, heap.released_bytes), (progress.retained_capacity_bytes, progress.released_bytes));
        actual.extend_from_slice(&scratch[..progress.written_bytes]);
    }
    assert!(cursor.complete);
    assert_eq!(actual, expected);
    for _ in 0..500_000 {
        if cursor.closed { break; }
        let (progress, heap) = semio_framework_trace::observe_heap_allocations_on_this_thread(|| cold(|effect| cursor.close(effect).unwrap()));
        assert_eq!((heap.requested_bytes, heap.released_bytes), (progress.retained_capacity_bytes, progress.released_bytes));
    }
    assert!(cursor.closed);
}

#[test]
fn actual_tessellation_response_factory_preserves_large_wire_and_receipts() {
    use protocol::OpBinary;
    use semio_framework_job::{default_now_us, Generation, OperationId, OriginalConstructionAdmission, OriginalJobDecodeOwner, OriginalJobFixtureCaller, OriginalTurnFailure, StepContext};
    use semio_framework_value::{DslValue, Number, RetirementDemand, ValueError, retirement::RetireOwned, retained_clone::RetainedCloneClose};
    use semio_plugin_job::original_steps::{begun, retired, retired_poll, receipt};
    const G: RetainedCloneGrant = RetainedCloneGrant { maximum_items: 64, maximum_copy_bytes: 32768, maximum_capacity_bytes: 1 << 24, maximum_release_bytes: 1 << 20, maximum_depth: 64 };
    fn event<T>(caller: &mut OriginalJobFixtureCaller, decoder: &mut OriginalJobDecodeOwner, run: impl FnOnce(&mut StepContext<'_>) -> Result<T, OriginalTurnFailure>) -> T {
        let (result, heap) = semio_framework_trace::observe_heap_allocations_on_this_thread(|| caller.turn_with_decoder(G, decoder, run));
        let receipt = caller.receipt();
        assert_eq!((heap.requested_bytes, heap.released_bytes), (receipt.retained_capacity_bytes, receipt.released_bytes));
        result.unwrap()
    }
    fn retire<T: RetireOwned>(caller: &mut OriginalJobFixtureCaller, decoder: &mut OriginalJobDecodeOwner, mut value: Option<T>) {
        let mut close = RetainedCloneClose::default();
        for _ in 0..500_000 {
            if value.is_none() && close.is_empty() { return; }
            let d = if close.is_empty() { close.next_owner_demands::<T>(true, &None, G.maximum_copy_bytes).unwrap() } else { close.demands(G.maximum_copy_bytes).unwrap() };
            event(caller, decoder, |cx| cx.with_original_retirement(|cx| {
                if close.is_empty() { begun(cx, d, |effect| close.begin_granted(&mut value, effect))?; }
                else { retired_poll(cx, d, |effect| close.step_granted(G.maximum_copy_bytes, effect))?; }
                Ok(())
            }));
        }
        panic!("reply owner did not retire")
    }
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧪️response-wire.json")).unwrap();
    let vertices = fixture["triangles"].as_u64().unwrap() as usize * 3;
    assert_eq!(vertices, fixture["vertices"].as_u64().unwrap() as usize);
    assert_eq!(vertices * 3, fixture["positionValues"].as_u64().unwrap() as usize);
    assert_eq!((0..vertices).sum::<usize>(), fixture["indexSum"].as_u64().unwrap() as usize);
    let positions = DslValue::Array((0..vertices * 3).map(|i| DslValue::Number(Number::Float(if i % 9 == 3 || i % 9 == 7 { 1.0 } else { 0.0 }))).collect());
    let indices = DslValue::Array((0..vertices).map(|i| DslValue::Number(Number::UInt(i as u64))).collect());
    let mesh = DslValue::Object(vec![("positions".into(), positions), ("indices".into(), indices)]);
    let output = DslValue::Object(vec![("done".into(), DslValue::Bool(true)), ("cancellable".into(), DslValue::Bool(false)), ("phase".into(), DslValue::String("complete".into())), ("handle".into(), DslValue::String("brep:fixture".into())), ("mesh".into(), mesh)]);
    let mut args = Some(DslValue::Object(vec![("windowId".into(), DslValue::String("preview".into())), ("windowKindId".into(), DslValue::String("world3d".into())), ("nodeHash".into(), DslValue::Number(Number::UInt(9))), ("handle".into(), DslValue::String("brep:fixture".into())), ("tolerance".into(), DslValue::Number(Number::Float(0.05))), ("output".into(), output)]));
    let mut fault = None;
    let factory = <Generation3dPlayApp as ArtifactEditor>::original_action_command_producer().unwrap();
    let birth_demand = factory.birth_demands().unwrap();
    let frame_bytes = birth_demand.capacity_bytes;
    assert!(birth_demand.copy_bytes <= G.maximum_copy_bytes && birth_demand.capacity_bytes <= G.maximum_capacity_bytes && birth_demand.depth <= G.maximum_depth, "factory birth quote {birth_demand:?}");
    let stock = RetainedCloneGrant { maximum_items: 1 << 30, maximum_copy_bytes: 1 << 30, maximum_capacity_bytes: 1 << 29, maximum_release_bytes: 1 << 29, maximum_depth: 64 };
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(731), Generation(1), stock, default_now_us, u64::MAX, 1 << 30);
    let mut decoder = OriginalJobDecodeOwner::empty();
    let mut admission = OriginalConstructionAdmission::default();
    let mut owner = None;
    for _ in 0..128 { if event(&mut caller, &mut decoder, |cx| factory.admit(cx, &mut admission, &mut owner)) { break; } }
    assert!(owner.is_some(), "factory birth did not settle: demand={birth_demand:?}, last receipt={:?}", caller.receipt());
    let action = fixture["action"].as_str().unwrap();
    let turn_limit = (vertices * 4).saturating_mul(48).saturating_add(131_072);
    let (mut progressing_turns, mut business_turns, mut quiet_turns) = (0usize, 0usize, 0usize);
    for _ in 0..turn_limit {
        if owner.as_ref().unwrap().ready() { break; }
        let d = owner.as_ref().unwrap().demands(action, &args, &fault, G.maximum_copy_bytes).unwrap();
        assert!(d.copy_bytes <= G.maximum_copy_bytes && d.depth <= G.maximum_depth);
        let (before, after) = event(&mut caller, &mut decoder, |cx| {
            let before = cx.retained_progress();
            owner.as_mut().unwrap().advance(action, &mut args, &mut fault, cx)?;
            Ok((before, cx.retained_progress()))
        });
        business_turns += usize::from(before != after);
        if caller.receipt() == Default::default() { quiet_turns += 1; } else { progressing_turns += 1; quiet_turns = 0; }
        if quiet_turns == 1_000 { break; }
    }
    assert!(owner.as_ref().unwrap().ready(), "producer stalled: demand={:?}, receipt={:?}, remaining={:?}, fuel={}, args_present={}, turn_limit={}, progressing_turns={}, business_turns={}, quiet_turns={}", owner.as_ref().unwrap().demands(action, &args, &fault, G.maximum_copy_bytes), caller.receipt(), caller.remaining_grant(), caller.fuel_remaining(), args.is_some(), turn_limit, progressing_turns, business_turns, quiet_turns);
    let (mut command, mut wire) = (None, None);
    for _ in 0..128 { if event(&mut caller, &mut decoder, |cx| owner.as_mut().unwrap().take_into(&mut command, &mut wire, cx)) { break; } }
    let expected = command.as_ref().unwrap().encode_op().unwrap();
    assert!(expected.len() >= fixture["minimumWireBytes"].as_u64().unwrap() as usize);
    let mut actual = Vec::new();
    for i in 0..wire.as_ref().unwrap().page_count() { actual.extend_from_slice(wire.as_ref().unwrap().page(i).unwrap()); }
    assert_eq!(actual, expected);
    for _ in 0..500_000 { if owner.as_ref().unwrap().terminal_is_empty() { break; } event(&mut caller, &mut decoder, |cx| cx.with_original_retirement(|cx| owner.as_mut().unwrap().close_step(cx))); }
    assert!(owner.as_ref().unwrap().terminal_is_empty());
    event(&mut caller, &mut decoder, |cx| cx.with_original_retirement(|cx| {
        let d = RetirementDemand { release_bytes: frame_bytes, depth: 1, ..Default::default() };
        retired(cx, d, |effect| { if !effect.performed(1)? { return Err(ValueError::invariant("owner release was not funded")); } owner.take(); Ok(RetainedCloneStep::Complete(receipt(d))) })?;
        Ok(())
    }));
    retire(&mut caller, &mut decoder, args);
    retire(&mut caller, &mut decoder, command);
    retire(&mut caller, &mut decoder, wire);
    while !admission.terminal_is_empty() { event(&mut caller, &mut decoder, |cx| cx.with_original_retirement(|cx| admission.close_step(cx).map(|_| ()))); }
    let decoder_grant = RetainedCloneGrant { maximum_items: 2, ..G };
    while !decoder.terminal_is_empty() { caller.turn(decoder_grant, |cx| cx.with_original_retirement(|cx| decoder.close_on_source(cx).map(|_| ()))).unwrap(); }
    caller.retire(G);
}
