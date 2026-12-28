import {afterAll,expect,test} from "bun:test";
import Ajv from "ajv";
import {createHash} from "node:crypto";
import {mkdtempSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {readCasTransientsV1} from "../../../../🗄️cas/📌️pins/🟦️.ts";
import {createCasStoreV1} from "../../../../🗄️cas/🗃️store/🟦️.ts";
import {CAS_POLICY_V1} from "../../../../🗄️cas/🧬️schema/🟦️.ts";
import {httpRemoteExecutionContentV1} from "../../../../🌐️remote-execution/🗄️content/🟦️.ts";
import {startRemoteCacheServerV1} from "../../🟦️.ts";
import {parseRemoteCacheLeaseRequestV1,parseRemoteCacheLeasesPathV1,REMOTE_CACHE_LEASE_POLICY_V1} from "../🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import vectors from "./🔣️.json" with {type:"json"};

const scratch:string[]=[];
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const sha=(text:string):string=>createHash("sha256").update(text).digest("hex"),bytesOf=(value:unknown):Uint8Array=>new TextEncoder().encode(JSON.stringify(value));
const start=async(writeGate?:()=>Readonly<{retryAfterSeconds:number;text:string}>|undefined)=>{
 const base=mkdtempSync(join(tmpdir(),"rcache-leases-"));scratch.push(base);
 const root=join(base,"cas"),host=createCasStoreV1({root,policy:{...CAS_POLICY_V1,transientGraceMs:1000}});
 const server=await startRemoteCacheServerV1({directory:join(base,"dir"),host:"127.0.0.1",port:0,maximumBytes:2**30,maximumEntryBytes:2**24,maximumAgeDays:30,defaultInstance:"main",tokens:{read:"r",write:"t"},validation:"off",hostStore:host,...writeGate===undefined?{}:{writeGate}});
 return {root,server};
};

test("a lease request is read exactly as the schema and Ajv read it",()=>{
 const oracle=new Ajv({strict:false}).compile({...schema.definitions.Request,definitions:schema.definitions});
 for(const row of vectors.requests){
  expect(oracle(row.value),row.name).toBe(row.valid);
  expect(parseRemoteCacheLeaseRequestV1(bytesOf(row.value))!==undefined,row.name).toBe(row.valid);
 }
 expect(parseRemoteCacheLeaseRequestV1(new TextEncoder().encode("{"))).toBeUndefined();
 for(const row of vectors.paths)expect(parseRemoteCacheLeasesPathV1(row.path,"main")??null,row.path).toBe(row.namespace);
});

test("the largest allowed request fits the byte bound",()=>{
 const value={version:1,lease:"input:"+"a".repeat(128),end:false,hashes:Array.from({length:REMOTE_CACHE_LEASE_POLICY_V1.maximumHashes},(_,index)=>sha(String(index)))};
 expect(parseRemoteCacheLeaseRequestV1(bytesOf(value))).toBeDefined();expect(bytesOf(value).length).toBeLessThanOrEqual(REMOTE_CACHE_LEASE_POLICY_V1.maximumBytes);
});

test("a client asks for many blobs in one request per batch and never one by one",async()=>{
 for(const row of vectors.batches){
  const methods:string[]=[],digests=Array.from({length:row.hashes},(_,index)=>({hash:sha(String(index)),size:1})),gone=digests.at(-1)!;
  const content=httpRemoteExecutionContentV1({endpoint:"http://store.invalid",retries:0,fetch:(async(_target,options)=>{methods.push(options!.method!);const asked=JSON.parse(new TextDecoder().decode(options!.body as Uint8Array)) as {end:boolean;hashes:string[]};return Response.json({version:1,missing:asked.end?[]:asked.hashes.filter(hash=>hash===gone.hash)});}) as typeof fetch});
  expect(await content.missing("semio",digests,undefined,"input:op-1")).toEqual([gone]);
  await content.release!("semio",digests.map(digest=>digest.hash),"input:op-1");
  expect(methods).toEqual(Array.from({length:row.requests*2},()=>"POST"));
 }
});

test("an answer outside the schema or a refusal is an error, never a list of present blobs",async()=>{
 for(const answer of [()=>new Response("no"),()=>Response.json({version:1}),()=>new Response("Not found",{status:404}),()=>new Response("Forbidden",{status:403})]){
  const content=httpRemoteExecutionContentV1({endpoint:"http://store.invalid",retries:0,fetch:(async()=>answer()) as unknown as typeof fetch});
  await expect(content.missing("semio",[{hash:sha("x"),size:1}],undefined,"input:op-1")).rejects.toThrow();
 }
});

test("the server leases every blob before it answers which are missing, and ends one action's lease without the other's",async()=>{
 const {root,server}=await start();
 try{
  const content=httpRemoteExecutionContentV1({endpoint:server.url,token:"t"}),texts=Array.from({length:300},(_,index)=>`blob ${index}`),digests=texts.map(text=>({hash:sha(text),size:text.length}));
  await Promise.all(texts.slice(0,200).map((text,index)=>content.write("main",digests[index]!,new TextEncoder().encode(text))));
  expect(await content.missing("main",digests,undefined,"input:one")).toEqual(await content.missing("main",digests));
  expect(await content.missing("main",digests,undefined,"input:two")).toEqual(digests.slice(200));
  const held=await readCasTransientsV1(root);for(const digest of digests)expect(held.get(digest.hash)!).toBeGreaterThan(Date.now()+60000);
  const all=digests.map(digest=>digest.hash),until=async()=>{await Bun.sleep(1200);return Math.max(...await readCasTransientsV1(root).then(rows=>all.map(hash=>rows.get(hash)??0)));};
  await content.release!("main",all,"input:one");expect(await until()).toBeGreaterThan(Date.now()+60000);
  await content.release!("main",all,"input:two");expect(await until()).toBeLessThan(Date.now()+2000);
 }finally{await server.stop();}
},60000);

test("a lease needs the write right, the POST method, a readable body of bounded size and an open write gate",async()=>{
 let closed=false;const {server}=await start(()=>closed?{retryAfterSeconds:1,text:"closed / geschlossen"}:undefined);
 try{
  const ask=async(token:string,body:string,method="POST")=>{const response=await fetch(`${server.url}/main/v1/leases`,{method,headers:{authorization:`Bearer ${token}`},...method==="POST"?{body}:{}});await response.arrayBuffer();return response.status;},good=JSON.stringify({version:1,lease:"input:one",end:false,hashes:[sha("x")]});
  expect(await ask("t",good)).toBe(200);expect([401,403]).toContain(await ask("r",good));expect(await ask("t","","GET")).toBe(405);expect(await ask("t","{}")).toBe(400);
  expect(await ask("t"," ".repeat(REMOTE_CACHE_LEASE_POLICY_V1.maximumBytes+1))).toBe(413);
  closed=true;expect(await ask("t",good)).toBe(503);
 }finally{await server.stop();}
});
