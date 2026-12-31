import fs from 'node:fs';import assert from 'node:assert/strict';import path from 'node:path';import Parser from 'web-tree-sitter';
const t=import.meta.dirname,g=t+'/🗑️generated',rows=JSON.parse(fs.readFileSync(t+'/bim-dxf-snapshot-draft.json'));
const under=fs.readFileSync(g+'/sheet-objects/'+rows[0].after,'utf8'),vectors=fs.readFileSync(g+'/sheet-objects/'+JSON.parse(fs.readFileSync(t+'/bim-dxf-owned-cancel-layer-review.json')).changes[0].after,'utf8');
for(const row of rows)assert.equal(Bun.SHA256.hash(fs.readFileSync(g+'/sheet-objects/'+row.after),'hex'),row.after);
await Parser.init({locateFile:()=>path.join(process.cwd(),'node_modules/web-tree-sitter/tree-sitter.wasm')});const parser=new Parser();parser.setLanguage(await Parser.Language.load(path.join(process.cwd(),'node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm')));
const ut=parser.parse(under),vt=parser.parse(vectors);assert.equal(ut.rootNode.hasError(),false);assert.equal(vt.rootNode.hasError(),false);
function item(tree,kind,name){const n=tree.rootNode.descendantsOfType(kind).find(n=>n.childForFieldName('name')?.text===name);assert.ok(n,name);return n.text}
const placed=item(ut,'function_item','placed_by_id'),visibleAt=item(ut,'function_item','visible_at'),sheet='#[derive(Default)]\n'+item(vt,'struct_item','SheetVectors'),visible='#[derive(Default)]\n'+item(vt,'struct_item','VisibleUnderlays'),layers='#[derive(Default)]\n'+item(vt,'struct_item','ReferenceLayers'),pending=item(vt,'struct_item','PendingStroke');
const dashed=item(vt,'function_item','dashed'),vectorHook=item(vt,'function_item','testkit_dxf_chunk_loading');
const commandRows=JSON.parse(fs.readFileSync(t+'/bim-dxf-owned-cancel-layer-review.json')).changes,commandTree=parser.parse(fs.readFileSync(g+'/sheet-objects/'+commandRows[1].after,'utf8'));assert.equal(commandTree.rootNode.hasError(),false);const workHook=item(commandTree,'function_item','testkit_dxf_chunk_loading');
const a=vectors.indexOf('    pub fn advance('),b=vectors.indexOf('\n}\n\n#[cfg(test)]',a);assert.ok(a>=0&&b>a);const methods=vectors.slice(a,b);
const stub=`extern crate self as semio_framework_value;
use std::collections::BTreeMap;\nextern crate self as semio_s_artifact_bim_model_schema;
pub mod standards { pub mod v1 { pub mod subsets { pub mod any { pub mod schema { pub mod snapshot { pub mod values { pub use crate::{AnnotationHost,ViewKind}; } } } } } } }
#[derive(Clone,Copy)]pub enum ViewKind{Plan,CeilingPlan,Section,Elevation,Camera}
pub enum AnnotationHost{Storey{storey:String},View{view:String}}
struct View{kind:ViewKind,storey:Option<String>,detail_of:Option<String>}
struct Indexed<V>(BTreeMap<String,V>);
impl<V> Indexed<V>{fn get(&self,key:&str)->Option<&V>{self.0.get(key)}fn get_index(&self,n:usize)->Option<(&String,&V)>{self.0.iter().nth(n)}fn len(&self)->usize{self.0.len()}fn is_empty(&self)->bool{self.0.is_empty()}fn remove(&mut self,key:&str)->Option<V>{self.0.remove(key)}fn keys(&self)->impl Iterator<Item=&String>{self.0.keys()}}

pub mod retirement {pub trait RetireOwned{type RetirementCursor;fn retirement_seed(self)->Self::RetirementCursor;fn retirement_ready(&self)->bool{true}fn retirement_always_ready()->bool{false}fn controlled_retirement_supported()->bool;}impl<T> RetireOwned for Vec<T>{type RetirementCursor=();fn retirement_seed(self){}fn controlled_retirement_supported()->bool{true}}}
#[derive(Clone,Copy)] struct Point2{x:f64,y:f64}
struct Layer{name:String,style:u32}
struct UnderlayStyle{pattern:Vec<f64>}
struct Underlay {file:String,position:Point2,rotation:f64,scale:f64,opacity:f64,hidden_layers:Vec<String>,order:i32,on:AnnotationHost,visible:bool}
struct UnderlayFile{content:UnderlayContent}
enum UnderlayContent{Drawing{step:f64,styles:Vec<UnderlayStyle>,chunks:Vec<String>,layers:Vec<Layer>,offset:Point2},Picture{width:u32,height:u32}}
struct ModelSnapshot{underlays:Indexed<Underlay>,underlay_files:BTreeMap<String,UnderlayFile>,views:BTreeMap<String,View>}
struct Map;impl Map{fn point(&self,_:&(),x:f64,y:f64)->(f64,f64){(x,y)}}
struct PlacedViewport{viewport:String,window:(),map:Map}impl PlacedViewport{fn drawn_view(&self)->Option<&str>{Some("view")}}
struct SheetLayout{viewports:Vec<PlacedViewport>}
struct VectorStroke{points:Vec<[f64;2]>,closed:bool,colour:Option<[f64;3]>,dashed:bool}
mod underlays{
 use super::*;
 #[derive(Clone,Copy)]pub struct Placement{pub position:[f64;2],pub rotation:f64,pub scale:f64,pub offset:[f64;2]}
 pub struct Placed<'a>{pub id:&'a str,pub underlay:&'a Underlay,pub content:&'a UnderlayContent,pub placement:Placement}
 pub static SHOWN:std::sync::atomic::AtomicUsize=std::sync::atomic::AtomicUsize::new(0);
 pub fn shown_in<'a>(model:&'a ModelSnapshot,_:&str)->Vec<Placed<'a>>{SHOWN.fetch_add(1,std::sync::atomic::Ordering::SeqCst);let mut v:Vec<_>=model.underlays.keys().map(|id|placed_by_id(model,id).unwrap()).collect();v.sort_by_key(|r|(r.underlay.order,r.id));v}
 pub struct ReadyPoints(pub Vec<[f64;2]>);
 #[derive(Debug,PartialEq)]pub struct BlockPath(pub Option<u32>,pub u32,pub bool,pub bool,pub Vec<[f64;2]>);
 pub type Blocks=BTreeMap<u32,Vec<BlockPath>>;
 pub struct Line<'a>{pub style:u32,pub text:bool,pub closed:bool,pub points:&'a [[f64;2]]}
 pub enum ReplayEvent<'a>{Begin{layer:u32,style:u32,text:bool,closed:bool},Point([f64;2]),End,Stroke(Line<'a>)}
 pub struct ChunkLoading{tag:u8,left:u8}
 impl ChunkLoading{pub fn new(bytes:&[u8],_:f64)->Result<Self,&'static str>{Ok(Self{tag:bytes[0],left:8})}pub fn step(&mut self)->Result<Option<ChunkReplay>,&'static str>{if self.left>0{self.left-=1;Ok(None)}else{Ok(Some(ChunkReplay{tag:self.tag,next:0}))}}}
 pub struct ChunkReplay{tag:u8,next:u8}
 impl ChunkReplay{pub fn step(&mut self,_:&mut Blocks,styles:&[u32],hidden:&[u32],visit:&mut dyn FnMut(ReplayEvent<'_>))->Result<bool,&'static str>{
  if self.tag==b'a'{assert_eq!(styles,&[7,8,9]);assert_eq!(hidden,&[0,2])}else{assert_eq!(styles,&[3,4]);assert_eq!(hidden,&[1])}
  match self.next{0=>visit(ReplayEvent::Begin{layer:0,style:0,text:false,closed:false}),1=>visit(ReplayEvent::Point([1.0,2.0])),2=>visit(ReplayEvent::End),_=>return Ok(true)}self.next+=1;Ok(false)
 }}
 pub fn chunk<'a>(_:&'a ModelSnapshot,key:&str)->Result<&'a[u8],String>{if key=="a"{Ok(b"a")}else{Ok(b"b")}}
 pub struct Reach;impl Reach{pub fn new(_:&Placement,_:&(),_:&dyn Fn(f64,f64)->(f64,f64))->Self{Self}pub fn meets(&self,_:&[[f64;2]])->bool{true}pub fn meets_bounds(&self,_:[f64;2],_:[f64;2])->bool{true}}
 pub fn per_unit(_:&Placed<'_>,_:&dyn Fn(f64,f64)->(f64,f64))->f64{1.0}
 pub struct Paint{pub colour:Option<[f64;3]>,pub dashes:Vec<f64>}
 pub const MIN_PERIOD:f64=0.3;
 pub fn paint(_:Option<&UnderlayStyle>,_:f64,_:f64,_:bool)->Paint{Paint{colour:None,dashes:vec![]}}
 pub fn on_paper(_:&Placement,p:[f64;2],_:&dyn Fn(f64,f64)->(f64,f64))->(f64,f64){(p[0],p[1])}
 pub fn corners(_:&Placed<'_>,_:u32,_:u32,_:&(),_:&dyn Fn(f64,f64)->(f64,f64))->Option<()>{None}
`;
const make=`fn model()->ModelSnapshot{
 let p=Point2{x:0.0,y:0.0};let mut underlays=BTreeMap::new();let mut underlay_files=BTreeMap::new();
 for (id,order,hidden,layer_names,styles) in [("a",2,vec!["x","z"],vec!["x","y","z"],vec![7,8,9]),("b",1,vec!["missing","q"],vec!["p","q"],vec![3,4])] {
  underlays.insert(id.into(),Underlay{file:id.into(),position:p,rotation:0.0,scale:1.0,opacity:1.0,hidden_layers:hidden.into_iter().map(str::to_owned).collect(),order,on:AnnotationHost::View{view:"view".into()},visible:true});
  let layers=layer_names.into_iter().zip(styles).map(|(name,style)|Layer{name:name.into(),style}).collect();
  underlay_files.insert(id.into(),UnderlayFile{content:UnderlayContent::Drawing{step:1.0,styles:vec![UnderlayStyle{pattern:vec![1.0,-1.0]}],chunks:vec![id.into()],layers,offset:p}});
 }
 let mut views=BTreeMap::new();views.insert("view".into(),View{kind:ViewKind::Plan,storey:None,detail_of:None});ModelSnapshot{underlays:Indexed(underlays),underlay_files,views}
}
fn sheet()->SheetLayout{SheetLayout{viewports:vec![PlacedViewport{viewport:"v".into(),window:(),map:Map}]}}
#[test]
fn caches_ordered_references_and_incrementally_builds_layers(){
 use std::sync::atomic::Ordering;
 underlays::SHOWN.store(0,Ordering::SeqCst);let model=model();let sheet=sheet();let mut vectors=SheetVectors::default();
 assert!(!vectors.advance(&model,&sheet,1).unwrap());assert_eq!(vectors.visible.as_ref().unwrap().scan,0);
 assert!(!vectors.advance(&model,&sheet,1).unwrap());assert_eq!(vectors.visible.as_ref().unwrap().scan,1);
 while !vectors.visible.as_ref().unwrap().complete {assert!(!vectors.advance(&model,&sheet,1).unwrap())}
 assert_eq!(vectors.visible.as_ref().unwrap().queue.keys().map(|(_,id)|id.as_str()).collect::<Vec<_>>(),vec!["b","a"]);
 let mut turns=0;while !vectors.advance(&model,&sheet,1).unwrap(){turns+=1;assert!(turns<1000)}
 assert!(turns>10);assert_eq!(underlays::SHOWN.load(Ordering::SeqCst),0);assert_eq!(vectors.strokes["v"].iter().map(|x|x.points.clone()).collect::<Vec<_>>(),vec![vec![[1.0,2.0]],vec![[1.0,2.0]]]);assert!(vectors.strokes["v"].iter().all(|s|s.dashed));
}
#[test]
fn removed_reference_is_reported_and_snapshot_remains_owned(){
 let mut model=model();let sheet=sheet();let mut vectors=SheetVectors::default();
 loop {assert!(!vectors.advance(&model,&sheet,1).unwrap());if vectors.visible.as_ref().is_some_and(|v|v.current.is_some()){break}}
 model.underlays.remove("b");let error=vectors.advance(&model,&sheet,1).err().unwrap();assert!(error.contains("b"));assert_eq!(vectors.visible.as_ref().unwrap().current.as_deref(),Some("b"));
}
#[test]
fn visibility_honors_plan_storey_detail_parent_hidden_and_missing_files(){
 let mut model=model();model.views.insert("parent".into(),View{kind:ViewKind::Plan,storey:Some("ground".into()),detail_of:None});
 model.views.insert("detail".into(),View{kind:ViewKind::Section,storey:None,detail_of:Some("parent".into())});
 model.views.insert("camera".into(),View{kind:ViewKind::Camera,storey:None,detail_of:None});
 let p=Point2{x:0.0,y:0.0};
 for(id,on,visible,file) in [("c",AnnotationHost::Storey{storey:"ground".into()},true,"a"),("d",AnnotationHost::View{view:"parent".into()},true,"a"),("e",AnnotationHost::Storey{storey:"ground".into()},false,"a"),("f",AnnotationHost::Storey{storey:"ground".into()},true,"missing")]{
  model.underlays.0.insert(id.into(),Underlay{file:file.into(),position:p,rotation:0.0,scale:1.0,opacity:1.0,hidden_layers:vec![],order:0,on,visible});
 }
 let ids=|view:&str|(0..model.underlays.len()).filter_map(|i|underlays::visible_at(&model,view,i).map(|x|x.0.to_owned())).collect::<Vec<_>>();
 assert_eq!(ids("detail"),vec!["c","d"]);assert!(ids("camera").is_empty());
}

`;
const fixture=JSON.parse(fs.readFileSync(t+'/bim-dxf-discovery-vectors.json'));
const literal=s=>JSON.stringify(s);
const option=s=>s===null?'None':'Some('+literal(s)+'.into())';
const views=fixture.views.map(v=>`views.insert(${literal(v.id)}.into(),View{kind:ViewKind::${v.kind},storey:${option(v.storey)},detail_of:${option(v.detailOf)}});`).join('\n');
const underlays=fixture.underlays.map(u=>`underlays.insert(${literal(u.id)}.into(),Underlay{file:${literal(u.file?'shared':'missing')}.into(),position:p,rotation:0.0,scale:1.0,opacity:1.0,hidden_layers:vec![],order:${u.order},on:AnnotationHost::${u.hostKind==='view'?'View{view:':'Storey{storey:'}${literal(u.host)}.into()},visible:${u.visible}});`).join('\n');
const expectations=fixture.views.map(v=>`{let mut found:Vec<(i32,String)>=(0..model.underlays.len()).filter_map(|i|underlays::visible_at(&model,${literal(v.id)},i)).map(|(id,order)|(order,id.to_owned())).collect();found.sort();assert_eq!(found.into_iter().map(|(_,id)|id).collect::<Vec<_>>(),Vec::<String>::from([${fixture.expected[v.id].map(x=>literal(x)+'.to_owned()').join(',')}]));}`).join('\n');
const vectorTest=`
#[test]
fn language_neutral_discovery_vectors_match(){
 let p=Point2{x:0.0,y:0.0};let mut views=BTreeMap::new();let mut underlays=BTreeMap::new();let mut underlay_files=BTreeMap::new();
 ${views}
 ${underlays}
 underlay_files.insert("shared".into(),UnderlayFile{content:UnderlayContent::Picture{width:1,height:1}});
 let model=ModelSnapshot{underlays:Indexed(underlays),underlay_files,views};
 ${expectations}
}
`;

