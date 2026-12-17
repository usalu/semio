import Ajv2020 from "ajv/dist/2020.js";
import {join,resolve} from "node:path";
const dir=import.meta.dir, fixture=await Bun.file(join(dir,"viewer-records.json")).json(), schema=await Bun.file(join(dir,"viewer-records.schema.json")).json();
const validate=new Ajv2020({strict:true}).compile(schema);
if(!validate(fixture))throw Error(JSON.stringify(validate.errors));
if(fixture.records.length!==fixture.bindings.length)throw Error("Record/binding count differs");
const rows=fixture.records.map((r,i)=>{
 const b=fixture.bindings[i];
 if((r.image===null)!==(b===null))throw Error("Image/binding mismatch");
 const image=r.image===null?"":`,("image".into(),DslValue::Object(vec![("assetId".into(),DslValue::Text(${JSON.stringify(r.image.assetId)}.into())),("width".into(),DslValue::Number),("height".into(),DslValue::Number)]))`;
 return `(DslValue::Object(vec![("id".into(),DslValue::Text(${JSON.stringify(r.id)}.into()))${image}]),${b===null?"None":`Some(candidate::ImageBinding{image_field:${b.image_field},asset_field:${b.asset_field},uri:${b.uri}})`})`;
}).join(",");
const out=join(dir,"🗑️generated","viewer-records");await Bun.$`mkdir -p ${out}`.quiet();
const candidate=resolve(dir,"viewer-records-candidate.rs");
const shim=`extern crate self as semio_framework_value;
#[derive(Debug)] pub enum DslValue{Text(String),Number,Object(Vec<(String,DslValue)>),Array(Vec<DslValue>)}
#[derive(Clone,Copy,Default)] pub struct RetainedCloneGrant{pub maximum_items:usize,pub maximum_copy_bytes:usize,pub maximum_depth:usize}
#[derive(Default)] pub struct RetainedCloneProgress{pub copied_items:usize,pub copied_bytes:usize}
pub mod retirement{pub trait RetireOwned{type RetirementCursor;fn retirement_seed(self)->Self::RetirementCursor;fn controlled_retirement_supported()->bool{true}}
impl<A,B> RetireOwned for (A,B){type RetirementCursor=();fn retirement_seed(self){}}}
pub mod candidate{#[derive(Clone,Copy,Debug)]pub struct ImageBinding{pub image_field:usize,pub asset_field:usize,pub uri:usize}}
#[path=${JSON.stringify(candidate)}] pub mod assembly;
fn g(n:usize)->RetainedCloneGrant{RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:n,maximum_depth:1}}
fn inputs()->Vec<(DslValue,Option<candidate::ImageBinding>)>{vec![${rows}]}
#[test] fn paid_complete_only(){
 let input=inputs();let n=input.len();let records=Vec::with_capacity(n);let bindings=Vec::with_capacity(n);
 let(mut owner,admission)=match assembly::ViewerRecords::admit(records,bindings,n,g(usize::MAX)){Ok(x)=>x,Err(_)=>panic!("admit")};
 assert_eq!(admission.copied_items,1);
 let mut it=input.into_iter();let (first,binding)=it.next().unwrap();
 let(first,binding)=match owner.push(first,binding,g(0)){Err(x)=>x,Ok(_)=>panic!("unpaid push")};
 assert_eq!(owner.push(first,binding,g(usize::MAX)).ok().unwrap().copied_items,1);
 let mut owner=match owner.finish(g(usize::MAX)){Err(owner)=>owner,Ok(_)=>panic!("partial output")};
 for(row,binding) in it{assert_eq!(owner.push(row,binding,g(usize::MAX)).ok().unwrap().copied_items,1)}
 let owner=match owner.finish(g(0)){Err(owner)=>owner,Ok(_)=>panic!("unpaid finish")};
 let((records,bindings),progress)=match owner.finish(g(usize::MAX)){Ok(x)=>x,Err(_)=>panic!("finish")};
 let DslValue::Array(records)=records else{panic!("array")};assert_eq!(records.len(),n);assert_eq!(bindings.len(),n);
 assert_eq!(progress.copied_items,1);
 assert!(matches!(&records[0],DslValue::Object(v) if matches!(&v[0].1,DslValue::Text(id) if id=="frame")));assert!(matches!(&records[1],DslValue::Object(v) if v.len()==2));assert_eq!(bindings[2].as_ref().unwrap().uri,1);
}
#[test] fn rejects_insufficient_capacity_and_overflow(){
 let(records,bindings)=match assembly::ViewerRecords::admit(Vec::new(),Vec::new(),1,g(usize::MAX)){Err(x)=>x,Ok(_)=>panic!("capacity")};
 assert!(records.is_empty()&&bindings.is_empty());
 let(mut owner,_)=match assembly::ViewerRecords::admit(Vec::new(),Vec::new(),0,g(usize::MAX)){Ok(x)=>x,Err(_)=>panic!("empty")};
 assert!(owner.push(DslValue::Text("extra".into()),None,g(usize::MAX)).is_err());
}
`;
await Bun.write(join(out,"shim.rs"),shim);
const rustc=resolve(".cache/b/t/m/r/9171f2f44c79a380/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc"), exe=join(out,"test");
for(const cmd of [[rustc,"--edition=2021","--test",join(out,"shim.rs"),"-o",exe],[exe]]){let r=Bun.spawnSync(cmd,{stdout:"inherit",stderr:"inherit"});if(r.exitCode)process.exit(r.exitCode)}
console.log("Neutral fixture validated by Ajv.");
