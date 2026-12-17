"""🧪 Exercise the staged painter's exact compact scope dispatch with a draw double."""
from pathlib import Path
import runpy
import subprocess
import sys

ticket=Path(__file__).resolve().parent;out=ticket/'🗑️generated'
previous=runpy.run_path(str(ticket/'check-canvas-indexed-scope-planner-dec13.py'))
stage=runpy.run_path(str(ticket/'stage-canvas-compact-scope-consumer-dec13.py'))
candidate=stage['candidate'];start=candidate.index('        let operation = self.ops.get(self.index).ok_or(CanvasCandidatePaintError::InvalidPlan)?;');end=candidate.index('                let sources = &self.sources;',start)
dispatch=candidate[start:end]
extra='''
extern crate self as semio_ui_draw_contract;
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub struct GroupMark(pub u64);
#[path="../canvas-indexed-scope-planner-dec13.rs"] mod indexed_scope_planner;
#[path="../canvas-compact-scope-buffer-dec13.rs"] mod compact_scope_buffer;
#[path="../canvas-compact-scope-stack-dec13.rs"] mod compact_scope_stack;
#[path="../canvas-compact-scope-build-dec13.rs"] mod compact_scope_build;
use indexed_scope_planner::CanvasCompactScopeOp;
#[derive(Debug)] enum CanvasCandidatePaintError {InvalidPlan,Group(())}
fn canvas_group_blend(mode:&str)->Option<&str>{match mode{"normal"|"multiply"|"screen"=>Some(mode),_=>None}}
struct FakeDraw {events:Vec<String>, fail:bool}
impl FakeDraw {
 fn begin_group(&mut self,_:(),opacity:f32,blend:&str,_:bool,serial:u64)->Result<GroupMark,()>{if self.fail{return Err(())}self.events.push(format!("+{serial}:{opacity}:{blend}"));Ok(GroupMark(serial))}
 fn end_group(&mut self,mark:GroupMark)->Result<(),()>{if self.fail{return Err(())}self.events.push(format!("-{}",mark.0));Ok(())}
}
struct Ctx<'a>{draw:&'a mut FakeDraw}
struct Painter{layers:Vec<CanvasLayer>,ops:compact_scope_buffer::CanvasCompactScopeBuffer,stack:compact_scope_stack::CanvasCompactScopeStack,index:usize,serial:u64}
impl Painter {fn step(&mut self,ctx:&mut Ctx<'_>)->Result<(),CanvasCandidatePaintError>{let inner=();
''' + dispatch + '''
                let _ = layer;ctx.draw.events.push(format!("p:{index}:{isolated_node}"));
            }
        }
        self.index+=1;Ok(())
}}
const GRANT:RetainedCloneGrant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:65536,maximum_capacity_bytes:16777216,maximum_release_bytes:16777216,maximum_depth:4};
fn prepared(raw:&str)->(Vec<CanvasLayer>,compact_scope_buffer::CanvasCompactScopeBuffer){
 let layers:Vec<CanvasLayer>=serde_json::from_str(raw).unwrap();let mut build=match compact_scope_build::CanvasCompactScopeBuild::new(layers,4){Ok(value)=>value,Err(_)=>panic!("extent")};
 loop{match build.step(GRANT).0{compact_scope_build::CanvasScopeBuildStep::Pending=>{},compact_scope_build::CanvasScopeBuildStep::Ready=>break,compact_scope_build::CanvasScopeBuildStep::Rejected(_)=>panic!("invalid")}}build.take_ready(GRANT).unwrap().0
}
fn close(mut painter:Painter){painter.ops.close_step(GRANT).unwrap();drop(painter.layers);}
#[test] fn exact_dispatch_uses_nested_group_and_isolated_node_once(){
 let (layers,ops)=prepared(r#"[{"groups":[{"id":"g","opacity":0.5,"blendMode":"multiply"}]},{"opacity":0.5,"blendMode":"screen","groups":[{"id":"g","opacity":0.5,"blendMode":"multiply"}]}]"#);
 let mut painter=Painter{layers,ops,stack:Default::default(),index:0,serial:0};let mut draw=FakeDraw{events:Vec::new(),fail:false};while painter.index<painter.ops.len(){painter.step(&mut Ctx{draw:&mut draw}).unwrap();}
 assert_eq!(draw.events,["+1:0.5:multiply","p:0:false","+2:0.5:screen","p:1:true","-2","-1"]);assert!(painter.stack.is_empty());close(painter);
}
#[test] fn draw_denial_keeps_input_and_operation_owner(){
 let (layers,ops)=prepared(r#"[{"groups":[{"id":"g","opacity":1,"blendMode":"normal"}]}]"#);let mut painter=Painter{layers,ops,stack:Default::default(),index:0,serial:0};let mut draw=FakeDraw{events:Vec::new(),fail:true};
 assert!(painter.step(&mut Ctx{draw:&mut draw}).is_err());assert_eq!(painter.index,0);assert_eq!(painter.layers.len(),1);assert!(!painter.ops.is_empty());close(painter);
}
'''
body='\n'.join([previous['stub'],'use serde::Deserialize;','mod canvas2d_paint { use serde::Deserialize;',previous['segment'],'}',previous['face'],previous['wire'],extra])
source=out/'canvas-compact-consumer-test.rs';binary=out/('canvas-compact-consumer-test.exe' if sys.platform=='win32' else 'canvas-compact-consumer-test');rsp=out/'canvas-compact-consumer-test.rsp';source.write_text(body)
args=list(previous['args']);args[args.index(str(previous['source']))]=str(source);args[args.index(str(previous['binary']))]=str(binary);rsp.write_text('\n'.join(args)+'\n')
try:
    subprocess.run(['repo','tools','exec','--light','rustc','--','@'+str(rsp)],check=True)
    subprocess.run([str(binary),'--test-threads=1'],check=True)
finally:source.unlink(missing_ok=True);binary.unlink(missing_ok=True);rsp.unlink(missing_ok=True)
