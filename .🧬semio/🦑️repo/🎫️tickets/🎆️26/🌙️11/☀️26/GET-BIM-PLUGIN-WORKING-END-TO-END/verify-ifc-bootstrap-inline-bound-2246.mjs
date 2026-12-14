import assert from "node:assert/strict";
import { readFileSync as r, writeFileSync as w, mkdtempSync as temp, rmSync as rm } from "node:fs";
import { join } from "node:path";
const g=join(import.meta.dir,"🗑️generated"),stage=join(g,"bim-build-2237"),sha=x=>new Bun.CryptoHasher("sha256").update(x).digest("hex");
const inventory=r(join(stage,"inventory.json"));assert.equal(sha(inventory),"e701e1b4a8c029dd9d76bfdb5ac84a8287c25d417eebd75d629aa3bc34d4010c");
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
const leaf=fields(writer,"OriginalIfcSimpleDonor"),writerFields=fields(writer,"OriginalIfcWriterStart");
assert.equal(leaf.get("name"),"String");
assert.equal(leaf.get("texts"),"[Option<String>; 5]");
assert.equal(leaf.get("references"),"Vec<V>");
assert.equal(leaf.get("arguments"),"Vec<V>");
assert.equal(leaf.get("entities"),"Option<Vec<(String, Vec<V>)>>");
assert.equal(leaf.get("text_index"),"usize");
assert.equal(leaf.get("description_offset"),"usize");
const retirement=r("🧰️framework/🔨️modules/🌱️value/♻️retirement/🎮️controlled/🦀️.rs","utf8");
assert.match(retirement,/struct Slot<T>\(Option<T>\)/u);
assert.match(retirement,/value: ManuallyDrop<Slot<T>>/u);
function counts(type) {
 const direct=Array.from(writerFields.values()).filter(v=>v==="Option<"+type+">").length;
 const retirement=Array.from(writerFields.values()).filter(v=>v==="Option<semio_framework_value::retirement::controlled::ControlledRetirement<"+type+">>").length;
 return [direct,retirement];
}
for(const type of ["OriginalIfcPropertyCursor","OriginalIfcSetCursor"])assert.equal(fields(writer,type).get("donor"),"Option<OriginalIfcSimpleDonor>");
const countsByType=["OriginalIfcSimpleDonor","OriginalIfcPropertyCursor","OriginalIfcSetCursor"].map(counts);
assert.deepEqual(countsByType,[[9,9],[6,9],[5,5]]);
const count=countsByType.flat().reduce((a,b)=>a+b,0);
const bfields=fields(carrier,"OriginalIfcColdBootstrap"),cfields=fields(carrier,"OriginalIfcExportCarrier"),sfields=fields(carrier,"StagedExport");
assert.match(bfields.get("writer"),/OriginalIfcWriterStart>$/u);
assert.equal(bfields.get("carrier"),"Option<OriginalIfcExportCarrier>");
assert.match(cfields.get("bootstrap"),/OriginalIfcWriterStart>$/u);
assert.equal(sfields.get("original_carrier"),"Option<OriginalIfcExportCarrier>");
assert.match(prefix,/writer: Option<OriginalIfcWriterStart>,/u);
assert.match(carrier,/size_of::<Option<Self>>\(\), 0, 0\)/u);
const rs=`
use std::mem::size_of;
fn main(){
 let leaf=size_of::<String>()+5*size_of::<Option<String>>()
 +2*size_of::<Vec<usize>>()+size_of::<Option<Vec<(String,Vec<usize>)>>>()+2*size_of::<usize>();
 let writer=leaf*${count};
 let cold_bootstrap=2*writer;
 assert!(writer>4096);
 println!(r#"{{"leafBytes":{},"writerProjectedBytes":{},"coldBootstrapProjectedBytes":{},"strictCopyGrant":4096}}"#,leaf,writer,cold_bootstrap);
}
`;
const dir=temp(join(g,"ib-")),file=join(dir,"f.rs"),bin=join(dir,process.platform==="win32"?"f.exe":"f");
try{w(file,rs);const run=Bun.spawnSync(["rustc","--edition=2024",file,"-o",bin],{stdout:"inherit",stderr:"inherit"});assert.equal(run.exitCode,0);const check=Bun.spawnSync([bin],{stdout:"pipe",stderr:"inherit"});assert.equal(check.exitCode,0);const result=JSON.parse(check.stdout.toString());assert.equal(result.coldBootstrapProjectedBytes,2*result.writerProjectedBytes);console.log(JSON.stringify({countsByType,...result}));}
finally{rm(dir,{force:true,recursive:true});}
