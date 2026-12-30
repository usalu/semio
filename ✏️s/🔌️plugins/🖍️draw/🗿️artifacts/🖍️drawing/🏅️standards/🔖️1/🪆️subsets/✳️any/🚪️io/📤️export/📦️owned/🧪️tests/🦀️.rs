//! 🧫️ Registered native formats preserve original custody and match the shared independent oracle.
use super::*;
use semio_os_kernel::io::io_mechanism::{io_register,io_begin_owned_serialization,io_owned_serialization_demand};
use semio_framework_job::{OperationId, Generation, OriginalJobFixtureCaller};
use semio_framework_test_fixtures::fixture_text;
use semio_s_artifact_draw_drawing_io::byte_writer::physical_close as close_owned;
use semio_framework_trace::observe_heap_allocations_on_this_thread as observe;
#[path = "🖼️demo-default/🦀️.rs"]
mod demo_default;

const TURN_GRANT: RetainedCloneGrant = RetainedCloneGrant {
    maximum_items: 4096,
    maximum_copy_bytes: 1 << 20,
    maximum_capacity_bytes: 1 << 25,
    maximum_release_bytes: 1 << 25,
    maximum_depth: 256,
};
const SOURCE_STOCK: RetainedCloneGrant = RetainedCloneGrant {
    maximum_items: 1 << 22,
    maximum_copy_bytes: 1 << 28,
    maximum_capacity_bytes: 1 << 26,
    maximum_release_bytes: 1 << 27,
    maximum_depth: TURN_GRANT.maximum_depth,
};

fn serializer_caller(operation: u64, generation: u64) -> OriginalJobFixtureCaller {
    OriginalJobFixtureCaller::admit(OperationId(operation), Generation(generation), SOURCE_STOCK, || Some(0), u64::MAX, 1 << 28)
}

fn advance(job: &mut dyn OwnedSerializerJob, caller: &mut OriginalJobFixtureCaller, fuel: u64) -> OwnedSerializerStep {
    advance_observed(job, caller, fuel, TURN_GRANT).0
}

fn advance_observed(job: &mut dyn OwnedSerializerJob, caller: &mut OriginalJobFixtureCaller, fuel: u64, grant: RetainedCloneGrant) -> (OwnedSerializerStep, &'static str, u64) {
    caller.turn(grant, |cx| {
        cx.with_original_work_loan(fuel, cx.original_absolute_deadline_us(), |cx| {
            let before = cx.fuel_remaining();
            let result = job.advance_serialization(cx);
            Ok((result, cx.stage(), before - cx.fuel_remaining()))
        })
    }).unwrap()
}
fn corpus()->serde_json::Value{serde_json::from_str(fixture_text!("../../📦️owned/🧪️tests/🧫️fixtures/🔣️.json")).unwrap()}
fn handoffs()->serde_json::Value{serde_json::from_str(fixture_text!("../../../../../../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🚪️io/📤️serialization/📦️owned/🧪️tests/🧫️fixtures/🔣️.json")).unwrap()}
fn terminal_grant(row:&serde_json::Value)->RetainedCloneGrant{let g=&row["grant"];RetainedCloneGrant{maximum_items:g["items"].as_u64().unwrap()as usize,maximum_copy_bytes:g["copy"].as_u64().unwrap()as usize,maximum_capacity_bytes:g["capacity"].as_u64().unwrap()as usize,maximum_release_bytes:g["release"].as_u64().unwrap()as usize,maximum_depth:g["depth"].as_u64().unwrap()as usize}}
fn target(format:&str)->ArtifactDialect{let(kind,standard)=match format{"png"=>("s.stdio.png","1.2"),"svg"=>("s.stdio.svg","1.1"),"dxf"=>("s.stdio.dxf","r12"),"dwg"=>("s.stdio.dwg","ac1018"),"txt"=>("s.stdio.txt","utf-8"),"json"=>("s.stdio.json","rfc8259"),_=>("s.stdio.pdf","1.4")};ArtifactDialect{artifact_kind:kind.into(),standard:standard.into(),subset:"*".into()}}
fn document()->DrawingSnapshot{document_named("rectangle")}
fn document_named(name:&str)->DrawingSnapshot{let rows:serde_json::Value=serde_json::from_str(fixture_text!("../../../../🧪️tests/🧫️fixtures/🎬️scene/📋️prepare/🔣️.json")).unwrap();let source=rows.as_array().unwrap().iter().find(|row|row["name"]==name).unwrap();let mut doc:DrawingSnapshot=serde_json::from_value(source["document"].clone()).unwrap();doc.artboard=Some(semio_s_artifact_draw_drawing_model::DrawingArtboard{width:2.0,height:1.0});doc}
type Store = store::ArtifactStore<DrawingSnapshot, semio_s_artifact_draw_drawing_mutations::DrawingMutation>;

