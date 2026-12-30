const {readFileSync}=require('node:fs');
const {spawnSync}=require('node:child_process');
const file="/Users/ueli/Documents/semio/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🖼️page/🧪️tests/🔬️unit/🧭️navigation/🦀️.rs";
const raw=readFileSync(file,'utf8');
const parsed=spawnSync('rustup',['run','nightly-2026-07-20','rustc','--crate-name','bookmark_test_parse','--edition=2021','-Zparse-crate-root-only=yes',file],{encoding:'utf8'});
if(parsed.status!==0) throw Error(parsed.stderr);
const start=raw.indexOf('#[test]\nfn rotated_fit_destinations_keep_their_named_axis()');
const end=raw.indexOf('\n#[test]',start+1);
if(start<0||end<0) throw Error('native test anchors changed');
const stubs=`#![allow(dead_code)]
macro_rules! include_str { ($s:literal) => { "" } }
mod serde_json { pub fn from_str<T>(_: &str)->Result<T,()> {unimplemented!()} }
struct Value; impl std::ops::Index<&str> for Value {type Output=Value;fn index(&self,_:&str)->&Value{self}} impl std::ops::Index<usize> for Value {type Output=Value;fn index(&self,_:usize)->&Value{self}} impl std::fmt::Display for Value {fn fmt(&self,_:&mut std::fmt::Formatter<'_>)->std::fmt::Result{Ok(())}} impl Value {fn as_f64(&self)->Option<f64>{None} fn as_i64(&self)->Option<i64>{None} fn as_bool(&self)->Option<bool>{None} fn as_str(&self)->Option<&str>{None} fn as_array(&self)->Option<&Vec<Value>>{None}}
struct PdfPage {media_box:[f64;4],crop_box:Option<[f64;4]>,content:Vec<()>,annotations:Vec<()>,rotate:i32} struct PdfSnapshot{pages:Vec<PdfPage>} fn source(_:&Value)->PdfSnapshot {unimplemented!()}
struct PageAnchor{bounds:[f64;4],pin:[bool;2],fits:bool} enum FollowTarget{Page{anchor:Option<PageAnchor>},Other} enum PdfDestination{Page{page:u32,fit:PdfDestinationFit}} enum PdfDestinationFit{FitHorizontal{top:Option<f64>},FitVertical{left:Option<f64>},FitBoundingBoxHorizontal{top:Option<f64>},FitBoundingBoxVertical{left:Option<f64>}} fn destination_target(_:&PdfSnapshot,_:&PdfDestination)->Option<FollowTarget>{None}
`;
const checked=spawnSync('rustup',['run','nightly-2026-07-20','rustc','--crate-name','bookmark_test_fixture','--edition=2021','--test','-Zno-codegen','-'],{input:stubs+raw.slice(start,end),encoding:'utf8'});
if(checked.status!==0)throw Error(checked.stderr);
console.log('Full native test source parses; exact added native test type-checks with small stubs');
