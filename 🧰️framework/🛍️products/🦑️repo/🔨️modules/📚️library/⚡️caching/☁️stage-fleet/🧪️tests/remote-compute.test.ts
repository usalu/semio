import {test,expect} from "bun:test";
import {mkdtemp,readFile,rm,writeFile} from "node:fs/promises";
import {tmpdir} from "node:os";
import {join} from "node:path";


import type {FleetClientV1} from "../../🦀️cargo/🗃️unit-cache/🛰️fleet/📡️client/🟦️.ts";

test("remote compute runs independently of cache and slot",async()=>{
 const {sharedStageCacheV1}=await import("../🟦️.ts"),{stageCacheV1}=await import("../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🗃️stage-cache/🟦️.ts");
 const root=await mkdtemp(join(tmpdir(),"semio-stage-"));try{
  for(const kind of ["no-client","unusable","no-slot"] as const){
   let local=0,remote=0;const client=kind==="unusable"?{usable:()=>false,state:()=>"open",settings:{upload:false}} as unknown as FleetClientV1:undefined;
   const cache=sharedStageCacheV1(stageCacheV1(join(root,kind)),{client}),output=join(root,kind+"-out");
   await cache.run({stage:"transpile",schemaVersion:1,inputs:{source:"a".repeat(64)},tools:{tool:"v1"}},output,async out=>{local++;await writeFile(join(out,"result"),"local");},undefined,kind==="no-slot"?undefined:"module",async out=>{remote++;await writeFile(join(out,"result"),"remote");return true;});
   expect([local,remote,await readFile(join(output,"result"),"utf8")]).toEqual([0,1,"remote"]);
  }
 }finally{await rm(root,{recursive:true,force:true});}
});
