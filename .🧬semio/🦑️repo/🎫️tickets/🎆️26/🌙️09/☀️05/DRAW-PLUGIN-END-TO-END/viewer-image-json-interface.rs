//! 🧪️ Type-checks the actual viewer projection owner against interface-shaped dependencies.
#![allow(dead_code)]
extern crate self as semio_framework_pack_json;
extern crate self as semio_framework_value;
extern crate self as semio_s_artifact_draw_drawing_scene;
use std::sync::Arc;
#[derive(Clone,Copy)]pub struct SceneIdentity{pub instance:u32,pub revision:u32}
pub mod identity{pub use super::SceneIdentity;}
pub struct RasterImage;
pub mod raster{use super::*;pub struct RasterSceneAsset{pub id:String,pub image:Arc<RasterImage>}}
pub mod asset{
 use super::*;
 pub struct PreparedRasterUri{pub identity:SceneIdentity,pub index:usize,pub image:Arc<RasterImage>,pub data:Vec<u8>}
 impl PreparedRasterUri{
  pub fn bytes(&self,id:SceneIdentity,index:usize)->Option<&[u8]>{(id.instance==self.identity.instance&&id.revision==self.identity.revision&&index==self.index).then_some(self.data.as_slice())}
  pub fn matches_asset(&self,id:SceneIdentity,index:usize,asset:&raster::RasterSceneAsset)->bool{self.bytes(id,index).is_some()&&Arc::ptr_eq(&self.image,&asset.image)}
 }
}
#[derive(Debug)]pub struct ValueError;impl ValueError{pub fn literal(_:ValueRefusalKind,_:&'static str)->Self{Self}}
pub enum ValueRefusalKind{InvariantViolated}
#[derive(Clone,Copy,Default)]pub struct RetainedCloneGrant{pub maximum_items:usize,pub maximum_copy_bytes:usize,pub maximum_capacity_bytes:usize,pub maximum_release_bytes:usize,pub maximum_depth:usize}
#[derive(Default)]pub struct RetainedCloneProgress{pub copied_items:usize,pub copied_bytes:usize}
#[derive(Default)]pub struct RetirementDemand;
pub struct NativeEncodeControl<'a>(std::marker::PhantomData<&'a ()>);
pub mod paged{pub trait Utf8Text{fn text_bytes(&self)->usize;fn text_chunk_count(&self)->usize;fn text_chunk(&self,index:usize)->Option<&str>;}}
pub mod retirement{pub trait RetireOwned{type RetirementCursor;fn retirement_ready(&self)->bool{true}fn retirement_seed(self)->Self::RetirementCursor;fn controlled_retirement_supported()->bool{true}}}
#[derive(Clone)]pub enum DslValue{Object(Vec<(String,DslValue)>),String(String),Number}
pub enum JsonWriteNode<'a>{NativeString(&'a dyn paged::Utf8Text),Object(usize),String(&'a str),Number}
pub trait JsonWriteSource{fn node_at_path(&self,path:&[usize])->Result<JsonWriteNode<'_>,ValueError>;fn object_key_at_path(&self,path:&[usize],index:usize)->Result<&str,ValueError>;}
impl DslValue{fn at(&self,path:&[usize])->Result<&Self,ValueError>{let mut current=self;for i in path{let Self::Object(fields)=current else{return Err(ValueError)};current=&fields.get(*i).ok_or(ValueError)?.1;}Ok(current)}}
impl JsonWriteSource for DslValue{
 fn node_at_path(&self,path:&[usize])->Result<JsonWriteNode<'_>,ValueError>{Ok(match self.at(path)?{Self::Object(fields)=>JsonWriteNode::Object(fields.len()),Self::String(value)=>JsonWriteNode::String(value),Self::Number=>JsonWriteNode::Number})}
 fn object_key_at_path(&self,path:&[usize],index:usize)->Result<&str,ValueError>{let Self::Object(fields)=self.at(path)? else{return Err(ValueError)};Ok(fields.get(index).ok_or(ValueError)?.0.as_str())}
}
pub mod native_encoding{pub struct NativeEncodeEffectSettlement;pub struct NativeEncodeEffectReceipt;pub struct NativeEncodeAllocationProgress;pub struct NativeEncodeAllocationOutcome;}
pub struct JsonBorrowedWriteCursor{a:Option<usize>,b:Option<native_encoding::NativeEncodeAllocationProgress>,c:Option<native_encoding::NativeEncodeAllocationOutcome>}impl JsonBorrowedWriteCursor{
 pub fn new()->Self{Self{a:None,b:None,c:None}}pub fn set_output_ceiling(&mut self,_:usize){}
 pub fn normal_step_demands_with_copy<S:JsonWriteSource>(&self,_:&S,_:usize)->Result<RetirementDemand,ValueError>{Ok(Default::default())}
 pub fn bind_original_turn(&mut self,_:&native_encoding::NativeEncodeEffectSettlement,_:RetainedCloneProgress)->Result<(),ValueError>{Ok(())}
 pub fn acknowledge_posted_turn(&mut self,_:native_encoding::NativeEncodeEffectReceipt)->Result<(),(ValueError,native_encoding::NativeEncodeEffectReceipt)>{Ok(())}
 pub fn allocation_state_mut(&mut self)->(&mut Option<usize>,&mut Option<native_encoding::NativeEncodeAllocationProgress>,&mut Option<native_encoding::NativeEncodeAllocationOutcome>){(&mut self.a,&mut self.b,&mut self.c)}
 pub fn normal_step_demands<S:JsonWriteSource>(&self,_:&S)->Result<RetirementDemand,ValueError>{Ok(Default::default())}
 pub fn step<S:JsonWriteSource>(&mut self,source:&S,_:usize,_:&mut NativeEncodeControl<'_>,_:RetainedCloneGrant)->Result<Option<String>,ValueError>{assert_eq!(source.object_key_at_path(&[1],0)?,"src");let JsonWriteNode::NativeString(text)=source.node_at_path(&[1,0])? else{return Err(ValueError)};let mut result=String::new();for index in 0..text.text_chunk_count(){result.push_str(text.text_chunk(index).ok_or(ValueError)?)}Ok(Some(result))}
 pub fn progress(&self)->(usize,bool){(0,false)}pub fn last_turn_work(&self)->u64{0}pub fn normal_step_progress(&self)->RetainedCloneProgress{Default::default()}
}
impl retirement::RetireOwned for JsonBorrowedWriteCursor{type RetirementCursor=();fn retirement_seed(self){}}
impl retirement::RetireOwned for (DslValue,asset::PreparedRasterUri,JsonBorrowedWriteCursor){type RetirementCursor=();fn retirement_seed(self){}}
#[path="../../../../../../../✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/👁️viewer/🎭️modes/👁️view/🪟️windows/🖼️canvas/📤️json/🦀️.rs"]mod projection;
fn main(){
 let identity=SceneIdentity{instance:1,revision:1};let image=Arc::new(RasterImage);
 let asset=raster::RasterSceneAsset{id:"same".into(),image:image.clone()};
 let record=DslValue::Object(vec![("id".into(),DslValue::String("node".into())),("image".into(),DslValue::Object(vec![("assetId".into(),DslValue::String("same".into())),("width".into(),DslValue::Number),("height".into(),DslValue::Number)]))]);
 let payload=format!("data:image/png;base64,{}", "A".repeat(513));let uri=asset::PreparedRasterUri{identity,index:0,image,data:payload.as_bytes().to_vec()};
 let grant=RetainedCloneGrant{maximum_items:10,maximum_copy_bytes:100000,maximum_depth:10,..Default::default()};
 let blocked=asset::PreparedRasterUri{identity,index:0,image:asset.image.clone(),data:payload.as_bytes().to_vec()};let denied=projection::ViewerImageJson::admit(record.clone(),blocked,identity,0,&asset,1,0,10000,RetainedCloneGrant{maximum_items:0,..grant});assert!(matches!(denied,Err((None,_,_))));
 let other=raster::RasterSceneAsset{id:"same".into(),image:Arc::new(RasterImage)};let changed=asset::PreparedRasterUri{identity,index:0,image:asset.image.clone(),data:payload.as_bytes().to_vec()};assert!(matches!(projection::ViewerImageJson::admit(record.clone(),changed,identity,0,&other,1,0,10000,grant),Err((Some(_),_,_))));
 let (mut owner,progress)=match projection::ViewerImageJson::admit(record,uri,identity,0,&asset,1,0,10000,grant){Ok(v)=>v,Err(_)=>panic!("admit")};
 assert_eq!(progress.copied_items,1);let mut control=NativeEncodeControl(std::marker::PhantomData);assert_eq!(owner.step(1,&mut control,grant).unwrap().unwrap(),payload);
 owner.cancel();assert!(owner.step(1,&mut control,grant).is_err());println!("borrowed image source and admission checks passed");
}
