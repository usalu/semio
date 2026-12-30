import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFile} from "node:fs/promises";
import {resolve,sep} from "node:path";
import {makeFixture} from "./ifc-earlier-private-label-fixture.ts";
const bundle=resolve(process.argv[2]??""),root=resolve(import.meta.dirname,"🗑️generated"),pin=process.argv[3];assert.ok(bundle.startsWith(root+sep));assert.match(pin??"",/^[a-f0-9]{64}$/);assert.equal(createHash("sha256").update(await readFile(bundle)).digest("hex"),pin);
const worker=new Worker(bundle,{type:"module"}),send=(data:unknown,kind:string)=>new Promise<any>((accept,reject)=>{const timer=setTimeout(()=>reject(Error("worker timeout")),20000);worker.onerror=e=>{clearTimeout(timer);reject(Error(e.message));};worker.onmessage=e=>{const r=e.data;if(r.kind==="progress")return;clearTimeout(timer);worker.onmessage=null;r.kind===kind?accept(r):reject(Error("unexpected "+r.kind+" "+r.message));};worker.postMessage(data);});
try{for(const edition of ["IFC4","IFC2X3"] as const){
 const product=edition==="IFC4"?30n:17n,source=await makeFixture(edition),blob=new Blob([source]),name={kind:"set",id:product,value:"Retained name"},edit={kind:"setPrivateLabel",product,set:9002n,relation:9003n,property:9001n,value:"Changed"};
 let opened=await send({kind:"open",edition,source:blob,preview:false,replay:[]},"opened"),rev=opened.state.revision;
 const oversized=await send({kind:"edit",revision:rev,edit:{...edit,value:"x".repeat(65535)}},"error");assert.match(oversized.message,/ifc\.label\.length/u);const untouched=await send({kind:"export",revision:rev},"exported");assert.equal(await untouched.file.text(),source);
 let rows=await send({kind:"properties",revision:rev,product,requestId:"before"},"properties");assert.equal(rows.revision,rev);assert.equal(rows.product,product);assert.equal(rows.requestId,"before");assert.equal(rows.rows.find((x:any)=>x.property===9001n).value.value,"Reference A");
 const address={product,set:9002n,relation:9003n,property:9001n};const eligible=await send({kind:"property-eligibility",revision:rev,requestId:"eligible",...address},"property-eligibility");assert.equal(eligible.eligible,true);assert.equal(eligible.value,"Reference A");assert.equal(eligible.revision,rev);assert.equal(eligible.requestId,"eligible");
 let applied=await send({kind:"edit",revision:rev,edit:name},"edited");rev=applied.state.revision;
 await send({kind:"property-eligibility",revision:opened.state.revision,requestId:"stale",...address},"error");
 await send({kind:"edit",revision:opened.state.revision,edit},"error");
 applied=await send({kind:"edit",revision:rev,edit},"edited");assert.equal(applied.change.product,product);rev=applied.state.revision;
 rows=await send({kind:"properties",revision:rev,product,requestId:"after"},"properties");assert.equal(rows.rows.find((x:any)=>x.property===9001n).value.value,"Changed");
 applied=await send({kind:"edit",revision:rev,edit:{kind:"undo"}},"edited");rev=applied.state.revision;rows=await send({kind:"properties",revision:rev,product,requestId:"undo"},"properties");assert.equal(rows.rows.find((x:any)=>x.property===9001n).value.value,"Reference A");
 applied=await send({kind:"edit",revision:rev,edit:{kind:"redo"}},"edited");rev=applied.state.revision;const output=await send({kind:"export",revision:rev},"exported"),edited=await output.file.text();assert.ok(edited.includes("IFCLABEL('Changed')"));assert.ok(edited.includes("'Retained name'"));
 opened=await send({kind:"open",edition,source:blob,preview:false,replay:[name,edit]},"opened");rev=opened.state.revision;const replay=await send({kind:"export",revision:rev},"exported");assert.equal(await replay.file.text(),edited);rows=await send({kind:"properties",revision:rev,product,requestId:"replay"},"properties");assert.equal(rows.rows.find((x:any)=>x.property===9001n).value.value,"Changed");
 const shared=await makeFixture(edition,"property-shared"),sharedOpen=await send({kind:"open",edition,source:new Blob([shared]),preview:false,replay:[]},"opened");await send({kind:"property-eligibility",revision:sharedOpen.state.revision,requestId:"shared",...address},"error");
 console.log(JSON.stringify({edition,bundle:pin,status:"pass",eligibility:true,sharedRefused:true,queryBefore:true,staleRefused:true,mixedHistory:true,undo:true,redo:true,replay:true,outputSha256:createHash("sha256").update(edited).digest("hex")}));
}}finally{worker.terminate();}
