//! 🧪️ A same-owner accepted tree fixture feeds the actual nonempty paid roster producer without asserting GPU acceptance.
use super::*;
use semio_framework_job::{OriginalJobFixtureCaller,OperationId,Generation};
use semio_framework_value::RetainedCloneGrant;
#[cfg(feature = "host-plumbing-law")]
use semio_framework_value::RetireOwned;
#[cfg(feature = "host-plumbing-law")]
use semio_framework_trace::observe_heap_allocations_on_this_thread as observe;
fn clock()->Option<u64>{Some(1000)}

#[test]
fn presenter_slice_spends_available_fuel_and_retires_donated_output_after_input_changes() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../🧪️tests/🧫️fixtures/🧊️wgpu/🎬️media-slots/🎟️collect/🔣️.json")).unwrap();
    let law = &fixture["presenterSlice"];
    let policy: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../🔌️plugin/🧪️testing/🎟️caller/🧪️tests/🧫️fixtures/🎟️caller.json")).unwrap();
    let stock: RetainedCloneGrant = serde_json::from_value(policy["grant"].clone()).unwrap();
    let mut caller = OriginalJobFixtureCaller::admit(
        OperationId(policy["operation"].as_u64().unwrap()), Generation(policy["generation"].as_u64().unwrap()),
        stock, clock, policy["deadlineUs"].as_u64().unwrap(), policy["fuel"].as_u64().unwrap(),
    );
    let mut engine = Ui::new(semio_ui_locale::Locale::En);
    let mut roster = OriginalPresentedRoster::default();
    let mut source = PresentedRosterSource { bodies: &[], surfaces: &[], owners: &[], panels: &[], docks: &[], blocked: false };
    let mut output = Vec::new();
    caller.turn(stock, |cx| {
        let before = (cx.retained_progress(), cx.fuel_remaining());
        let maximum_items = law["unfundedItems"].as_u64().unwrap() as usize;
        assert!(!cx.with_retained_loan(RetainedCloneGrant { maximum_items, ..stock }, |cx| {
            roster.advance_batch(&source, &mut engine, &mut output, cx)
        })?);
        assert_eq!(before, (cx.retained_progress(), cx.fuel_remaining()));

        let slice_fuel = law["firstSliceFuel"].as_u64().unwrap();
        cx.with_original_work_loan(slice_fuel, cx.deadline_us(), |cx| {
            assert!(!roster.advance_batch(&source, &mut engine, &mut output, cx)?);
            assert!(cx.fuel_exhausted());
            Ok(())
        })?;
        assert_eq!(cx.retained_progress().copied_items - before.0.copied_items, law["firstSliceItems"].as_u64().unwrap() as usize);
        assert_eq!(before.1 - cx.fuel_remaining(), slice_fuel);

        let mut settled_handback = false;
        while !roster.output_donated() {
            assert!(!roster.advance(&source, &mut engine, &mut output, cx)?);
            if roster.phase == 13 {
                settled_handback = roster.measure.as_ref().is_some_and(RetainedCloneSource::terminal_is_empty);
            }
            assert!(!cx.should_yield());
        }
        source.blocked = true;
        while !roster.advance_batch(&source, &mut engine, &mut output, cx)? {
            assert!(!cx.should_yield());
        }
        assert!(roster.terminal_is_empty());
        assert!(settled_handback);
        let reference = serde_json::to_vec(&law["output"]).unwrap();
        assert_eq!(roster.measure_length, reference.len());
        assert_eq!(serde_json::to_vec(&output).unwrap(), reference);
        Ok(())
    }).unwrap();
    caller.retire(stock);
}

