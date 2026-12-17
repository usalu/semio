import {resolve,join} from "node:path";
const dir=import.meta.dir,out=join(dir,"🗑️generated","replace-drawing-owned");await Bun.$`mkdir -p ${out}`.quiet();
const candidate=resolve(dir,"replace-drawing-content-owned.rs");
const shim=`extern crate self as semio_framework_value;
extern crate self as semio_framework_value_persistent;
extern crate self as semio_s_artifact_draw_drawing_model;
#[derive(Clone,Copy,Default)]pub struct RetainedCloneGrant{pub maximum_items:usize,pub maximum_copy_bytes:usize,pub maximum_depth:usize}
#[derive(Default)]pub struct RetainedCloneProgress{pub copied_items:usize,pub copied_bytes:usize}
pub mod retirement{pub trait RetireOwned{type RetirementCursor;fn retirement_seed(self)->Self::RetirementCursor;fn controlled_retirement_supported()->bool{true}}
impl<A,B> RetireOwned for (A,B){type RetirementCursor=();fn retirement_seed(self){}}
impl<A,B,C,D> RetireOwned for (A,B,C,D){type RetirementCursor=();fn retirement_seed(self){}}}
pub mod paged{pub struct PagedUtf8<const N:usize>(pub String);pub struct PagedMap<T,const N:usize>(pub Vec<T>);}
pub mod list{pub struct PagedList<T,const N:usize>(pub Vec<T>);}
pub struct DrawingArtboard{pub width:u32,pub height:u32}
pub struct DrawingImageAsset{pub data:Vec<u8>}
pub struct DrawingLayerNode{pub id:u32}
pub mod snapshot{use super::*;pub struct DrawingSnapshot{pub schema:paged::PagedUtf8<{usize::MAX}>,pub id:paged::PagedUtf8<{usize::MAX}>,pub title:Option<paged::PagedUtf8<{usize::MAX}>>,pub layers:list::PagedList<DrawingLayerNode,{usize::MAX}>,pub assets:paged::PagedMap<DrawingImageAsset,{usize::MAX}>,pub artboard:Option<DrawingArtboard>}}
#[path=${JSON.stringify(candidate)}]mod candidate;
fn grant(bytes:usize)->RetainedCloneGrant{RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:bytes,maximum_depth:1}}
fn main(){
 let snapshot=snapshot::DrawingSnapshot{schema:paged::PagedUtf8("drawing.document".into()),id:paged::PagedUtf8("owner".into()),title:Some(paged::PagedUtf8("SVG".into())),layers:list::PagedList((0..768).map(|id|DrawingLayerNode{id}).collect()),assets:paged::PagedMap(vec![DrawingImageAsset{data:vec![1,2,3,4]}]),artboard:Some(DrawingArtboard{width:80,height:60})};
 let address=snapshot.layers.0.as_ptr();let raster=snapshot.assets.0[0].data.as_ptr();
 let snapshot=match candidate::ReplaceDrawingContent::admit(snapshot,grant(0)){Err(snapshot)=>snapshot,Ok(_)=>panic!("unpaid admitted")};
 assert_eq!(snapshot.layers.0.as_ptr(),address);
 let((result,identity),receipt)=match candidate::ReplaceDrawingContent::admit(snapshot,grant(usize::MAX)){Ok(v)=>v,Err(_)=>panic!("paid refused")};
 assert_eq!(receipt.copied_items,1);assert_eq!(receipt.copied_bytes,std::mem::size_of_val(&result)+std::mem::size_of_val(&identity));
 assert_eq!(result.layers.0.as_ptr(),address);assert_eq!(result.assets.0[0].data.as_ptr(),raster);assert_eq!(result.layers.0.len(),768);
 assert_eq!(result.title.as_ref().unwrap().0,"SVG");assert_eq!(result.artboard.as_ref().unwrap().width,80);assert_eq!(identity.schema.0,"drawing.document");assert_eq!(identity.id.0,"owner");
 let old=snapshot::DrawingSnapshot{schema:paged::PagedUtf8("drawing.document".into()),id:paged::PagedUtf8("bound-id".into()),title:Some(paged::PagedUtf8("Old".into())),layers:list::PagedList(vec![DrawingLayerNode{id:999}]),assets:paged::PagedMap(vec![DrawingImageAsset{data:vec![9,8,7,6]}]),artboard:Some(DrawingArtboard{width:40,height:30})};
 let old_layers=old.layers.0.as_ptr();let old_raster=old.assets.0[0].data.as_ptr();
 let(old,result)=match result.exchange(old,grant(0)){Err(v)=>v,Ok(_)=>panic!("unpaid exchange")};assert_eq!(old.layers.0.as_ptr(),old_layers);assert_eq!(result.layers.0.as_ptr(),address);
 let((replaced,inverse),_)=match result.exchange(old,grant(usize::MAX)){Ok(v)=>v,Err(_)=>panic!("exchange")};
 assert_eq!(replaced.id.0,"bound-id");assert_eq!(replaced.layers.0.as_ptr(),address);assert_eq!(inverse.layers.0.as_ptr(),old_layers);assert_eq!(inverse.assets.0[0].data.as_ptr(),old_raster);
 let((restored,redo),_)=match inverse.exchange(replaced,grant(usize::MAX)){Ok(v)=>v,Err(_)=>panic!("undo")};assert_eq!(restored.layers.0.as_ptr(),old_layers);assert_eq!(restored.assets.0[0].data.as_ptr(),old_raster);assert_eq!(restored.title.as_ref().unwrap().0,"Old");assert_eq!(redo.layers.0.as_ptr(),address);
 println!("paid no-clone owned admission, exchange and undo passed");
}
`;
await Bun.write(join(out,"shim.rs"),shim);
const rustc=resolve(".cache/b/t/m/r/9171f2f44c79a380/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc"),exe=join(out,"test");
for(const cmd of [[rustc,"--edition=2021",join(out,"shim.rs"),"-o",exe],[exe]]){let r=Bun.spawnSync(cmd,{stdout:"inherit",stderr:"inherit"});if(r.exitCode)process.exit(r.exitCode)}
