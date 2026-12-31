import fs from 'node:fs';import path from 'node:path';import assert from 'node:assert/strict';import {inflateRawSync} from 'node:zlib';import Parser from 'web-tree-sitter';import {landChangesetV1} from '../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🟦️.ts';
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
const neededHistory=['new','allocated_bytes','ready','next_allocation_bytes','reserve','push','read_back','reset','release'].map(n=>find(stateTree,'function_item',n)).join('\n');
const historyDrop=stateTree.rootNode.descendantsOfType('impl_item').find(n=>n.text.startsWith('impl Drop for RetainedInflateHistory'));assert.ok(historyDrop);
const statePieces=[
 '#[derive(Clone, Copy, Debug, PartialEq, Eq)]\n'+find(stateTree,'enum_item','InflateOutcome'),
 '#[derive(Clone, Copy)]\n'+find(stateTree,'enum_item','BlockCursor'),
 find(stateTree,'enum_item','Phase'),
 '#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]\n'+find(stateTree,'struct_item','RetainedInflateAllocationStep'),
 '#[derive(Clone, Copy, Debug, PartialEq, Eq)]\n'+find(stateTree,'struct_item','RetainedInflateAllocationError'),
 '#[derive(Clone, Copy, Debug, PartialEq, Eq)]\n'+find(stateTree,'enum_item','RetainedInflateCloseStep'),
 find(stateTree,'const_item','RETAINED_INFLATE_WINDOW_BYTES'),
 find(stateTree,'struct_item','RetainedInflateHistory'),
 'impl RetainedInflateHistory{'+neededHistory+'}',
 historyDrop.text,
 find(stateTree,'enum_item','InflateHistory'),findImpl(stateTree,'InflateHistory'),
 '#[derive(Clone, Copy, PartialEq, Eq)]\n'+find(stateTree,'enum_item','RetainedInflateClosePhase'),
 find(stateTree,'struct_item','Inflater')
].join('\n');
const methods=['new','try_new_retained','next_retained_allocation_bytes','reserve_retained_history','retained_allocated_bytes','next_retained_release_allocation_bytes','last_retained_close_work','close_retained_step','retained_terminal_is_empty','history_ready','push_history_limited','push_history','advance','block_step'].map(n=>find(inflaterTree,'function_item',n)).join('\n');
const realInflater=`#[path="${defBase+defFiles[0]}"] mod errors_and_tables;use errors_and_tables::*;
#[path="${defBase+defFiles[1]}"] mod bit_io_and_huffman;use bit_io_and_huffman::*;
#[derive(Clone,Copy,Debug,PartialEq,Eq)] enum ValueRefusalKind{AllocationFailed,InvariantViolated,OwnershipLimit}
${statePieces.replaceAll('pub(super)','pub(crate)')}
impl Inflater{${methods}}
${find(inflaterTree,'function_item','inflate')}
`;
const fixtureRust=corpus.cases.flatMap(c=>c.chunks.map((chunk,i)=>`(vec![${Array.from(Buffer.from(chunk,'base64')).join(',')}],vec![${Array.from(Buffer.from(c.raw[i],'base64')).join(',')}])`)).join(',\n');
const tests=`
fn close(mut decoder:Inflater, allocated:usize){
 assert_eq!(decoder.close_retained_step(0,0),RetainedInflateCloseStep::Pending{released_items:0,released_bytes:0});
 for _ in 0..8 {
  if decoder.retained_terminal_is_empty(){break}
  let release=decoder.next_retained_release_allocation_bytes().unwrap_or(0);
  if release>0 {assert_eq!(decoder.close_retained_step(1,release-1),RetainedInflateCloseStep::Pending{released_items:0,released_bytes:0});}
  let step=decoder.close_retained_step(1,release);
  assert!(decoder.last_retained_close_work()<=1);
  if let RetainedInflateCloseStep::Pending{released_bytes,..}=step{assert!(released_bytes==0||released_bytes==allocated);}
 }
 assert!(decoder.retained_terminal_is_empty());drop(decoder);
}
fn held(input:&[u8],cut:Option<usize>)->(Option<Result<Vec<u8>,DeflateError>>,usize){
 let mut decoder=Inflater::try_new_retained(RETAINED_INFLATE_WINDOW_BYTES,RETAINED_INFLATE_WINDOW_BYTES).unwrap();
 let denied=decoder.reserve_retained_history(RETAINED_INFLATE_WINDOW_BYTES-1).unwrap();assert!(!denied.progressed);
 let granted=decoder.reserve_retained_history(RETAINED_INFLATE_WINDOW_BYTES).unwrap();assert!(granted.progressed);let allocated=granted.allocated_bytes;assert!(allocated<=RETAINED_INFLATE_WINDOW_BYTES);
 let(mut out,mut index,mut pending,mut turns)=(Vec::new(),0usize,None,0usize);
 let result=loop {
  if cut.is_some_and(|cut|turns>=cut){break None}
  if pending.is_none()&&index<input.len(){pending=Some(input[index]);index+=1}
  turns+=1;assert!(turns<10000000);
  match decoder.advance(&mut pending,index>=input.len()){
   Ok(InflateOutcome::NeedInput)=>{},
   Ok(InflateOutcome::Wrote(byte))=>{if out.len()>=1<<20{break Some(Err(DeflateError::OutputLimitExceeded))}out.push(byte)},
   Ok(InflateOutcome::Done)=>break Some(Ok(out)),
   Err(error)=>break Some(Err(error)),
  }
 };
 close(decoder,allocated);(result,turns)
}
#[test]
fn retained_byte_turns_match_real_cold_inflate_and_retire_on_cuts(){
 let cases=vec![${fixtureRust}];for (compressed,raw) in cases {
  assert_eq!(inflate(&compressed,1<<20).unwrap(),raw);
  let (actual,turns)=held(&compressed,None);assert_eq!(actual.unwrap().unwrap(),raw);assert!(turns>=raw.len());
  for cut in [0,1,2,7,turns/2,turns.saturating_sub(1)]{let(result,_)=held(&compressed,Some(cut));assert!(result.is_none())}
  for n in 0..compressed.len(){let actual=held(&compressed[..n],None).0.unwrap();assert_eq!(actual,inflate(&compressed[..n],1<<20),"prefix {n}")}
 }
}
`;
const dir=fs.mkdtempSync(g+'/retained-inflate-proof-');
try{fs.writeFileSync(dir+'/proof.rs',realInflater+'\n'+tests);const exe=dir+'/proof',compiled=Bun.spawnSync(['rustc','--edition=2021','--test','-Awarnings',dir+'/proof.rs','-o',exe]);assert.equal(compiled.exitCode,0,compiled.stderr.toString());const run=Bun.spawnSync([exe]);assert.equal(run.exitCode,0,run.stdout.toString()+run.stderr.toString());console.log('Pinned retained inflater matched cold inflater and zlib fixtures across byte turns, compressed prefixes and close cuts; funded effect not exercised.')}finally{fs.rmSync(dir,{recursive:true,force:true});stateTree.delete();inflaterTree.delete();tree.delete()}
