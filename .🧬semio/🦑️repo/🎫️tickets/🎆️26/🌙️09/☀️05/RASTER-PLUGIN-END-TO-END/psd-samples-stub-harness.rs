//! 🧪️ Isolated executable against minimal owner/model stubs; real dependency compilation is still required.
extern crate self as semio_framework_value;
extern crate self as semio_s_artifact_stdio_psd;
#[derive(Clone,Copy,Debug,Default)] pub struct RetainedCloneGrant{pub maximum_items:usize,pub maximum_copy_bytes:usize,pub maximum_capacity_bytes:usize,pub maximum_release_bytes:usize,pub maximum_depth:usize}
#[derive(Clone,Copy,Debug,Default)] pub struct RetirementDemand{pub copy_bytes:usize,pub capacity_bytes:usize,pub depth:usize}
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)] pub struct RetainedCloneProgress{pub copied_items:usize,pub copied_bytes:usize,pub retained_capacity_bytes:usize}
impl RetainedCloneProgress{pub fn fits(&self,g:RetainedCloneGrant)->bool{self.copied_items<=g.maximum_items&&self.copied_bytes<=g.maximum_copy_bytes&&self.retained_capacity_bytes<=g.maximum_capacity_bytes}}
pub enum RetainedCloneStep{Progress(RetainedCloneProgress),Complete(RetainedCloneProgress)}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum ValueRefusalKind{InvalidValue,AllocationFailed,InvariantViolated}
#[derive(Debug)] pub struct ValueError{pub kind:ValueRefusalKind,pub retained:RetainedCloneProgress}
impl ValueError{pub fn literal(kind:ValueRefusalKind,_:&str)->Self{Self{kind,retained:Default::default()}}pub fn with_retained_progress(mut self,progress:RetainedCloneProgress)->Self{self.retained=progress;self}pub fn retained_progress(&self)->RetainedCloneProgress{self.retained}}
pub mod retained_clone{use super::*;pub fn retained_clone_grant_admits(g:RetainedCloneGrant,d:RetirementDemand)->bool{g.maximum_copy_bytes>=d.copy_bytes&&g.maximum_capacity_bytes>=d.capacity_bytes&&g.maximum_depth>=d.depth}}
pub mod retirement{pub mod controlled{pub struct ControlledRetirement<T>(pub T);impl<T> ControlledRetirement<T>{pub fn retain(value:T)->Self{Self(value)}}}}
#[derive(Clone,Copy,PartialEq,Eq)] pub enum PsdColorMode{Rgb,Grayscale,Other}
impl PsdColorMode{pub fn channels(self)->usize{if self==Self::Rgb{3}else{1}}}
#[derive(Clone,Copy,Default)] pub struct PsdRect{pub top:i32,pub left:i32,pub bottom:i32,pub right:i32}
impl PsdRect{pub fn width(self)->usize{usize::try_from(i64::from(self.right)-i64::from(self.left)).unwrap_or(0)}pub fn height(self)->usize{usize::try_from(i64::from(self.bottom)-i64::from(self.top)).unwrap_or(0)}}
pub struct PsdPlane{pub id:i16,pub data:Vec<u8>}
pub struct PsdMask{pub rect:PsdRect,pub default_color:u8,pub flags:u8,pub parameters:Vec<u8>}
impl PsdMask{pub fn disabled(&self)->bool{self.flags&2!=0}}
pub struct PsdLayer{pub rect:PsdRect,pub planes:Vec<PsdPlane>,pub mask:Option<PsdMask>}
pub struct PsdDocument{pub depth:u16,pub width:u32,pub height:u32,pub color_mode:PsdColorMode,pub composite:Vec<Vec<u8>>}
#[path="psd-samples-draft.rs"] mod draft;
use draft::PsdRasterSamples;
fn grant()->RetainedCloneGrant{RetainedCloneGrant{maximum_items:16,maximum_copy_bytes:32768,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:16}}
fn run(mut cursor:PsdRasterSamples)->Vec<u8>{for _ in 0..100{if cursor.done(){break}cursor.advance(grant(),1).unwrap();}assert!(cursor.done());cursor.take().unwrap()}
fn main(){
 let document=PsdDocument{depth:8,width:2,height:1,color_mode:PsdColorMode::Rgb,composite:vec![]};let rect=PsdRect{top:0,left:0,bottom:1,right:2};let mut layer=PsdLayer{rect,planes:vec![PsdPlane{id:0,data:vec![10,20]},PsdPlane{id:1,data:vec![30,40]},PsdPlane{id:2,data:vec![50,60]},PsdPlane{id:-1,data:vec![70,80]},PsdPlane{id:-2,data:vec![64]}],mask:Some(PsdMask{rect:PsdRect{top:0,left:1,bottom:1,right:2},default_color:255,flags:0,parameters:vec![]})};
 assert_eq!(run(PsdRasterSamples::layer(&document,&layer).unwrap()),vec![10,30,50,70,20,40,60,80]);assert_eq!(run(PsdRasterSamples::masked_layer(&document,&layer).unwrap()),vec![10,30,50,70,20,40,60,20]);layer.mask.as_mut().unwrap().default_color=0;assert_eq!(run(PsdRasterSamples::masked_layer(&document,&layer).unwrap()),vec![10,30,50,0,20,40,60,20]);layer.mask.as_mut().unwrap().default_color=255;assert_eq!(run(PsdRasterSamples::mask(&document,&layer,PsdRect{top:0,left:0,bottom:1,right:3}).unwrap()),vec![255,255,255,255,64,64,64,255,255,255,255,255]);layer.mask.as_mut().unwrap().flags=2;assert_eq!(run(PsdRasterSamples::masked_layer(&document,&layer).unwrap()),vec![10,30,50,70,20,40,60,80]);layer.mask.as_mut().unwrap().flags=1;assert!(PsdRasterSamples::masked_layer(&document,&layer).is_err());layer.mask=None;layer.planes[1].data.clear();assert!(PsdRasterSamples::layer(&document,&layer).is_err());
 let args:Vec<_>=std::env::args().skip(1).map(|value|value.parse::<usize>().unwrap()).collect();assert_eq!(args.len(),4);draft::stub_overage::run(args[0],args[1],args[2],args[3]);println!("PSD sample draft: 7 sample checks and allocator latch law passed with value-owner stubs");
}
