import assert from "node:assert/strict";
import { readFileSync as r, writeFileSync as w, mkdtempSync as temp, rmSync as rm } from "node:fs";
import { join } from "node:path";
const g=join(import.meta.dir,"🗑️generated"),stage=join(g,"bim-build-2302"),sha=x=>new Bun.CryptoHasher("sha256").update(x).digest("hex");
const inventory=r(join(stage,"inventory.json"));assert.equal(sha(inventory),"b0a03004cb25a6e229be8fce71775e76b5e74fc077561bf92c59c335e8073f76");
const rows=JSON.parse(inventory);
function load(suffix){const [,,hash]=rows.find(([p])=>p.endsWith(suffix));const b=r(join(stage,"objects",hash));assert.equal(sha(b),hash);return b.toString("utf8");}
const writer=load("🏗️ifc/🧰️writer/🦀️.rs"),carrier=load("🏗️ifc/🦀️.rs"),prefix=load("🌱️ifc2x3-prefix/🦀️.rs");
function fields(text,name){
 const start=text.indexOf("struct "+name+" {");assert.ok(start>=0,name);
 const a=text.indexOf("{",start),z=text.indexOf("}",a);
 const textBody=text.slice(a+1,z);assert.ok(!textBody.includes("{"),name);
 let startField=0,depth=0;const out=new Map();
 for(let i=0;i<textBody.length;i++){
  const c=textBody[i];if(c==="<"||c==="["||c==="(")depth++;if(c===">"||c==="]"||c===")")depth--;
  if(c!==","||depth!==0)continue;
  const field=textBody.slice(startField,i).trim(),split=field.indexOf(":");
  assert.ok(split>0,field);out.set(field.slice(0,split),field.slice(split+1).trim());startField=i+1;
 }
 const final=textBody.slice(startField).trim();if(final){const split=final.indexOf(":");assert.ok(split>0,final);out.set(final.slice(0,split),final.slice(split+1).trim());}
 return out;
}
const wr=fields(writer,"OriginalIfcWriterStart"),prop=fields(writer,"OriginalIfcPropertyCursor"),set=fields(writer,"OriginalIfcSetCursor"),key=fields(writer,"OriginalIfcPropertyKey");
const page=r("🧰️framework/🔨️modules/🌱️value/📋️list/🦀️.rs","utf8");
const nativeList=/pub struct PagedList<T, const N: usize> \{([^}]+)\}/u.exec(page)?.[1];
assert.ok(nativeList);assert.match(nativeList,/root:\s*Vec<Page<T>>/u);assert.equal((nativeList.match(/:\s*usize/g)??[]).length,5);
const retirement=r("🧰️framework/🔨️modules/🌱️value/♻️retirement/🎮️controlled/🦀️.rs","utf8");
assert.match(retirement,/struct Slot<T>\(Option<T>\)/u);
assert.match(retirement,/value: ManuallyDrop<Slot<T>>/u);
assert.match(writer,/type OriginalIfcSimpleDonorPage\s*=\s*[^;]*PagedList<OriginalIfcSimpleDonor, 1>/u);
const count=name=>[...wr.values()].filter(type=>type==="Option<"+name+">"||type==="Option<semio_framework_value::retirement::controlled::ControlledRetirement<"+name+">>").length;
const direct=count("OriginalIfcSimpleDonorPage"),properties=count("OriginalIfcPropertyCursor"),sets=count("OriginalIfcSetCursor");
const pairCount=[...wr.values()].filter(type=>type==="[Option<OriginalIfcPropertyCursor>; 2]").length;const singlePages=[...wr.values()].filter(type=>type.includes("semio_framework_value::PagedList<OriginalIfcPropertyCursor, 1>")||type.includes("semio_framework_value::PagedList<OriginalIfcStaticDonor, 1>")||type.includes("semio_framework_value::PagedList<OriginalIfcSetCursor, 1>")).length;const inlinePages=singlePages+[...wr.values()].filter(type=>type.startsWith("[Option<")&&type.includes("PagedList<OriginalIfcPropertyCursor")).length;console.log({direct,properties,sets,pairCount,inlinePages});assert.deepEqual([direct,sets,pairCount],[18,0,0]);const inlinedProperties=properties+pairCount*2;
for(const cursor of [prop,set]){
 assert.equal(cursor.get("donor"),"Option<OriginalIfcSimpleDonorPage>");
 assert.equal(cursor.get("key"),"Option<OriginalIfcPropertyKey>");
}
assert.equal(prop.get("previous"),"u64");assert.equal(prop.get("template_index"),"usize");assert.equal(prop.get("property_index"),"usize");
for(const [field,type] of Object.entries({set_template:"bool",classification_relation:"bool",segment:"usize",offset:"usize",high:"u64",low:"u64",digits:"Option<[u8; 22]>"}))assert.equal(key.get(field),type);
const bootstrap=fields(carrier,"OriginalIfcColdBootstrap"),owner=fields(carrier,"OriginalIfcExportCarrier");
assert.ok(!bootstrap.has("writer"));assert.equal(bootstrap.get("carrier"),"Option<OriginalIfcExportCarrier>");
assert.match(owner.get("bootstrap"),/OriginalIfcWriterStart>$/u);
const primitiveSizes=new Map([["bool",1],["u8",1],["u64",8],["usize",8],["Option<u64>",16],["Option<usize>",16],["Option<u8>",2],["[Option<u64>; 4]",64],["Vec<u64>",24]]); const scalarLower=[...wr.values()].reduce((sum,type)=>sum+(primitiveSizes.get(type)??0),0); console.log({scalarLower});
const rs=`
use std::mem::size_of;
fn main(){
 let page=size_of::<Vec<usize>>()+5*size_of::<usize>();
 let key=2*size_of::<bool>()+2*size_of::<usize>()+2*size_of::<u64>()+size_of::<Option<[u8;22]>>();
 let index=2*size_of::<usize>()+size_of::<u64>();
 let bound=(${direct}+${inlinedProperties}+${sets}+${inlinePages})*page+(${inlinedProperties}+${sets})*key+${inlinedProperties}*index;
 assert!(bound>0);
 println!(r#"{{"pageLowerBytes":{},"keyLowerBytes":{},"indexLowerBytes":{},"writerAndBootstrapLowerBytes":{},"strictCopyGrant":4096,"withScalarsLowerBytes":{}}}"#,page,key,index,bound,bound+${scalarLower});
}
`;
const dir=temp(join(g,"lb-")),file=join(dir,"f.rs"),bin=join(dir,process.platform==="win32"?"f.exe":"f");
try{w(file,rs);const run=Bun.spawnSync(["rustc","--edition=2024",file,"-o",bin],{stdout:"inherit",stderr:"inherit"});assert.equal(run.exitCode,0);const check=Bun.spawnSync([bin],{stdout:"inherit",stderr:"inherit"});assert.equal(check.exitCode,0);}
finally{rm(dir,{force:true,recursive:true});}
