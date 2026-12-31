import Ajv2020 from 'ajv/dist/2020.js';import fs from 'node:fs';import path from 'node:path';import assert from 'node:assert/strict';import {inflateRawSync,deflateRawSync} from 'node:zlib';import Parser from 'web-tree-sitter';import {landChangesetV1} from '../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🟦️.ts';
const ticket=import.meta.dirname,g=ticket+'/🗑️generated',root='/Users/ueli/.l/3f08/c/11ee309f406c',rows=JSON.parse(fs.readFileSync(ticket+'/bim-dxf-decode-mount-draft.json'));
const source=fs.readFileSync(g+'/sheet-objects/'+rows[0].after,'utf8');assert.equal(Bun.SHA256.hash(source,'hex'),rows[0].after);
const parents=new Map();
for(const stage of [...fs.readdirSync(g+'/am').sort().map(n=>'am/'+n),'rff','ime','preview','export','compiler']){const dir=g+'/'+stage;for(const row of landChangesetV1(dir).entries)parents.set(row.path,{row,dir});}
for(const row of JSON.parse(fs.readFileSync(g+'/sheet-draft-1625.json')).changes)parents.set(row.path,{row,dir:g+'/sheet'});
const codecPath='✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🖇️underlay-kit/🧫️fixtures/codec/🔣️.json',saved=parents.get(codecPath);
const codecBytes=saved?fs.readFileSync(saved.dir===g+'/sheet'?g+'/sheet-objects/'+saved.row.after:saved.dir+'/objects/'+saved.row.after):fs.readFileSync(root+'/'+codecPath);
if(saved)assert.equal(Bun.SHA256.hash(codecBytes,'hex'),saved.row.after);
const corpus=JSON.parse(codecBytes), fixtures=[];
for(const c of corpus.cases)for(let i=0;i<c.chunks.length;i++){const raw=inflateRawSync(Buffer.from(c.chunks[i],'base64'));assert.deepEqual(raw,Buffer.from(c.raw[i],'base64'));fixtures.push([Array.from(Buffer.from(c.chunks[i],'base64')),c.step]);}
await Parser.init({locateFile:()=>path.join(process.cwd(),'node_modules/web-tree-sitter/tree-sitter.wasm')});const parser=new Parser();parser.setLanguage(await Parser.Language.load(path.join(process.cwd(),'node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm')));
const tree=parser.parse(source);assert.equal(tree.rootNode.hasError(),false);
function item(kind,name){const n=tree.rootNode.descendantsOfType(kind).find(n=>n.childForFieldName('name')?.text===name);assert.ok(n,name);return n.text}
function impl(name){const n=tree.rootNode.descendantsOfType('impl_item').find(n=>n.childForFieldName('type')?.text?.startsWith(name));assert.ok(n,name);return n.text}
const constants=['CHUNK_BYTES','INFLATED_BYTES','INSERT_BYTES','TEXT_BYTES','MAX_TEXT_BYTES','VARINT_BYTES','VARINT_MAXIMUM','COORDINATE_MAXIMUM'].map(n=>item('const_item',n)).join('\n');
const declarations=['Path','Insert','Text'].map(n=>'#[derive(Clone, Debug, PartialEq)]\n'+item('struct_item',n)).join('\n')+'\n#[derive(Clone, Debug, PartialEq)]\n'+item('enum_item','Section')+'\n#[derive(Clone, Copy, Debug, PartialEq, Eq)]\n'+item('enum_item','PathError');
const extracted=[item('struct_item','Reader'),impl('Reader'),item('enum_item','Event'),item('function_item','check_step'),item('function_item','walk'),item('function_item','decode_chunk'),'#[derive(Debug, PartialEq)]\n'+item('enum_item','ChunkEvent'),item('enum_item','DecodePhase'),item('struct_item','ChunkDecoder'),impl('ChunkDecoder')].join('\n');
const defBase='/Users/ueli/.l/3f08/c/11ee309f406c/🧰️framework/🔨️modules/🗜️deflate/';
const defFiles=['📋️errors-and-tables/🦀️.rs','🔁️bit-io-and-huffman/🦀️.rs','🧱️inflate-state/🦀️.rs','🚰️inflater/🦀️.rs'];
const defHashes=['4ec184adc2d7c5c37eae8320ab3e294372378bfd963c3ff5479689dd0d6cb65b','cce786364f2ce17c925f760b170bbaef576800fd12b596e873af9dfc24d981e8','d29f648a0fb775237e4de82eaf6a6daaf46931ffa73a983f5dc1fc3e15618e6c','7dae1e38a526f82b2e2ff6f6bd58b2a82e0be459c956158199d3ca844a7d0765'];
const candidate=[null,null,'6fe659e5baa563c7372d4b17be0d76601cdc817ee64657d81fc0a59bfa333c03','e1752011773524e1dcb19ba6635cfd20234483126a8a6a11755958a8d4dbbb2d'];
const defSources=defFiles.map((f,i)=>{const text=fs.readFileSync(candidate[i]?g+'/sheet-objects/'+candidate[i]:defBase+f,'utf8');assert.equal(Bun.SHA256.hash(text,'hex'),candidate[i]??defHashes[i]);return text});
const stateTree=parser.parse(defSources[2]),inflaterTree=parser.parse(defSources[3]);
function find(tree,kind,name){const node=tree.rootNode.descendantsOfType(kind).find(n=>n.childForFieldName('name')?.text===name);assert.ok(node,name);return node.text}
function findImpl(tree,name){const node=tree.rootNode.descendantsOfType('impl_item').find(n=>n.childForFieldName('type')?.text===name);assert.ok(node,name);return node.text}
const statePieces=['#[derive(Clone, Copy, Debug, PartialEq, Eq)]\n'+find(stateTree,'enum_item','InflateOutcome'),'#[derive(Clone, Copy)]\n'+find(stateTree,'enum_item','BlockCursor'),find(stateTree,'enum_item','Phase'),find(stateTree,'enum_item','InflateHistory'),findImpl(stateTree,'InflateHistory'),'#[derive(Clone, Copy, PartialEq, Eq)]\n'+find(stateTree,'enum_item','RetainedInflateClosePhase'),find(stateTree,'struct_item','Inflater')].join('\n');
const methods=['new','history_ready','push_history_limited','push_history','advance','block_step'].map(n=>find(inflaterTree,'function_item',n)).join('\n');
const fakeRetained=`struct RetainedInflateHistory;
impl RetainedInflateHistory {fn ready(&self)->bool{false} fn push(&mut self,_:u8)->Result<(),DeflateError>{Err(DeflateError::BadDistance)} fn read_back(&self,_:usize)->Result<u8,DeflateError>{Err(DeflateError::BadDistance)}}`;
const realInflater=`#[path="${defBase+defFiles[0]}"] mod errors_and_tables;
use errors_and_tables::*;
#[path="${defBase+defFiles[1]}"] mod bit_io_and_huffman;
use bit_io_and_huffman::*;
${fakeRetained}
${statePieces.replaceAll('pub(super)','pub(crate)')}
impl Inflater{${methods}}
${find(inflaterTree,'function_item','inflate')}
${find(inflaterTree,'function_item','inflate_head')}
`;

