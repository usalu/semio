use super::*;
fn grant()->RetainedCloneGrant {RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:32<<20,maximum_capacity_bytes:32<<20,maximum_release_bytes:32<<20,maximum_depth:64}}
fn input()->semio_ui_prepared::PreparedRenderInput{semio_ui_prepared::PreparedRenderInput{raster_producers:Default::default(),uploads:Vec::new(),limits:semio_ui_prepared::Limits{max_upload_items:4},preview_generation:42}}
fn child(source:&str)->FrameCanvasRasterConversion{let mut requests=CanvasRasterRequests::new(1,16<<20);requests.collect("canvas","image",source).unwrap();FrameCanvasRasterConversion::new(requests,42)}
fn close(child:&mut FrameCanvasRasterConversion){child.begin_close();for _ in 0..100_000 {if child.terminal_is_empty(){return} let demand=child.next_close_demand(1<<20).unwrap();let quota=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:demand.copy_bytes.max(1<<20),maximum_capacity_bytes:demand.capacity_bytes,maximum_release_bytes:demand.release_bytes,maximum_depth:demand.depth};let mut marker=None;match effect::with_effect(quota,1<<40,&mut marker,|e|child.close_step(e)){FrameCanvasRasterStep::Pending(_)|FrameCanvasRasterStep::Complete=>{},_=>panic!("frame close failed")}}panic!("frame close stalled")}
fn close_input(input:&mut semio_ui_prepared::PreparedRenderInput){while let Some(mut producer)=input.raster_producers.pop(){producer.begin_close();for _ in 0..10_000{if producer.terminal_is_empty(){break}let q=producer.next_close_demands(1<<20).unwrap();producer.close_step(q).unwrap();}assert!(producer.terminal_is_empty())}let mut marker=None;effect::with_effect(grant(),1<<40,&mut marker,|e|{assert!(e.performed(1).unwrap());input.raster_producers.release_backing_step()});}
#[test] fn newest_frame_produces_pixels_and_retires(){let source="{{SMALL}}";let bytes=semio_framework_io_base64::base64_standard_decode(source.split_once(',').unwrap().1).unwrap();let mut oracle=png::Decoder::new(std::io::Cursor::new(bytes)).read_info().unwrap();let mut pixels=vec![0;oracle.output_buffer_size()];let info=oracle.next_frame(&mut pixels).unwrap();pixels.truncate(info.buffer_size());let mut c=child(source);let mut i=input();for _ in 0..100_000{let mut marker=None;match effect::with_effect(grant(),1<<40,&mut marker,|e|c.step(&mut i,e)){FrameCanvasRasterStep::Pending(_)=>{},FrameCanvasRasterStep::Complete=>break,FrameCanvasRasterStep::Fault(f,_)=>panic!("{f}"),FrameCanvasRasterStep::Unreconciled(_,_)=>panic!("receipt")}}assert!(c.terminal_is_empty());assert_eq!(i.raster_producers.len(),1);assert_eq!(i.raster_producers.last_mut().unwrap().original_source(),pixels);close_input(&mut i)}
#[test] fn pressure_refuses_before_output_or_private_publication(){use crate::semio_ui_prepared::{PreparedRasterClaimStep,PreparedRasterReserveStep};let reserve=|key:&str|{let v=match semio_ui_prepared::PreparedRasterReservation::try_reserve_source_step(key.to_owned(),0){PreparedRasterReserveStep::Ready(v)=>v,_=>panic!("reserve")};match v.try_claim_step(4000,1000){PreparedRasterClaimStep::Ready(v)=>v,_=>panic!("claim")}};let a=reserve("pressure-a");let b=reserve("pressure-b");let mut c=child("{{LARGE}}");let mut i=input();let mut refused=false;for _ in 0..100_000{let mut marker=None;let s=effect::with_effect(grant(),1<<40,&mut marker,|e|c.step(&mut i,e));assert!(marker.unwrap_or(0)<2_097_152);assert_eq!(i.raster_producers.len(),0);match s{FrameCanvasRasterStep::Pending(_)=>{},FrameCanvasRasterStep::Fault("raster extent claim refused",_)=>{refused=true;break},_=>panic!("unexpected pressure turn")}}assert!(refused);close(&mut c);close_input(&mut i);for v in [a,b]{let mut r=v.reject("pressure close",Vec::new());for _ in 0..10_000{if r.terminal_is_empty(){break}let q=r.next_close_demands(1<<20).unwrap();r.close_step(q).unwrap();}assert!(r.terminal_is_empty())}}
#[test] fn newest_frame_cancel_retires_requests_and_decoder(){for turns in [0,1,2,4,8,16,32,64]{let mut c=child("{{SMALL}}");let mut i=input();for _ in 0..turns{let mut marker=None;match effect::with_effect(grant(),1<<40,&mut marker,|e|c.step(&mut i,e)){FrameCanvasRasterStep::Pending(_)=>{},FrameCanvasRasterStep::Complete=>break,_=>panic!("unexpected frame turn")}}close(&mut c);close_input(&mut i)}}

#[cfg(workspace_credit)]
#[test]
fn cancel_after_decoder_cleanup_and_before_workspace_release() {
    let mut conversion = child("{{SMALL}}");
    let mut target = input();
    let mut reached = false;
    for _ in 0..100_000 {
        if conversion.conversion.as_ref().is_some_and(|owner| {
            owner.workspace_release_demand().is_some()
                && owner.decoder.as_ref().is_none_or(|decoder| decoder.terminal_is_empty())
                && owner.request.terminal_is_empty()
        }) {
            reached = true;
            break;
        }
        let mut marker = None;
        let step = effect::with_effect(grant(), 1 << 40, &mut marker, |effect| conversion.step(&mut target, effect));
        assert!(matches!(step, FrameCanvasRasterStep::Pending(_)));
    }
    assert!(reached);
    assert_eq!(target.raster_producers.len(), 0);
    close(&mut conversion);
    assert!(conversion.terminal_is_empty());
    assert_eq!(target.raster_producers.len(), 0);
    close_input(&mut target);
}
