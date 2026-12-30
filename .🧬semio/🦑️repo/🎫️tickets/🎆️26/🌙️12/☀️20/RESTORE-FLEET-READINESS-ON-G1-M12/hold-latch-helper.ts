/** 🧪 Runs the staged hold parser and latch helper against scratch files only. */
import { strict as assert } from "node:assert";
import { closeSync, existsSync, fsyncSync, lstatSync, mkdirSync, mkdtempSync, openSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join, parse } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const ticket=dirname(fileURLToPath(import.meta.url));let root=ticket;
while(!existsSync(join(root,".git"))){const parent=dirname(root);if(parent===root||parent===parse(root).root)throw Error("Repository root not found");root=parent;}
const validator=await import(pathToFileURL(join(root,"🧰️framework/🔨️modules/🧬️schema/✅️validator/🟦️.ts")).href);
const schema={definitions:{PublicationHold:{type:"object",additionalProperties:false,required:["version","held"],properties:{version:{const:1},held:{type:"boolean"}}}}};
const shape=validator.compileJsonSchemaSubset({$ref:"#/definitions/PublicationHold"},schema);
const lines=readFileSync(join(ticket,"publication-hold-typescript-v3.patch"),"utf8").split("\n");
const start=lines.findIndex(line=>line.startsWith("+type PublicationHoldStateV1="));
const end=lines.findIndex((line,index)=>index>start&&line.startsWith("+async function appendUnheldV1("));
assert(start>=0&&end>start);
const source=lines.slice(start,end).map(line=>{assert(line.startsWith("+")||line.startsWith(" "));return line.slice(1);}).join("\n");
const js=new Bun.Transpiler({loader:"ts"}).transformSync(source);
const fn=new Function("join","lstatSync","readFileSync","openSync","writeFileSync","fsyncSync","closeSync","requireReplicaShapeV1",js+"\nreturn {publicationHoldV1,readPublicationHoldV1};");
const {publicationHoldV1,readPublicationHoldV1}=fn(join,lstatSync,readFileSync,openSync,writeFileSync,fsyncSync,closeSync,(_name:string,value:unknown)=>{if(shape.validate(value).length)throw Error("invalid");});
const scratch=mkdtempSync(join(ticket,"🗑️generated","latch-helper-"));
try{
 const dir=join(scratch,".cache","f");mkdirSync(dir,{recursive:true});
 const request=join(dir,"publication-hold.json"),latch=join(dir,"publication-hold-fence.json");
 assert.equal(publicationHoldV1(scratch),false);
 writeFileSync(request,'{"held":false,"version":1}');assert.equal(publicationHoldV1(scratch),false);assert.equal(existsSync(latch),false);
 writeFileSync(request,'{"version":1,"held":true}');assert.equal(publicationHoldV1(scratch),true);assert.equal(readPublicationHoldV1(latch,true),"on");
 rmSync(request);assert.equal(publicationHoldV1(scratch),true);
 for(const value of ['{"version":1,"held":false}','{"version":1,"held":true,"held":true}','{"version":1.0,"held":true}','invalid']){writeFileSync(latch,value);assert.equal(readPublicationHoldV1(latch,true),"invalid");assert.equal(publicationHoldV1(scratch),true);}
 rmSync(latch);writeFileSync(request,"invalid");assert.equal(publicationHoldV1(scratch),true);assert.equal(readPublicationHoldV1(latch,true),"on");
 rmSync(request);assert.equal(publicationHoldV1(scratch),true);
 console.log("staged latch helper: 12 assertions passed using actual schema-subset validator");
}finally{rmSync(scratch,{recursive:true,force:true});}