const more=`struct Pages{dxf_vectors:Option<SheetVectors>}
struct Held(Pages);impl Held{fn original(&self)->Option<&Pages>{Some(&self.0)}}
struct SheetsExportWork{writer:Option<Held>}
impl SheetsExportWork{${workHook}}
#[test]
fn loading_owner_is_observable_through_mounted_accessors(){
 let model=model();let sheet=sheet();let mut vectors=SheetVectors::default();
 let mut found=false;for _ in 0..100{assert!(!vectors.advance(&model,&sheet,4).unwrap());if vectors.testkit_dxf_chunk_loading(){found=true;break}}
 assert!(found);let work=SheetsExportWork{writer:Some(Held(Pages{dxf_vectors:Some(vectors)}))};assert!(work.testkit_dxf_chunk_loading());
}
`;
const dir=fs.mkdtempSync(g+'/snapshot-proof-');
try{fs.writeFileSync(dir+'/proof.rs',stub+placed+'\n'+visibleAt+'\n}\n'+dashed+'\n'+visible+layers+pending+sheet+'\nimpl SheetVectors {\n'+vectorHook+'\n'+methods+'\n}\n'+make+vectorTest+more);
 const exe=dir+'/proof',compiled=Bun.spawnSync(['rustc','--edition=2021','--test','-Awarnings',dir+'/proof.rs','-o',exe]);assert.equal(compiled.exitCode,0,compiled.stderr.toString());
 const run=Bun.spawnSync([exe,'--test-threads=1']);assert.equal(run.exitCode,0,run.stdout.toString()+run.stderr.toString());
 console.log('Exact SheetVectors snapshot and placed_by_id compiled with model/replay/retirement stubs; order, cache reuse, layer visibility and missing reference passed.');
}finally{fs.rmSync(dir,{recursive:true,force:true});ut.delete();vt.delete();commandTree.delete()}
