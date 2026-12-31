import fs from 'node:fs';import path from 'node:path';import assert from 'node:assert/strict';import Parser from 'web-tree-sitter';import Ajv2020 from 'ajv/dist/2020.js';import lodash from 'lodash';
const t=import.meta.dirname,g=t+'/🗑️generated',root='/Users/ueli/.l/3f08/c/11ee309f406c/',file='🧰️framework/🔨️modules/🌱️value/♻️retirement/📋️collection/🦀️.rs',physical='🧰️framework/🔨️modules/🌱️value/🎟️control/🧬️contract/📏️physical/🦀️.rs';
const raw=fs.readFileSync(root+file,'utf8'),phys=fs.readFileSync(root+physical,'utf8');assert.equal(Bun.SHA256.hash(raw,'hex'),'3634f5603d5fecdd40c840b283149ce6566d2aecb83e60630e71c2e74144bb21');assert.equal(Bun.SHA256.hash(phys,'hex'),'d3cebf2d14f08e7311100e79c0666a946b8b43e3652758ff406b1fc8a760720d');
const fixture={sizes:[4096,65536,1048576],denialDelta:1};const schema={$schema:'https://json-schema.org/draft/2020-12/schema',type:'object',additionalProperties:false,required:['sizes','denialDelta'],properties:{sizes:{type:'array',minItems:1,items:{type:'integer',minimum:1}},denialDelta:{const:1}}};assert.ok(new Ajv2020().validate(schema,fixture));for(const n of fixture.sizes)assert.equal(lodash.gte(n-1,n),false);
await Parser.init({locateFile:()=>path.join(process.cwd(),'node_modules/web-tree-sitter/tree-sitter.wasm')});const parser=new Parser();parser.setLanguage(await Parser.Language.load(path.join(process.cwd(),'node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm')));
const tree=parser.parse(raw),pt=parser.parse(phys);function get(tree,name){let n=tree.rootNode.descendantsOfType('function_item').find(x=>x.childForFieldName('name')?.text===name);assert.ok(n,name);return n.text}
const demand=get(tree,'next_demand'),terminal=get(tree,'terminal_is_empty'),whole=get(tree,'freed_whole'),admit=get(pt,'retained_clone_grant_admits');
const rust=`
use std::mem::{ManuallyDrop,size_of};
#[derive(Debug,Default)]struct RetirementDemand{copy_bytes:usize,capacity_bytes:usize,release_bytes:usize,depth:usize}
#[derive(Default,Clone,Copy)]struct RetainedCloneGrant{maximum_items:usize,maximum_copy_bytes:usize,maximum_capacity_bytes:usize,maximum_release_bytes:usize,maximum_depth:usize}
#[derive(Debug)]struct ValueError;
trait RetireOwned{fn retirement_element_copy_bytes()->usize;}
impl RetireOwned for u8{fn retirement_element_copy_bytes()->usize{1}}
fn retirement_cursor_birth_demand<T>(_:&T)->Result<RetirementDemand,ValueError>{Ok(Default::default())}
fn cold_slice<'a,T:RetireOwned+'a>(_:impl Iterator<Item=&'a T>,_:usize)->Option<(usize,usize)>{None}
const RETIREMENT_PAGE_BYTES:usize=65536;const BULK_ELEMENT_BYTES:usize=256;
${whole}
${admit}
struct Collection<T:RetireOwned>{original:ManuallyDrop<Vec<T>>,pending:ManuallyDrop<Option<T>>}
impl<T:RetireOwned> Collection<T>{${demand}\n${terminal}}
#[test]fn byte_buffer_release_quote_requires_entire_backing(){
 for size in [${fixture.sizes.join(',')}]{
  let mut owner=Collection{original:ManuallyDrop::new(vec![42u8;size]),pending:ManuallyDrop::new(None)};
  let capacity=owner.original.capacity();let demand=owner.next_demand(4096).unwrap();assert_eq!(demand.release_bytes,capacity);assert_eq!(demand.copy_bytes,size_of::<Vec<u8>>());
  let mut grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:usize::MAX,maximum_capacity_bytes:0,maximum_release_bytes:capacity-1,maximum_depth:1};
  assert!(!retained_clone_grant_admits(grant,demand));let demand=owner.next_demand(4096).unwrap();grant.maximum_release_bytes=capacity;assert!(retained_clone_grant_admits(grant,demand));
  unsafe{ManuallyDrop::drop(&mut owner.original);ManuallyDrop::drop(&mut owner.pending);}
 }
}
`;
const dir=fs.mkdtempSync(g+'/raw-retirement-');try{fs.writeFileSync(dir+'/proof.rs',rust);let c=Bun.spawnSync(['rustc','--edition=2021','--test','-Awarnings',dir+'/proof.rs','-o',dir+'/proof']);assert.equal(c.exitCode,0,c.stderr.toString());let r=Bun.spawnSync([dir+'/proof']);assert.equal(r.exitCode,0,r.stdout.toString()+r.stderr.toString());console.log('Exact Vec<u8> demand and grant predicate require the whole measured capacity; non-byte branches are stubbed, no actual effect or release executed.')}finally{fs.rmSync(dir,{recursive:true,force:true});tree.delete();pt.delete()}