#[test]
fn roster_cancellation_retires_each_owned_projection_and_publication_handoff() {
    let policy: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../🔌️plugin/🧪️testing/🎟️caller/🧪️tests/🧫️fixtures/🎟️caller.json")).unwrap();
    let stock: RetainedCloneGrant = serde_json::from_value(policy["grant"].clone()).unwrap();
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../🧪️tests/🧫️fixtures/🧊️wgpu/🎬️media-slots/🎟️collect/🔣️.json")).unwrap();
    for value in fixture["handoffCancellationCuts"].as_array().unwrap() {
        let cut = value.as_str().unwrap();
        let mut caller = OriginalJobFixtureCaller::admit(OperationId(policy["operation"].as_u64().unwrap()), Generation(policy["generation"].as_u64().unwrap()), stock, clock, policy["deadlineUs"].as_u64().unwrap(), policy["fuel"].as_u64().unwrap());
        let mut engine = Ui::new(semio_ui_locale::Locale::En);
        let source = PresentedRosterSource { bodies: &[], surfaces: &[], owners: &[], panels: &[], docks: &[], blocked: false };
        let mut roster = OriginalPresentedRoster::default();
        let mut output = Vec::new();
        caller.turn(stock, |cx| {
            let mut found = false;
            for _ in 0..1000 {
                assert!(!roster.advance(&source, &mut engine, &mut output, cx)?);
                let admission = roster.measure_admission.as_ref();
                found = match cut {
                    "projectionStart" => admission.is_some_and(|a| a.phase() == "projectionStart"),
                    "projectionAnswer" => admission.is_some_and(|a| a.projection_result() == Some(true)),
                    "handoff" => roster.measure.is_some() && admission.is_some_and(|a| !a.terminal_is_empty()),
                    "authorityReturned" => roster.measure.as_ref().is_some_and(|source| !source.terminal_is_empty())
                        && roster.owners.as_ref().and_then(ControlledRetirement::original).is_some_and(|owners| owners.back.is_some()),
                    _ => false,
                };
                if found { break; }
            }
            assert!(found, "missing cancellation cut {cut}");
            let progress = cx.borrowed_original_cancel_token()?.signal_cancelled_flag_step(cx.retained_grant()).unwrap();
            cx.consume_retained(progress)?;
            cx.consume_fuel(1);
            for _ in 0..10000 {
                if roster.close_step(&mut engine, cx)? { break; }
                assert!(!cx.fuel_exhausted());
            }
            assert!(roster.terminal_is_empty(), "unretired cancellation cut {cut}");
            assert!(output.is_empty());
            Ok(())
        }).unwrap();
        caller.retire(stock);
    }
}

