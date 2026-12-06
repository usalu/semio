import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {mkdtempSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import identities from "./key-identity.json" with {type:"json"};
import cases from "./fingerprint-demand.json" with {type:"json"};
import {runScheduledInvocationV1,scheduledKeyV1} from "../../../🧭️invocation/🗓️schedule/🟦️.ts";
import {SCHEDULER_POLICY_V1} from "../../🟦️.ts";
import {createFileSchedulerStoreV1} from "../../💾️store/🟦️.ts";

test("the caller fingerprints only a new scheduler submission",async()=>{
 using db=new Database(":memory:");
 const oracle=db.query("select case when ? then 0 else 1 end as count");
 for(const row of cases){
  const directory=mkdtempSync(join(tmpdir(),"scheduler-fingerprint-"));
  try{
   let count=0,executions=0;
   const store=createFileSchedulerStoreV1(directory,SCHEDULER_POLICY_V1,{host:()=>({budgetMegabytes:10000})});
   const result=await runScheduledInvocationV1({args:["capacity","run"],fingerprint:()=>{count++;return "ab".repeat(32);},
    workspace:directory,environment:{HOME:directory,SEMIO_LANGUAGE:"en",...row.nested?{SEMIO_SCHEDULED_JOB:"parent"}:{}},
    estimate:{class:"phase:compile",floorMegabytes:1,limitMegabytes:1},store,write:()=>{},
    work:async context=>{executions++;if(row.nested)expect(context.jobId).toBe("parent");}});
   expect(result.exit).toBe("ok");expect(executions).toBe(1);
   expect(count).toBe(row.fingerprints);expect(count).toBe((oracle.get(Number(row.nested)) as {count:number}).count);
  }finally{rmSync(directory,{recursive:true,force:true});}
 }
});

test("work identities bind the full argument list and fingerprint",()=>{
 for(const row of identities)expect(scheduledKeyV1(row.args,row.fingerprint)).toBe(row.key);
});
