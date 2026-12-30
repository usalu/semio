import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { resolve,sep } from "node:path";
import { makeFixture } from "./ifc-earlier-private-label-fixture.ts";
const bundle=resolve(process.argv[2]??""),root=resolve(import.meta.dirname,"🗑️generated"),expected=process.argv[3];
assert.ok(bundle.startsWith(root+sep));assert.match(expected??"",/^[0-9a-f]{64}$/);assert.equal(createHash("sha256").update(await readFile(bundle)).digest("hex"),expected);
const send=(worker:Worker,data:unknown,kind:string)=>new Promise<any>((accept,reject)=>{const timer=setTimeout(()=>reject(Error("worker timeout "+kind)),20000);worker.onerror=e=>{clearTimeout(timer);reject(Error(e.message));};worker.onmessage=e=>{const r=e.data;if(r.kind==="progress")return;clearTimeout(timer);worker.onmessage=null;r.kind===kind?accept(r):reject(Error("worker response "+r.kind));};worker.postMessage(data);});
for(const edition of ["IFC4","IFC2X3"] as const){
 const base=await makeFixture(edition),filler=Array.from({length:512},(_,i)=>`#${20000+i}=IFCPROPERTYSINGLEVALUE('filler',$,IFCLABEL('x'),$);`).join("\n"),source=base.replace(/ENDSEC;\s*END-ISO-10303-21;/u,filler+"\nENDSEC;\nEND-ISO-10303-21;"),product=edition==="IFC4"?30n:17n,blob=new Blob([source]);let worker=new Worker(bundle,{type:"module"});
 try{
  const opened=await send(worker,{kind:"open",edition,source:blob,preview:false,replay:[]},"opened");
  const phase=await new Promise<string>((accept,reject)=>{const timer=setTimeout(()=>reject(Error("cancel progress timeout")),20000);worker.onerror=e=>{clearTimeout(timer);reject(Error(e.message));};worker.onmessage=e=>{const r=e.data;if(r.kind==="progress"&&r.phase==="edition-label-proof"){clearTimeout(timer);worker.terminate();accept(r.phase);}else if(r.kind!=="progress"){clearTimeout(timer);reject(Error("mutation completed before cancel"));}};worker.postMessage({kind:"edit",revision:opened.state.revision,edit:{kind:"setPrivateLabel",product,set:9002n,relation:9003n,property:9001n,value:"Cancel"}});});
  worker=new Worker(bundle,{type:"module"});const reopened=await send(worker,{kind:"open",edition,source:blob,preview:false,replay:[]},"opened");const exported=await send(worker,{kind:"export",revision:reopened.state.revision},"exported");assert.equal(await exported.file.text(),source);
  console.log(JSON.stringify({edition,phase,recoveredOriginal:true,revision:reopened.state.revision,bundle:expected}));
 }finally{worker.terminate();}
}
