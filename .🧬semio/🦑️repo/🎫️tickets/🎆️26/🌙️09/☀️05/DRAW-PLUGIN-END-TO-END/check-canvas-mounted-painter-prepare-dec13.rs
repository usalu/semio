extern crate self as semio_renderer_wgpu_scene_canvas2d;
extern crate self as semio_ui_theme;
pub use compact_scope_buffer::CanvasCompactScopeBuffer;
pub mod geometry {#[derive(Clone,Copy)]pub struct Rect;}
use geometry::Rect;
#[derive(Clone,Copy)]pub struct Viewport;
pub struct CanvasSceneUpdate{pub viewport:Viewport}
pub struct CanvasRasterRequests;
impl CanvasRasterRequests{fn new(_:usize,_:usize)->Self{Self}}
pub struct CanvasGroupPainter{layers:Vec<CanvasLayer>,ops:CanvasCompactScopeBuffer,sources:Vec<(String,String)>}
impl CanvasGroupPainter{
 fn new(layers:Vec<CanvasLayer>,ops:CanvasCompactScopeBuffer,sources:Vec<(String,String)>,_:CanvasRasterRequests,
        _:Viewport,_:Rect,_:usize,_:usize,_:bool,_:bool,_:bool)->Self{Self{layers,ops,sources}}
}
fn painter_settings()->painter_prepare::CanvasMountedPainterSettings {
    painter_prepare::CanvasMountedPainterSettings{bounds:Rect,group_depth:4,item_limit:8,byte_limit:4096,
        raster_request_limit:8,raster_source_byte_limit:1024,overlay:false,checkerboard:false,empty:false}
}

#[test]
fn scoped_painter_uses_the_same_original_layer_and_raster_owners(){
    use painter_prepare::{CanvasMountedPainterPrepare,CanvasMountedPainterStep as Step};
    let mut job=caller();
    let mut layers=Some(serde_json::from_str::<Vec<CanvasLayer>>(r#"[{},{}]"#).unwrap());
    let pointer=layers.as_ref().unwrap().as_ptr();
    let mut sources=Some(vec![("asset".into(),"source".into())]);
    let raster=sources.as_ref().unwrap().as_ptr();
    let mut painter=None;
    let mut build=CanvasMountedPainterPrepare::default();
    let settings=painter_settings();
    let update=CanvasSceneUpdate{viewport:Viewport};
    let short=RetainedCloneGrant{maximum_copy_bytes:0,..TURN};
    assert_eq!(job.turn(short,|cx|build.advance_original_step(&mut layers,&mut sources,&mut painter,&update,&settings,cx)).unwrap(),(Step::Pending,false));
    assert_eq!(layers.as_ref().unwrap().as_ptr(),pointer);
    for _ in 0..256 {
        let(state,_)=job.turn(TURN,|cx|build.advance_original_step(&mut layers,&mut sources,&mut painter,&update,&settings,cx)).unwrap();
        if state==Step::Ready {break;}
        assert_eq!(state,Step::Pending);
    }
    assert!(build.terminal_is_empty()&&layers.is_none()&&sources.is_none());
    let mut painter=painter.unwrap();
    assert_eq!(painter.layers.as_ptr(),pointer);
    assert_eq!(painter.sources.as_ptr(),raster);
    assert_eq!(painter.ops.len(),2);
    assert!(original(&mut job,TURN,|effect|painter.ops.close_original(effect)).0);
    job.retire(STOCK);
}

#[test]
fn cancelled_scope_returns_the_layer_vector_after_the_backing_is_released(){
    let mut job=caller();
    let mut layers=Some(serde_json::from_str::<Vec<CanvasLayer>>(r#"[{}]"#).unwrap());
    let pointer=layers.as_ref().unwrap().as_ptr();
    let mut sources=Some(Vec::new());
    let mut painter=None;
    let mut build=painter_prepare::CanvasMountedPainterPrepare::default();
    let settings=painter_settings();
    let update=CanvasSceneUpdate{viewport:Viewport};
    for _ in 0..2 {
        assert!(job.turn(TURN,|cx|build.advance_original_step(&mut layers,&mut sources,&mut painter,&update,&settings,cx)).unwrap().1);
    }
    assert!(layers.is_none()&&painter.is_none());
    assert_eq!(job.turn(TURN,|cx|build.close_original_step(&mut layers,cx)).unwrap(),(false,true));
    let short=RetainedCloneGrant{maximum_release_bytes:0,..TURN};
    assert_eq!(job.turn(short,|cx|build.close_original_step(&mut layers,cx)).unwrap(),(false,false));
    assert!(layers.is_none());
    for _ in 0..16 {
        if job.turn(TURN,|cx|build.close_original_step(&mut layers,cx)).unwrap().0 {break;}
    }
    assert!(build.terminal_is_empty());
    assert_eq!(layers.as_ref().unwrap().as_ptr(),pointer);
    assert!(sources.is_some());
    job.retire(STOCK);
}
