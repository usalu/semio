import {expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,readdirSync,rmSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {cacheRunnerPortsV1,collectCacheV1} from "../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧹️cache-gc/🏃️runner/🟦️.ts";
import {readCacheLedgerV1} from "../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🧾️ledger/🟦️.ts";
import policy from "../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🧾️ledger/🔣️policy.json" with {type:"json"};
import {inputManifestV1,inputStoreV1,keepInputProductV1,lookupInputProductV1} from "../../🟦️.ts";

const BYTES=200_000;

test("the declared area funds the store from the run records without raising the native root",()=>{
 const budget=(id:string)=>(policy.areas.find(area=>area.id===id) as {budget:{bytes:number}}).budget.bytes;
 expect(budget("input-products")+budget("run-records")).toBe(8*1024**3);
 expect(policy.roots.native.maximumBytes).toBe(9579790336);
});

test("the collector evicts the oldest whole entry when the store is over its budget",async()=>{
 const workspace=mkdtempSync(join(tmpdir(),"semio-inputs-gc-"));
 try{
  const store=inputStoreV1(workspace),tiny=structuredClone(policy) as typeof policy;
  (tiny.areas.find(area=>area.id==="input-products") as {budget:{bytes:number}}).budget.bytes=2*BYTES+BYTES/2;
  mkdirSync(workspace,{recursive:true});writeFileSync(join(workspace,"Cargo.lock"),"version = 4\n");writeFileSync(join(workspace,"product.bin"),Buffer.alloc(BYTES,7));
  const manifests=await Promise.all(["oldest","older","newest"].map(owner=>inputManifestV1({root:workspace,product:{kind:"wasm-web",owner,mode:"prototype",name:owner},sources:[],facts:{}})));
  for(const [at,manifest] of manifests.entries()){
   const key=await keepInputProductV1(store,manifest,new Map([["product.bin",join(workspace,"product.bin")]]),{}),folder=join(store,readdirSync(store).find(name=>name.endsWith(key))!),then=new Date(Date.now()-(3-at)*86_400_000);
   for(const path of [join(folder,"files","product.bin"),join(folder,"files"),join(folder,"receipt.json"),folder])utimesSync(path,then,then);
  }
  const lines:string[]=[],result=await collectCacheV1(workspace,readCacheLedgerV1(tiny),{dryRun:false,only:new Set(["input-products"])},cacheRunnerPortsV1({signal:new AbortController().signal,progress:async()=>{},exclusive:async()=>({release:()=>{}})}),{write:line=>lines.push(line),language:"en"});
  expect(result.failed).toEqual([]);
  expect(readdirSync(store).length).toBe(2);
  expect((await lookupInputProductV1(store,manifests[0]!)).hit).toBe(false);
  expect((await lookupInputProductV1(store,manifests[2]!)).hit).toBe(true);
  expect(lines.join("\n")).toContain("input-products/");
 }finally{rmSync(workspace,{recursive:true,force:true});}
},120000);
