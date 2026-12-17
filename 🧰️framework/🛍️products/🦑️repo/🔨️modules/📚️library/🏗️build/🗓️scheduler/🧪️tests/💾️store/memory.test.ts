import Ajv from "ajv";
import {Database} from "bun:sqlite";
import {expect,test} from "bun:test";
import {mkdtempSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {SCHEDULER_POLICY_V1,type SchedulerEventV1} from "../../🟦️.ts";
import {createFileSchedulerStoreV1,defaultSchedulerHostV1} from "../../💾️store/🟦️.ts";
import schema from "../../🧬️schema/🔣️.json" with {type:"json"};
import fixture from "./memory.json" with {type:"json"};

test("the scheduler defers positive reservations when available memory is unknown and resumes on a fresh sample",async()=>{
 const ajv=new Ajv({strict:false});
 expect(ajv.validate({$schema:schema.$schema,definitions:schema.definitions,$ref:"#/definitions/MemoryAdmissionFixture"},fixture)).toBe(true);
 using db=new Database(":memory:");
 db.run("CREATE TABLE jobs (id TEXT PRIMARY KEY, reserve INTEGER, status TEXT)");
 const directory=mkdtempSync(join(tmpdir(),"scheduler-memory-"));
 try{
  let sample=fixture[0]!;
  const store=createFileSchedulerStoreV1(directory,SCHEDULER_POLICY_V1,{
   now:()=>sample.at,
   host:()=>({...defaultSchedulerHostV1(()=>sample.availableMegabytes===null?undefined:sample.availableMegabytes*2**20),budgetMegabytes:8192,shedding:false,loadPerCore:()=>0}),
  });
  for(const row of fixture){
   sample=row;
   const events:SchedulerEventV1[]=row.events.map(event=>{
    if(event.kind==="cancel"){db.run("DELETE FROM jobs WHERE id=?", [event.id]);return {type:"cancelled",at:row.at,ticket:event.id};}
    if(event.kind==="complete"){db.run("DELETE FROM jobs WHERE id=?", [event.id]);return {type:"completed",at:row.at,jobId:event.id,exit:"ok"};}
    const amount=event.reserveMegabytes!;
    db.run("INSERT INTO jobs VALUES (?, ?, 'queued')",[event.id,amount]);
    return {type:"submitted",at:row.at,jobId:event.id,request:{id:event.id,agent:event.id,workspace:"fixture",class:amount===0?"plan":"compile",priority:"agent",depth:0,key:event.id,estimate:{class:"fixture",floorMegabytes:0,learnedPeakMegabytes:amount,limitMegabytes:amount}}};
   });
   db.run("UPDATE jobs SET status='running' WHERE status='queued' AND (reserve=0 OR ? IS NOT NULL)",[row.availableMegabytes]);
   for(const status of ["queued","running"] as const){
    const oracle=db.query<{id:string},[string]>("SELECT id FROM jobs WHERE status=? ORDER BY id").all(status).map(job=>job.id);
    expect(oracle,`SQLite ${status} at ${row.at}`).toEqual(row[status]);
   }
   await store.transact(()=>({events,result:undefined}));
   const snapshot=await store.snapshot();
   for(const status of ["queued","running"] as const)expect(snapshot[status].map(job=>job.jobId).sort(),`scheduler ${status} at ${row.at}`).toEqual(row[status]);
  }
 }finally{rmSync(directory,{recursive:true,force:true});}
});