fn retirement_grant(demand: semio_framework_value::RetirementDemand) -> RetainedCloneGrant {
    RetainedCloneGrant {
        maximum_items: 1,
        maximum_copy_bytes: demand.copy_bytes,
        maximum_capacity_bytes: demand.capacity_bytes,
        maximum_release_bytes: demand.release_bytes,
        maximum_depth: demand.depth,
    }
}

fn effect_turn<T>(grant: RetainedCloneGrant, run: impl FnOnce(&mut RetainedAllocationEffect<'_>) -> T) -> T {
    let mut turn = semio_framework_job::OriginalRetirementPump::new()
        .turn(1 << 24, u64::MAX, || Some(0), grant).unwrap();
    turn.with_effect(run).unwrap().unwrap().0
}

fn progress(poll: OriginalRetirementPoll) -> RetainedCloneProgress {
    match poll {
        RetainedWorkPoll::Complete(turn) => turn.result.unwrap().progress(),
        RetainedWorkPoll::Pending { .. } => Default::default(),
    }
}

fn pump_returns(issuer: &mut Store, active: &mut Option<Box<dyn semio_framework_value::ErasedSnapshotRetirement>>) {
    if active.is_none() && issuer.returned_snapshot_read_count() == 0 { return; }
    let demand = if let Some(owner) = active.as_ref() {
        let body = owner.next_copy_byte_demand().unwrap().max(owner.next_release_byte_demand().unwrap());
        store::os_store::snapshot_read::artifact_retirement_box_demands(owner, body).unwrap()
    } else {
        issuer.returned_snapshot_read_retirement_demand().unwrap()
    };
    let grant = retirement_grant(demand);
    let (receipt, physical) = observe(|| effect_turn(grant, |effect| {
        if active.is_some() {
            return progress(store::os_store::snapshot_read::artifact_retirement_box_close_step(active, grant.maximum_copy_bytes, effect));
        }
        let (owner, receipt) = issuer.take_returned_snapshot_read_retirement(effect).unwrap();
        assert!(owner.is_some(), "the quoted retirement demand must fund the admission of a returned read");
        *active = owner;
        receipt
    }));
    assert!(receipt.fits(grant));
    assert!(!physical.overflowed);
    assert_eq!((physical.requested_bytes, physical.released_bytes), (receipt.retained_capacity_bytes, receipt.released_bytes));
}

fn close_job(mut job: Box<dyn OwnedSerializerJob>, issuer: &mut Store, caller: &mut OriginalJobFixtureCaller) {
    let mut returned = None;
    job.begin_close();
    for _ in 0..2_000_000 {
        pump_returns(issuer, &mut returned);
        if job.terminal_is_empty() { break; }
        let copy = job.next_close_copy_byte_demand().unwrap();
        let release = job.next_close_release_byte_demand().unwrap();
        let grant = RetainedCloneGrant {
            maximum_items: 1,
            maximum_copy_bytes: copy,
            maximum_capacity_bytes: job.next_close_capacity_byte_demand(copy.max(release)).unwrap(),
            maximum_release_bytes: release,
            maximum_depth: job.next_close_depth_demand().unwrap(),
        };
        for axis in 0..5 {
            let mut denied = grant;
            let limit = match axis {
                0 => &mut denied.maximum_items,
                1 => &mut denied.maximum_copy_bytes,
                2 => &mut denied.maximum_capacity_bytes,
                3 => &mut denied.maximum_release_bytes,
                _ => &mut denied.maximum_depth,
            };
            if *limit == 0 { continue; }
            *limit -= 1;
            caller.turn(grant, |cx| cx.with_original_retirement(|cx| {
                let (result, heap) = observe(|| cx.with_retained_loan(denied, |cx| job.close_step(cx)));
                assert!(!heap.overflowed);
                assert_eq!((heap.requested_bytes, heap.released_bytes), (0, 0));
                match result {
                    Ok(step) => assert_eq!(step.progress(), Default::default()),
                    Err(error) => assert_eq!(error.effects, Default::default()),
                }
                Ok(())
            })).unwrap();
        }
        caller.turn(grant, |cx| cx.with_original_retirement(|cx| {
            let (result, heap) = observe(|| job.close_step(cx));
            let receipt = result?.progress();
            assert!(receipt.fits(grant));
            assert!(!heap.overflowed);
            assert_eq!((heap.requested_bytes, heap.released_bytes), (receipt.retained_capacity_bytes, receipt.released_bytes));
            Ok(())
        })).unwrap();
    }
    assert!(job.terminal_is_empty());
    for _ in 0..100000 {
        if returned.is_none() && issuer.returned_snapshot_read_count() == 0 { break; }
        pump_returns(issuer, &mut returned);
    }
    assert!(returned.is_none() && issuer.returned_snapshot_read_count() == 0);
    let frame = job.terminal_frame_release_bytes().unwrap();
    let (_, physical) = observe(|| drop(job));
    assert_eq!((physical.requested_bytes, physical.released_bytes), (0, frame));
}

#[semio_framework_async_macros::async_test]
async fn drawing_owned_serializer_original_routes(){
 io_register(semio_s_artifact_draw_drawing::io().entries).unwrap();let contract=corpus();
 for format in contract["formats"].as_array().unwrap().iter().map(|value|value.as_str().unwrap()){
  for fuel in contract["workGrants"].as_array().unwrap().iter().map(|value|value.as_u64().unwrap()){
   let mut issuer=store::ArtifactStore::new::<::semio_os_kernel::os_store::ArtifactSnapshotPublication>(store::os_store::document_materialize::create_document_envelope::<DrawingSnapshot,semio_s_artifact_draw_drawing_mutations::DrawingMutation>("drawing.drawing","captured-native-export",document(),None, &::semio_os_kernel::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer),protocol::ActorId(protocol::LOCAL_ACTOR_ID.into())).await.unwrap();issuer.install_document_store_owners_exact(::semio_os_kernel::os_store::document_store_owners::funded_bounded_artifact_store_owners().expect("funded bounded document owners"));let generation=issuer.generation();let revision=issuer.content_revision_now();let read=issuer.snapshot_read().unwrap();let original=read.get()as*const DrawingSnapshot;let mut request=OwnedSerializerRequest{source:read.into_erased(),route:(semio_s_artifact_draw_drawing_model::DRAWING_DIALECT.into(),target(format)),generation,revision,options:DslValue::Object(vec![("width".into(),DslValue::uint(2)),("height".into(),DslValue::uint(1)),("transparent".into(),DslValue::Bool(true))]),children:None};let options=request.options.as_object().unwrap().as_ptr();let route=request.route.1.artifact_kind.as_ptr();
   let (quote, allocation) = observe(|| io_owned_serialization_demand(&request));
   let demand = quote.expect("calculate the actual registered Draw serializer demand");
   assert_eq!((allocation.requested_bytes, allocation.released_bytes), (0, 0));
   assert_eq!(demand.capacity_bytes, size_of::<DrawingOwnedSerializerJob>());
   for row in contract["constructorFunding"].as_array().unwrap() {
    let grant = RetainedCloneGrant {
     maximum_items: row["items"].as_u64().unwrap() as usize,
     maximum_capacity_bytes: demand.capacity_bytes.checked_add_signed(row["capacityDelta"].as_i64().unwrap() as isize).unwrap(),
     maximum_depth: row["depth"].as_u64().unwrap() as usize,
     ..Default::default()
    };
    assert_eq!(demand.admit(grant).is_ok(), row["accepted"].as_bool().unwrap(), "{}", row["name"]);
   }
   let grant=RetainedCloneGrant{maximum_items:1,maximum_capacity_bytes:demand.capacity_bytes,maximum_depth:demand.depth,..Default::default()};
   for axis in contract["deniedBirth"].as_array().unwrap(){let mut denied=grant;match axis.as_str().unwrap(){"items"=>denied.maximum_items=0,"capacity"=>denied.maximum_capacity_bytes-=1,_=>denied.maximum_depth=0}let(result,physical)=observe(||io_begin_owned_serialization(request,denied));let refusal=match result{Err(refusal)=>refusal,Ok(_)=>panic!("Denied constructor admitted")};assert_eq!((physical.requested_bytes,physical.released_bytes),(0,0));assert_eq!(refusal.progress,Default::default());request=refusal.request;assert_eq!(request.source.get::<DrawingSnapshot>().unwrap()as*const DrawingSnapshot,original);assert_eq!(request.options.as_object().unwrap().as_ptr(),options);assert_eq!(request.route.1.artifact_kind.as_ptr(),route);}
   let(result,physical)=observe(||io_begin_owned_serialization(request,grant));let admission=match result{Ok(admission)=>admission,Err(refusal)=>panic!("Native route refused: {}",refusal.error)};assert_eq!(physical.requested_bytes,admission.progress.retained_capacity_bytes);assert_eq!(physical.released_bytes,0);assert_eq!(admission.progress.retained_capacity_bytes,demand.capacity_bytes);let mut job=admission.job;let mut caller=serializer_caller(17,generation);assert_eq!(advance(&mut *job,&mut caller,0),OwnedSerializerStep::Pending);let mut completed=false;
   let mut raster_work = 0;
   for _ in 0..1_000_000 {
       let (step, stage, spent) = advance_observed(&mut *job, &mut caller, fuel, TURN_GRANT);
       assert!(spent <= fuel);
       if stage == "raster" { raster_work = raster_work.max(spent); }
       match step {
           OwnedSerializerStep::Pending => {},
           OwnedSerializerStep::Complete => { completed = true; break; },
           other => panic!("Native serializer failed: {other:?} {}", job.fault().map_or("", |fault| fault.message.as_str())),
       }
   }
   assert!(completed);
   let raster_turn = &contract["rasterTurn"];
   if format == "png" && Some(fuel) == raster_turn["fuel"].as_u64() {
       assert!(raster_work >= raster_turn["minimumSpent"].as_u64().unwrap());
   }
   let output=job.output().unwrap();let page=output.page(0).unwrap().as_ptr();for row in handoffs()["terminalHandoffs"].as_array().unwrap().iter().filter(|row|row["kind"]=="output"&&row["current"]==true&&row["finished"]==true&&row["available"]==true&&row["cancelled"]==false&&row["accepted"]==false){let denied=terminal_grant(row);let(result,physical)=observe(||job.take_output(denied));assert!(result.is_err());assert_eq!((physical.requested_bytes,physical.released_bytes),(0,0));assert_eq!(job.output().unwrap().page(0).unwrap().as_ptr(),page);}let(result,physical)=observe(||job.take_output(RetainedCloneGrant{maximum_items:1,maximum_depth:1,..Default::default()}));let handoff=result.unwrap().unwrap();assert_eq!((physical.requested_bytes,physical.released_bytes),(0,0));assert_eq!(handoff.progress,RetainedCloneProgress{copied_items:1,..Default::default()});assert_eq!(handoff.output.page(0).unwrap().as_ptr(),page);assert!(job.output().is_none());let bytes=(0..handoff.output.page_count()).flat_map(|index|handoff.output.page(index).unwrap().iter().copied()).collect::<Vec<_>>();
   if format=="png"{let decoder=png::Decoder::new(std::io::Cursor::new(&bytes));let mut reader=decoder.read_info().unwrap();let mut pixels=vec![0;reader.output_buffer_size()];let info=reader.next_frame(&mut pixels).unwrap();assert_eq!((info.width,info.height),(2,1));assert_eq!(pixels[..info.buffer_size()],contract["expected"].as_array().unwrap().iter().map(|n|n.as_u64().unwrap()as u8).collect::<Vec<_>>());}
   if let Some(directory)=std::env::var_os("SEMIO_TEST_ARTIFACT_DIR"){let directory=std::path::PathBuf::from(directory);std::fs::create_dir_all(&directory).unwrap();std::fs::write(directory.join(format!("{format}-{fuel}.{format}")),&bytes).unwrap();}close_job(job,&mut issuer,&mut caller);caller.retire_exact();close_owned(handoff.output);if fuel==1{for stop in contract["cancelTurns"].as_array().unwrap().iter().map(|value|value.as_u64().unwrap()){let read=issuer.snapshot_read().unwrap();let request=OwnedSerializerRequest{source:read.into_erased(),route:(semio_s_artifact_draw_drawing_model::DRAWING_DIALECT.into(),target(format)),generation,revision,options:DslValue::Null,children:None};let mut cancelled=match io_begin_owned_serialization(request,grant){Ok(admission)=>admission.job,Err(refusal)=>panic!("{}",refusal.error)};let mut cancel_caller=serializer_caller(18,generation);for _ in 0..stop{if advance(&mut *cancelled,&mut cancel_caller,1)!=OwnedSerializerStep::Pending{break;}}if stop==40{for _ in 0..1_000_000{if cancelled.output().is_some(){break;}assert_ne!(advance(&mut *cancelled,&mut cancel_caller,4096),OwnedSerializerStep::Fault);}assert!(cancelled.output().is_some());}cancel_caller.cancel().cancel().await;assert_eq!(advance(&mut *cancelled,&mut cancel_caller,1),OwnedSerializerStep::Cancelled);assert!(cancelled.output().is_none());assert!(cancelled.take_output(RetainedCloneGrant{maximum_items:1,maximum_depth:1,..Default::default()}).is_err());close_job(cancelled,&mut issuer,&mut cancel_caller);cancel_caller.retire_exact();}}
   if fuel==1&&format=="png"{let request=OwnedSerializerRequest{source:issuer.snapshot_read().unwrap().into_erased(),route:(semio_s_artifact_draw_drawing_model::DRAWING_DIALECT.into(),target(format)),generation,revision,options:DslValue::Object(vec![("width".into(),DslValue::uint(contract["fault"]["width"].as_u64().unwrap())),("height".into(),DslValue::uint(contract["fault"]["height"].as_u64().unwrap()))]),children:None};let mut failed=match io_begin_owned_serialization(request,grant){Ok(admission)=>admission.job,Err(refusal)=>panic!("{}",refusal.error)};let mut fault_caller=serializer_caller(19,generation);let mut observed=false;for _ in 0..10{if advance(&mut *failed,&mut fault_caller,1)==OwnedSerializerStep::Fault{observed=true;break;}}assert!(observed);let message=failed.fault().unwrap().message.as_ptr();assert!(failed.output().is_none());for row in handoffs()["terminalHandoffs"].as_array().unwrap().iter().filter(|row|row["kind"]=="fault"&&row["current"]==true&&row["finished"]==true&&row["available"]==true&&row["cancelled"]==false&&row["accepted"]==false){let denied=terminal_grant(row);let(result,physical)=observe(||failed.take_fault(denied));assert!(result.is_err());assert_eq!((physical.requested_bytes,physical.released_bytes),(0,0));assert_eq!(failed.fault().unwrap().message.as_ptr(),message);}let(result,physical)=observe(||failed.take_fault(RetainedCloneGrant{maximum_items:1,maximum_depth:1,..Default::default()}));let handoff=result.unwrap().unwrap();assert_eq!((physical.requested_bytes,physical.released_bytes),(0,0));assert_eq!(handoff.fault.message.as_ptr(),message);assert_eq!(handoff.progress,RetainedCloneProgress{copied_items:1,..Default::default()});assert!(failed.fault().is_none()&&failed.output().is_none());close_job(failed,&mut issuer,&mut fault_caller);fault_caller.retire_exact();close_owned(handoff.fault);}for _ in 0..1_000_000{if issuer.close_owned_terminal_is_empty(){break;}let demand=issuer.close_owned_demands(4096).unwrap();effect_turn(retirement_grant(demand),|effect|progress(issuer.close_owned_step(effect)));}assert!(issuer.close_owned_terminal_is_empty());
  }
 }
}


#[semio_framework_async_macros::async_test]
async fn drawing_demo_png_uses_the_mounted_component_preparation_grant() {
    let contract = corpus();
    let sample = &contract["demoPng"];
    let work: serde_json::Value = serde_json::from_str(include_str!("../../../../✏️editor/🎮️commands/📤️export-document/🧪️tests/🧫️fixtures/📦️transport/⏱️work.json")).unwrap();
    let fuel = work["unitsPerStep"].as_u64().unwrap();
    let width = sample["width"].as_u64().unwrap() as u32;
    let height = sample["height"].as_u64().unwrap() as u32;
    let transparent = sample["transparent"].as_bool().unwrap();
    let document = semio_s_artifact_draw_drawing_model::io::text::snapshot::parse_dsl(
        semio_s_artifact_draw_drawing_examples::demo::PRIMARY_TEXT,
    ).unwrap();
    let envelope = store::os_store::document_materialize::create_document_envelope::<DrawingSnapshot, semio_s_artifact_draw_drawing_mutations::DrawingMutation>(
        "drawing.drawing", "mounted-demo-png", document, None,
        &::semio_os_kernel::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer,
    );
    let mut issuer = Store::new::<::semio_os_kernel::os_store::ArtifactSnapshotPublication>(envelope, protocol::ActorId(protocol::LOCAL_ACTOR_ID.into())).await.unwrap();
    issuer.install_document_store_owners_exact(::semio_os_kernel::os_store::document_store_owners::funded_bounded_artifact_store_owners().unwrap());
    let generation = issuer.generation();
    let request = OwnedSerializerRequest {
        source: issuer.snapshot_read().unwrap().into_erased(),
        route: (semio_s_artifact_draw_drawing_model::DRAWING_DIALECT.into(), target("png")),
        generation, revision: issuer.content_revision_now(), children: None,
        options: DslValue::Object(vec![
            ("width".into(), DslValue::uint(u64::from(width))),
            ("height".into(), DslValue::uint(u64::from(height))),
            ("transparent".into(), DslValue::Bool(transparent)),
        ]),
    };
    let grant = semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.preparation;
    let admission = png_admit(request, grant).unwrap_or_else(|refusal| panic!("Demo PNG admission: {}", refusal.error));
    let mut job = admission.job;
    let mut caller = serializer_caller(29, generation);
    let mut stage = "prepare";
    for _ in 0..100_000 {
        let (step, current_stage, _) = advance_observed(&mut *job, &mut caller, fuel, grant);
        stage = current_stage;
        match step {
            OwnedSerializerStep::Pending => {},
            OwnedSerializerStep::Complete => break,
            other => panic!("Demo PNG failed at {stage}: {other:?} {}", job.fault().map_or("", |fault| fault.message.as_str())),
        }
    }
    let output = job.output().unwrap_or_else(|| panic!("Demo PNG did not finish, last stage {stage}"));
    let bytes = (0..output.page_count()).flat_map(|index| output.page(index).unwrap().iter().copied()).collect::<Vec<_>>();
    let decoder = png::Decoder::new(std::io::Cursor::new(bytes));
    let mut reader = decoder.read_info().unwrap();
    let mut pixels = vec![0; reader.output_buffer_size()];
    let info = reader.next_frame(&mut pixels).unwrap();
    assert_eq!((info.width, info.height), (width, height));
    assert!(pixels[..info.buffer_size()].chunks_exact(4).any(|pixel| pixel[3] != 0));
    close_job(job, &mut issuer, &mut caller);
    caller.retire_exact();
    for _ in 0..1_000_000 {
        if issuer.close_owned_terminal_is_empty() { break; }
        let demand = issuer.close_owned_demands(4096).unwrap();
        effect_turn(retirement_grant(demand), |effect| progress(issuer.close_owned_step(effect)));
    }
    assert!(issuer.close_owned_terminal_is_empty());
}

#[test]
fn drawing_compressed_png_original_funding() {
    let contract = corpus();
    let row = &contract["pngOriginalFunding"];
    let width = row["width"].as_u64().unwrap() as u32;
    let height = row["height"].as_u64().unwrap() as u32;
    let capacity = row["capacity"].as_u64().unwrap() as usize;
    let encoded = row["encodedBytes"].as_u64().unwrap() as usize;
    let mut caller = serializer_caller(27, 1);
    let mut image = Some(semio_framework_pixels::RasterImage::new(width, height));
    let original = image.as_ref().unwrap().pixels.as_ptr();
    let mut encoder = None;
    let exact = RetainedCloneGrant { maximum_capacity_bytes: capacity, ..TURN_GRANT };
    let denied = RetainedCloneGrant { maximum_capacity_bytes: row["deniedCapacity"].as_u64().unwrap() as usize, ..exact };

    caller.bare_turn(denied, |cx| {
        let before = cx.retained_progress();
        let (result, heap) = observe(|| admit_png_encoder(cx, &mut image, &mut encoder));
        assert!(!result.unwrap());
        assert_eq!(cx.retained_progress(), before);
        assert_eq!((heap.requested_bytes, heap.released_bytes), (0, 0));
        Ok(())
    }).unwrap();
    assert_eq!(image.as_ref().unwrap().pixels.as_ptr(), original);
    assert!(encoder.is_none());

    caller.bare_turn(exact, |cx| {
        let before = cx.retained_progress();
        let (result, heap) = observe(|| admit_png_encoder(cx, &mut image, &mut encoder));
        assert!(result.unwrap());
        assert_eq!(cx.retained_progress().retained_capacity_bytes - before.retained_capacity_bytes, capacity);
        assert_eq!((heap.requested_bytes, heap.released_bytes), (capacity, 0));
        Ok(())
    }).unwrap();
    assert!(image.is_none());
    let mut encoder = encoder.unwrap();
    assert_eq!(encoder.image.pixels.as_ptr(), original);
    let before_bytes = encoder.bytes.len();
    let before_input = encoder.progress().completed;
    let denied_copy = RetainedCloneGrant { maximum_copy_bytes: encoder.next_copy_byte_demand() - 1, ..TURN_GRANT };
    caller.bare_turn(denied_copy, |cx| {
        let before = cx.retained_progress();
        let (result, heap) = observe(|| advance_png_encoder(cx, &mut encoder));
        assert!(result.unwrap().is_none());
        assert_eq!(cx.retained_progress(), before);
        assert_eq!((heap.requested_bytes, heap.released_bytes), (0, 0));
        Ok(())
    }).unwrap();
    assert_eq!(encoder.progress().completed, before_input);
    assert_eq!(encoder.bytes.len(), before_bytes);

    let mut finished = false;
    for _ in 0..width as usize * height as usize * 4 / 4096 + 2 {
        finished = caller.bare_turn(TURN_GRANT, |cx| {
            let (result, heap) = observe(|| advance_png_encoder(cx, &mut encoder));
            assert_eq!((heap.requested_bytes, heap.released_bytes), (0, 0));
            Ok(result.unwrap().unwrap())
        }).unwrap();
        if finished { break; }
    }
    assert!(finished);
    let bytes = encoder.result().unwrap();
    assert_eq!(bytes.len(), encoded);
    assert_eq!((bytes[43] >> 1) & 3, 1, "the first IDAT starts with fixed-Huffman DEFLATE");
    {
        let decoder = png::Decoder::new(std::io::Cursor::new(bytes));
        let mut reader = decoder.read_info().unwrap();
        let mut pixels = vec![0; reader.output_buffer_size()];
        let info = reader.next_frame(&mut pixels).unwrap();
        assert_eq!((info.width, info.height), (width, height));
        assert!(pixels[..info.buffer_size()].iter().all(|byte| *byte == 0));
    }
    if let Some(directory) = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR") {
        let directory = std::path::PathBuf::from(directory);
        std::fs::create_dir_all(&directory).unwrap();
        std::fs::write(directory.join("compressed-original-2048.png"), bytes).unwrap();
    }
    close_owned(encoder);
    caller.retire_exact();
}

