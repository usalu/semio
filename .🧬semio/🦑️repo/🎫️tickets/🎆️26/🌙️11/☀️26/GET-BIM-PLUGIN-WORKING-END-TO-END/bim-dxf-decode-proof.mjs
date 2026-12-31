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
for(const c of corpus.cases)for(let i=0;i<c.chunks.length;i++){const raw=inflateRawSync(Buffer.from(c.chunks[i],'base64'));assert.deepEqual(raw,Buffer.from(c.raw[i],'base64'));fixtures.push([Array.from(raw),c.step]);}
await Parser.init({locateFile:()=>path.join(process.cwd(),'node_modules/web-tree-sitter/tree-sitter.wasm')});const parser=new Parser();parser.setLanguage(await Parser.Language.load(path.join(process.cwd(),'node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm')));
const tree=parser.parse(source);assert.equal(tree.rootNode.hasError(),false);
function item(kind,name){const n=tree.rootNode.descendantsOfType(kind).find(n=>n.childForFieldName('name')?.text===name);assert.ok(n,name);return n.text}
function impl(name){const n=tree.rootNode.descendantsOfType('impl_item').find(n=>n.childForFieldName('type')?.text?.startsWith(name));assert.ok(n,name);return n.text}
const constants=['CHUNK_BYTES','INFLATED_BYTES','INSERT_BYTES','TEXT_BYTES','MAX_TEXT_BYTES','VARINT_BYTES','VARINT_MAXIMUM','COORDINATE_MAXIMUM'].map(n=>item('const_item',n)).join('\n');
const declarations=['Path','Insert','Text'].map(n=>'#[derive(Clone, Debug, PartialEq)]\n'+item('struct_item',n)).join('\n')+'\n#[derive(Clone, Debug, PartialEq)]\n'+item('enum_item','Section')+'\n#[derive(Clone, Copy, Debug, PartialEq, Eq)]\n'+item('enum_item','PathError');
const extracted=[item('struct_item','Reader'),impl('Reader'),item('enum_item','Event'),item('function_item','check_step'),item('function_item','walk'),item('function_item','decode_chunk'),'#[derive(Debug, PartialEq)]\n'+item('enum_item','ChunkEvent'),item('enum_item','DecodePhase'),item('struct_item','ChunkDecoder'),impl('ChunkDecoder')].join('\n');
const stub=`type P=[f64;2];
enum DeflateError{UnexpectedEnd,OutputLimitExceeded,Other}
fn inflate(bytes:&[u8],limit:usize)->Result<Vec<u8>,DeflateError>{if bytes.len()>limit{Err(DeflateError::OutputLimitExceeded)}else{Ok(bytes.to_vec())}}
`;
const fixtureRust=fixtures.map(([bytes,step])=>`(vec![${bytes.join(',')}],${Number(step).toPrecision(17)}f64)`).join(',\n');
const tests=`
fn sliced(chunk:&[u8],step:f64)->Result<Vec<Section>,PathError>{
 let mut decoder=ChunkDecoder::new(chunk,step)?;let mut sections=Vec::new();let mut path:Option<Path>=None;
 loop{match decoder.step()?{
 ChunkEvent::Paths{block,layer,style}=>sections.push(Section::Paths{block,layer,style,paths:Vec::new()}),
 ChunkEvent::PathStart{closed}=>path=Some(Path{closed,points:Vec::new()}),
 ChunkEvent::Point(p)=>path.as_mut().unwrap().points.push(p),
 ChunkEvent::PathEnd=>if let Some(Section::Paths{paths,..})=sections.last_mut(){paths.push(path.take().unwrap())}else{panic!("path")},
 ChunkEvent::Texts{block,layer,style}=>sections.push(Section::Texts{block,layer,style,texts:Vec::new()}),
 ChunkEvent::Text(t)=>if let Some(Section::Texts{texts,..})=sections.last_mut(){texts.push(t)}else{panic!("text")},
 ChunkEvent::Inserts=>sections.push(Section::Inserts(Vec::new())),
 ChunkEvent::Insert(i)=>if let Some(Section::Inserts(items))=sections.last_mut(){items.push(i)}else{panic!("insert")},
 ChunkEvent::Progress=>{},ChunkEvent::Done=>return Ok(sections),
 }}
}
#[test]
fn codec_and_all_raw_prefixes_match_original_decoder(){
 let fixtures=vec![${fixtureRust}];for (raw,step) in fixtures {assert_eq!(sliced(&raw,step),decode_chunk(&raw,step));for n in 0..raw.len(){assert_eq!(sliced(&raw[..n],step),decode_chunk(&raw[..n],step),"prefix {n}");}}
 for raw in [vec![3],vec![0,0,1,0,1,0],vec![255;9]] {assert_eq!(sliced(&raw,1.0),decode_chunk(&raw,1.0));}
 assert_eq!(sliced(&[],0.0),decode_chunk(&[],0.0));
}
`;
const longTest="#[test]\nfn long_path_yields_one_coordinate_at_a_time(){\n let n=16000usize;let mut raw=vec![0,0,1,0,1];let mut header=(n as u64)<<1;\n while header>=128{raw.push((header as u8)|128);header>>=7}raw.push(header as u8);\n for _ in 0..n{raw.extend_from_slice(&[2,0]);}\n let mut d=ChunkDecoder::new(&raw,1.0).unwrap();\n assert!(matches!(d.step().unwrap(),ChunkEvent::Paths{..}));\n assert!(matches!(d.step().unwrap(),ChunkEvent::PathStart{closed:false}));\n for i in 1..=n{assert_eq!(d.step().unwrap(),ChunkEvent::Point([i as f64,0.0]));}\n assert_eq!(d.step().unwrap(),ChunkEvent::PathEnd);\n assert_eq!(d.step().unwrap(),ChunkEvent::Progress);\n assert_eq!(d.step().unwrap(),ChunkEvent::Done);\n}\n";
const mutationTest=`#[test]
fn utf8_and_record_mutations_match_original_refusals() {
 let fixtures=vec![${fixtureRust}];
 let (raw,step)=&fixtures[3];
 for i in 0..raw.len(){for byte in [0x80u8,0xc0,0xc1,0xed,0xf0,0xf4,0xf5,0xff]{
  let mut changed=raw.clone();changed[i]=byte;
  assert_eq!(sliced(&changed,*step),decode_chunk(&changed,*step),"mutation {i} {byte}");
 }}
}
`;
const repeatErrorTest=`#[test]
fn invalid_utf8_retains_partial_text_until_owner_is_retired(){
 let fixtures=vec![${fixtureRust}];
 let (mut raw,step)=fixtures[3].clone();
 let needle=[0x54u8,0xc3,0xbc,0x72];
 let at=raw.windows(needle.len()).position(|w|w==needle).unwrap();
 raw[at+2]=0xff;
 let mut decoder=ChunkDecoder::new(&raw,step).unwrap();
 loop {match decoder.step(){Ok(ChunkEvent::Done)=>panic!("invalid accepted"),Ok(_)=>{},Err(error)=>{assert_eq!(error,PathError::Encoding);break}}}
 assert_eq!(decoder.step(),Err(PathError::Encoding));
}
`;
const dir=fs.mkdtempSync(g+'/decode-proof-');
try{fs.writeFileSync(dir+'/proof.rs',stub+constants+'\n'+declarations+'\n'+extracted+'\n'+tests+longTest+mutationTest+repeatErrorTest);const exe=dir+'/proof',compiled=Bun.spawnSync(['rustc','--edition=2021','--test','-Awarnings',dir+'/proof.rs','-o',exe]);assert.equal(compiled.exitCode,0,compiled.stderr.toString());const run=Bun.spawnSync([exe]);assert.equal(run.exitCode,0,run.stdout.toString()+run.stderr.toString());console.log('Node zlib matched codec fixture raw streams; exact Rust cursor matched original sections and all raw prefixes.')}finally{fs.rmSync(dir,{recursive:true,force:true});tree.delete()}
