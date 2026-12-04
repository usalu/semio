import {expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {join,resolve} from "node:path";
import Ajv from "ajv";
import schema from "./sourcing-publication-rows.schema.json" with {type:"json"};

const ticket=import.meta.dir;
const publication=resolve("🧰️framework/🔨️modules/🏃️process/📦️artifacts/📤️publication/🟦️.ts");
const patch=readFileSync(join(ticket,"sourcing-prepared-browser-completion.patch"),"utf8");
const section=patch.split(/^--- a\//mu).find(part=>resolve(part.split("\t")[0]!)===publication);
if(!section)throw Error("Publication candidate missing");
let candidate=readFileSync(publication,"utf8");
for(const hunk of section.split(/^@@[^\n]*\n/mu).slice(1)){
 const lines=hunk.split("\n");while(lines.at(-1)==="")lines.pop();
 const before=lines.filter(line=>line.startsWith(" ")||line.startsWith("-")).map(line=>line.slice(1)).join("\n");
 const after=lines.filter(line=>line.startsWith(" ")||line.startsWith("+")).map(line=>line.slice(1)).join("\n");
 if(!before||candidate.indexOf(before)<0||candidate.indexOf(before)!==candidate.lastIndexOf(before))throw Error("Publication candidate hunk mismatch");
 candidate=candidate.replace(before,after);
}
Bun.plugin({name:"sourcing-issued-capture-candidate",setup(build){build.onLoad({filter:/📦️artifacts\/📤️publication\/🟦️\.ts$/u},()=>({contents:candidate,loader:"ts"}));}});
type Row=Readonly<{name:string;byteLength:number;sha256:string}>;
const digest=(bytes:string)=>createHash("sha256").update(bytes).digest("hex");

test("issued publication reports captured final rows only after successful publication",async()=>{
 const base=join(ticket,"🗑️generated");mkdirSync(base,{recursive:true});
 const box=mkdtempSync(join(base,"capture-")),destination=join(box,"out"),leases=join(box,"leases");mkdirSync(leases);
 const inputs=new Map([["bridge.js","bridge one"],["rewritten.js","rewritten one"],["core.wasm","core one"]]);
 const files=new Map<string,string>();for(const[name,bytes]of inputs){const path=join(box,name);writeFileSync(path,bytes);files.set(name,path);}
 try{
  const routing=await import("@semio-tech/process/routing"),{stageOwnedArtifactsV1}=await import(publication);
  await routing.withScriptProcessEnvelope(routing.createScriptProcessEnvelope({version:1,owner:"test:sourcing-capture",maximumElapsedMilliseconds:45000},{},Date.now()),async invocation=>{
   const control=routing.createIssuedResourceControlV1(invocation,"test:sourcing-publication",20000);
   let calls=0,rows:readonly Row[]=[];
   await routing.withAcceptedPhysicalCleanupV1(control,{version:1,kind:"artifact-scratch",resource:"artifact:"+destination,reserveMilliseconds:5000},async(cleanup,bodyControl)=>{
    await stageOwnedArtifactsV1(destination,"fixture:sourcing",files,{control:bodyControl,signal:bodyControl.signal,cleanup,leaseDirectory:leases,onPublished:(actual:readonly Row[])=>{calls++;rows=actual;expect(existsSync(join(destination,".semio-artifact.json"))).toBe(true);}});
   });
   expect(calls).toBe(1);
   const actual=rows.map(({name,byteLength,sha256})=>({name,byteLength,sha256})).sort((a,b)=>a.name.localeCompare(b.name));
   expect(new Ajv().validate(schema,actual)).toBe(true);
   expect(actual).toEqual([...inputs].map(([name,bytes])=>({name,byteLength:Buffer.byteLength(bytes),sha256:digest(bytes)})).sort((a,b)=>a.name.localeCompare(b.name)));
   for(const row of rows)expect(digest(readFileSync(join(destination,row.name),"utf8"))).toBe(row.sha256);
  });
  const unowned=join(box,"unowned");mkdirSync(unowned);writeFileSync(join(unowned,"sentinel"),"keep");
  for(const target of [unowned,destination]){
   let failedCalls=0;
   await expect(routing.withScriptProcessEnvelope(routing.createScriptProcessEnvelope({version:1,owner:"test:sourcing-refusal",maximumElapsedMilliseconds:45000},{},Date.now()),async invocation=>{
    const control=routing.createIssuedResourceControlV1(invocation,"test:sourcing-publication",20000);
    await routing.withAcceptedPhysicalCleanupV1(control,{version:1,kind:"artifact-scratch",resource:"artifact:"+unowned,reserveMilliseconds:5000},async(cleanup,bodyControl)=>stageOwnedArtifactsV1(target,"fixture:sourcing",files,{control:bodyControl,signal:bodyControl.signal,cleanup,leaseDirectory:leases,onPublished:()=>{failedCalls++;}}));
   })).rejects.toThrow();
   expect(failedCalls).toBe(0);expect(readFileSync(join(unowned,"sentinel"),"utf8")).toBe("keep");
  }
 }finally{rmSync(box,{recursive:true,force:true});}
},60000);

test("concurrent owned writers retain their own captured rows",async()=>{
 const base=join(ticket,"🗑️generated");mkdirSync(base,{recursive:true});
 const box=mkdtempSync(join(base,"writers-")),destination=join(box,"out"),leases=join(box,"leases");mkdirSync(leases);
 const routing=await import("@semio-tech/process/routing"),{stageOwnedArtifactsV1}=await import(publication);
 try{
  const publish=async(text:string)=>{
   const source=join(box,text);writeFileSync(source,text);let rows:readonly Row[]=[];
   await routing.withScriptProcessEnvelope(routing.createScriptProcessEnvelope({version:1,owner:"test:writer:"+text,maximumElapsedMilliseconds:45000},{},Date.now()),async invocation=>{
    const control=routing.createIssuedResourceControlV1(invocation,"test:publication",20000);
    await routing.withAcceptedPhysicalCleanupV1(control,{version:1,kind:"artifact-scratch",resource:"artifact:"+destination,reserveMilliseconds:5000},async(cleanup,bodyControl)=>stageOwnedArtifactsV1(destination,"fixture:shared",new Map([["file",source]]),{control:bodyControl,signal:bodyControl.signal,cleanup,leaseDirectory:leases,onPublished:value=>{rows=value;}}));
   });
   return rows;
  };
  const [first,second]=await Promise.all([publish("first"),publish("second")]);
  expect(first.map(({name,byteLength,sha256})=>({name,byteLength,sha256}))).toEqual([{name:"file",byteLength:5,sha256:digest("first")}]);
  expect(second.map(({name,byteLength,sha256})=>({name,byteLength,sha256}))).toEqual([{name:"file",byteLength:6,sha256:digest("second")}]);
  expect(["first","second"]).toContain(readFileSync(join(destination,"file"),"utf8"));
 }finally{rmSync(box,{recursive:true,force:true});}
},60000);
