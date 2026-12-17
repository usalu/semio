"""🧪 Exercise the actual staged compact painter constructor and operation dispatch."""
from pathlib import Path
from hashlib import sha256
from zipfile import ZipFile
import json,subprocess
p=Path(__file__).parent;g=p/"🗑️generated"
stage=g/"wgpu-canvas-compact-painter-binding-dec13.zip"
assert sha256(stage.read_bytes()).hexdigest()=="7c15063b7b481d2a663207fc53153d9d9b65edd3f2b3d37084caebe4dae286e8"
scope=g/"wgpu-canvas-compact-scope-original-turn-dec13.zip"
assert sha256(scope.read_bytes()).hexdigest()=="6f3ed5ceeed39156b12f2a1290556c1562679b24ad56b9eb04add5c7d9c729ff"
with ZipFile(stage) as z,ZipFile(scope) as parent:
 m=json.loads(z.read("stage.json"));sm=json.loads(parent.read("stage.json"))
 def get(z,manifest,suffix):
  key=next(k for k in manifest["bases"] if k.endswith(suffix));return z.read("tree/"+key).decode()
 painter=get(z,m,"🔷️shape-fills-and-render/🦀️.rs")
 stack=get(z,m,"📚️compact-scope-stack/🦀️.rs")
 buffer=get(parent,sm,"📦️compact-scope-buffer/🦀️.rs")
 planner=get(parent,sm,"🧭️indexed-scope-planner/🦀️.rs")
 struct=painter[painter.index("pub struct CanvasGroupPainter {"):painter.index("\nimpl CanvasGroupPainter {")]
 a=painter.index("    pub fn new(layers:",painter.index("impl CanvasGroupPainter {"));b=painter.index("\n    /// 🧩 Paints one plan",a)
 ctor=painter[a:b]
 a=painter.index("        let operation = self.ops.get(self.index).ok_or(CanvasCandidatePaintError::InvalidPlan)?;");b=painter.index("                let sources = &self.sources;",a)
 dispatch=painter[a:b]
 assert "serde_json" not in ctor and "matches_input(&self.layers)" in painter
 assert painter.count("fn draw_text")==0
 assert "paint_layers(scene, &self.layers" in painter
 assert painter.count("semio_renderer_wgpu_canvas2d_host::paint(scene, inner")==2
 assert dispatch.index("peek_end(op)")<dispatch.index("ctx.draw.end_group(mark)")<dispatch.index("self.stack.end(op)")
 types=planner[planner.index("/// 📍 A group is referenced"):planner.index("/// ❌ A plan or its explicitly bounded index")]
 rust=[k for k in m["bases"] if k.endswith(".rs") and k!=next(k for k in m["bases"] if k.endswith("🎨️scene-canvas2d/🦀️.rs"))]
 code="\n".join("mod staged_%d {\n%s\n}"%(i,z.read("tree/"+k).decode()) for i,k in enumerate(rust))
 subprocess.run(["repo","tools","exec","--light","rustc","--","--edition=2024","-Zparse-crate-root-only","-"],input=code,text=True,check=True)
