import fs from 'node:fs';
import path from 'node:path';
import assert from 'node:assert/strict';
import {landChangesetV1} from '../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🟦️.ts';
const ticket=import.meta.dirname,g=ticket+'/🗑️generated',root='/Users/ueli/.l/3f08/c/11ee309f406c';
const rows=JSON.parse(fs.readFileSync(ticket+'/bim-dxf-text-mount-draft.json'));
const font=fs.readFileSync(g+'/sheet-objects/'+rows[0].after,'utf8').replace(', semio_framework_value::RetireOwned','');
const under=fs.readFileSync(g+'/sheet-objects/'+rows[3].after,'utf8');
for(const i of [0,3,4])assert.equal(Bun.SHA256.hash(fs.readFileSync(g+'/sheet-objects/'+rows[i].after),'hex'),rows[i].after);
const helper=under.slice(under.indexOf('struct ReadyTexts('),under.indexOf('/// 📏️ Paper millimetres per file unit')).replace('#[derive(semio_framework_value::RetireOwned)]','');
assert.ok(helper.includes('pub struct TextReplay'));
const fontPath='✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🖇️underlay-kit/🔤️stroke-font/🔣️.json';
const parents=new Map();
for(const stage of [...fs.readdirSync(g+'/am').sort().map(n=>'am/'+n),'rff','ime','preview','export','compiler']){const dir=g+'/'+stage;for(const row of landChangesetV1(dir).entries)parents.set(row.path,{row,dir});}
for(const row of JSON.parse(fs.readFileSync(g+'/sheet-draft-1614.json')).changes)parents.set(row.path,{row,dir:g+'/sheet'});
const saved=parents.get(fontPath),fontData=saved?fs.readFileSync(saved.dir===g+'/sheet'?g+'/sheet-objects/'+saved.row.after:saved.dir+'/objects/'+saved.row.after):fs.readFileSync(root+'/'+fontPath);
const dir=fs.mkdtempSync(g+'/text-mount-proof-');
try {
 fs.writeFileSync(dir+'/font.json',fontData);
 const body=font.replace('include_str!("🔣️.json")','include_str!('+JSON.stringify(dir+'/font.json')+')');
 const stub=`extern crate self as semio_framework_value;
extern crate self as semio_s_artifact_bim_model_underlay_kit;
pub type P=[f64;2];
pub mod retirement {
 pub trait RetireOwned { type RetirementCursor; fn retirement_seed(self)->Self::RetirementCursor; fn retirement_ready(&self)->bool{true} fn retirement_always_ready()->bool{false} fn controlled_retirement_supported()->bool; }
 impl RetireOwned for std::collections::VecDeque<crate::paths::Text>{type RetirementCursor=();fn retirement_seed(self){}fn controlled_retirement_supported()->bool{true}}
}
pub mod paths{
 pub struct Text{pub matrix:[f64;6],pub anchor:u8,pub fit:f32,pub text:String}
 pub enum Section{Texts{block:Option<u32>,layer:Option<u32>,style:u32,texts:Vec<Text>},Other} pub fn decode_chunk(_:&[u8],_:f64)->Result<Vec<Section>,&'static str>{Ok(vec![Section::Texts{block:None,layer:Some(0),style:2,texts:vec![Text{text:"Aä\nB".into(),matrix:[2.0,0.0,0.0,3.0,7.0,-4.0],anchor:6,fit:2.5}]}])} pub fn segment_count(n:usize,c:bool)->usize{if n<2{0}else{n-1+usize::from(c)}}
}
pub struct Line<'a>{pub layer:u32,pub style:u32,pub text:bool,pub closed:bool,pub points:&'a [[f64;2]]}
`;
 const tests=`
#[test]
fn direct_text_replay_matches_original_and_skips_hidden(){
 let text=paths::Text{text:"Aä\\nB".into(),matrix:[2.0,0.0,0.0,3.0,7.0,-4.0],anchor:6,fit:2.5};
 let mut expected=Vec::new();stroke_font::strokes(&text,|p|expected.push(p.to_vec()));
 let mut replay=TextReplay::new(vec![text],3,4,false);let mut actual=Vec::new();
 for _ in 0..1000 {let before=actual.len();let done=replay.step(&mut |line|{assert_eq!((line.layer,line.style,line.text,line.closed),(3,4,true,false));actual.push(line.points.to_vec())});assert!(actual.len()-before<=1);if done{break}}
 assert_eq!(actual,expected);assert!(replay.step(&mut |_|panic!("completed")));
 let text=paths::Text{text:"A".repeat(32768),matrix:[1.0,0.0,0.0,1.0,0.0,0.0],anchor:0,fit:0.0};
 let mut hidden=TextReplay::new(vec![text],0,0,true);assert!(hidden.step(&mut |_|panic!("hidden")));
}
`;
 const vecSource=fs.readFileSync(g+'/sheet-objects/'+rows[4].after,'utf8');const start=vecSource.indexOf('    fn advance_reference('),end=vecSource.indexOf('\n}\n\n#[cfg(test)]',start);assert.ok(start>=0&&end>start);const actualMethod=vecSource.slice(start,end);
 fs.writeFileSync(dir+'/proof.rs',stub+'\npub mod stroke_font {\n'+body+'\n}\n'+helper+'\n'+tests+"\n#[derive(Default)] struct ModelSnapshot;\nstruct Map;impl Map{fn point(&self,_:&(),x:f64,y:f64)->(f64,f64){(x,y)}}\nstruct PlacedViewport{viewport:String,window:(),map:Map}\nenum UnderlayContent{Drawing{step:f64,styles:Vec<()>,chunks:Vec<String>},Picture{width:u32,height:u32}}\nstruct Underlay{opacity:f64}\nstruct VectorStroke{points:Vec<[f64;2]>,closed:bool,colour:Option<[f64;3]>,dashed:bool}\n#[derive(Default)] struct SheetVectors{chunk:usize,blocks:(),text:Option<TextReplay>,strokes:std::collections::BTreeMap<String,Vec<VectorStroke>>,pictures:bool}\nmod underlays{\n pub use crate::{Line,TextReplay};\n pub struct Placed<'a>{pub content:&'a crate::UnderlayContent,pub placement:(),pub underlay:crate::Underlay}\n pub fn chunk<'a>(_:&'a crate::ModelSnapshot,_:&str)->Result<&'a[u8],String>{Ok(&[1])}\n pub fn layer_styles(_:&Placed<'_>)->Vec<u32>{vec![0]} pub fn hidden_layers(_:&Placed<'_>)->Vec<u32>{vec![]}\n pub struct Reach;impl Reach{pub fn new(_:&(),_:&(),_:&dyn Fn(f64,f64)->(f64,f64))->Self{Self}pub fn meets(&self,_:&[[f64;2]])->bool{true}}\n pub fn per_unit(_:&Placed<'_>,_:&dyn Fn(f64,f64)->(f64,f64))->f64{1.0}\n pub struct Paint{pub colour:Option<[f64;3]>,pub dashes:Vec<f64>}\n pub fn paint(_:Option<&()>,_:f64,_:f64,_:bool)->Paint{Paint{colour:None,dashes:vec![]}}\n pub fn on_paper(_:&(),p:[f64;2],_:&dyn Fn(f64,f64)->(f64,f64))->(f64,f64){(p[0],p[1])}\n pub fn style_of(_:&[u32],_:u32,_:u32,_:Option<(u32,u32)>)->Result<u32,&'static str>{Ok(0)}\n pub fn corners(_:&Placed<'_>,_:u32,_:u32,_:&(),_:&dyn Fn(f64,f64)->(f64,f64))->Option<()>{None}\n pub fn read_sections(_:&mut (),_:Vec<crate::paths::Section>,_:&[u32],_:&[u32],_:&mut dyn FnMut(Line<'_>))->Result<(),&'static str>{Ok(())}\n}\n\n"+'impl SheetVectors {\n'+actualMethod+'\n}\n'+"#[test]\nfn sheet_vector_text_chunk_is_sliced_in_order() {\n let source=paths::Text{text:\"Aä\\nB\".into(),matrix:[2.0,0.0,0.0,3.0,7.0,-4.0],anchor:6,fit:2.5};\n let mut expected=Vec::new();stroke_font::strokes(&source,|p|expected.push(p.to_vec()));\n let content=UnderlayContent::Drawing{step:1.0,styles:vec![()],chunks:vec![\"one\".into()]};\n let viewport=PlacedViewport{viewport:\"v\".into(),window:(),map:Map};\n let reference=underlays::Placed{content:&content,placement:(),underlay:Underlay{opacity:1.0}};\n let model=ModelSnapshot;let mut vectors=SheetVectors::default();\n assert!(!vectors.advance_reference(&model,&viewport,&reference).unwrap());assert!(vectors.text.is_some());\n let mut turns=0;while !vectors.advance_reference(&model,&viewport,&reference).unwrap(){turns+=1;assert!(turns<1000)}\n assert!(turns>3);assert_eq!(vectors.strokes[\"v\"].iter().map(|s|s.points.clone()).collect::<Vec<_>>(),expected);assert_eq!(vectors.chunk,1);\n}\n");
 const exe=dir+'/proof',compiled=Bun.spawnSync(['rustc','--edition=2021','--test','-Awarnings',dir+'/proof.rs','-o',exe]);
 assert.equal(compiled.exitCode,0,compiled.stderr.toString());
 const run=Bun.spawnSync([exe]);assert.equal(run.exitCode,0,run.stdout.toString()+run.stderr.toString());
 console.log('Exact staged TextReplay and font code compiled with retirement trait stub; visible/hidden parity passed.');
} finally {fs.rmSync(dir,{recursive:true,force:true})}