const cold=fs.readFileSync(ticket+'/bim-dxf-cold-inflate-cursor.rs','utf8');
const pairs=corpus.cases.flatMap(c=>c.chunks.map((chunk,i)=>`(vec![${Array.from(Buffer.from(chunk,'base64')).join(',')}],vec![${Array.from(Buffer.from(c.raw[i],'base64')).join(',')}])`)).join(',\n');
const maxBytes=Array.from(deflateRawSync(Buffer.alloc(1<<20,65))),overBytes=Array.from(deflateRawSync(Buffer.alloc((1<<20)+1,65)));
assert.ok(maxBytes.length<=98304&&overBytes.length<=98304);
const staged=JSON.parse(fs.readFileSync(ticket+'/bim-dxf-history-limit-layer-review.json'));
const fixtureBytes=fs.readFileSync(g+'/sheet-objects/'+staged.changes[3].after),schemaBytes=fs.readFileSync(g+'/sheet-objects/'+staged.changes[4].after);
assert.equal(Bun.SHA256.hash(fixtureBytes,'hex'),staged.changes[3].after);assert.equal(Bun.SHA256.hash(schemaBytes,'hex'),staged.changes[4].after);
const fixture=JSON.parse(fixtureBytes),fixtureSchema=JSON.parse(schemaBytes);assert.ok(new Ajv2020().validate(fixtureSchema,fixture));
for(const c of fixture.cases){assert.ok(c.limit<c.length);assert.deepEqual(inflateRawSync(Buffer.from(c.compressed)),Buffer.alloc(c.length,c.byte));}
const fixtureRust=fixture.cases.map(c=>`("${c.name}",vec![${c.compressed.join(',')}],${c.limit}usize,${c.length}usize,${c.byte}u8)`).join(',');

