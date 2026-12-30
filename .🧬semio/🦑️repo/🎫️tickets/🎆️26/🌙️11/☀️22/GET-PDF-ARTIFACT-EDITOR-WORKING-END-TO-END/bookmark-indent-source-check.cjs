const {readFileSync}=require('node:fs');
const {spawnSync}=require('node:child_process');
const nav="/Users/ueli/Documents/semio/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🖼️page/🧭️navigation/🦀️.rs", test="/Users/ueli/Documents/semio/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🖼️page/🧪️tests/🔬️unit/🧭️navigation/🦀️.rs";
for(const file of [nav,test]){const r=spawnSync('rustup',['run','nightly-2026-07-20','rustc','--crate-name','outline_parse','--edition=2021','-Zparse-crate-root-only=yes',file],{encoding:'utf8'});if(r.status!==0)throw Error(r.stderr)}
const raw=readFileSync(nav,'utf8'), start=raw.indexOf('pub fn edit_outline('), end=raw.indexOf('/// 📎️',start), text=raw.slice(start,end);
const indent=text.slice(text.indexOf('        "indent" if'),text.indexOf('        "outdent" =>'));
if(start<0||end<0||!indent.includes('if items[at - 1].children.is_empty() { items[at - 1].open = true; }'))throw Error('new parent expansion guard missing');
if(indent.split('items[at - 1].open = true').length!==2)throw Error('existing parent expansion must be preserved');
const stubs=`#![allow(dead_code)]
#[derive(Clone)] struct Item {children:Vec<Item>,title:String,open:bool} impl Item {fn to_page(title:String,_:u32)->Self{Self{children:vec![],title,open:false}}} type PdfOutlineItem=Item;
struct PdfSnapshot{outlines:Vec<Item>,pages:Vec<()>} struct Fault; fn fault<T:AsRef<str>>(_:T)->Fault{Fault} struct SetOutlines{outlines:Vec<Item>} enum PdfMutation{SetOutlines(SetOutlines)}
fn outline_path(path:&str)->Option<Vec<usize>>{path.split('.').map(|x|x.parse().ok()).collect()} fn outline_item<'a>(items:&'a[Item],path:&[usize])->Option<&'a Item>{let (first,rest)=path.split_first()?;let item=items.get(*first)?;if rest.is_empty(){Some(item)}else{outline_item(&item.children,rest)}}
`;
const r=spawnSync('rustup',['run','nightly-2026-07-20','rustc','--crate-name','outline_body','--edition=2021','--test','-Zno-codegen','-'],{input:stubs+text,encoding:'utf8'});if(r.status!==0)throw Error(r.stderr);
const testRaw=readFileSync(test,'utf8'), ts=testRaw.indexOf('#[test]\nfn indent_opens_only_a_new_parent()'), te=testRaw.indexOf('\n#[test]',ts+1);
if(ts<0||te<0)throw Error('native test anchors changed');
const testStubs=`#![allow(dead_code)]
macro_rules! include_str { ($s:literal) => { "" } }
mod serde_json { pub fn from_str<T>(_:&str)->Result<T,()>{unimplemented!()} }
struct Value; impl std::ops::Index<&str> for Value {type Output=Value;fn index(&self,_:&str)->&Value{self}} impl std::fmt::Display for Value {fn fmt(&self,_:&mut std::fmt::Formatter<'_>)->std::fmt::Result{Ok(())}} impl Value {fn as_bool(&self)->Option<bool>{None} fn as_array(&self)->Option<&Vec<Value>>{None}}
#[derive(Clone)] struct PdfOutlineItem{title:String,children:Vec<PdfOutlineItem>,open:bool} impl PdfOutlineItem{fn to_page<T:Into<String>>(t:T,_:u32)->Self{Self{title:t.into(),children:vec![],open:false}}}
#[derive(Clone)] struct Snapshot{outlines:Vec<PdfOutlineItem>} fn source(_:&Value)->Snapshot{unimplemented!()} fn fixture()->Value{Value} fn strings(_:&Value)->Vec<String>{vec![]} fn applied(s:&Snapshot,_:Vec<()>)->Snapshot{s.clone()} fn edit_outline(_:&Snapshot,_:&str,_:&str,_:&str,_:usize)->Result<Vec<()>,()>{Ok(vec![])}
`;
const check=spawnSync('rustup',['run','nightly-2026-07-20','rustc','--crate-name','outline_test','--edition=2021','--test','-Zno-codegen','-'],{input:testStubs+testRaw.slice(ts,te),encoding:'utf8'});if(check.status!==0)throw Error(check.stderr);
console.log('Full navigation and test sources parse; exact edit_outline body and native test type-check with stubs');