#[cfg(feature = "host-plumbing-law")]
fn delta(before:RetainedCloneProgress,after:RetainedCloneProgress)->RetainedCloneProgress{RetainedCloneProgress{copied_items:after.copied_items-before.copied_items,copied_bytes:after.copied_bytes-before.copied_bytes,retained_capacity_bytes:after.retained_capacity_bytes-before.retained_capacity_bytes,released_bytes:after.released_bytes-before.released_bytes}}
#[test]
#[cfg(feature = "host-plumbing-law")]
fn original_presented_roster_nonempty_same_source_system_receipts_cancellation_and_full_paid_close(){
 let law:serde_json::Value=serde_json::from_str(include_str!("../../../../../🧪️tests/🧫️fixtures/🧊️wgpu/🎬️media-slots/🎟️collect/🔣️.json")).unwrap();let accepted:serde_json::Value=serde_json::from_str(include_str!("../../../../../🧪️tests/🧫️fixtures/🎬️presented-media-slots/🔣️.json")).unwrap();let policy:serde_json::Value=serde_json::from_str(include_str!("../../../../../../../🔌️plugin/🧪️testing/🎟️caller/🧪️tests/🧫️fixtures/🎟️caller.json")).unwrap();let stock:RetainedCloneGrant=serde_json::from_value(policy["grant"].clone()).unwrap();
 for copy in [1,3,64]{for cut in [0usize,1,13,64,usize::MAX]{
  let vector=&accepted["cases"][0];let mut fixture=Some(super::super::tests::tree(super::super::tests::props(),vector));let node=fixture.as_ref().unwrap().root.unwrap();let original_params=match &fixture.as_ref().unwrap().node(node).unwrap().spec.0{UiNode::ExternalSlot(slot)=>slot.params_json.as_ptr(),_=>panic!("original media fixture node")};let mut ui=Ui::new(semio_ui_locale::Locale::En);let surface=ui.try_admit_surface("media.video.viewer").unwrap();let bodies=vec![("media.video.viewer".to_owned(),Rect::new(100.,80.,300.,300.))];let surfaces=vec![("media.video.viewer".to_owned(),surface)];let owners=vec![("media.video.viewer".to_owned(),Some(super::super::tests::owner()))];let source=PresentedRosterSource{bodies:&bodies,surfaces:&surfaces,owners:&owners,panels:&[],docks:&[],blocked:false};let(mut caller,bootstrap)=observe(||OriginalJobFixtureCaller::admit(OperationId(policy["operation"].as_u64().unwrap()),Generation(policy["generation"].as_u64().unwrap()),stock,clock,policy["deadlineUs"].as_u64().unwrap(),policy["fuel"].as_u64().unwrap()));let mut born=bootstrap.requested_bytes;let mut freed=bootstrap.released_bytes;
  caller.turn(stock,|cx|{let identity=(cx.operation(),cx.generation(),cx.clock_source()as usize,cx.deadline_us(),cx.original_recipient_identity());assert!(ui.donate_original_presented_fixture_tree(surface,&mut fixture,cx)?);assert!(fixture.is_none());let mut cursor=OriginalPresentedRoster::default();let mut output=Vec::new();let mut failure=None;
   for _ in 0..cut{let before=cx.retained_progress();let fuel=cx.fuel_remaining();let(result,heap)=observe(||cx.with_retained_loan(RetainedCloneGrant{maximum_items:0,..cx.retained_grant()},|same|{assert!(!cursor.advance(&source,&mut ui,&mut output,same)?);Ok(())}));result?;assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));assert_eq!(before,cx.retained_progress());assert_eq!(fuel,cx.fuel_remaining());let before=cx.retained_progress();let(result,heap)=observe(||cx.with_retained_loan(RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:64.min(cx.retained_grant().maximum_copy_bytes),..cx.retained_grant()},|same|cursor.advance(&source,&mut ui,&mut output,same)));let progress=delta(before,cx.retained_progress());assert_eq!((heap.requested_bytes,heap.released_bytes),(progress.retained_capacity_bytes,progress.released_bytes));born+=heap.requested_bytes;freed+=heap.released_bytes;match result{Ok(true)=>break,Ok(false)=>{},Err(original)=>{failure=Some(original);break}}assert!(!cx.fuel_exhausted())}
   if cut==usize::MAX{assert!(failure.is_none());assert_eq!(output.len(),1);let slot=&output[0];assert_eq!(slot.token,law["token"].as_str().unwrap());assert_eq!(slot.rect,serde_json::from_value::<PresentedMediaRect>(vector["expectedRect"].clone()).unwrap());assert_eq!(slot.clip,serde_json::from_value::<PresentedMediaRect>(vector["expectedClip"].clone()).unwrap());let reference=serde_json::to_vec(&output).unwrap();assert_eq!(cursor.measure_length,reference.len());let tree=ui.presented_tree("media.video.viewer",surface).unwrap();assert!(matches!(&tree.node(node).unwrap().spec.0,UiNode::ExternalSlot(slot)if slot.params_json.as_ptr()==original_params));
    let pointer=output.as_ptr();let expected=serde_json::to_value(&output).unwrap();let capacity=semio_framework_value::retirement::arc_custody::shared_retirement_allocation_bytes::<semio_renderer_wgpu_host_plumbing::render_snapshot::RenderSnapshot>();assert!(cx.retained_grant().maximum_capacity_bytes>=capacity);let(sink,heap)=observe(||semio_renderer_wgpu_host_plumbing::render_snapshot::RenderSnapshotSink::new(semio_renderer_wgpu_host_plumbing::render_snapshot::RenderSnapshot::new(0,ui_render::CursorRequest::Default,semio_ui_wgpu_hosting::cursor::SemioCursor::Default,false,None)));assert_eq!(heap.requested_bytes,capacity);born+=heap.requested_bytes;freed+=heap.released_bytes;cx.consume_retained(RetainedCloneProgress{copied_items:1,retained_capacity_bytes:heap.requested_bytes,released_bytes:heap.released_bytes,..Default::default()})?;cx.consume_fuel(1);
    let mut original=Some(semio_renderer_wgpu_host_plumbing::render_snapshot::RenderSnapshot::new(0,ui_render::CursorRequest::Default,semio_ui_wgpu_hosting::cursor::SemioCursor::Default,false,None).with_media_slots(std::mem::take(&mut output)));assert!(sink.retain_original_publication(&mut original,cx)?);assert!(original.is_none());let mut other=Some(semio_renderer_wgpu_host_plumbing::render_snapshot::RenderSnapshot::new(0,ui_render::CursorRequest::Default,semio_ui_wgpu_hosting::cursor::SemioCursor::Default,false,None));let before=cx.retained_progress();let fuel=cx.fuel_remaining();let(result,heap)=observe(||sink.retain_original_publication(&mut other,cx));assert!(!result?);assert!(other.is_some());assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));assert_eq!(cx.retained_progress(),before);assert_eq!(cx.fuel_remaining(),fuel);drop(other);
    loop{let before=cx.retained_progress();let(result,heap)=observe(||cx.with_retained_loan(RetainedCloneGrant{maximum_items:1,..cx.retained_grant()},|same|sink.publish_on_original_caller(same)));let progress=delta(before,cx.retained_progress());assert_eq!((heap.requested_bytes,heap.released_bytes),(progress.retained_capacity_bytes,progress.released_bytes));born+=heap.requested_bytes;freed+=heap.released_bytes;if result?{break}assert!(!cx.fuel_exhausted())}
    let loan=sink.acquire_output_on_original_caller(cx)?.unwrap();assert_eq!(loan.snapshot().media_slots.as_ptr(),pointer);let mut wire=semio_renderer_wgpu_host_plumbing::browser_original_output::OriginalBrowserOutput::new(semio_renderer_wgpu_host_plumbing::browser_original_output::BrowserTickOutput{presentation_generation:cx.generation().0,media_slots:semio_renderer_wgpu_host_plumbing::browser_original_output::BrowserMediaOutput::Snapshot(loan),cursor:"default",fullscreen:None,request_frame:true,next_deadline_delay_ms:None,continue_frame:true,progress:0.,quarantined:false,fault_code:None,fault_detail:None});cx.consume_retained(RetainedCloneProgress{copied_items:1,..Default::default()})?;cx.consume_fuel(1);
    loop{let before=cx.retained_progress();let(result,heap)=observe(||cx.with_retained_loan(RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:64.min(cx.retained_grant().maximum_copy_bytes),..cx.retained_grant()},|same|wire.advance(same)));let progress=delta(before,cx.retained_progress());assert_eq!((heap.requested_bytes,heap.released_bytes),(progress.retained_capacity_bytes,progress.released_bytes));born+=heap.requested_bytes;freed+=heap.released_bytes;if result?{break}assert!(!cx.fuel_exhausted())}let native:serde_json::Value=serde_json::from_slice(wire.bytes().unwrap()).unwrap();assert_eq!(native["mediaSlots"],expected);
    while !wire.terminal_is_empty(){let before=cx.retained_progress();let(result,heap)=observe(||cx.with_retained_loan(RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:copy.min(cx.retained_grant().maximum_copy_bytes),..cx.retained_grant()},|same|wire.close_step(same)));result?;let progress=delta(before,cx.retained_progress());assert_eq!((heap.requested_bytes,heap.released_bytes),(progress.retained_capacity_bytes,progress.released_bytes));born+=heap.requested_bytes;freed+=heap.released_bytes;assert!(!cx.fuel_exhausted())}assert_eq!(observe(||drop(wire)).1.released_bytes,0);
    loop{let before=cx.retained_progress();let(result,heap)=observe(||cx.with_retained_loan(RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:copy.min(cx.retained_grant().maximum_copy_bytes),..cx.retained_grant()},|same|sink.close_on_original_caller(same)));let progress=delta(before,cx.retained_progress());assert_eq!((heap.requested_bytes,heap.released_bytes),(progress.retained_capacity_bytes,progress.released_bytes));born+=heap.requested_bytes;freed+=heap.released_bytes;if result?{break}assert!(!cx.fuel_exhausted())}assert_eq!(observe(||drop(sink)).1.released_bytes,0);
}else{let grant=cx.retained_grant();let progress=cx.borrowed_original_cancel_token()?.signal_cancelled_flag_step(grant).unwrap();cx.consume_retained(progress)?;cx.consume_fuel(1)}
   while !cursor.terminal_is_empty(){let before=cx.retained_progress();let(result,heap)=observe(||cx.with_retained_loan(RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:copy.min(cx.retained_grant().maximum_copy_bytes),..cx.retained_grant()},|same|cursor.close_step(&mut ui,same)));match result{Ok(_)=>{},Err(original)=>{assert!(failure.is_none());failure=Some(original)}}let progress=delta(before,cx.retained_progress());assert_eq!((heap.requested_bytes,heap.released_bytes),(progress.retained_capacity_bytes,progress.released_bytes));born+=heap.requested_bytes;freed+=heap.released_bytes;assert!(!cx.fuel_exhausted())}assert_eq!(observe(||drop(cursor)).1.released_bytes,0);let mut output=ControlledRetirement::new((output,failure)).unwrap_or_else(|_|unreachable!());while !output.terminal_is_empty(){let before=cx.retained_progress();let(result,heap)=observe(||cx.with_retained_loan(RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:copy.min(cx.retained_grant().maximum_copy_bytes),..cx.retained_grant()},|same|{let body=same.retained_grant().maximum_copy_bytes;let demand=output.selected_demand(body)?;let _=semio_framework_job::close_original_effect_step(same,demand,|effect|output.step(body,effect))?;Ok(())}));result?;let progress=delta(before,cx.retained_progress());assert_eq!((heap.requested_bytes,heap.released_bytes),(progress.retained_capacity_bytes,progress.released_bytes));born+=heap.requested_bytes;freed+=heap.released_bytes;assert!(!cx.fuel_exhausted())}assert_eq!(observe(||drop(output)).1.released_bytes,0);assert!(ui.take_original_presented_fixture_tree(surface,&mut fixture,cx)?);assert_eq!((cx.operation(),cx.generation(),cx.clock_source()as usize,cx.deadline_us(),cx.original_recipient_identity()),identity);Ok(())}).unwrap();let(_,heap)=observe(||caller.retire(stock));born+=heap.requested_bytes;freed+=heap.released_bytes;assert_eq!(born,freed);super::super::tests::retire(fixture.take().unwrap());
 }}
}

