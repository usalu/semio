//! 🧪️ Exercises the ticket candidate against interface-shaped scene and JSON dependencies.
#![allow(dead_code)]
extern crate self as semio_framework_pack_json;
extern crate self as semio_framework_value;
extern crate self as semio_s_artifact_draw_drawing_scene;
use std::sync::Arc;
#[macro_export]macro_rules! artifact_retire_leaf{($t:ty)=>{impl $crate::retirement::RetireOwned for $t{type RetirementCursor=();fn retirement_seed(self){}}};}
#[derive(Clone,Copy)]pub struct SceneIdentity{pub instance:u32,pub revision:u32}impl SceneIdentity{pub fn matches(self,other:Self)->bool{self.instance!=0&&self.instance==other.instance&&self.revision==other.revision}}
pub mod identity{pub use super::SceneIdentity;}
pub struct RasterImage(pub u8);
pub mod raster{use super::*;pub struct RasterSceneAsset{pub id:String,pub image:Arc<RasterImage>}}
pub mod preparation{use super::*;pub struct DocumentScenePlan{pub assets:Vec<raster::RasterSceneAsset>}}
pub mod asset{
 use super::*;
 pub struct PreparedRasterUri{pub identity:SceneIdentity,pub index:usize,pub image:Arc<RasterImage>,pub data:Vec<u8>}
 impl PreparedRasterUri{
  pub fn bytes(&self,id:SceneIdentity,index:usize)->Option<&[u8]>{(id.matches(self.identity)&&index==self.index).then_some(self.data.as_slice())}
  pub fn matches_asset(&self,id:SceneIdentity,index:usize,asset:&raster::RasterSceneAsset)->bool{self.bytes(id,index).is_some()&&Arc::ptr_eq(&self.image,&asset.image)}
 }
}
#[derive(Debug)]pub struct ValueError;impl ValueError{pub fn literal(_:ValueRefusalKind,_:&'static str)->Self{Self}}
pub enum ValueRefusalKind{InvariantViolated}
#[derive(Clone,Copy,Default)]pub struct RetainedCloneGrant{pub maximum_items:usize,pub maximum_copy_bytes:usize,pub maximum_capacity_bytes:usize,pub maximum_release_bytes:usize,pub maximum_depth:usize}
#[derive(Clone,Copy,Default)]pub struct RetainedCloneProgress{pub copied_items:usize,pub copied_bytes:usize}
#[derive(Default)]pub struct RetirementDemand{pub copy_bytes:usize,pub depth:usize}
pub struct NativeEncodeControl<'a>(std::marker::PhantomData<&'a ()>);
pub mod native_encoding{pub struct NativeEncodeEffectSettlement;pub struct NativeEncodeEffectReceipt;pub struct NativeEncodeAllocationProgress;pub struct NativeEncodeAllocationOutcome;}
pub mod paged{pub trait Utf8Text{fn text_bytes(&self)->usize;fn text_chunk_count(&self)->usize;fn text_chunk(&self,index:usize)->Option<&str>;}}
pub mod retirement{pub trait RetireOwned{type RetirementCursor;fn retirement_ready(&self)->bool{true}fn retirement_seed(self)->Self::RetirementCursor;fn controlled_retirement_supported()->bool{true}}}
impl retirement::RetireOwned for asset::PreparedRasterUri{type RetirementCursor=();fn retirement_seed(self){}}
impl<A,B,C,D> retirement::RetireOwned for (A,B,C,D){type RetirementCursor=();fn retirement_seed(self){}}
#[derive(Clone)]pub enum DslValue{Array(Vec<DslValue>),Object(Vec<(String,DslValue)>),String(String),Number}
pub enum JsonWriteNode<'a>{NativeString(&'a dyn paged::Utf8Text),Array(usize),Object(usize),String(&'a str),Number}
pub trait JsonWriteSource{fn node_at_path(&self,path:&[usize])->Result<JsonWriteNode<'_>,ValueError>;fn object_key_at_path(&self,path:&[usize],index:usize)->Result<&str,ValueError>;}
impl DslValue{fn at(&self,path:&[usize])->Result<&Self,ValueError>{let mut current=self;for i in path{current=match current{Self::Array(values)=>values.get(*i),Self::Object(fields)=>fields.get(*i).map(|row|&row.1),_=>None}.ok_or(ValueError)?;}Ok(current)}}
impl JsonWriteSource for DslValue{
 fn node_at_path(&self,path:&[usize])->Result<JsonWriteNode<'_>,ValueError>{Ok(match self.at(path)?{Self::Array(values)=>JsonWriteNode::Array(values.len()),Self::Object(fields)=>JsonWriteNode::Object(fields.len()),Self::String(value)=>JsonWriteNode::String(value),Self::Number=>JsonWriteNode::Number})}
 fn object_key_at_path(&self,path:&[usize],index:usize)->Result<&str,ValueError>{let Self::Object(fields)=self.at(path)? else{return Err(ValueError)};Ok(fields.get(index).ok_or(ValueError)?.0.as_str())}
}
pub struct JsonBorrowedWriteCursor{a:Option<usize>,b:Option<native_encoding::NativeEncodeAllocationProgress>,c:Option<native_encoding::NativeEncodeAllocationOutcome>}impl JsonBorrowedWriteCursor{
 pub fn new()->Self{Self{a:None,b:None,c:None}}pub fn set_output_ceiling(&mut self,_:usize){}
 pub fn normal_step_demands_with_copy<S:JsonWriteSource>(&self,_:&S,_:usize)->Result<RetirementDemand,ValueError>{Ok(Default::default())}
 pub fn bind_original_turn(&mut self,_:&native_encoding::NativeEncodeEffectSettlement,_:RetainedCloneProgress)->Result<(),ValueError>{Ok(())}
 pub fn acknowledge_posted_turn(&mut self,_:native_encoding::NativeEncodeEffectReceipt)->Result<(),(ValueError,native_encoding::NativeEncodeEffectReceipt)>{Ok(())}
 pub fn allocation_state_mut(&mut self)->(&mut Option<usize>,&mut Option<native_encoding::NativeEncodeAllocationProgress>,&mut Option<native_encoding::NativeEncodeAllocationOutcome>){(&mut self.a,&mut self.b,&mut self.c)}
 pub fn step<S:JsonWriteSource>(&mut self,source:&S,_:usize,_:&mut NativeEncodeControl<'_>,_:RetainedCloneGrant)->Result<Option<String>,ValueError>{
  let JsonWriteNode::Array(count)=source.node_at_path(&[])? else{return Err(ValueError)};let mut output=String::new();
  for row in 0..count{assert_eq!(source.object_key_at_path(&[row,1],0)?,"src");let JsonWriteNode::NativeString(text)=source.node_at_path(&[row,1,0])? else{return Err(ValueError)};for n in 0..text.text_chunk_count(){output.push_str(text.text_chunk(n).ok_or(ValueError)?)}output.push('|');}
  Ok(Some(output))
 }
 pub fn last_turn_work(&self)->u64{1}pub fn normal_step_progress(&self)->RetainedCloneProgress{Default::default()}
}
impl retirement::RetireOwned for JsonBorrowedWriteCursor{type RetirementCursor=();fn retirement_seed(self){}}
fn fault(_:&'static str)->ValueError{ValueError}
struct UriText{identity:SceneIdentity,index:usize,uri:asset::PreparedRasterUri}
impl paged::Utf8Text for UriText{
 fn text_bytes(&self)->usize{self.uri.bytes(self.identity,self.index).map_or(0,<[u8]>::len)}
 fn text_chunk_count(&self)->usize{self.text_bytes().div_ceil(256)}
 fn text_chunk(&self,index:usize)->Option<&str>{let bytes=self.uri.bytes(self.identity,self.index)?;let start=index.checked_mul(256)?;let end=start.saturating_add(256).min(bytes.len());if start>=end{return None}std::str::from_utf8(&bytes[start..end]).ok()}
}
#[path="viewer-canvas-json-candidate.rs"]mod candidate;
fn record(id:&str)->DslValue{DslValue::Object(vec![("id".into(),DslValue::String("node".into())),("image".into(),DslValue::Object(vec![("assetId".into(),DslValue::String(id.into())),("width".into(),DslValue::Number),("height".into(),DslValue::Number)]))])}
fn main(){
 let identity=SceneIdentity{instance:1,revision:1};let red=Arc::new(RasterImage(1));let green=Arc::new(RasterImage(2));let blue=Arc::new(RasterImage(3));
 let plan=preparation::DocumentScenePlan{assets:vec![raster::RasterSceneAsset{id:"shared".into(),image:red},raster::RasterSceneAsset{id:"shared".into(),image:green},raster::RasterSceneAsset{id:"blue".into(),image:blue}]};
 let grant=RetainedCloneGrant{maximum_items:10,maximum_copy_bytes:100000,maximum_depth:10,..Default::default()};
 let bound=|index:usize|{let a=&plan.assets[index];let uri=asset::PreparedRasterUri{identity,index,image:a.image.clone(),data:vec![b'0'+index as u8]};match candidate::BoundImage::admit(uri,identity,index,a,grant){Ok((value,_))=>value,Err(_)=>panic!("bound")}};
 let binding=|uri|Some(candidate::ImageBinding{image_field:1,asset_field:0,uri});
 let inputs=||DslValue::Array(vec![record("shared"),record("shared"),record("blue")]);
 let (mut owner,_)=match candidate::ViewerCanvasJson::admit(inputs(),vec![bound(0),bound(1),bound(2)],vec![binding(0),binding(0),binding(2)],identity,7,&plan,10000,grant){Ok(v)=>v,Err(_)=>panic!("admit")};
 let mut control=NativeEncodeControl(std::marker::PhantomData);
 assert!(owner.step(identity,7,&plan,1,&mut control,RetainedCloneGrant{maximum_items:0,..grant}).unwrap().is_none());assert_eq!(owner.last_turn_work(),0);
 let mut output=None;for _ in 0..30{let next=owner.step(identity,7,&plan,1,&mut control,grant).unwrap();assert!(owner.last_turn_work()<=1);if let Some(done)=next{output=Some(done);break}}
 assert_eq!(output.as_deref(),Some("0|0|2|"));
 let(mut wrong,_)=match candidate::ViewerCanvasJson::admit(inputs(),vec![bound(0),bound(1),bound(2)],vec![binding(1),binding(0),binding(2)],identity,7,&plan,10000,grant){Ok(v)=>v,Err(_)=>panic!("wrong")};
 let mut refused=false;for _ in 0..30{match wrong.step(identity,7,&plan,1,&mut control,grant){Ok(None)=>{},Err(_)=>{refused=true;break},Ok(Some(_))=>panic!("wrong duplicate published")}}assert!(refused);
 let(mut missing,_)=match candidate::ViewerCanvasJson::admit(DslValue::Array(vec![record("missing")]),vec![bound(0)],vec![binding(0)],identity,7,&plan,10000,grant){Ok(v)=>v,Err(_)=>panic!("missing")};let mut absent=false;for _ in 0..40{match missing.step(identity,7,&plan,1,&mut control,grant){Ok(None)=>{},Err(_)=>{absent=true;break},Ok(Some(_))=>panic!("missing asset published")}}assert!(absent);
 let(mut stale,_)=match candidate::ViewerCanvasJson::admit(inputs(),vec![bound(0)],vec![binding(0),binding(0),binding(0)],identity,7,&plan,10000,grant){Ok(v)=>v,Err(_)=>panic!("stale")};
 assert!(stale.step(identity,8,&plan,1,&mut control,grant).is_err());stale.cancel();assert!(stale.step(identity,7,&plan,1,&mut control,grant).is_err());
 println!("multi-image validation, shared identity, denial, stale and cancel passed");
}