#[path="🎟️font/🦀️.rs"]
mod original_font_block;
#[path="🐘️pdf-scale/🦀️.rs"]
mod pdf_scale;

/// 📐️ The CAD, text and JSON routes run through the same owned job as PNG, SVG and PDF and emit bytes an independent reader recognises.
#[semio_framework_async_macros::async_test]
async fn drawing_owned_cad_text_and_json_routes_emit_independently_readable_bytes(){
 io_register(semio_s_artifact_draw_drawing::io().entries).unwrap();
 for (format,source) in [("dxf","rectangle"),("dwg","rectangle"),("txt","rectangle"),("txt","text stays explicit"),("json","rectangle")]{
  let mut issuer=store::ArtifactStore::new::<::semio_os_kernel::os_store::ArtifactSnapshotPublication>(store::os_store::document_materialize::create_document_envelope::<DrawingSnapshot,semio_s_artifact_draw_drawing_mutations::DrawingMutation>("drawing.drawing","captured-native-cad-export",document_named(source),None,&::semio_os_kernel::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer),protocol::ActorId(protocol::LOCAL_ACTOR_ID.into())).await.unwrap();
  issuer.install_document_store_owners_exact(::semio_os_kernel::os_store::document_store_owners::funded_bounded_artifact_store_owners().expect("funded bounded document owners"));
  let generation=issuer.generation();let revision=issuer.content_revision_now();let read=issuer.snapshot_read().unwrap();
  let request=OwnedSerializerRequest{source:read.into_erased(),route:(semio_s_artifact_draw_drawing_model::DRAWING_DIALECT.into(),target(format)),generation,revision,options:DslValue::Null,children:None};
  let demand=io_owned_serialization_demand(&request).expect("serializer demand");
  let grant=RetainedCloneGrant{maximum_items:1,maximum_capacity_bytes:demand.capacity_bytes,maximum_depth:demand.depth,..Default::default()};
  let admission=match io_begin_owned_serialization(request,grant){Ok(admission)=>admission,Err(refusal)=>panic!("{format} route refused: {}",refusal.error)};
  let mut job=admission.job;let mut caller=serializer_caller(31,generation);let mut completed=false;
  for _ in 0..1_000_000{match advance(&mut *job,&mut caller,4096){OwnedSerializerStep::Pending=>{},OwnedSerializerStep::Complete=>{completed=true;break;},other=>panic!("{format} serializer failed: {other:?} {}",job.fault().map_or("",|fault|fault.message.as_str()))}}
  assert!(completed,"{format} export must complete");
  let handoff=job.take_output(RetainedCloneGrant{maximum_items:1,maximum_depth:1,..Default::default()}).unwrap().unwrap();
  let bytes=(0..handoff.output.page_count()).flat_map(|index|handoff.output.page(index).unwrap().iter().copied()).collect::<Vec<_>>();
  assert!(!bytes.is_empty(),"{format} output");
  match (format,source){
   ("dxf",_)=>{let text=String::from_utf8_lossy(&bytes);for marker in ["SECTION","ENTITIES","ENDSEC","EOF"]{assert!(text.contains(marker),"DXF lacks {marker}");}},
   ("dwg",_)=>assert!(bytes.starts_with(b"AC10"),"DWG version magic: {:?}",&bytes[..bytes.len().min(8)]),
   ("txt","rectangle")=>assert_eq!(bytes,b"\n"),
   ("txt",_)=>assert_eq!(std::str::from_utf8(&bytes).unwrap(),"Grüße 😀\n"),
   _=>{let parsed:serde_json::Value=serde_json::from_slice(&bytes).expect("an independent JSON reader parses the export");assert_eq!(parsed["schema"],serde_json::json!(semio_s_artifact_draw_drawing_model::DRAWING_DOCUMENT_SCHEMA));assert_eq!(parsed["layers"].as_array().unwrap().len(),document_named(source).layers.len());}
  }
  close_job(job,&mut issuer,&mut caller);caller.retire_exact();close_owned(handoff.output);
  for _ in 0..1_000_000{if issuer.close_owned_terminal_is_empty(){break;}let demand=issuer.close_owned_demands(4096).unwrap();effect_turn(retirement_grant(demand),|effect|progress(issuer.close_owned_step(effect)));}
  assert!(issuer.close_owned_terminal_is_empty());
 }
}