stub=r"""
extern crate self as semio_framework_job;
extern crate self as semio_renderer_wgpu_scene_state;
extern crate self as semio_ui_draw_contract;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub struct GroupMark(pub u64);
#[derive(Default,Clone,Copy)]pub struct RetainedCloneGrant{pub maximum_items:usize,pub maximum_copy_bytes:usize,pub maximum_capacity_bytes:usize,pub maximum_release_bytes:usize,pub maximum_depth:usize}
#[derive(Default)]pub struct RetainedCloneProgress{pub copied_items:usize,pub copied_bytes:usize,pub retained_capacity_bytes:usize,pub released_bytes:usize}
#[derive(Default)]pub struct CanvasGroup{pub opacity:f32,pub blend_mode:String}
#[derive(Default)]pub struct CanvasLayer{pub groups:Vec<CanvasGroup>,pub opacity:Option<f32>,pub blend_mode:Option<String>}
#[derive(Clone,Copy,Default)]pub struct Rect;
#[derive(Default)]pub struct Viewport;
#[derive(Default)]pub struct CanvasRasterRequests;
pub struct CanvasPaintOrder;
#[derive(Debug)]pub enum CanvasCandidatePaintError{InvalidPlan,Group(())}
fn canvas_group_blend(mode:&str)->Option<&str>{match mode{"normal"|"multiply"|"screen"=>Some(mode),_=>None}}
struct Draw{events:Vec<String>,fail_end:bool}
impl Draw{
 fn begin_group(&mut self,_:Rect,opacity:f32,blend:&str,_:bool,serial:u64)->Result<GroupMark,()>{self.events.push(format!("+{serial}:{opacity}:{blend}"));Ok(GroupMark(serial))}
 fn end_group(&mut self,mark:GroupMark)->Result<(),()>{if self.fail_end{return Err(())}self.events.push(format!("-{}",mark.0));Ok(())}
}
struct Ctx<'a>{draw:&'a mut Draw}
"""
tests=r"""
use indexed_scope_planner::CanvasCompactScopeOp;
const GRANT:RetainedCloneGrant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:65536,maximum_capacity_bytes:16777216,maximum_release_bytes:16777216,maximum_depth:4};
impl CanvasGroupPainter {
 CTOR
 fn step_fragment(&mut self,ctx:&mut Ctx<'_>)->Result<(),CanvasCandidatePaintError>{let inner=Rect;
 DISPATCH
 let _=layer;ctx.draw.events.push(format!("p:{index}:{isolated_node}"));
 }
 }
 self.index+=1;Ok(())
 }
}
fn setup()->CanvasGroupPainter{
 use indexed_scope_planner::{CanvasGroupIndex as I,CanvasCompactScopeOp as O};
 let layers=vec![CanvasLayer{groups:vec![CanvasGroup{opacity:0.5,blend_mode:"multiply".into()}],..Default::default()},CanvasLayer{opacity:Some(0.5),blend_mode:Some("screen".into()),..Default::default()}];
 let ptr=layers.as_ptr();let mut ops=compact_scope_buffer::CanvasCompactScopeBuffer::new(layers.len()).unwrap();assert!(ops.reserve_step(GRANT).unwrap().0);
 for op in [O::BeginGroup(I{layer:0,depth:0}),O::Paint(0),O::BeginLayer(1),O::Paint(1),O::EndLayer(1),O::EndGroup(I{layer:0,depth:0})]{assert!(ops.push(op,GRANT).unwrap().0)}
 assert!(ops.seal(&layers));let painter=CanvasGroupPainter::new(layers,ops,vec![],CanvasRasterRequests,Viewport,Rect,20,20,false,false,false);assert_eq!(painter.layers.as_ptr(),ptr);painter
}
fn finish(mut p:CanvasGroupPainter){assert!(p.ops.close_step(GRANT).unwrap().0);}
#[test]fn exact_constructor_and_dispatch_maintain_group_order(){
 let mut p=setup();let mut d=Draw{events:vec![],fail_end:false};
 while p.index<p.ops.len(){p.step_fragment(&mut Ctx{draw:&mut d}).unwrap()}
 assert_eq!(d.events,["+1:0.5:multiply","p:0:false","+2:0.5:screen","p:1:true","-2","-1"]);assert!(p.stack.is_empty());finish(p);
}
#[test]fn rejected_group_end_keeps_mark_for_retry(){
 let mut p=setup();let mut d=Draw{events:vec![],fail_end:false};
 for _ in 0..4{p.step_fragment(&mut Ctx{draw:&mut d}).unwrap();}
 d.fail_end=true;assert!(p.step_fragment(&mut Ctx{draw:&mut d}).is_err());assert_eq!(p.index,4);assert!(!p.stack.is_empty());d.fail_end=false;
 while p.index<p.ops.len(){p.step_fragment(&mut Ctx{draw:&mut d}).unwrap()}
 assert_eq!(d.events,["+1:0.5:multiply","p:0:false","+2:0.5:screen","p:1:true","-2","-1"]);finish(p);
}
"""
tests=tests.replace("CTOR",ctor).replace("DISPATCH",dispatch)
body=stub+"\nmod indexed_scope_planner {\n"+types+"}\nmod compact_scope_buffer {\n"+buffer+"\n}\nmod compact_scope_stack {\n"+stack+"\n}\n"+struct+"\n"+tests
h=g/"canvas-compact-painter-binding-harness-dec13.rs";binary=g/"canvas-compact-painter-binding-harness-dec13"
try:
 h.write_text(body)
 subprocess.run(["repo","tools","exec","--light","rustc","--","--edition=2024","--test",str(h),"-o",str(binary)],check=True)
 subprocess.run([str(binary.resolve())],check=True)
finally:h.unlink(missing_ok=True);binary.unlink(missing_ok=True)
