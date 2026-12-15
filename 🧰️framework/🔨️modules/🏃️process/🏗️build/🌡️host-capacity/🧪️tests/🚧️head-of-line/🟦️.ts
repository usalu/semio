/** 🚧️ Contract: a graph plan that is far from its lean minimum and waited the aging bound does not hold the line for ever (the queue of 2026-12-05: 6104 MB plan, 3072 MB command, 768 MB test-file, 1152 MB free, the test-file waited over an hour). A smaller request runs ahead of it when it fits the room now and beside the head's minimum once everything running has ended (grants admitted since the head arrived stay counted, so the head is never delayed beyond the end of the grants that ran when it arrived); a young or near head keeps the next free room; a head beyond the machine is refused with the bilingual `never` message and blocks nobody.
 * @see ../../📏️decision/🟦️.ts (`hostReservationEndMillisecondsV1`, `wait.farHeadBasisPoints`, `wait.farHeadMilliseconds`)
 * @see ./🔣️.json */
import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {pinnedBuildPolicyV1 as buildPolicy} from "../📌️policy/🟦️.ts";
import schema from "../../🧬️schema/🔣️.json";
import {evaluateHostCapacityV1,hostReservationEndMillisecondsV1,readHostCapacityPolicyV1} from "../../📏️decision/🟦️.ts";
import fixture from "./🔣️.json";

const policy=readHostCapacityPolicyV1(buildPolicy.hostCapacity),origin=10_000_000;
const grantOf=(row:(typeof fixture.grants)[number])=>({id:row.id,operation:row.operation,jobs:1,cpu:1,reservedMegabytes:row.reserved,admittedAtMs:origin-row.ageSeconds*1000,arrivedAtMs:origin-row.ageSeconds*1000,observedMegabytes:row.observed,priority:(row.operation)==="command"?"batch":"interactive",pid:1,bootAtMs:0}) as never;
const request=(id:string,operation:string,megabytes:number,extra:object={})=>({id,operation,priority:"batch",minimumJobs:1,preferredJobs:1,fixedMegabytes:megabytes,perJobMegabytes:0,cpuPerJob:1,...extra});
const decide=(row:(typeof fixture.cases)[number]&{availableMegabytes?:number;planFixedMegabytes?:number;planMinimumMegabytes?:number;planFloorMegabytes?:number})=>{
 const waited=row.waitedSeconds,waiters=[
  {request:request("plan","graph-plan",row.planFixedMegabytes??6104,{priority:"interactive",retainReservation:true,minimumMegabytes:row.planMinimumMegabytes??3200,floorMegabytes:row.planFloorMegabytes??2048}),arrivedAtMs:origin-waited*1000,pid:2},
  {request:request("cmd","command",3072),arrivedAtMs:origin-(waited-5)*1000,pid:3},
  {request:request("tf","test-file",768),arrivedAtMs:origin-(waited-10)*1000,pid:4}] as never;
 const host={version:1,atMs:origin,platform:"darwin",cores:16,totalMegabytes:fixture.totalMegabytes,availableMegabytes:row.availableMegabytes??fixture.availableMegabytes,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:3} as never;
 return evaluateHostCapacityV1(policy,host,fixture.grants.map(grantOf),waiters,origin);
};

for(const row of fixture.cases)test(row.name,()=>{
 const evaluation=decide(row);
 expect(evaluation.decisions.filter(decision=>decision.verdict==="admit").map(decision=>decision.id),row.name).toEqual(row.expectedAdmitted);
 if("expectedPlan" in row)expect(evaluation.decisions.find(decision=>decision.id==="plan"),row.name).toMatchObject({verdict:"wait",reason:row.expectedPlan});
 expect(evaluation.decisions.find(decision=>decision.id==="cmd"),row.name).toMatchObject({verdict:"wait"});
});

test("the 768 MB request runs exactly when SQLite agrees: the head is far from its minimum (room below its share), the strict reservation of the plain request ended, the room fits it and the drained room fits it beside the head's least need and the grants admitted since the head arrived",()=>{
 const db=new Database(":memory:");
 try{
  for(const row of fixture.cases.filter(each=>!("planFixedMegabytes" in each))){
   const evaluation=decide(row),least=2048,since=fixture.grants.filter(grant=>grant.ageSeconds<row.waitedSeconds).reduce((sum,grant)=>sum+grant.observed,0);
   const verdict=db.query("select (?1>=(case when ?3*10000<?4*?5 then ?2 else ?8 end) and ?3>=768 and ?6-?4-?7>=768) as ok").get(row.waitedSeconds*1000,policy.wait.farHeadMilliseconds!,evaluation.headroomMegabytes,least,policy.wait.farHeadBasisPoints!,evaluation.reachableMegabytes,since,policy.wait.starvedMilliseconds!) as {ok:number};
   expect(evaluation.decisions.some(decision=>decision.id==="tf"&&decision.verdict==="admit"),row.name).toBe(verdict.ok===1);
  }
 }finally{db.close();}
});

test("whatever yields never books more than the room above the floor and the strict reservation ends exactly at the authored far-head bound, never later than starvedMilliseconds",()=>{
 expect(policy.wait.farHeadBasisPoints).toBeGreaterThan(0);
 expect(hostReservationEndMillisecondsV1(policy,true)).toBe(Math.min(policy.wait.farHeadMilliseconds!,policy.wait.starvedMilliseconds!));
 expect(hostReservationEndMillisecondsV1(policy,false)).toBe(policy.wait.starvedMilliseconds!);
 expect(hostReservationEndMillisecondsV1({...policy,wait:{...policy.wait,farHeadMilliseconds:undefined}},true)).toBe(policy.wait.starvedMilliseconds!);
 for(const row of fixture.cases){
  const evaluation=decide(row),booked=evaluation.decisions.filter(decision=>decision.verdict==="admit").reduce((sum,decision)=>sum+decision.reservedMegabytes,0);
  expect(booked,row.name).toBeLessThanOrEqual(Math.max(0,evaluation.headroomMegabytes));
 }
});

test("a request that does not fit the room above the floor is never admitted ahead of a far head, however long the head waited",()=>{
 for(const availableMegabytes of [2048+700,2048+400,2048]){
  const evaluation=decide({name:"floor",waitedSeconds:3600,availableMegabytes,expectedAdmitted:[]});
  expect(evaluation.decisions.filter(decision=>decision.verdict==="admit"),String(availableMegabytes)).toEqual([]);
 }
});

test("the refusal of a plan beyond the machine is bilingual",()=>{
 const text=JSON.stringify(schema.definitions.Messages.const);
 expect(text).toContain("the request can never fit this machine");
 expect(text).toContain("die Anfrage passt nie auf diesen Rechner");
});
