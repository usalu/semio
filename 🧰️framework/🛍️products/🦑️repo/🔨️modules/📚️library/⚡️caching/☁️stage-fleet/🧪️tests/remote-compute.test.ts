import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import fixture from "./claim-release.json" with {type:"json"};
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

test("the producer can release its exact fleet claim once before finishing local work", async()=>{
 const {sharedStageCacheV1}=await import("../🟦️.ts"),{stageCacheV1}=await import("../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🗃️stage-cache/🟦️.ts");
 const root=await mkdtemp(join(tmpdir(),"semio-stage-claim-"));
 const db=new Database(":memory:");
 try{
  db.exec("create table event (position integer primary key, name text)");
  for(const entry of fixture.cases){
   const events:string[]=[];
   const client=entry.fleet===false?undefined:{
    usable:()=>true,claimsUsable:()=>true,settings:{upload:false},
    getResult:async()=>"miss",claim:async()=>{events.push("claim");return {state:"granted"};},
    release:async()=>{events.push("release");},renew:async()=>"held",
   } as unknown as FleetClientV1;
   const cache=sharedStageCacheV1(stageCacheV1(join(root,entry.id)),{client});
   await cache.run({stage:"transpile",schemaVersion:1,inputs:{source:"a".repeat(64)},tools:{tool:"v1"}},
    join(root,entry.id+"-out"),async(out,releaseClaim)=>{
     events.push("start");
     await Promise.all([releaseClaim(),releaseClaim()]);
     events.push("end");
     await writeFile(join(out,"result"),"local");
    },undefined,entry.fleet?"module":undefined);
   for(const [index,name] of events.entries())db.run("insert into event values (?,?)",[index,name]);
   expect(events,entry.id).toEqual(entry.events);
   const audit=db.query<{claimed:number; released:number; early:number},[]>(
     "select count(case when name='claim' then 1 end) claimed, count(case when name='release' then 1 end) released, coalesce(max(case when name='release' then position end)<max(case when name='end' then position end),1) early from event").get();
   expect(audit,entry.id).toEqual({claimed:Number(entry.fleet),released:Number(entry.fleet),early:1});
   db.run("delete from event");
  }
 }finally{db.close();await rm(root,{recursive:true,force:true});}
});
