import fs from 'node:fs';
import path from 'node:path';
import assert from 'node:assert/strict';
import Ajv2020 from 'ajv/dist/2020.js';
import {Matrix3,Vector2} from 'three';
import {landChangesetV1} from '../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🟦️.ts';
const ticket=import.meta.dirname,g=ticket+'/🗑️generated',root='/Users/ueli/.l/3f08/c/11ee309f406c';
const fixture=JSON.parse(fs.readFileSync(ticket+'/bim-dxf-font-vectors.json'));
const schema=JSON.parse(fs.readFileSync(ticket+'/bim-dxf-font-vectors.schema.json'));
const validate=new Ajv2020().compile(schema);assert.ok(validate(fixture),JSON.stringify(validate.errors));
const rows=JSON.parse(fs.readFileSync(ticket+'/bim-dxf-font-draft.json'));
const source=fs.readFileSync(g+'/sheet-objects/'+rows[0].after,'utf8');
assert.equal(Bun.SHA256.hash(source,'hex'),rows[0].after);
const fontPath='✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🖇️underlay-kit/🔤️stroke-font/🔣️.json';
const parents=new Map();
for(const stage of [...fs.readdirSync(g+'/am').sort().map(n=>'am/'+n),'rff','ime','preview','export','compiler']){const dir=g+'/'+stage;for(const row of landChangesetV1(dir).entries)parents.set(row.path,{row,dir});}
for(const row of JSON.parse(fs.readFileSync(g+'/sheet-draft-1614.json')).changes)parents.set(row.path,{row,dir:g+'/sheet'});
const saved=parents.get(fontPath);
const fontBytes=saved?fs.readFileSync(saved.dir===g+'/sheet'?g+'/sheet-objects/'+saved.row.after:saved.dir+'/objects/'+saved.row.after):fs.readFileSync(root+'/'+fontPath);
if(saved)assert.equal(Bun.SHA256.hash(fontBytes,'hex'),saved.row.after);
const dir=fs.mkdtempSync(g+'/font-proof-');
try {
 const fontFile=dir+'/font.json';fs.writeFileSync(fontFile,fontBytes);
 const normalized=source.replace('include_str!("🔣️.json")','include_str!('+JSON.stringify(fontFile)+')');
 assert.notEqual(normalized,source);
 const cases=fixture.cases.map(row=>`Text{text:${JSON.stringify(row.text)}.to_owned(),matrix:[${row.matrix.map(x=>Number(x).toFixed(8)).join(',')}],anchor:${row.anchor},fit:${Number(row.fit).toFixed(8)}}`).join(',\n');
 const stub=`type P=[f64;2];
mod paths {
 pub struct Text{pub matrix:[f64;6],pub anchor:u8,pub fit:f32,pub text:String}
 pub fn segment_count(n:usize,closed:bool)->usize{if n<2 {0} else {n-1+usize::from(closed)}}
}
`;
 const tests=`
#[test]
fn same_output_and_incremental_visits(){
 let cases=vec![${cases}];
 for (index,text) in cases.iter().enumerate(){
  let mut expected=Vec::new();strokes(text,|line|expected.push(line.to_vec()));
  let mut cursor=StrokeCursor::new();let mut actual=Vec::new();let mut done=false;
  for _ in 0..(text.text.len()+1)*40+100 {
   let before=actual.len();done=cursor.step(text,&mut |line|actual.push(line.to_vec()));
   assert!(actual.len()-before<=1);
   if done{break}
  }
  assert!(done,"case {}",index);assert_eq!(actual,expected,"case {}",index);
  assert!(cursor.step(text,&mut |_|panic!("completed cursor emitted")));
  if index==0 {for line in actual {print!("ORACLE");for p in line {print!(" {:.17},{:.17}",p[0],p[1]);}println!();}}
 }
}
#[test]
fn long_input_yields_before_emitting(){
 let text=Text{text:"A".repeat(32768),matrix:[1.0,0.0,0.0,1.0,0.0,0.0],anchor:0,fit:0.0};
 let mut cursor=StrokeCursor::new();for _ in 0..100 {assert!(!cursor.step(&text,&mut |_|panic!("premature output")));}
}
`;
 const input=dir+'/proof.rs',exe=dir+(process.platform==='win32'?'/proof.exe':'/proof');
 fs.writeFileSync(input,stub+'\nmod font {\n'+normalized+'\n'+tests+'\n}');
 const compile=Bun.spawnSync(['rustc','--edition=2021','--test','-Awarnings',input,'-o',exe]);
 assert.equal(compile.exitCode,0,compile.stderr.toString());
 const run=Bun.spawnSync([exe,'--nocapture']);assert.equal(run.exitCode,0,run.stdout.toString()+run.stderr.toString());
 const lines=run.stdout.toString().split('\n').filter(l=>l.startsWith('ORACLE')).map(l=>l.split(' ').slice(1).map(pair=>pair.split(',').map(Number)));
 const [a,b,c,d,e,f]=fixture.cases[0].matrix;const matrix=new Matrix3().set(a,c,e,b,d,f,0,0,1);
 const expected=[fixture.oracleGlyph,fixture.oracleStroke].map(line=>line.map(([x,y])=>{const p=new Vector2((x+1)/6,y/6).applyMatrix3(matrix);return [p.x,p.y]}));
 assert.equal(lines.length,expected.length);
 for(let i=0;i<lines.length;i++){assert.equal(lines[i].length,expected[i].length);for(let j=0;j<lines[i].length;j++)for(let k=0;k<2;k++)assert.ok(Math.abs(lines[i][j][k]-expected[i][j][k])<1e-12);}
 console.log('Isolated Rust cursor parity and bounded-turn tests passed; AJV and Three.js affine oracle matched.');
} finally {fs.rmSync(dir,{recursive:true,force:true})}
