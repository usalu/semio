const {readFileSync}=require('node:fs');
const {spawnSync}=require('node:child_process');
const structure="/Users/ueli/Documents/semio/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🖼️page/🔭️view/♿️accessibility/🏷️structure/🦀️.rs";
const test="/Users/ueli/Documents/semio/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🖼️page/🧪️tests/🔬️unit/♿️accessibility.rs";
const codec="/Users/ueli/Documents/semio/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🚪️io/🔤️text-string/🦀️.rs";
for(const f of [structure,test,codec]){let r=spawnSync('rustup',['run','nightly-2026-07-20','rustc','--crate-name','alt_parse','--edition=2021','-Zparse-crate-root-only=yes',f],{encoding:'utf8'});if(r.status!==0)throw Error(r.stderr)}
const source=readFileSync(structure,'utf8'), start=source.indexOf('fn text(value:'), end=source.indexOf('\nstruct Graph',start);
const importPath='semio_s_artifact_stdio_pdf_snapshot_2::standards::v1_7::subsets::base::io::text_string::decode_text_string';
if(start<0||end<0||!source.includes(importPath)||!source.slice(start,end).includes('PdfObject::Str(bytes) => Some(decode_text_string(bytes))'))throw Error('canonical decoder not mounted');
let canonical=readFileSync(codec,'utf8').split('#[cfg(test)]')[0].replace(/^\/\/!.*\n/u,'');
let stub=`#![allow(dead_code)]
mod canonical {${canonical}}
use canonical::decode_text_string;
enum PdfObject { Text(String), Str(Vec<u8>), Other }
`;
let checked=spawnSync('rustup',['run','nightly-2026-07-20','rustc','--crate-name','alt_exact','--edition=2021','--test','-Zno-codegen','-'],{input:stub+source.slice(start,end),encoding:'utf8'});if(checked.status!==0)throw Error(checked.stderr);
const testSource=readFileSync(test,'utf8'), ts=testSource.indexOf('#[test]\nfn figure_alternative_uses_pdf_text_string_encoding()');
if(ts<0)throw Error('native regression anchor missing');
const native=`#![allow(dead_code)]
macro_rules! json { ($($tt:tt)*) => { Value } }
mod serde_json { pub fn from_str<T>(_:&str)->Result<T,()>{unimplemented!()} }
struct Value; impl std::ops::Index<&str> for Value {type Output=Value;fn index(&self,_:&str)->&Value{self}} impl std::fmt::Display for Value{fn fmt(&self,_:&mut std::fmt::Formatter<'_>)->std::fmt::Result{Ok(())}} impl Value {fn as_str(&self)->Option<&str>{None} fn as_array(&self)->Option<&Vec<Value>>{None}}
const FIXTURE:&str=""; const PDF:&[u8]=b""; struct Snapshot; struct Figure{alternative:Option<String>} struct Review{figures:Vec<Figure>} fn decode_pdf(_:&[u8])->Result<Snapshot,()>{Ok(Snapshot)} fn encode_pdf(_:&Snapshot)->Result<Vec<u8>,()>{Ok(vec![])} fn accessibility_review(_:&Snapshot)->Review{Review{figures:vec![]}} fn apply_payload(_:&Snapshot,_:&str,_:&str)->Result<Vec<()>,()>{Ok(vec![])} fn apply_pdf_mutation(_:&mut Snapshot,_:&()){}
`;
let nativeCheck=spawnSync('rustup',['run','nightly-2026-07-20','rustc','--crate-name','alt_test_exact','--edition=2021','--test','-Zno-codegen','-'],{input:native+testSource.slice(ts),encoding:'utf8'});if(nativeCheck.status!==0)throw Error(nativeCheck.stderr);
console.log('Full structure, regression and canonical codec parse; exact reader and native test type-check with stubs');
