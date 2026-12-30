import { createHash } from "node:crypto";
import { createRequire } from "node:module";
import { test } from "node:test";
import assert from "node:assert/strict";
import { before, after, base } from "./root-worker-mount-plan.mjs";
import { checkFlatIngress } from "./flat-land-ingress.mjs";
const require=createRequire(import.meta.url),diff=require("diff"),enc=new TextEncoder(),hash=x=>createHash("sha256").update(x).digest("hex");
const payloads=new Map(), current=new Map([...before].map(([p,s])=>[p,enc.encode(s)]));
const entries=[...after].sort(([a],[b])=>a<b?-1:a>b?1:0).map(([path,text],i)=>{const source=before.get(path),kind=source===undefined?"create":"patch",payload=`f${i}.dat`,bytes=enc.encode(kind==="create"?text:diff.createPatch(path,source,text));payloads.set(payload,bytes);return {path,kind,pre:source===undefined?null:hash(enc.encode(source)),post:hash(enc.encode(text)),payload,payloadSha256:hash(bytes)}});
const descriptor={version:1,id:"root-worker",lane:"root-worker",title:"Root broker entry",entries};
const encode=d=>enc.encode(JSON.stringify(d)), descriptorBytes=encode(descriptor), expected=hash(descriptorBytes),physical=(path,kind)=>kind==="create"?{safe:true,absent:true}:{safe:true,identity:path};
test("real root worker plan checks entirely in memory",()=>{const out=checkFlatIngress(descriptorBytes,expected,payloads,current,physical);assert.equal(out.result.size,9);for(const [path,value] of out.result)assert.equal(new TextDecoder().decode(value),after.get(path));});
test("changed descriptor, payload, live source or new target refuse",()=>{
 assert.throws(()=>checkFlatIngress(enc.encode('{}'),expected,payloads,current,physical),/descriptor digest/);
 const entry=entries.find(x=>x.kind==='patch'),p=new Map(payloads);p.set(entry.payload,enc.encode('wrong'));assert.throws(()=>checkFlatIngress(descriptorBytes,expected,p,current,physical),/payload digest/);
 const c=new Map(current);c.set(entry.path,enc.encode('drift'));assert.throws(()=>checkFlatIngress(descriptorBytes,expected,payloads,c,physical),/source drift/);
 const occupied=new Map(current);occupied.set(base.newFile,enc.encode('existing'));assert.throws(()=>checkFlatIngress(descriptorBytes,expected,payloads,occupied,physical),/new target exists/);
});
test("unsafe scope, postimage and physical identity refuse",()=>{
 const bad=structuredClone(descriptor);bad.entries[0].path='🧰️framework/../outside';let raw=encode(bad);assert.throws(()=>checkFlatIngress(raw,hash(raw),payloads,current,physical),/path/);
 const wrong=structuredClone(descriptor);wrong.entries[0].post='0'.repeat(64);raw=encode(wrong);assert.throws(()=>checkFlatIngress(raw,hash(raw),payloads,current,physical),/postimage/);
 assert.throws(()=>checkFlatIngress(descriptorBytes,expected,payloads,current,(p,k)=>k==='create'?{safe:true,absent:true}:{safe:true,identity:'same'}),/physical custody/);
 assert.throws(()=>checkFlatIngress(descriptorBytes,expected,payloads,current,()=>({safe:false})),/physical custody/);
});
