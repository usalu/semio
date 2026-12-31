import fs from 'node:fs';import path from 'node:path';import assert from 'node:assert/strict';import Parser from 'web-tree-sitter';import lodash from 'lodash';import Ajv2020 from 'ajv/dist/2020.js';
const t=import.meta.dirname,g=t+'/🗑️generated/sheet-objects/',rows=JSON.parse(fs.readFileSync(t+'/bim-dxf-dash-noalloc-draft.json'));
for(const row of rows)assert.equal(Bun.SHA256.hash(fs.readFileSync(g+row.after),'hex'),row.after);
const fixture=JSON.parse(fs.readFileSync(g+rows[1].after)),schema=JSON.parse(fs.readFileSync(g+rows[2].after));assert.ok(new Ajv2020().validate(schema,fixture));
for(const c of fixture.cases){const period=lodash.sumBy(c.pattern,x=>Math.abs(x)*c.scale);const expected=Number.isFinite(period)&&period>=0.3&&lodash.uniq(c.pattern.map(x=>x>=0)).length>1;assert.equal(expected,c.expected);}
await Parser.init({locateFile:()=>path.join(process.cwd(),'node_modules/web-tree-sitter/tree-sitter.wasm')});const parser=new Parser();parser.setLanguage(await Parser.Language.load(path.join(process.cwd(),'node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm')));
const vectors=fs.readFileSync(g+rows[0].after,'utf8'),under=fs.readFileSync(g+'bff009065dc829a83b7ccade0a493f2c9acefebaa8f63ad4644cbce6bdc6f8a1','utf8');
assert.equal(Bun.SHA256.hash(under,'hex'),'bff009065dc829a83b7ccade0a493f2c9acefebaa8f63ad4644cbce6bdc6f8a1');const vt=parser.parse(vectors),ut=parser.parse(under);assert.equal(vt.rootNode.hasError(),false);
function item(tree,name){const n=tree.rootNode.descendantsOfType('function_item').find(n=>n.childForFieldName('name')?.text===name);assert.ok(n,name);return n.text}
const helper=item(vt,'dashed'),baseline=item(ut,'dashes');assert.equal((vectors.match(/underlays::paint\(styles\.get\(/g)||[]).length,2);assert.equal((vectors.match(/scale, true\)/g)||[]).length,2);assert.equal((vectors.match(/is_some_and\(\|style\| dashed\(&style\.pattern, scale\)\)/g)||[]).length,2);
const rustCases=fixture.cases.map(c=>`(vec![${c.pattern.map(x=>Number(x).toFixed(8)).join(',')}],${Number(c.scale).toFixed(8)},${c.expected})`).join(',');
const rust=`
use std::alloc::{GlobalAlloc,Layout,System};use std::sync::atomic::{AtomicUsize,Ordering};
struct Count;static ALLOCS:AtomicUsize=AtomicUsize::new(0);
unsafe impl GlobalAlloc for Count {unsafe fn alloc(&self,l:Layout)->*mut u8{ALLOCS.fetch_add(1,Ordering::Relaxed);System.alloc(l)}unsafe fn dealloc(&self,p:*mut u8,l:Layout){System.dealloc(p,l)}}
#[global_allocator]static A:Count=Count;
mod underlays{pub const MIN_PERIOD:f64=0.3;}
use underlays::MIN_PERIOD;
${baseline}
${helper}
#[test] fn fixture_and_edge_cases(){
for (p,s,want) in vec![${rustCases}]{assert_eq!(dashed(&p,s),want);assert_eq!(!dashes(&p,s).0.is_empty(),want);}
let values=[-1.0,0.0,1.0,f64::NAN,f64::INFINITY,f64::NEG_INFINITY];
for a in values{for b in values{for c in values{for scale in [-1.0,0.0,0.1,1.0,f64::NAN,f64::INFINITY] {let p=[a,b,c];assert_eq!(dashed(&p,scale),!dashes(&p,scale).0.is_empty(),"{p:?} {scale:?}");}}}}
let p=vec![1.0,-1.0].repeat(50000);let before=ALLOCS.load(Ordering::Relaxed);assert!(dashed(&p,1.0));assert_eq!(ALLOCS.load(Ordering::Relaxed),before);
}`;
const dir=fs.mkdtempSync(t+'/🗑️generated/dash-proof-');try{fs.writeFileSync(dir+'/test.rs',rust);let c=Bun.spawnSync(['rustc','--edition=2021','--test','-Awarnings',dir+'/test.rs','-o',dir+'/test']);assert.equal(c.exitCode,0,c.stderr.toString());let r=Bun.spawnSync([dir+'/test','--test-threads=1']);assert.equal(r.exitCode,0,r.stdout.toString()+r.stderr.toString());console.log('Pinned dash logic matches original and Lodash fixture, edge values and allocation counter; full native integration not run.')}finally{fs.rmSync(dir,{recursive:true,force:true});vt.delete();ut.delete()}
