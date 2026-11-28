import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {join} from "node:path";
import {applySchedulerEventV1,decideTickV1,emptySchedulerStateV1,schedulerSnapshotV1,SCHEDULER_POLICY_V1,type JobRequestV1,type SchedulerEventV1,type SchedulerPolicyV1} from "../g163/🟦️.ts";
import {requireTestToolV1} from "../../../../../../../../../../../🧰️framework/🔨️modules/🏃️process/🧪️testing/🧰️toolchain/🟦️.ts";

/** ⚖️ The law of the one accounting: the scheduler books no memory of its own, it asks the room of the capacity ledger. Every world equals the independent oracle; total admitted never exceeds the room of the ledger (except the one job an idle scheduler always starts); a job that fits is admitted when no running holder blocks it; a running job that holds nothing at the ledger (waiting in an inner gate) blocks nobody.
 * @see ./🐍️.py */
type World={id:string;budgetMegabytes:number;roomMegabytes:number;running:{id:string;reserve:number;age:number}[];queued:{id:string;reserve:number;age:number}[];starts:string[]};
const policy:SchedulerPolicyV1={...SCHEDULER_POLICY_V1,heartbeatTimeoutMs:1e12} as SchedulerPolicyV1,NOW=10_000_000;
const requestOf=(id:string,reserve:number):JobRequestV1=>({id,agent:"a",workspace:"w",class:"compile",priority:"agent",depth:0,key:id,estimate:{class:"phase:compile",floorMegabytes:0,limitMegabytes:reserve}});

function decide(world:Pick<World,"budgetMegabytes"|"roomMegabytes"|"running"|"queued">):string[]{
 const state=emptySchedulerStateV1(),fold=(event:SchedulerEventV1):void=>applySchedulerEventV1(policy,state,event);
 for(const job of world.running){fold({type:"submitted",at:NOW-job.age,jobId:job.id,request:requestOf(job.id,job.reserve)});fold({type:"started",at:NOW-job.age,jobId:job.id,runner:job.id,reserveMegabytes:job.reserve});}
 for(const job of world.queued)fold({type:"submitted",at:NOW-job.age,jobId:job.id,request:requestOf(job.id,job.reserve)});
 return decideTickV1(policy,state,NOW,{budgetMegabytes:world.budgetMegabytes,roomMegabytes:world.roomMegabytes}).flatMap(event=>event.type==="started"?[event.jobId]:[]);
}

test("1000 generated worlds start exactly the jobs of the independent oracle and never admit above the room of the ledger",()=>{
 const result=spawnSync(requireTestToolV1("python"),["-I",join(import.meta.dir,"🐍️.py"),"generate","185","1000"],{encoding:"utf8",maxBuffer:1<<26});
 expect(result.status,result.stderr).toBe(0);
 const worlds=result.stdout.trim().split("\n").map(line=>JSON.parse(line) as World);
 expect(worlds.length).toBe(1000);
 let admitting=0,idle=0;
 for(const world of worlds){
  const started=decide(world);
  expect(started,world.id).toEqual(world.starts);
  const reserveOf=new Map([...world.running,...world.queued].map(job=>[job.id,job.reserve]));
  const starting=world.running.filter(job=>job.age<policy.startingMs).reduce((sum,job)=>sum+job.reserve,0),admitted=started.reduce((sum,id)=>sum+reserveOf.get(id)!,0);
  if(world.running.length===0&&started.length>0){idle++;if(started.length>1)expect(admitted,world.id).toBeLessThanOrEqual(world.roomMegabytes);}
  else expect(starting+admitted,world.id).toBeLessThanOrEqual(world.roomMegabytes);
  if(started.length>0)admitting++;
 }
 expect(admitting).toBeGreaterThan(200);expect(idle).toBeGreaterThan(100);
});

test("a running job that holds nothing at the ledger blocks nobody: the ledger room admits the next job although the running estimate would fill the host",()=>{
 const room={budgetMegabytes:10000,roomMegabytes:9000};
 expect(decide({...room,running:[{id:"r",reserve:8000,age:60000}],queued:[{id:"q",reserve:4000,age:0}]})).toEqual(["q"]);
 expect(decide({...room,running:[{id:"r",reserve:8000,age:1000}],queued:[{id:"q",reserve:4000,age:0}]}),"inside the starting window the estimate still counts").toEqual([]);
 expect(decide({budgetMegabytes:10000,roomMegabytes:3000,running:[{id:"r",reserve:8000,age:60000}],queued:[{id:"q",reserve:4000,age:0}]}),"the ledger is short: the host limit holds").toEqual([]);
});

test("an idle scheduler starts one job whose estimate exceeds the room; the inner gate decides",()=>{
 expect(decide({budgetMegabytes:8000,roomMegabytes:100,running:[],queued:[{id:"big",reserve:6000,age:0},{id:"other",reserve:2000,age:0}]})).toEqual(["big"]);
});

test("the snapshot reports what the ledger lacks, never a book of the scheduler",()=>{
 const state=emptySchedulerStateV1();applySchedulerEventV1(policy,state,{type:"submitted",at:0,jobId:"a",request:requestOf("a",5000)});applySchedulerEventV1(policy,state,{type:"started",at:0,jobId:"a",runner:"a",reserveMegabytes:5000});
 expect(schedulerSnapshotV1(policy,state,100,{budgetMegabytes:10000,roomMegabytes:10000}).reservedMegabytes).toBe(0);
 expect(schedulerSnapshotV1(policy,state,100,{budgetMegabytes:10000,roomMegabytes:2500}).reservedMegabytes).toBe(7500);
});
