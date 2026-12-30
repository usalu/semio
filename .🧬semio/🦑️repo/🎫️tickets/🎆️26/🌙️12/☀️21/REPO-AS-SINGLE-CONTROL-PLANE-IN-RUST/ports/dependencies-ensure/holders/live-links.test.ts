import {expect,test} from "bun:test";
import {existsSync,mkdirSync,mkdtempSync,realpathSync,rmSync,symlinkSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {loadProductFunctionsV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧩️extracted-function/🟦️.ts";
import {checkoutShortParentV1} from "../../../../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🏠️short-base/🟦️.ts";
import {registerDependencyConsumerV1} from "../../🔗️consumers/🟦️.ts";
import {collectDependencyGenerationsV1} from "../../♻️collection/🟦️.ts";

const K=(letter:string)=>letter.repeat(20),HOUR=3600000,all=["a","b","c","d","e","f"].map(K),linked=["a","b","c","d"].map(K),unlinked=["e","f"].map(K);

const fixture=()=>{
 const scratch=realpathSync(mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"live-links-"))),store=join(scratch,"store"),checkout=join(scratch,"checkout"),previous=process.env.SEMIO_LAND_CACHE;
 process.env.SEMIO_LAND_CACHE=join(scratch,"beside");
 const overlay=checkoutShortParentV1(checkout),modules=(key:string)=>join(store,"j",key,"node_modules");
 const link=(at:string,target:string)=>{mkdirSync(dirname(at),{recursive:true});symlinkSync(target,at);};
 for(const [key,ready] of [["a",true],["b",true],["c",false],["d",true],["e",true],["f",false]] as const){mkdirSync(modules(K(key)),{recursive:true});writeFileSync(join(modules(K(key)),"x.js"),"1");if(ready)writeFileSync(join(store,"j",K(key),"bindings.json"),JSON.stringify({bindings:[]}));}
 link(join(modules(K("b")),"shared"),modules(K("d")));
 for(const key of all){const at=new Date(Date.now()-2000*HOUR);for(const path of [join(store,"j",key,"node_modules"),join(store,"j",key)])utimesSync(path,at,at);}
 mkdirSync(join(store,"pointer"),{recursive:true});writeFileSync(join(store,"pointer","s.pointer.json"),JSON.stringify({version:1,purpose:"dependency-generation-pointer",scope:".",generation:K("a")+"0123",retired:[]}));
 link(join(checkout,"node_modules"),modules(K("a")));
 registerDependencyConsumerV1(store,checkout,[{scope:".",generation:K("a")+"0".repeat(44),links:["node_modules"]}]);
 mkdirSync(join(overlay,"s"),{recursive:true});writeFileSync(join(overlay,"s","lane.linked.json"),JSON.stringify({version:1,offsets:["pkg"]}));
 link(join(overlay,"s","lane","node_modules"),modules(K("b")));
 link(join(overlay,"s","lane","pkg","node_modules","half"),modules(K("c")));
 const present=()=>all.filter(key=>existsSync(join(store,"j",key)));
 const done=()=>{if(previous===undefined)delete process.env.SEMIO_LAND_CACHE;else process.env.SEMIO_LAND_CACHE=previous;rmSync(scratch,{recursive:true,force:true});};
 return{scratch,store,overlay,present,done};
};

const sweep=async(store:string,leases:string)=>{
 const {collectJavascriptDependencyGenerationsV1}=await loadProductFunctionsV1(new URL("../../💾️storage/🟦️.ts",import.meta.url),["collectJavascriptDependencyGenerationsV1"],{
  requireRepositoryCacheStoreV1:()=>{},requireRepositoryCacheStoreReadCustodyV1:()=>{},checkResourceLeaseControl:()=>{},repositoryLeaseDirectoryV1:()=>leases,
  writeOwnedCommandOutputV1:async(_stream:unknown,line:string)=>{if(line.includes("collection failed"))throw Error(line);},javascriptDependencyConcurrencyReportV1:()=>async()=>{},
 });
 await collectJavascriptDependencyGenerationsV1!(dirname(store),{root:store},{signal:new AbortController().signal,remainingMilliseconds:()=>null,publish:async()=>{},yieldContinuation:async()=>{}},{neededBytes:Number.MAX_SAFE_INTEGER});
};

const remove:Readonly<Record<string,(store:string,leases:string)=>Promise<unknown>>>={
 "the sweep of the installer under the hardest pressure":sweep,
 "the collection of the cache cleanup under the hardest pressure":store=>collectDependencyGenerationsV1(store,{commands:()=>[],freeFraction:()=>0,dryRun:false}),
};

for(const [name,run] of Object.entries(remove))test(name+" keeps every generation a link leads to, finished or not, and takes it once the link is gone",async()=>{
 if(process.platform==="win32")return;
 const world=fixture(),leases=join(world.scratch,"leases");
 try{
  await run(world.store,leases);
  expect(world.present()).toEqual(linked);
  expect(unlinked.some(key=>existsSync(join(world.store,"j",key)))).toBe(false);
  rmSync(join(world.overlay,"s","lane"),{recursive:true,force:true});
  await run(world.store,leases);
  expect(world.present()).toEqual([K("a")]);
 }finally{world.done();}
},60000);
