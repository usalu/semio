#![allow(dead_code)]
extern crate self as ui_contract;
pub const UI_TEXT_MAX_BYTES: usize = 4096;
pub mod window_resource {
 #[derive(Clone,Copy,Debug,PartialEq,Eq)] pub struct WindowResource { pub owner:u64,pub bytes:u32 }
 #[derive(Clone,Copy,Debug,PartialEq,Eq)] pub struct WindowResourcePage { pub resource:WindowResource }
 pub const WINDOW_RESOURCE_CONTENT_BODY_KEY:&str="framework.scene.content";pub const WINDOW_RESOURCE_PAGE_BYTES:usize=131072;
 impl WindowResource {pub fn parse_request_key(_: &str)->Option<Self>{None}}
 impl WindowResourcePage {pub fn parse(_: &str)->Option<Self>{None}}
}
use std::mem::size_of;
use window_resource::WindowResourcePage;
#[derive(Clone,Copy,PartialEq,Eq)] pub struct PageFrontier {pub window_generation:u64,pub document_generation:u64,pub document_revision:u64,pub surface:u64}
#[derive(Default)] pub struct RetainedCloneProgress {pub copied_items:usize,pub copied_bytes:usize}
#[derive(Clone,Copy)] pub struct RetainedCloneGrant {pub maximum_items:usize,pub maximum_depth:usize,pub maximum_copy_bytes:usize}
pub struct RetainedAllocationEffect<'a>(std::marker::PhantomData<&'a ()>);
impl RetainedAllocationEffect<'_> {pub fn grant(&self)->RetainedCloneGrant{unimplemented!()} pub fn performed(&mut self,_:u64)->Result<bool,ValueError>{unimplemented!()} pub fn nested(&mut self,_:RetainedCloneGrant)->RetainedAllocationEffect<'_>{unimplemented!()}}
#[derive(Debug)] pub struct ValueError;impl ValueError {pub fn with_retained_progress(self,_:RetainedCloneProgress)->Self{self}}
fn invalid()->ValueError{ValueError}
pub struct Witness;impl Witness {pub fn begin(&self,_:WindowResourcePage)->Result<(),()>{Ok(())}}
pub struct PagedPageCheckpoint {pub frontier:PageFrontier,pub initial_witness:Witness}
impl PagedPageCheckpoint {pub fn append(&mut self,_:PageFrontier,_:&str,_:&mut RetainedAllocationEffect<'_>)->Result<(usize,RetainedCloneProgress),ValueError>{unimplemented!()}}
#[path = "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/⚙️engine/🪟️surfaces/🚚️resource/📄️paged-checkpoint/🧵️content-frames/🦀️.rs"] mod content_frames;
fn main() {}
