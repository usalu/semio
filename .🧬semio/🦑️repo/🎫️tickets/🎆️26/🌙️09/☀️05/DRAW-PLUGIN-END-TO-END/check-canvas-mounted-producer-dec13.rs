
use retained_document_consumer::{UiDocumentProducerRetirement,UiDocumentProducerStep};
use producer::{CanvasMountedProducer,CanvasMountedProducerLimits};

fn limits()->CanvasMountedProducerLimits{
    CanvasMountedProducerLimits{
        source_bytes:1<<20,layers:512,rasters:512,parse_depth:128,native_work:100000,layer_batch:8,
        native_demand:semio_framework_value::RetirementDemand{copy_bytes:65536,capacity_bytes:0,release_bytes:1<<20,depth:128,..Default::default()},
        painter:CanvasMountedPainterSettings{bounds:Rect{size:0},group_depth:16,item_limit:1024,byte_limit:1<<20,
            raster_request_limit:32,raster_source_byte_limit:1<<20,overlay:false,checkerboard:false,empty:false},
    }
}

#[test]
fn mounted_producer_moves_captured_viewer_data_into_frame_ports(){
    let mut job=caller();
    let mut decoder=job.admitted_decoder();
    let mut producer=CanvasMountedProducer::new(limits());
    let scene=ui::UiComponentSceneNode{component_kind:ui::SurfaceKind::Canvas2d,canvas_2d:Some(ui::Canvas{
        layers_json:VIEWER_LAYERS.to_owned(),overlay_layers_json:None,raster_sources_json:Some(VIEWER_RASTER.to_owned()),
    })};
    let slot=SceneSlot{node:3,document_id:Some(4),component_generation:7,content_revision:8,rect:Rect{size:120},content:scene_slots::SlotContent::Scene(&scene)};
    let mut output=SceneFrameOutput::default();
    let mut installed=false;
    let mut elapsed=Vec::new();
    for _ in 0..10000 {
        let begin=std::time::Instant::now();
        let step=job.turn_with_decoder(STOCK,&mut decoder,|cx|
            producer.prepare_original_step(&slot,&mut output,"view",5,6,cx)
        ).unwrap();
        elapsed.push(begin.elapsed().as_micros());
        if step==UiDocumentProducerStep::Installed{installed=true;break;}
        assert_eq!(step,UiDocumentProducerStep::Pending);
    }
    assert!(installed);
    elapsed.sort_unstable();
    println!("Mounted producer turns {}, median {} us, p95 {} us, maximum {} us",
        elapsed.len(),elapsed[elapsed.len()/2],elapsed[(elapsed.len()*95-1)/100],elapsed[elapsed.len()-1]);
    assert_eq!((output.layers,output.rasters),(2,1));
    #[cfg(exact_scope)]
    {
        let mut painter=output.held.take().unwrap();
        assert_eq!(painter.ops.len(),2);
        job.turn(STOCK,|cx|{
            let (result,work)=cx.with_original_source_effect(STOCK,|_,effect|painter.ops.close_original(effect))?.unwrap();
            let (closed,progress)=result?;
            assert!(closed);
            semio_framework_job::receive_original_retained_work::<semio_framework_value::ValueError>(cx,
                semio_framework_value::RetainedWorkOutcome{result:Ok(semio_framework_value::RetainedCloneStep::Progress(progress)),work})?;
            Ok(())
        }).unwrap();
    }
    assert!(producer.terminal_is_empty());
    for _ in 0..10000 {
        if decoder.terminal_is_empty(){break;}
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
fn mounted_producer_retires_partial_viewer_without_publishing(){
    use semio_framework_job::InteractiveJobCloseStep;
    let mut job=caller();
    let mut decoder=job.admitted_decoder();
    job.retain_dispatch().unwrap();
    let mut producer=CanvasMountedProducer::new(limits());
    let scene=ui::UiComponentSceneNode{component_kind:ui::SurfaceKind::Canvas2d,canvas_2d:Some(ui::Canvas{
        layers_json:VIEWER_LAYERS.to_owned(),overlay_layers_json:None,raster_sources_json:Some(VIEWER_RASTER.to_owned()),
    })};
    let slot=SceneSlot{node:3,document_id:Some(4),component_generation:7,content_revision:8,rect:Rect{size:120},content:scene_slots::SlotContent::Scene(&scene)};
    let mut output=SceneFrameOutput::default();
    for _ in 0..32 {
        assert_eq!(job.turn_with_decoder(STOCK,&mut decoder,|cx|
            producer.prepare_original_step(&slot,&mut output,"view",5,6,cx)
        ).unwrap(),UiDocumentProducerStep::Pending);
    }
    assert!(producer.progress_witness()>0&&!producer.terminal_is_empty());
    job.cancel().cancel_now();
    let mut closed=false;
    for _ in 0..10000 {
        if matches!(job.turn_with_decoder(STOCK,&mut decoder,|cx|
            cx.with_original_retirement(|cx|producer.close_original_step(cx))
        ).unwrap(),InteractiveJobCloseStep::Complete{..}){closed=true;break;}
    }
    assert!(closed&&producer.terminal_is_empty());
    assert_eq!((output.layers,output.rasters),(0,0));
    for _ in 0..10000 {
        if decoder.terminal_is_empty(){break;}
        job.turn(STOCK,|cx|cx.with_original_retirement(|cx|{
            decoder.retirement_demands(cx.retained_grant().maximum_copy_bytes)?;
            decoder.close_on_source(cx)?;
            Ok(())
        })).unwrap();
    }
    assert!(decoder.terminal_is_empty());
    println!("Mounted producer inline size: {}",std::mem::size_of::<CanvasMountedProducer>());
    job.retire(STOCK);
}
