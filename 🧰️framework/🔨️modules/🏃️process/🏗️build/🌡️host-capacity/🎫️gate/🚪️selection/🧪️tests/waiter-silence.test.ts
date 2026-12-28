import {Database} from "bun:sqlite";
import {expect,test} from "bun:test";
import {existsSync,mkdtempSync,rmSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {ownProcessIdentityV1} from "../../../../../🔖️identity/🟦️.ts";
import {readHostCapacityPolicyV1} from "../../../📏️decision/🟦️.ts";
import policy from "../../../🧪️tests/🧫️fixtures/🔣️.json" with {type:"json"};
import schema from "../../../🧬️schema/🔣️.json" with {type:"json"};
import {prepare,readWaiters} from "../../📖️status/🟦️.ts";
import cases from "./waiter-silence.json" with {type:"json"};

test("a queued row is reclaimed only past the stale polls of the schema, as sqlite computes it",()=>{
 const oracle=new Database(":memory:"),bound=oracle.query("select ?1 > ?2 * ?3 as reclaimed"),own=ownProcessIdentityV1();
 try{
  for(const row of cases){
   const directory=prepare(mkdtempSync(join(tmpdir(),"waiter-silence-")));
   try{
    const now=Date.now(),arrivedAtMs=now-row.silentMs,path=join(directory,"queue",`${String(arrivedAtMs).padStart(15,"0")}-pending-${own.pid}.json`);
    const read=readHostCapacityPolicyV1({...policy.policy,wait:{...policy.policy.wait,pollMilliseconds:row.pollMs}});
    writeFileSync(path,JSON.stringify({request:{id:`pending-${own.pid}`,operation:"exec",priority:"batch",minimumJobs:1,preferredJobs:1,fixedMegabytes:16,perJobMegabytes:0,cpuPerJob:1},pid:own.pid,startMs:own.startMs,arrivedAtMs}));
    utimesSync(path,new Date(arrivedAtMs),new Date(arrivedAtMs));
    expect(bound.get(row.silentMs,row.pollMs,schema.definitions.Protocol.const.waiterStalePolls),row.name).toEqual({reclaimed:Number(row.reclaimed)});
    expect(readWaiters(directory,now,read).length,row.name).toBe(row.reclaimed?0:1);
    expect(existsSync(path),row.name).toBe(!row.reclaimed);
   }finally{rmSync(directory,{recursive:true,force:true});}
  }
 }finally{oracle.close();}
});
