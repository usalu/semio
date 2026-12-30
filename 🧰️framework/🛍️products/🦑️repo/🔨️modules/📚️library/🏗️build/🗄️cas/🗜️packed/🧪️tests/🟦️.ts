import {afterAll,describe,expect,test} from "bun:test";
import {packStoredV1} from "./🧰️pack.ts";
import {putCasFileSyncV1} from "../../🗃️store/🔁️sync/🟦️.ts";
import layout from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🧬️schema/📍️install-layout.json" with {type:"json"};
import {createHash} from "node:crypto";
import {existsSync,mkdirSync,mkdtempSync,rmSync,statSync,writeFileSync,readFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {spawnSync} from "node:child_process";
import vectors from "./🔣️.json" with {type:"json"};
import {casPackedPathV1,readCasPackedV1} from "../🟦️.ts";
import {createCasStoreV1} from "../../🗃️store/🟦️.ts";
import {casUsageV1} from "../../🗃️store/📏️usage/🟦️.ts";
import {reclaimCasObjectsV1} from "../../🪦️reclaim/🟦️.ts";
import {startRemoteCacheServerV1} from "../../../🌐️remote-cache/🖥️server/🟦️.ts";
import {CAS_POLICY_V1} from "../../🧬️schema/🟦️.ts";


const base=mkdtempSync(join(tmpdir(),"cas-packed-"));
afterAll(()=>rmSync(base,{recursive:true,force:true}));
const python=process.platform==="win32"?"python":"python3",oracle=join(import.meta.dir,"🐍️.py");
const run=(...args:string[]):string=>{const done=spawnSync(python,[oracle,...args],{encoding:"utf8"});if(done.status!==0)throw Error(done.stderr);return done.stdout;};
const sha=(bytes:Uint8Array):string=>createHash("sha256").update(bytes).digest("hex");
type Vector=(typeof vectors.vectors)[number];
const content=(vector:Vector):Buffer=>{
 if(vector.kind==="repeat"){const unit=Buffer.from((vector as {unit:string}).unit);return unit.length===0?Buffer.alloc(0):Buffer.alloc(vector.length,unit);}
 const parts:Buffer[]=[];let link=Buffer.from((vector as {seed:string}).seed);
 for(let length=0;length<vector.length;length+=32){link=createHash("sha256").update(link).digest();parts.push(link);}
 return Buffer.concat(parts).subarray(0,vector.length);
};

describe("packed objects",()=>{
 test.each(vectors.vectors.map(vector=>[vector.name,vector] as const))("%s reads back in its declared form, under the digest and size of the content",async(_name,vector)=>{
  const root=join(base,"cas-"+vector.name.replaceAll(" ","-")),store=createCasStoreV1({root}),bytes=content(vector),hash=sha(bytes);
  if("sha256" in vector)expect(hash).toBe((vector as {sha256:string}).sha256);
  expect(await store.putChecked([bytes],{hash,size:bytes.length})).toEqual({outcome:"created",digest:{hash,size:bytes.length}});
  const raw=store.objectPath(hash),packed=vector.form==="packed";
  expect([existsSync(raw),existsSync(casPackedPathV1(raw))]).toEqual([true,false]);if(packed)packStoredV1(raw);
  expect([existsSync(raw),existsSync(casPackedPathV1(raw))]).toEqual([!packed,packed]);
  expect(await store.has([hash])).toEqual([true]);
  expect((await store.open(hash))!.size).toBe(bytes.length);
  expect(sha((await store.read(hash))!)).toBe(hash);
  if(packed){
   expect(JSON.parse(run("read",casPackedPathV1(raw)))).toEqual({sha256:hash,declared:bytes.length,length:bytes.length});
   expect((await casUsageV1(root)).contentBytes).toBe(statSync(casPackedPathV1(raw)).size);
   const got=(await store.get(hash))!;
   expect(got).toEqual({path:raw,size:bytes.length});
   expect(sha(readFileSync(raw))).toBe(hash);
  }
  const later=()=>Date.now()+CAS_POLICY_V1.minAgeMs+60000;
  expect((await reclaimCasObjectsV1(store,[hash],{now:later})).entries).toBe(1);
  expect(await store.has([hash])).toEqual([false]);
  expect(existsSync(casPackedPathV1(raw))).toBe(false);
 });

 test("a file the oracle packed reads back",async()=>{
  const bytes=content(vectors.vectors.at(-1)!),source=join(base,"content"),target=join(base,"oracle.z");writeFileSync(source,bytes);run("write",source,target);
  expect(sha(await readCasPackedV1(target))).toBe(sha(bytes));
 });

 test("no writer packs, even when the installed native program declares that it reads packed objects",async()=>{
  const home=join(base,"declaring"),generation="1".repeat(64),root=join(home,...(process.platform==="win32"?["AppData","Local",...layout.windowsDirectory]:layout.unixReceiptDirectory)),folder=join(root,"g",generation),previous=process.env.SEMIO_REPO_INSTALL_HOME;
  mkdirSync(folder,{recursive:true});writeFileSync(join(root,"current.json"),JSON.stringify({version:1,generation}));writeFileSync(join(folder,"store-formats.json"),JSON.stringify({version:1,formats:["packed"]}));
  process.env.SEMIO_REPO_INSTALL_HOME=home;
  try{
   const bytes=content(vectors.vectors.at(-1)!),hash=sha(bytes),source=join(base,"declared-source");writeFileSync(source,bytes);
   const cache=createCasStoreV1({root:join(base,"cas-declared")}),server=await startRemoteCacheServerV1({directory:join(base,"server-declared"),host:"127.0.0.1",port:0,maximumBytes:2**30,maximumEntryBytes:2**24,maximumAgeDays:30,defaultInstance:"main",tokens:{write:"t"},validation:"off",hostStore:cache});
   try{expect((await fetch(`${server.url}/main/cas/${hash}`,{method:"PUT",headers:{authorization:"Bearer t"},body:new Uint8Array(bytes)})).status).toBe(200);}finally{await server.stop();}
   const files=join(base,"cas-declared-file");putCasFileSyncV1(files,source);
   for(const raw of [cache.objectPath(hash),createCasStoreV1({root:files}).objectPath(hash)])expect([existsSync(raw),existsSync(casPackedPathV1(raw))]).toEqual([true,false]);
  }finally{if(previous===undefined)delete process.env.SEMIO_REPO_INSTALL_HOME;else process.env.SEMIO_REPO_INSTALL_HOME=previous;}
 });

 test("a damaged packed object is removed and reads as absent",async()=>{
  const store=createCasStoreV1({root:join(base,"cas-damaged")}),bytes=content(vectors.vectors.at(-1)!),hash=sha(bytes);
  await store.putChecked([bytes],{hash});
  const file=packStoredV1(store.objectPath(hash)),cut=readFileSync(file).subarray(0,200);rmSync(file);writeFileSync(file,cut);
  await expect(store.read(hash)).rejects.toThrow();
  expect(await store.has([hash])).toEqual([false]);
 });

 test("the server answers the content and its size, small and streamed, of an object that is packed",async()=>{
  const store=createCasStoreV1({root:join(base,"cas-server")});
  const server=await startRemoteCacheServerV1({directory:join(base,"server"),host:"127.0.0.1",port:0,maximumBytes:2**30,maximumEntryBytes:2**24,maximumAgeDays:30,defaultInstance:"main",tokens:{write:"t"},validation:"off",hostStore:store});
  try{
   for(const vector of [vectors.vectors[2]!,vectors.vectors.at(-1)!]){
    const bytes=content(vector),hash=sha(bytes),url=`${server.url}/main/cas/${hash}`,headers={authorization:"Bearer t"};
    expect((await fetch(url,{method:"PUT",headers,body:new Uint8Array(bytes)})).status).toBe(200);
    expect([existsSync(store.objectPath(hash)),existsSync(casPackedPathV1(store.objectPath(hash)))]).toEqual([true,false]);packStoredV1(store.objectPath(hash));
    const head=await fetch(url,{method:"HEAD",headers});expect([head.status,head.headers.get("content-length")]).toEqual([200,String(bytes.length)]);
    const got=await fetch(url,{headers});expect(got.status).toBe(200);expect(sha(new Uint8Array(await got.arrayBuffer()))).toBe(hash);
    expect(existsSync(store.objectPath(hash))).toBe(false);
   }
  }finally{await server.stop();}
 });
});