#[test]
fn raster_diagnostic_matches_neutral_oracle_and_limits_samples() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/📊️raster-diagnostic/🔣️.json")).unwrap();
    let mut diagnostic = RasterDiagnostic::default();
    let mut emitted = Vec::new();
    for (index, turn) in fixture["turns"].as_array().unwrap().iter().enumerate() {
        let phase = match turn["phase"].as_str().unwrap() { "path" => "path", "compositing" => "compositing", _ => panic!("unknown phase") };
        if diagnostic.record(("raster", phase), turn["work"].as_u64().unwrap(), turn["semantic"].as_u64().unwrap(), turn["silent"].as_bool().unwrap()) { emitted.push((index + 1) as u64); }
    }
    let expected = &fixture["expected"];
    assert_eq!((diagnostic.calls, diagnostic.work, diagnostic.semantic, diagnostic.silent), (expected["callbacks"].as_u64().unwrap(), expected["work"].as_u64().unwrap(), expected["semantic"].as_u64().unwrap(), expected["silent"].as_u64().unwrap()));
    assert_eq!(serde_json::to_value(emitted).unwrap(), expected["emittedAt"]);
    let mut periodic = RasterDiagnostic::default();
    for call in 1..=fixture["interval"].as_u64().unwrap() {
        assert_eq!(periodic.record(("raster", "path"), 0, 0, true), call == 1 || call == fixture["interval"].as_u64().unwrap());
    }
}

