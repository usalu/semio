static CLOCK_VALUE: std::sync::atomic::AtomicU64=std::sync::atomic::AtomicU64::new(0);
static CLOCK_STEP: std::sync::atomic::AtomicU64=std::sync::atomic::AtomicU64::new(0);

fn fixture_now() -> Option<u64> {
    use std::sync::atomic::Ordering::Relaxed;
    Some(CLOCK_VALUE.fetch_add(CLOCK_STEP.load(Relaxed),Relaxed))
}

#[test]
fn mounted_producer_yields_on_tight_clock_and_resumes_the_same_source() {
    use semio_framework_job::{Generation,InteractiveJobCloseStep,OperationId,OriginalJobFixtureCaller};
    use std::sync::atomic::Ordering::Relaxed;
    let mut job=OriginalJobFixtureCaller::admit(OperationId(91),Generation(9),STOCK,fixture_now,u64::MAX,1<<28);
    job.retain_dispatch().unwrap();
    let mut decoder=job.admitted_decoder();
    let mut producer=CanvasMountedProducer::new(limits());
    let scene=ui::UiComponentSceneNode{host_id:"canvas".into(),surface_id:"surface".into(),controller_id:"camera".into(),component_kind:ui::SurfaceKind::Canvas2d,canvas_2d:Some(ui::Canvas{camera_x:91.0,camera_y:94.0,zoom:1.0,framing:None,
        layers_json:VIEWER_LAYERS.to_owned(),overlay_layers_json:None,raster_sources_json:Some(VIEWER_RASTER.to_owned()),
    })};
    let key=tree::NodeKey::Explicit("drawing".into());
    let slot=SceneSlot{key:&key,node:3,document_id:Some(4),component_generation:7,content_revision:8,source_stamp:17,tree_incarnation:41,
        layout_epoch:53,rect:Rect{w:120.0,h:120.0},content:scene_slots::SlotContent::Scene(&scene)};
    let mut output=SceneFrameOutput::default();
    let mut reached_decode=false;
    for _ in 0..128 {
        assert_eq!(job.turn_with_decoder(STOCK,&mut decoder,|cx|
            producer.prepare_original_step(&slot,&mut output,"view",5,6,false,cx)).unwrap(),UiDocumentProducerStep::Pending);
        if producer.fixture_phase_name()=="Decode" {
            reached_decode=true;
            break;
        }
    }
    assert!(reached_decode);
    for _ in 0..4 {
        assert_eq!(job.turn_with_decoder(STOCK,&mut decoder,|cx|
            producer.prepare_original_step(&slot,&mut output,"view",5,6,false,cx)).unwrap(),UiDocumentProducerStep::Pending);
    }
    let limit=CLOCK_VALUE.load(Relaxed)+4;
    CLOCK_STEP.store(1,Relaxed);
    let expired=job.turn_with_decoder(STOCK,&mut decoder,|cx|{
        cx.with_original_work_loan(1<<28,limit,|cx|
            producer.prepare_original_step(&slot,&mut output,"view",5,6,false,cx).map(|step|step==UiDocumentProducerStep::Pending))
    }).unwrap();
    CLOCK_STEP.store(0,Relaxed);
    assert!(CLOCK_VALUE.load(Relaxed)>=limit);
    assert!(expired);
    assert_eq!(producer.fixture_phase_name(),"Decode");
    let held=producer.progress_witness();
    for _ in 0..32 {
        assert_eq!(job.turn_with_decoder(STOCK,&mut decoder,|cx|
            producer.prepare_original_step(&slot,&mut output,"view",5,6,false,cx)).unwrap(),UiDocumentProducerStep::Pending);
        if producer.progress_witness()>held { break; }
    }
    assert!(producer.progress_witness()>held);
    assert_eq!((output.layers,output.rasters),(0,0));
    job.cancel().cancel_now();
    for _ in 0..8192 {
        if matches!(job.turn_with_decoder(STOCK,&mut decoder,|cx|
            cx.with_original_retirement(|cx|producer.close_original_step(cx))).unwrap(), InteractiveJobCloseStep::Complete{..}) {
            break;
        }
    }
    assert!(producer.terminal_is_empty());
    for _ in 0..8192 {
        if decoder.terminal_is_empty() { break; }
        job.turn(STOCK,|cx|cx.with_original_retirement(|cx|{
            decoder.retirement_demands(cx.retained_grant().maximum_copy_bytes)?;
            decoder.close_on_source(cx)?;
            Ok(())
        })).unwrap();
    }
    assert!(decoder.terminal_is_empty());
    job.retire(STOCK);
}

#[test]
fn mounted_producer_preserves_an_action_cancellation_without_a_clock_witness() {
    use semio_framework_value::{RetirementDemand,ValueError,ValueRefusalKind};
    let mut job=caller();
    let mut decoder=job.admitted_decoder();
    let mut scope=None;
    let mut entered=false;
    let demand=RetirementDemand { copy_bytes:65536,release_bytes:1<<20,depth:128,..Default::default() };
    for _ in 0..32 {
        job.turn_with_decoder(STOCK,&mut decoder,|cx|{
            cx.with_resumable_native_receiving_work(&mut scope,demand,|_,_,_|{
                entered=true;
                Err(ValueError::literal(ValueRefusalKind::Canceled,"mounted action cancelled").with_scope("draw"))
            })?;
            cx.settle_receiving_scope()?;
            Ok(())
        }).unwrap();
        if entered { break; }
    }
    assert!(entered);
    let outcome=scope.take().unwrap();
    assert!(outcome.source_refusal.is_none());
    let refused=outcome.call.unwrap_err().operation.unwrap();
    assert_eq!(refused.kind,ValueRefusalKind::Canceled);
    assert_eq!(refused.scope(),Some("draw"));
    assert_eq!(refused.message,"mounted action cancelled");
    for _ in 0..8192 {
        if decoder.terminal_is_empty() { break; }
        job.turn(STOCK,|cx|cx.with_original_retirement(|cx|{
            decoder.retirement_demands(cx.retained_grant().maximum_copy_bytes)?;
            decoder.close_on_source(cx)?;
            Ok(())
        })).unwrap();
    }
    assert!(decoder.terminal_is_empty());
    job.retire(STOCK);
}
