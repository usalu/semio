import {resolve,join} from "node:path";
const dir=import.meta.dir,out=join(dir,"🗑️generated","viewer-scene-bindings");await Bun.$`mkdir -p ${out}`.quiet();
const fixture=await Bun.file(join(dir,"viewer-mounted-raster.json")).json();
let source=await Bun.file(join(dir,"raster-source-interface.rs")).text();source=source.slice(0,source.indexOf("fn main(){"));source=source.replace(/#\[path="([^"]+)"\]/g,(_,path)=>`#[path=${JSON.stringify(resolve(dir,path))}]`);
source=source.replace("pub struct Plan{pub assets:Vec<raster::RasterSceneAsset>}","pub struct Plan{pub assets:Vec<raster::RasterSceneAsset>,pub nodes:Vec<preparation::DocumentSceneNode>}");
source+=`\npub mod preparation{pub type DocumentScenePlan=crate::Plan;pub struct DocumentSceneNode{pub content:DocumentSceneContent}pub enum DocumentSceneContent{Group,Path,Glyphs,Image{asset:String},Other}}
#[macro_export]macro_rules! artifact_retire_leaf{($t:ty)=>{impl $crate::retirement::RetireOwned for $t{type RetirementCursor=();fn retirement_seed(self){}fn controlled_retirement_supported()->bool{true}}};}
impl<T> retirement::RetireOwned for Vec<T>{type RetirementCursor=();fn retirement_seed(self){}fn controlled_retirement_supported()->bool{true}}
pub mod scene_json_source{use super::*;pub struct RasterText{pub source:SceneIdentity,pub index:usize,pub uri:asset::PreparedRasterUri}}
#[path=${JSON.stringify(resolve(dir,"viewer-scene-bindings-json.rs"))}]mod bindings;
fn main(){
 let id=SceneIdentity{instance:${fixture.instance},base:${fixture.base},revision:${fixture.revision}};let other=SceneIdentity{revision:${fixture.nextRevision},..id};
 let red=std::sync::Arc::new(RasterImage{pixel:${fixture.before[0]}});let blue=std::sync::Arc::new(RasterImage{pixel:${fixture.after[0]}});
 let plan=Plan{assets:vec![raster::RasterSceneAsset{id:"same".into(),image:red},raster::RasterSceneAsset{id:"same".into(),image:blue}],nodes:vec![preparation::DocumentSceneNode{content:preparation::DocumentSceneContent::Group},preparation::DocumentSceneNode{content:preparation::DocumentSceneContent::Image{asset:"same".into()}},preparation::DocumentSceneNode{content:preparation::DocumentSceneContent::Path}]};
 let grant=RetainedCloneGrant{maximum_items:1000,maximum_copy_bytes:100000,maximum_depth:10,..Default::default()};
 let uri=|i:usize|{let mut work=asset::PreparedRasterSourceWork::admit(id,i,&plan.assets[i],100,100,grant).result.unwrap().unwrap().0;work.advance(1,grant).result.unwrap();work.take_output(id,i,grant).result.unwrap().unwrap().0};
 let images=vec![scene_json_source::RasterText{source:id,index:0,uri:uri(0)},scene_json_source::RasterText{source:id,index:1,uri:uri(1)}];
 let(mut owner,_)=match bindings::SceneBindings::admit(id,41,&plan,Vec::with_capacity(plan.nodes.len()),grant){Ok(v)=>v,Err(_)=>panic!("admit")};
 assert!(owner.step(other,41,&plan,&images,grant).result.is_err());assert!(owner.step(id,42,&plan,&images,grant).result.is_err());
 assert_eq!(owner.step(id,41,&plan,&images,RetainedCloneGrant{maximum_items:0,..grant}).work,0);
 for _ in 0..30{if owner.ready(){break}assert!(owner.step(id,41,&plan,&images,grant).result.is_ok())}
 assert!(owner.ready());assert!(owner.take(id,41,&plan,&images,RetainedCloneGrant{maximum_items:0,..grant}).is_none());
 let(rows,_)=owner.take(id,41,&plan,&images,grant).unwrap();assert_eq!(rows.len(),2);assert_eq!((rows[0].node,rows[0].asset),(1,Some(0)));assert_eq!((rows[1].node,rows[1].asset),(2,None));assert!(owner.take(id,41,&plan,&images,grant).is_none());
 let wrong=vec![scene_json_source::RasterText{source:id,index:0,uri:uri(1)},scene_json_source::RasterText{source:id,index:1,uri:uri(0)}];let(mut broken,_)=match bindings::SceneBindings::admit(id,41,&plan,Vec::with_capacity(plan.nodes.len()),grant){Ok(v)=>v,Err(_)=>panic!("admit")};let mut refused=false;for _ in 0..30{if broken.step(id,41,&plan,&wrong,grant).result.is_err(){refused=true;break}}assert!(refused);
 println!("funded scene bindings, first duplicate ID, stale source and exact raster refusal passed");
}
`;
source=source.replace("revision:${fixture.revision}},other=SceneIdentity","revision:${fixture.revision}};let other=SceneIdentity");
source=source.replace("DocumentSceneContent::Group}","DocumentSceneContent::Group{}}").replace("DocumentSceneContent::Path}","DocumentSceneContent::Path{}}");
source=source.replace("pub enum DocumentSceneContent{Group,Path,Glyphs,","pub enum DocumentSceneContent{Group{},Path{},Glyphs{},");
await Bun.write(join(out,"shim.rs"),source);
const rustc=resolve(".cache/b/t/m/r/9171f2f44c79a380/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc"),exe=join(out,"test");
for(const cmd of [[rustc,"--edition=2021",join(out,"shim.rs"),"-o",exe],[exe]]){let r=Bun.spawnSync(cmd,{stdout:"inherit",stderr:"inherit"});if(r.exitCode)process.exit(r.exitCode)}
