import {resolve,join} from "node:path";
const dir=import.meta.dir,out=join(dir,"🗑️generated","viewer-scene-json");await Bun.$`mkdir -p ${out}`.quiet();
const candidate=resolve(dir,"viewer-scene-json-source-owned.rs");
const source=`extern crate self as semio_framework_pack_json;extern crate self as semio_framework_value;extern crate self as semio_s_artifact_draw_drawing_scene;extern crate self as semio_s_artifact_draw_drawing_model;
#[derive(Clone,Copy)]pub enum Number{Int(i64),UInt(u64),Float(f64)}
#[derive(Debug)]pub struct ValueError;pub enum ValueRefusalKind{InvariantViolated}impl ValueError{pub fn literal(_:ValueRefusalKind,_:&str)->Self{Self}}
pub mod paged{pub trait Utf8Text{fn text_bytes(&self)->usize;fn text_chunk_count(&self)->usize;fn text_chunk(&self,index:usize)->Option<&str>;}}
pub enum JsonWriteNode<'a>{Null,Bool(bool),Number(Number),Float32(f32),String(&'a str),NativeString(&'a dyn paged::Utf8Text),Array(usize),Object(usize)}
pub trait JsonWriteSource{fn node_at_path(&self,path:&[usize])->Result<JsonWriteNode<'_>,ValueError>;fn object_key_at_path(&self,path:&[usize],index:usize)->Result<&str,ValueError>;}
pub struct DslValue;impl JsonWriteSource for DslValue{fn node_at_path(&self,_:&[usize])->Result<JsonWriteNode<'_>,ValueError>{Ok(JsonWriteNode::Object(0))}fn object_key_at_path(&self,_:&[usize],_:usize)->Result<&str,ValueError>{Err(ValueError)}}
pub enum ArtifactCanonicalJsonText<'a>{Contiguous(&'a str),Native(&'a(dyn paged::Utf8Text+Sync)),Octets}
pub enum ArtifactCanonicalJsonNode<'a>{Null,Bool(bool),I64(i64),U64(u64),F64(f64),F32(f32),String(&'a str),Text(ArtifactCanonicalJsonText<'a>),Array(usize),Object(usize),Other}
pub trait ArtifactCanonicalJsonTree{fn canonical_tree_node(&self)->Result<ArtifactCanonicalJsonNode<'_>,ValueError>;fn canonical_tree_child(&self,_:usize)->Result<&dyn ArtifactCanonicalJsonTree,ValueError>{Err(ValueError)}fn canonical_tree_key(&self,_:usize)->Result<ArtifactCanonicalJsonText<'_>,ValueError>{Err(ValueError)}}
impl ArtifactCanonicalJsonTree for String{fn canonical_tree_node(&self)->Result<ArtifactCanonicalJsonNode<'_>,ValueError>{Ok(ArtifactCanonicalJsonNode::String(self))}}
pub enum PathSegment{Move{to:[f64;2]},Line{to:[f64;2]},Close}
static MOVE:&str="move";impl ArtifactCanonicalJsonTree for &str{fn canonical_tree_node(&self)->Result<ArtifactCanonicalJsonNode<'_>,ValueError>{Ok(ArtifactCanonicalJsonNode::String(self))}}
impl ArtifactCanonicalJsonTree for PathSegment{fn canonical_tree_node(&self)->Result<ArtifactCanonicalJsonNode<'_>,ValueError>{Ok(ArtifactCanonicalJsonNode::Object(1))}fn canonical_tree_child(&self,i:usize)->Result<&dyn ArtifactCanonicalJsonTree,ValueError>{if i==0{Ok(&MOVE)}else{Err(ValueError)}}fn canonical_tree_key(&self,i:usize)->Result<ArtifactCanonicalJsonText<'_>,ValueError>{if i==0{Ok(ArtifactCanonicalJsonText::Contiguous("kind"))}else{Err(ValueError)}}}
pub struct FillStyle;pub struct StrokeStyle;impl ArtifactCanonicalJsonTree for FillStyle{fn canonical_tree_node(&self)->Result<ArtifactCanonicalJsonNode<'_>,ValueError>{Ok(ArtifactCanonicalJsonNode::Object(0))}}impl ArtifactCanonicalJsonTree for StrokeStyle{fn canonical_tree_node(&self)->Result<ArtifactCanonicalJsonNode<'_>,ValueError>{Ok(ArtifactCanonicalJsonNode::Object(0))}}
pub mod fill_rule{pub enum FillRule{Evenodd,Nonzero}}
pub mod identity{#[derive(Clone,Copy)]pub struct SceneIdentity{pub instance:u32}}
pub mod asset{use super::identity::SceneIdentity;pub struct PreparedRasterUri(pub Vec<u8>);impl PreparedRasterUri{pub fn bytes(&self,_:SceneIdentity,_:usize)->Option<&[u8]>{Some(&self.0)}}}
pub mod preparation{use super::*;pub struct DrawingSceneGroup{pub id:String,pub opacity:f64,pub blend_mode:String}pub struct DocumentSceneNode{pub id:String,pub groups:Vec<DrawingSceneGroup>,pub transform:[f64;6],pub opacity:f64,pub blend_mode:String,pub visible:bool,pub content:DocumentSceneContent}pub struct DocumentScenePlan{pub nodes:Vec<DocumentSceneNode>}pub enum DocumentSceneContent{Image{width:f64,height:f64},Path{segments:Vec<PathSegment>,fill_rule:fill_rule::FillRule,fill:Option<FillStyle>,stroke:Option<StrokeStyle>},Glyphs{segments:Vec<PathSegment>,fill_rule:fill_rule::FillRule,fill:Option<FillStyle>,stroke:Option<StrokeStyle>},Group{}}}
pub mod retirement{pub trait RetireOwned{type RetirementCursor;fn retirement_seed(self)->Self::RetirementCursor;fn controlled_retirement_supported()->bool;}}
impl retirement::RetireOwned for asset::PreparedRasterUri{type RetirementCursor=();fn retirement_seed(self){}fn controlled_retirement_supported()->bool{true}}
pub mod scene_bindings{pub struct SceneBinding{pub node:usize,pub asset:Option<usize>}}
#[path=${JSON.stringify(candidate)}]mod projection;
fn main(){
 let node=|id:&str,content|preparation::DocumentSceneNode{id:id.into(),groups:vec![preparation::DrawingSceneGroup{id:"group".into(),opacity:0.5,blend_mode:"normal".into()}],transform:[1.,0.,0.,1.,0.,0.],opacity:1.,blend_mode:"normal".into(),visible:true,content};
 let plan=preparation::DocumentScenePlan{nodes:vec![node("path",preparation::DocumentSceneContent::Path{segments:vec![PathSegment::Move{to:[0.,0.]}],fill_rule:fill_rule::FillRule::Evenodd,fill:Some(FillStyle),stroke:None}),node("image",preparation::DocumentSceneContent::Image{width:3.,height:4.})]};
 let rows=vec![scene_bindings::SceneBinding{node:0,asset:None},scene_bindings::SceneBinding{node:1,asset:Some(0)}];let images=vec![projection::RasterText{source:identity::SceneIdentity{instance:1},index:0,uri:asset::PreparedRasterUri(vec![b'a';513])}];let frame=projection::SceneFrame::new(300.,200.);
 let source=projection::SceneJsonSource{plan:&plan,rows:&rows,images:&images,frame:&frame};
 assert!(matches!(source.node_at_path(&[]).unwrap(),JsonWriteNode::Array(3)));assert_eq!(source.object_key_at_path(&[0],3).unwrap(),"segments");assert!(matches!(source.node_at_path(&[0,3]).unwrap(),JsonWriteNode::Array(5)));assert!(matches!(source.node_at_path(&[0,4,0]).unwrap(),JsonWriteNode::String("solid")));assert_eq!(source.object_key_at_path(&[1],0).unwrap(),"id");
 assert_eq!(source.object_key_at_path(&[1,1,0],2).unwrap(),"blendMode");assert_eq!(source.object_key_at_path(&[1,3,0],0).unwrap(),"kind");
 assert!(matches!(source.node_at_path(&[1,3,0,0]).unwrap(),JsonWriteNode::String("move")));
 assert_eq!(source.object_key_at_path(&[2,7],0).unwrap(),"src");let JsonWriteNode::NativeString(text)=source.node_at_path(&[2,7,0]).unwrap()else{panic!("uri")};assert_eq!(text.text_bytes(),513);assert_eq!(text.text_chunk_count(),3);assert_eq!(text.text_chunk(2).unwrap().len(),1);
 assert!(matches!(source.node_at_path(&[2,7,1]).unwrap(),JsonWriteNode::Number(Number::Float(3.))));
 println!("borrowed scene projection, nested segment, groups and chunked URI passed");
}
`;
await Bun.write(join(out,"shim.rs"),source);
const rustc=resolve(".cache/b/t/m/r/9171f2f44c79a380/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc"),exe=join(out,"test");
for(const cmd of [[rustc,"--edition=2021",join(out,"shim.rs"),"-o",exe],[exe]]){let r=Bun.spawnSync(cmd,{stdout:"inherit",stderr:"inherit"});if(r.exitCode)process.exit(r.exitCode)}