#[test]
fn a_picture_past_the_download_limit_is_named_by_its_layer(){
    let document=|bytes:usize|->semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot{
        let fixture:serde_json::Value=serde_json::from_str(include_str!("../../../../🧬️schema/✅️validation/🧪️.json")).unwrap();
        let mut value:semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot=serde_json::from_value(fixture["base"].clone()).unwrap();
        let mut json=serde_json::to_value(&value).unwrap();
        json["assets"]["pixel"]["source"]["data"]=serde_json::Value::String(semio_framework_value::bytes::encode_base64(&vec![0u8;bytes]));
        value=serde_json::from_value(json).unwrap();
        value
    };
    assert_eq!(super::oversized_picture(&document(1024)),None);
    assert!(super::oversized_picture(&document(super::RAW_OUTPUT_LIMIT)).is_some());
}

#[test]
fn no_artboard_vector_bounds_include_each_effect_scope() {
 let cases:serde_json::Value=serde_json::from_str(include_str!("🧫️fixtures/✨️effect-bounds.json")).unwrap();
 for row in cases.as_array().unwrap() {
  let groups=row["effects"].as_array().unwrap().iter().map(|value| {
   let shadow=value.get("shadow").map(|shadow|semio_s_artifact_draw_drawing_model::DrawingSceneShadow{dx:shadow["dx"].as_f64().unwrap(),dy:shadow["dy"].as_f64().unwrap(),blur:shadow["blur"].as_f64().unwrap(),color:[0.0,0.0,0.0,1.0]});
   semio_s_artifact_draw_drawing_model::DrawingSceneGroup{id:"effect".into(),opacity:1.0,blend_mode:"normal".into(),effect:Some(semio_s_artifact_draw_drawing_model::DrawingSceneEffect{blur:value["blur"].as_f64().unwrap(),shadow})}
  }).collect::<Vec<_>>();
  let numbers=|key:&str| { let a=row[key].as_array().unwrap(); [a[0].as_f64().unwrap(),a[1].as_f64().unwrap(),a[2].as_f64().unwrap(),a[3].as_f64().unwrap()] };
  assert_eq!(effect_bounds(numbers("bounds"),&groups),numbers("expected"),"{}",row["name"]);
 }
}