const tests=`
fn map_error(e:DeflateError)->PathError {match e{DeflateError::UnexpectedEnd=>PathError::Truncated,DeflateError::OutputLimitExceeded=>PathError::TooLarge,_=>PathError::Encoding}}
fn expected(input:&[u8])->Result<Vec<u8>,PathError>{if input.len()>CHUNK_BYTES{return Err(PathError::TooLarge)}inflate(input,INFLATED_BYTES).map_err(map_error)}
fn drive(input:&[u8],budget:usize)->Result<Vec<u8>,PathError>{
 let mut held=ColdChunkInflation::new(input)?;let zero=held.advance(input,0);assert_eq!(zero,(0,Ok(false)));
 loop{let (spent,result)=held.advance(input,budget);assert!(spent<=budget);match result{Ok(true)=>return Ok(held.raw),Ok(false)=>assert_eq!(spent,budget),Err(error)=>return Err(error)}}
}
#[test]
fn budgeted_cold_inflate_matches_real_inflater_and_cancellation(){
 let cases=vec![${pairs}];
 for (compressed,raw) in cases{
  for budget in [1,17,128] {assert_eq!(drive(&compressed,budget).unwrap(),raw)}
  for n in 0..compressed.len(){assert_eq!(drive(&compressed[..n],17),expected(&compressed[..n]),"prefix {n}")}
  for budget in [0,1,7,23] {let mut held=ColdChunkInflation::new(&compressed).unwrap();let(spent,_)=held.advance(&compressed,budget);assert!(spent<=budget);drop(held)}
 }
}
#[test]
fn output_limit_and_input_limit_remain_exact(){
 let at=vec![${maxBytes.join(',')}];let over=vec![${overBytes.join(',')}];
 assert_eq!(drive(&at,4096).unwrap(),vec![65;1<<20]);
 assert_eq!(drive(&over,4096),Err(PathError::TooLarge));
 assert!(matches!(ColdChunkInflation::new(&vec![0;CHUNK_BYTES+1]),Err(PathError::TooLarge)));
}
`;
const benchmark=`#[test]
fn neutral_vectors_bound_every_output_path(){
 let cases=vec![${fixtureRust}];
 for (name,input,limit,length,byte) in cases {
  let mut d=Inflater::new();d.cold_output_limit=limit;
  let(mut index,mut pending)=(0usize,None);
  loop {
   if pending.is_none()&&index<input.len(){pending=Some(input[index]);index+=1}
   let before=match &d.history{InflateHistory::Cold(h)=>(h.len(),h.capacity()),_=>unreachable!()};
   match d.advance(&mut pending,index>=input.len()){
    Ok(InflateOutcome::NeedInput|InflateOutcome::Wrote(_))=>{},
    Ok(InflateOutcome::Done)=>panic!("missing overlimit {name}"),
    Err(DeflateError::OutputLimitExceeded)=>{let after=match &d.history{InflateHistory::Cold(h)=>(h.len(),h.capacity()),_=>unreachable!()};assert_eq!(before.0,limit);assert_eq!(after,before);break},
    Err(error)=>panic!("{name}: {error:?}"),
   }
  }
  assert_eq!(inflate(&input,limit),Err(DeflateError::OutputLimitExceeded));
  assert_eq!(inflate(&input,length).unwrap(),vec![byte;length]);
  let(head,more)=inflate_head(&input,limit).unwrap();assert_eq!(head,vec![byte;limit]);assert!(more);
 }
}
#[test]
fn overlimit_history_refuses_before_append_or_growth(){
 let input=vec![${overBytes.join(',')}];
 let mut decoder=Inflater::new();decoder.cold_output_limit=INFLATED_BYTES;
 let(mut index,mut pending)=(0usize,None);
 loop {
  if pending.is_none()&&index<input.len(){pending=Some(input[index]);index+=1}
  let before=match &decoder.history {InflateHistory::Cold(h)=>(h.len(),h.capacity()),_=>unreachable!()};
  match decoder.advance(&mut pending,index>=input.len()){
   Ok(InflateOutcome::NeedInput|InflateOutcome::Wrote(_))=>{},
   Ok(InflateOutcome::Done)=>panic!("missing overlimit"),
   Err(DeflateError::OutputLimitExceeded)=>{let after=match &decoder.history{InflateHistory::Cold(h)=>(h.len(),h.capacity()),_=>unreachable!()};assert_eq!(before.0,INFLATED_BYTES);assert_eq!(after,before);println!("METRIC history_len={} history_capacity={}",after.0,after.1);break},
   Err(error)=>panic!("{error:?}"),
  }
 }
 assert_eq!(inflate(&input,INFLATED_BYTES),Err(DeflateError::OutputLimitExceeded));
 let(head,more)=inflate_head(&input,INFLATED_BYTES).unwrap();assert_eq!(head.len(),INFLATED_BYTES);assert!(more);
}
#[test]
fn report_one_mebibyte_yields_and_relative_runtime(){
 let input=vec![${overBytes.join(',')}];let input=&input[..input.len()-0];
 let max_input=vec![${maxBytes.join(',')}];
 let begin=std::time::Instant::now();let whole=inflate(&max_input,INFLATED_BYTES).unwrap();let baseline=begin.elapsed().as_micros();
 let begin=std::time::Instant::now();let mut held=ColdChunkInflation::new(&max_input).unwrap();let mut turns=0usize;let mut total=0usize;
 loop{let(spent,result)=held.advance(&max_input,4096);turns+=1;total+=spent;assert!(spent<=4096);if result.unwrap(){break}}
 let sliced=begin.elapsed().as_micros();assert_eq!(held.raw,whole);assert!(turns>1);assert!(total>=1<<20);
 println!("METRIC baseline_us={baseline} sliced_us={sliced} turns={turns} actions={total}");
 std::hint::black_box(input);
}
`;
const stub='type P=[f64;2];\n'+realInflater+'\n#[derive(Clone,Copy,Debug,PartialEq,Eq)] enum PathError{Truncated,TooLarge,Encoding}\nconst CHUNK_BYTES:usize=98304;const INFLATED_BYTES:usize=1<<20;\n';
const dir=fs.mkdtempSync(g+'/cold-inflate-proof-');
try{fs.writeFileSync(dir+'/proof.rs',stub+cold+tests+benchmark);const exe=dir+'/proof',compiled=Bun.spawnSync(['rustc','--edition=2021','--test','-O','-Awarnings',dir+'/proof.rs','-o',exe]);assert.equal(compiled.exitCode,0,compiled.stderr.toString());const run=Bun.spawnSync([exe,'--nocapture','--test-threads=1']);assert.equal(run.exitCode,0,run.stdout.toString()+run.stderr.toString());console.log(run.stdout.toString().split('\n').filter(line=>line.includes('METRIC')).join('\n'));console.log('Pinned cold inflater yielded within exact action quotas, matched corpus/prefixes and enforced 1 MiB boundary. Pre-growth limit was checked. Cancellation used ordinary Drop; no physical accounting was tested.')}finally{fs.rmSync(dir,{recursive:true,force:true});tree.delete();stateTree.delete();inflaterTree.delete()}
