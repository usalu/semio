import assert from 'node:assert/strict';
import fs from 'node:fs';
const t=import.meta.dirname;
let m=fs.readFileSync(t+'/bim-dxf-mixed-proof.mjs','utf8'),d=fs.readFileSync(t+'/bim-dxf-decode-proof.mjs','utf8');
m=m.replace("import fs from 'node:fs'; import assert", "import fs from 'node:fs'; import path from 'node:path'; import {inflateRawSync} from 'node:zlib'; import Parser from 'web-tree-sitter'; import assert");
m=m.replace('bim-dxf-mixed-mount-draft.json','bim-dxf-decode-mount-draft.json');
m=m.replace("rows[1].after,'utf8');\nconst vectors=fs.readFileSync(g+'/sheet-objects/'+rows[2].after","rows[2].after,'utf8');\nconst vectors=fs.readFileSync(g+'/sheet-objects/'+rows[4].after");
m=m.replace('bim-dxf-cargo-layer-review-1629.json','bim-dxf-cargo-layer-review-1643.json');
const a=d.indexOf('await Parser.init('),b=d.indexOf('const stub=',a);assert.ok(a>=0&&b>a);
let extract=d.slice(a,b).replace('const tree=parser.parse(source);','const source=fs.readFileSync(g+\'/sheet-objects/\'+rows[0].after,\'utf8\');const tree=parser.parse(source);');
const codec=`const codecPath='✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🖇️underlay-kit/🧫️fixtures/codec/🔣️.json';
const codecRow=parents.get(codecPath);const codecData=codecRow?fs.readFileSync(codecRow.dir===g+'/sheet'?g+'/sheet-objects/'+codecRow.row.after:codecRow.dir+'/objects/'+codecRow.row.after):fs.readFileSync(root+'/'+codecPath);
const corpus=JSON.parse(codecData);const raw=Buffer.concat([inflateRawSync(Buffer.from(corpus.cases[1].chunks[0],'base64')),inflateRawSync(Buffer.from(corpus.cases[3].chunks[0],'base64'))]);const rawRust='const RAW:&[u8]=&['+Array.from(raw).join(',')+'];';
`;
m=m.replace("const dir=fs.mkdtempSync(g+'/mixed-proof-');",codec+extract+"\nconst dir=fs.mkdtempSync(g+'/decode-mount-proof-');");
const start=m.indexOf('pub mod paths{'),end=m.indexOf('\nuse paths::{Section',start);assert.ok(start>=0&&end>start);
const replacement=`enum DeflateError{UnexpectedEnd,OutputLimitExceeded,Other}
fn inflate(bytes:&[u8],limit:usize)->Result<Vec<u8>,DeflateError>{if bytes.len()>limit{Err(DeflateError::OutputLimitExceeded)}else{Ok(bytes.to_vec())}}
pub mod paths{
use crate::{P,inflate,DeflateError};
\${constants}
\${declarations}
\${extracted}
}
\${rawRust}`;
m=m.slice(0,start)+replacement+m.slice(end);
const f1=m.indexOf('fn fixture()->Vec<Section>{'),f2=m.indexOf('\n#[test]',f1);assert.ok(f1>=0&&f2>f1);m=m.slice(0,f1)+"fn fixture()->Vec<Section>{paths::decode_chunk(RAW,0.001).unwrap()}"+m.slice(f2);
m=m.replace('pub const STYLE_LAYER','pub const STYLE_LAYER');
m=m.replace('const constants=', 'const constants=');
m=m.replace("['CHUNK_BYTES','INFLATED_BYTES','INSERT_BYTES'", "['STYLE_LAYER','STYLE_INSERT','CHUNK_BYTES','INFLATED_BYTES','INSERT_BYTES'");
m=m.replace('pub use crate::{Line,ChunkReplay,ReadyPoints,ReplayEvent};','pub use crate::{Line,ChunkReplay,ChunkLoading,ReadyPoints,ReplayEvent};');
m=m.replace('replay:Option<ChunkReplay>,pending_stroke:', 'replay:Option<ChunkReplay>,loading:Option<ChunkLoading>,pending_stroke:');
m=m.replace('Result<&\'a[u8],String>{Ok(&[1])}',"Result<&'a[u8],String>{Ok(crate::RAW)}");
m=m.replace('pub fn layer_styles(_:&Placed<\'_>)->Vec<u32>{vec![0]}','pub fn layer_styles(_:&Placed<\'_>)->Vec<u32>{vec![0,1,2,3]}');
m=m.replaceAll('fixture(),&[0],&[]','fixture(),&[0,1,2,3],&[]');
m=m.replaceAll('step:1.0,styles:vec![()]','step:0.001,styles:vec![(),(),(),()]');
m=m.replace("Exact mixed cursor, legacy reader, font, and SheetVectors method compiled with model, decoder and retirement stubs; mixed direct/block/text parity passed.","Exact decoder, loader, replay, font and SheetVectors method compiled with model, retirement and identity-inflate stubs; mixed corpus parity passed.");
fs.writeFileSync(t+'/bim-dxf-decode-mount-proof.mjs',m);