#[test]
fn configuration_generation_is_optional_and_canonical() {
    let mut props = super::super::tests::props();
    let owner = super::super::tests::owner();
    use semio_ui_retained_tree::reconcile::media_transport_contract_valid;
    assert!(contract(&DslValue::from(props.clone()), &owner));
    assert!(media_transport_contract_valid(&props.to_string()));
    for (value, valid) in [("0", true), ("18446744073709551615", true), ("01", false), ("+1", false), ("18446744073709551616", false)] {
        props["resource"]["windowConfigGeneration"] = value.into();
        assert_eq!(contract(&DslValue::from(props.clone()), &owner), valid, "{value}");
        assert_eq!(media_transport_contract_valid(&props.to_string()), valid, "{value}");
    }
    props["resource"]["windowConfigGeneration"] = 1.into();
    assert!(!media_transport_contract_valid(&props.to_string()));
    assert!(!contract(&DslValue::from(props), &owner));
}

#[test]
fn resource_scope_is_optional_but_when_present_canonical() {
 let fixture:serde_json::Value=serde_json::from_str(include_str!("resource-scope.json")).unwrap();
 let owner=PresentedMediaOwner{plugin_id:"p".into(),controller_id:"c".into(),app_instance_id:3,parent_document_id:"doc".into()};
 for case in fixture["cases"].as_array().unwrap(){let mut props=fixture["props"].clone();if let Some(scope)=case["scope"].as_str(){let resource=props["resource"].as_object_mut().unwrap();if scope=="extra"{resource.insert("other".into(),true.into());}else{resource.insert("windowConfigGeneration".into(),scope.into());}}assert_eq!(contract(&DslValue::from(props),&owner),case["accepted"].as_bool().unwrap());}
}
