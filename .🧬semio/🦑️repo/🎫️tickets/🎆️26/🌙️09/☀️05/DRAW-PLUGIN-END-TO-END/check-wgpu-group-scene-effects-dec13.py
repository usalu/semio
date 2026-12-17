"""🧪 Compile and exercise the exact scene effect draft against native test doubles."""
from pathlib import Path
import subprocess
import sys

ticket = Path(__file__).resolve().parent
lines = (ticket / 'wgpu-group-scene-effects-dec13.patch').read_text().splitlines()
start = lines.index('+/// 🧭 A framing change to validate against the captured authority before frame publication.')
addition = '\n'.join(line[1:] for line in lines[start:] if line.startswith('+') and not line.startswith('+++'))
stub = '''
extern crate self as semio_ui_wgpu_input;
extern crate self as semio_ui_wgpu_hosting;
extern crate self as semio_renderer_wgpu_scene_canvas2d;
#[derive(Clone,Copy)] pub struct Viewport { x:f32,y:f32,zoom:f32 }
#[derive(Clone,Copy)] pub struct Rect { w:f32,h:f32 }
pub type ActionDescriptor = ();
pub struct HitTarget<E> { rect:Rect,event:Option<E>,control_id:Option<String>,kind:HitKind,drag_axis:Option<DragAxis>,drag_data:Option<()> }
pub enum HitKind { Generic } pub enum DragAxis { Both }
#[derive(PartialEq)] pub enum SurfaceKind { Canvas2d, Other }
pub struct Camera { x:f64,y:f64,zoom:f64 }
pub struct Framing { revision:u32 }
impl Framing { fn fit(&self,_:f64,_:f64)->Option<Camera>{Some(Camera{x:2.,y:3.,zoom:4.})} }
pub struct Canvas { camera_x:f64,camera_y:f64,zoom:f64,framing:Option<Framing> }
pub struct UiComponentSceneNode { host_id:String,surface_id:String,controller_id:String,component_kind:SurfaceKind,canvas_2d:Option<Canvas> }
pub struct FrameworkWidgetContext<'a> { marker:std::marker::PhantomData<&'a ()> }
pub struct CanvasGroupPainter { calls:u8 }
impl CanvasGroupPainter { fn matches_frame(&self,_:Rect,_:Viewport)->bool {true} fn step(&mut self,_:&UiComponentSceneNode,_:&mut FrameworkWidgetContext<'_>)->Result<bool,()> {self.calls+=1;Ok(self.calls==2)} }
pub mod scene_slots { #[derive(Debug,PartialEq)] pub enum ScenePaintStep { Fault, Pending, Complete } }
'''
tests = '''
#[test] fn stages_framing_and_hit_until_finished() {
 let scene=UiComponentSceneNode{host_id:"host".into(),surface_id:"surface".into(),controller_id:"controller".into(),component_kind:SurfaceKind::Canvas2d,canvas_2d:Some(Canvas{camera_x:0.,camera_y:0.,zoom:1.,framing:Some(Framing{revision:7})})};
 let mut effects=CanvasSceneEffects::new(&scene,Rect{w:100.,h:100.},42,Some(6),Viewport{x:8.,y:9.,zoom:1.}).ok().unwrap();
 assert_eq!(effects.viewport.x,2.); assert_eq!(effects.framing.as_ref().unwrap().expected_revision,Some(6)); assert!(effects.take_hit().is_none());
 let mut painter=CanvasGroupPainter{calls:0}; let mut ctx=FrameworkWidgetContext{marker:std::marker::PhantomData};
 assert_eq!(render_grouped_canvas_scene_step(&scene,41,&mut ctx,&mut painter,&mut effects),scene_slots::ScenePaintStep::Fault); assert_eq!(painter.calls,0);
 assert_eq!(render_grouped_canvas_scene_step(&scene,42,&mut ctx,&mut painter,&mut effects),scene_slots::ScenePaintStep::Pending); assert!(effects.take_hit().is_none());
 assert_eq!(render_grouped_canvas_scene_step(&scene,42,&mut ctx,&mut painter,&mut effects),scene_slots::ScenePaintStep::Complete); assert_eq!(effects.take_hit().unwrap().control_id.as_deref(),Some("host")); assert!(effects.take_hit().is_none());
}
#[test] fn matching_framing_revision_does_not_stage_an_update() {
 let scene=UiComponentSceneNode{host_id:"h".into(),surface_id:"s".into(),controller_id:"c".into(),component_kind:SurfaceKind::Canvas2d,canvas_2d:Some(Canvas{camera_x:0.,camera_y:0.,zoom:1.,framing:Some(Framing{revision:7})})};
 let effects=CanvasSceneEffects::new(&scene,Rect{w:1.,h:1.},1,Some(7),Viewport{x:8.,y:9.,zoom:1.}).ok().unwrap(); assert!(effects.framing.is_none()); assert_eq!(effects.viewport.x,8.);
}
'''
out = ticket / '🗑️generated'
source = out / 'group-scene-effects-test.rs'
binary = out / ('group-scene-effects-test.exe' if sys.platform == 'win32' else 'group-scene-effects-test')
source.write_text(stub + addition + tests)
try:
    subprocess.run(['repo', 'tools', 'exec', '--light', 'rustc', '--', '--edition=2024', '--test', str(source), '-o', str(binary)], check=True)
    subprocess.run([str(binary)], check=True)
finally:
    source.unlink(missing_ok=True)
    binary.unlink(missing_ok=True)
