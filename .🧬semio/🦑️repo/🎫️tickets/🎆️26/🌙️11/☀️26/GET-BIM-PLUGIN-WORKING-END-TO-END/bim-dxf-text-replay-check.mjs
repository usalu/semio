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
 pub fn segment_count(n:usize,c:bool)->usize{if n<2{0}else{n-1+usize::from(c)}}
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
 fs.writeFileSync(dir+'/proof.rs',stub+'\npub mod stroke_font {\n'+body+'\n}\n'+helper+'\n'+tests);
 const exe=dir+'/proof',compiled=Bun.spawnSync(['rustc','--edition=2021','--test','-Awarnings',dir+'/proof.rs','-o',exe]);
 assert.equal(compiled.exitCode,0,compiled.stderr.toString());
 const run=Bun.spawnSync([exe]);assert.equal(run.exitCode,0,run.stdout.toString()+run.stderr.toString());
 console.log('Exact staged TextReplay and font code compiled with retirement trait stub; visible/hidden parity passed.');
} finally {fs.rmSync(dir,{recursive:true,force:true})}