#[test]
fn no_artboard_svg_export_keeps_effect_scope_while_artboard_clips() {
 let fixtures:serde_json::Value=serde_json::from_str(fixture_text!("../../../../🧪️tests/🧫️fixtures/🎬️scene/📋️prepare/🔍️scale/🔣️.json")).unwrap();
 let row=fixtures["cases"].as_array().unwrap().iter().find(|row|row["name"]=="blur and shadow").unwrap();
 for (board,selected,expected) in [(None,false,"viewBox=\"10 4 50 40\""),(Some(semio_s_artifact_draw_drawing_model::DrawingArtboard{width:64.0,height:48.0}),false,"viewBox=\"0 0 64 48\""),(Some(semio_s_artifact_draw_drawing_model::DrawingArtboard{width:64.0,height:48.0}),true,"viewBox=\"10 4 50 40\"")] {
  let mut input=row["document"].clone();
  if selected { let mut far=input["layers"][0].clone();far["id"]=serde_json::json!("far");far["name"]=serde_json::json!("far");far["transform"]["x"]=serde_json::json!(10000);input["layers"].as_array_mut().unwrap().push(far); }
  let mut document:DrawingSnapshot=serde_json::from_value(input).unwrap();document.artboard=board;
  let selection=if selected{vec!["a".to_string()]}else{Vec::new()};
  let mut producer=ExportProducer::borrowed(&document,ExportOptions{format:"svg",width:None,height:None,transparent:true,scale:None,selection});
  let mut caller=serializer_caller(37,1);let mut complete=false;
  for _ in 0..1_000_000 {
   let result=caller.turn(TURN_GRANT,|cx|Ok::<_,semio_framework_job::OriginalTurnFailure>(producer.advance(1,[0;32],cx))).unwrap().unwrap();
   if result {complete=true;break;}
  }
  assert!(complete);
  let output=producer.output().unwrap();let bytes=(0..output.page_count()).flat_map(|index|output.page(index).unwrap().iter().copied()).collect::<Vec<_>>();
  let svg=String::from_utf8(bytes).unwrap();assert!(svg.contains(expected),"{svg}");assert!(svg.contains("<feOffset"));if selected{assert!(!svg.contains("data-layer-id=\"far\""));}
  producer.begin_close();
  for _ in 0..1_000_000 {
   if producer.terminal_is_empty(){break}
   let demand=producer.close_demands(32768).unwrap();
   caller.turn(retirement_grant(demand),|cx|cx.with_original_retirement(|cx|semio_framework_job::close_original_effect_step(cx,demand,|effect|producer.close_step(effect)))).unwrap();
  }
  assert!(producer.terminal_is_empty());caller.retire_exact();
 }
}
