from pathlib import Path
import subprocess, zipfile
t=Path(__file__).parent
z=zipfile.ZipFile(t/"🗑️generated/wgpu-group-blend-packet-inline-dec13.zip")
f=next(n for n in z.namelist() if n.endswith("🫥️group-alpha/🦀️.rs"))
source="\n".join(line for line in z.read(f).decode().splitlines() if not line.startswith("//!"))
h=r'''
extern crate self as semio_ui_theme;
pub mod geometry { #[derive(Clone, Copy)] pub struct Rect { pub x:f32,pub y:f32,pub w:f32,pub h:f32 } }
use std::mem::size_of;
#[derive(Clone, Copy, Debug, PartialEq)] pub struct ScissorRect { pub x:u32,pub y:u32,pub w:u32,pub h:u32 }
impl ScissorRect {
 fn from_rect(r: geometry::Rect,_:f32)->Self { Self{x:r.x as u32,y:r.y as u32,w:r.w as u32,h:r.h as u32} }
 fn intersect(&self, _: &Self)->Self {*self}
}
#[derive(Default)] pub struct DrawLayer { scissor:Option<ScissorRect>, clip:Option<()>, foreground_of:Option<usize>, group:Option<GroupAlpha> }
struct Layers(Vec<DrawLayer>);
impl Layers { fn try_push(&mut self,l:DrawLayer)->Result<(),()>{self.0.push(l);Ok(())} }
pub struct DrawList { group_active:Option<GroupAlpha>, group_active_generation:u64,group_sequence:u64,scissor_stack:Vec<ScissorRect>,clip_stack:Vec<()>,screen_h:f32,layers:Layers,admit:bool }
impl DrawList { fn claim_retained_output(&mut self,_:usize,_:usize)->bool{self.admit} fn active_foreground_of(&self)->Option<usize>{None} }
mod group { use super::*; SOURCE }
use group::*;
fn draw()->DrawList { DrawList{group_active:None,group_active_generation:0,group_sequence:0,scissor_stack:vec![],clip_stack:vec![],screen_h:10.,layers:Layers(vec![]),admit:true} }
fn rect()->geometry::Rect { geometry::Rect{x:0.,y:0.,w:4.,h:4.} }
#[test] fn crossed_and_reused_marks_fail_without_mutation(){
 let mut d=draw(); let r=rect();
 let a=d.begin_group(r,1.,GroupBlendMode::Multiply,true,1).unwrap();
 let b=d.begin_group(r,0.5,GroupBlendMode::Screen,true,2).unwrap();
 assert_eq!(d.end_group(a),Err(GroupError::MismatchedEnd));
 d.end_group(b).unwrap(); d.end_group(a).unwrap();
 let c=d.begin_group(r,1.,GroupBlendMode::Normal,true,1).unwrap();
 assert_eq!(d.end_group(a),Err(GroupError::MismatchedEnd));
 assert_eq!(d.layers.0.last().unwrap().group.unwrap().composite_space,GroupCompositeSpace::CanvasSrgb);
 d.end_group(c).unwrap();
 assert_eq!(d.end_group(c),Err(GroupError::MismatchedEnd));
}
#[test] fn refused_open_close_keep_inline_state() {
 let mut d=draw(); let r=rect();
 assert_eq!(d.begin_group(r,f32::NAN,GroupBlendMode::Normal,true,0),Err(GroupError::InvalidOpacity));
 d.admit=false; assert_eq!(d.begin_group(r,1.,GroupBlendMode::Normal,true,3),Err(GroupError::Capacity)); assert!(d.group_active.is_none());
 d.admit=true; let mark=d.begin_group(r,1.,GroupBlendMode::Normal,true,3).unwrap();
 d.admit=false; assert_eq!(d.end_group(mark),Err(GroupError::Capacity)); assert!(d.group_active.is_some());
 d.admit=true; d.end_group(mark).unwrap();
}
#[test] fn legacy_limit_and_full_alpha_are_preserved(){
 let mut d=draw(); let r=rect();
 let skip=d.begin_group_alpha(r,1.); d.end_group_alpha(skip); assert!(d.layers.0.is_empty());
 let mut marks=vec![]; for _ in 0..4 {marks.push(d.begin_group_alpha(r,0.5));}
 let denied=d.begin_group_alpha(r,0.5); assert_eq!(d.layers.0.len(),4); d.end_group_alpha(denied);
 assert_eq!(d.group_active.unwrap().depth,4);
 assert_eq!(d.group_active.unwrap().composite_space,GroupCompositeSpace::LinearAttachment);
 while let Some(m)=marks.pop(){d.end_group_alpha(m)} assert!(d.group_active.is_none());
}
#[test] fn explicit_depth_exceeds_legacy_limit(){
 let mut d=draw(); let mut marks=vec![];
 for id in 0..255 { marks.push(d.begin_group(rect(),1.,GroupBlendMode::Normal,true,id).unwrap()); }
 assert_eq!(d.begin_group(rect(),1.,GroupBlendMode::Normal,true,256),Err(GroupError::Depth));
 while let Some(m)=marks.pop(){d.end_group(m).unwrap()} assert!(d.group_active.is_none());
}
'''
out=t/"🗑️generated"
source_file=out/"group-packet-inline-harness.rs"
binary=out/"group-packet-inline-test"
source_file.write_text(h.replace("SOURCE",source))
subprocess.run(["repo","tools","exec","--light","rustc","--","--edition=2021","--test",str(source_file),"-o",str(binary)],check=True)
subprocess.run([str(binary)],check=True)
