import fs from 'node:fs'; import assert from 'node:assert/strict'; import {landChangesetV1} from '../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🟦️.ts';
const ticket=import.meta.dirname,g=ticket+'/🗑️generated',root='/Users/ueli/.l/3f08/c/11ee309f406c';
const rows=JSON.parse(fs.readFileSync(ticket+'/bim-dxf-mixed-mount-draft.json'));
const under=fs.readFileSync(g+'/sheet-objects/'+rows[1].after,'utf8');
const vectors=fs.readFileSync(g+'/sheet-objects/'+rows[2].after,'utf8');
for(const row of rows)assert.equal(Bun.SHA256.hash(fs.readFileSync(g+'/sheet-objects/'+row.after),'hex'),row.after);
const layer=JSON.parse(fs.readFileSync(ticket+'/bim-dxf-cargo-layer-review-1629.json')).changes;
const fontRow=layer.find(r=>r.path.includes('stroke-font/🦀️.rs')),font=fs.readFileSync(g+'/sheet-objects/'+fontRow.after,'utf8').replace(', semio_framework_value::RetireOwned','');
const fontPath='✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🖇️underlay-kit/🔤️stroke-font/🔣️.json', parents=new Map();
for(const stage of [...fs.readdirSync(g+'/am').sort().map(n=>'am/'+n),'rff','ime','preview','export','compiler']){const dir=g+'/'+stage;for(const row of landChangesetV1(dir).entries)parents.set(row.path,{row,dir});}
for(const row of JSON.parse(fs.readFileSync(g+'/sheet-draft-1625.json')).changes)parents.set(row.path,{row,dir:g+'/sheet'});
const saved=parents.get(fontPath),fontData=saved?fs.readFileSync(saved.dir===g+'/sheet'?g+'/sheet-objects/'+saved.row.after:saved.dir+'/objects/'+saved.row.after):fs.readFileSync(root+'/'+fontPath);
let style=under.slice(under.indexOf('pub fn style_of('),under.indexOf('/// 🧵️ Reads one chunk'));
let reader=under.slice(under.indexOf('pub fn read_sections('),under.indexOf('/// 🧺️ A text queue'));
let helpers=under.slice(under.indexOf('struct ReadyTexts('),under.indexOf('/// 📏️ Paper millimetres')).replaceAll('#[derive(semio_framework_value::RetireOwned)]','');
const retireBegin=vectors.indexOf('    fn retire_reference('),begin=vectors.indexOf('    fn advance_reference('),end=vectors.indexOf('\n}\n\n#[cfg(test)]',begin);
assert.ok(begin>=0&&end>begin);let actualMethod=vectors.slice(retireBegin,begin)+vectors.slice(begin,end);
const dir=fs.mkdtempSync(g+'/mixed-proof-');
try {
 fs.writeFileSync(dir+'/font.json',fontData);
 const body=font.replace('include_str!("🔣️.json")','include_str!('+JSON.stringify(dir+'/font.json')+')');
 const stub=`extern crate self as semio_framework_value;
extern crate self as semio_s_artifact_bim_model_underlay_kit;
pub type P=[f64;2];
pub mod retirement {
 pub trait RetireOwned { type RetirementCursor; fn retirement_seed(self)->Self::RetirementCursor; fn retirement_ready(&self)->bool{true} fn retirement_always_ready()->bool{false} fn controlled_retirement_supported()->bool; }
 impl<T> RetireOwned for std::collections::VecDeque<T>{type RetirementCursor=();fn retirement_seed(self){}fn controlled_retirement_supported()->bool{true}}
 impl<T> RetireOwned for Vec<T>{type RetirementCursor=();fn retirement_seed(self){}fn controlled_retirement_supported()->bool{true}}
}
pub mod paths{
 #[derive(Clone)] pub struct Text{pub matrix:[f64;6],pub anchor:u8,pub fit:f32,pub text:String}
 #[derive(Clone)] pub struct Path{pub closed:bool,pub points:Vec<[f64;2]>}
 #[derive(Clone)] pub struct Insert{pub block:u32,pub layer:u32,pub style:u32,pub matrix:[f64;6]}
 #[derive(Clone)] pub enum Section{Paths{block:Option<u32>,layer:Option<u32>,style:u32,paths:Vec<Path>},Texts{block:Option<u32>,layer:Option<u32>,style:u32,texts:Vec<Text>},Inserts(Vec<Insert>)}
 #[derive(Debug)] pub enum PathError{Layer}
 impl std::fmt::Display for PathError{fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{write!(f,"layer")}}
 pub const STYLE_LAYER:u32=0;pub const STYLE_INSERT:u32=1;
 pub fn segment_count(n:usize,c:bool)->usize{if n<2{0}else{n-1+usize::from(c)}}
 pub fn decode_chunk(_:&[u8],_:f64)->Result<Vec<Section>,PathError>{Ok(crate::fixture())}
}
use paths::{Section,PathError,STYLE_LAYER,STYLE_INSERT};
use stroke_font::strokes;
pub type Blocks=std::collections::BTreeMap<u32,Vec<BlockPath>>;
pub struct Line<'a>{pub layer:u32,pub style:u32,pub text:bool,pub closed:bool,pub points:&'a [[f64;2]]}
`;
 const blockRetire=fs.readFileSync(ticket+'/bim-dxf-block-retire.rs','utf8').replace('#[derive(semio_framework_value::RetireOwned)]','');const vectorRetire=fs.readFileSync(ticket+'/bim-dxf-vector-retire.rs','utf8').replace('#[derive(semio_framework_value::RetireOwned)]','');const fakeTrait=`impl retirement::RetireOwned for RetiringPath{type RetirementCursor=();fn retirement_seed(self){}fn controlled_retirement_supported()->bool{true}} impl retirement::RetireOwned for RetiringBlockPath{type RetirementCursor=();fn retirement_seed(self){}fn controlled_retirement_supported()->bool{true}} impl retirement::RetireOwned for RetiringVectorStroke{type RetirementCursor=();fn retirement_seed(self){}fn controlled_retirement_supported()->bool{true}}`;
 const fixtures=`
fn fixture()->Vec<Section>{
 let p=paths::Path{closed:false,points:vec![[0.0,0.0],[1.0,2.0],[3.0,4.0]]};
 let t=paths::Text{text:"Aä\\nB".into(),matrix:[1.0,0.0,0.0,1.0,0.0,0.0],anchor:2,fit:2.5};
 vec![Section::Paths{block:None,layer:Some(0),style:0,paths:vec![p.clone()]},
 Section::Paths{block:Some(7),layer:None,style:0,paths:vec![p]},
 Section::Texts{block:Some(7),layer:None,style:0,texts:vec![t.clone()]},
 Section::Inserts(vec![paths::Insert{block:7,layer:0,style:0,matrix:[2.0,0.0,0.0,3.0,7.0,-4.0]}]),
 Section::Texts{block:None,layer:Some(0),style:0,texts:vec![t]}]
}
#[test]
fn mixed_sections_and_inserted_text_match_existing_reader(){
 let mut legacy_blocks=Blocks::new();let mut actual_blocks=Blocks::new();let mut legacy=Vec::new();let mut actual=Vec::new();let mut pending:Option<(u32,u32,bool,bool,Vec<[f64;2]>)>=None;
 read_sections(&mut legacy_blocks,fixture(),&[0],&[],&mut |l|legacy.push((l.layer,l.style,l.text,l.closed,l.points.to_vec()))).unwrap();
 let mut cursor=ChunkReplay::new(fixture());let mut done=false;let mut steps=0;
 for _ in 0..10000 {let before=actual.len();done=cursor.step(&mut actual_blocks,&[0],&[],&mut |event|match event{ReplayEvent::Begin{layer,style,text,closed}=>pending=Some((layer,style,text,closed,Vec::new())),ReplayEvent::Point(point)=>pending.as_mut().unwrap().4.push(point),ReplayEvent::End=>actual.push(pending.take().unwrap()),ReplayEvent::Stroke(l)=>actual.push((l.layer,l.style,l.text,l.closed,l.points.to_vec()))}).unwrap();assert!(actual.len()-before<=1);steps+=1;if done{break}}
 assert!(done);assert_eq!(legacy,actual);assert_eq!(legacy_blocks,actual_blocks);assert!(steps>actual.len());
}
`;
 const pending=fs.readFileSync(ticket+'/bim-dxf-sheet-pending.rs','utf8').replace('#[derive(semio_framework_value::RetireOwned)]','');
 const sheetStub=pending+`
#[derive(Default)] struct ModelSnapshot;
struct Map;impl Map{fn point(&self,_:&bool,x:f64,y:f64)->(f64,f64){(x,y)}}
struct PlacedViewport{viewport:String,window:bool,map:Map}
enum UnderlayContent{Drawing{step:f64,styles:Vec<()>,chunks:Vec<String>},Picture{width:u32,height:u32}}
struct Underlay{opacity:f64}
struct VectorStroke{points:Vec<[f64;2]>,closed:bool,colour:Option<[f64;3]>,dashed:bool}
#[derive(Default)] struct SheetVectors{chunk:usize,blocks:Blocks,replay:Option<ChunkReplay>,pending_stroke:Option<PendingStroke>,strokes:std::collections::BTreeMap<String,Vec<VectorStroke>>,pictures:bool}
mod underlays{
 pub use crate::{Line,ChunkReplay,ReadyPoints,ReplayEvent};
 pub struct Placed<'a>{pub content:&'a crate::UnderlayContent,pub placement:(),pub underlay:crate::Underlay}
 pub fn chunk<'a>(_:&'a crate::ModelSnapshot,_:&str)->Result<&'a[u8],String>{Ok(&[1])}
 pub fn layer_styles(_:&Placed<'_>)->Vec<u32>{vec![0]} pub fn hidden_layers(_:&Placed<'_>)->Vec<u32>{vec![]}
 pub struct Reach(bool);impl Reach{pub fn new(_:&(),window:&bool,_:&dyn Fn(f64,f64)->(f64,f64))->Self{Self(*window)}pub fn meets(&self,_:&[[f64;2]])->bool{!self.0}pub fn meets_bounds(&self,_:[f64;2],_:[f64;2])->bool{!self.0}}
 pub fn per_unit(_:&Placed<'_>,_:&dyn Fn(f64,f64)->(f64,f64))->f64{1.0}
 pub struct Paint{pub colour:Option<[f64;3]>,pub dashes:Vec<f64>}
 pub fn paint(_:Option<&()>,_:f64,_:f64,_:bool)->Paint{Paint{colour:None,dashes:vec![]}}
 pub fn on_paper(_:&(),p:[f64;2],_:&dyn Fn(f64,f64)->(f64,f64))->(f64,f64){(p[0],p[1])}
 pub fn corners(_:&Placed<'_>,_:u32,_:u32,_:&bool,_:&dyn Fn(f64,f64)->(f64,f64))->Option<()>{None}
}
#[test]
fn block_cleanup_releases_one_point_per_turn(){
 let mut vectors=SheetVectors::default();
 vectors.blocks.insert(1,vec![BlockPath(None,0,false,false,vec![[1.0,2.0]])]);
 vectors.blocks.insert(2,vec![BlockPath(None,0,false,false,vec![[1.0,2.0]]),BlockPath(None,0,false,false,vec![[1.0,2.0]])]);
 let remaining=[3,2,2,1,1,1,0,0,0];let points=[2,2,1,1,1,0,0,0,0];
 for i in 0..remaining.len(){let done=vectors.retire_reference();assert_eq!(done,i==8);assert_eq!(vectors.blocks.values().map(Vec::len).sum::<usize>(),remaining[i]);assert_eq!(vectors.blocks.values().flatten().map(|p|p.4.len()).sum::<usize>(),points[i]);}
}
#[test]
fn clipped_paths_drain_before_the_next_path(){
 let content=UnderlayContent::Drawing{step:1.0,styles:vec![()],chunks:vec!["one".into()]};
 let viewport=PlacedViewport{viewport:"v".into(),window:true,map:Map};
 let reference=underlays::Placed{content:&content,placement:(),underlay:Underlay{opacity:1.0}};
 let model=ModelSnapshot;let mut vectors=SheetVectors::default();let mut draining=0;let mut turns=0;
 while !vectors.advance_reference(&model,&viewport,&reference).unwrap(){if vectors.pending_stroke.as_ref().is_some_and(|p|p.discarding){draining+=1}turns+=1;assert!(turns<10000)}
 assert!(draining>0);assert!(vectors.pending_stroke.is_none());assert!(vectors.strokes["v"].is_empty());
}
#[test]
fn mixed_chunk_is_replayed_through_actual_sheet_method(){
 let content=UnderlayContent::Drawing{step:1.0,styles:vec![()],chunks:vec!["one".into()]};
 let viewport=PlacedViewport{viewport:"v".into(),window:false,map:Map};
 let reference=underlays::Placed{content:&content,placement:(),underlay:Underlay{opacity:1.0}};
 let model=ModelSnapshot;let mut vectors=SheetVectors::default();let mut expected=Vec::new();
 read_sections(&mut Blocks::new(),fixture(),&[0],&[],&mut |line|expected.push(line.points.to_vec())).unwrap();
 assert!(!vectors.advance_reference(&model,&viewport,&reference).unwrap());
 let mut turns=0;while !vectors.advance_reference(&model,&viewport,&reference).unwrap(){turns+=1;assert!(turns<10000)}
 assert!(turns>expected.len());assert_eq!(vectors.strokes["v"].iter().map(|s|s.points.clone()).collect::<Vec<_>>(),expected);
}
`;
 fs.writeFileSync(dir+'/proof.rs',stub+'\npub mod stroke_font {\n'+body+'\n}\n'+style+reader+helpers+blockRetire+fakeTrait+fixtures+sheetStub+vectorRetire+'\nimpl SheetVectors {\n'+actualMethod+'\n}\n');
 const exe=dir+'/proof',compiled=Bun.spawnSync(['rustc','--edition=2021','--test','-Awarnings',dir+'/proof.rs','-o',exe]);assert.equal(compiled.exitCode,0,compiled.stderr.toString());
 const run=Bun.spawnSync([exe]);assert.equal(run.exitCode,0,run.stdout.toString()+run.stderr.toString());
 console.log('Exact mixed cursor, legacy reader, font, and SheetVectors method compiled with model, decoder and retirement stubs; mixed direct/block/text parity passed.');
} finally {fs.rmSync(dir,{recursive:true,force:true})}
