/** 🌊️ Contract: a head of the line that waited `headOfLineMilliseconds` reserves the memory it needs; growth requests of running grants go first only before that, and afterwards run ahead only when they fit beside the reservation, so a stream of fresh growth never starves a patient head (the 3000 MB command of 2026-12-11 that waited 3429 s behind cargo-growth grants).
 * @see ../../📏️decision/🟦️.ts (`decideHostCapacityV1`)
 * @see ./🔣️.json */
import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import buildPolicy from "../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json";
import {evaluateHostCapacityV1,readHostCapacityPolicyV1} from "../../📏️decision/🟦️.ts";
import fixture from "./🔣️.json";

const policy=readHostCapacityPolicyV1(buildPolicy.hostCapacity),origin=10_000_000;
const request=(id:string,operation:string,megabytes:number,extra:object={})=>({id,operation,priority:"batch",minimumJobs:1,preferredJobs:1,fixedMegabytes:megabytes,perJobMegabytes:0,cpuPerJob:1,...extra});
const decide=(row:(typeof fixture.cases)[number])=>{
 const grants=("drained" in row?[]:fixture.grants).map((each,at)=>({id:each.id,operation:each.operation,jobs:1,cpu:1,reservedMegabytes:each.reserved,admittedAtMs:origin-each.ageSeconds*1000,arrivedAtMs:origin-each.ageSeconds*1000,observedMegabytes:each.observed,retainReservation:each.operation==="cargo-orchestration",...("label" in each?{label:each.label}:{}),priority:(each.operation)==="command"?"batch":"interactive",pid:at+1,bootAtMs:0}) as never);
 const waiters=[{request:request(fixture.head.id,"command",fixture.head.megabytes),arrivedAtMs:origin-row.waitedSeconds*1000,pid:100},
  ...fixture.growths.map((each,at)=>({request:request(each.id,"cargo-growth",each.megabytes,{label:"unit-growth:parent"}),arrivedAtMs:origin-2000-at,pid:200+at}))] as never;
 const host={version:1,atMs:origin,platform:"darwin",cores:16,totalMegabytes:fixture.totalMegabytes,availableMegabytes:row.availableMegabytes,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:3} as never;
 return evaluateHostCapacityV1(policy,host,grants,waiters,origin);
};

for(const row of fixture.cases)test(row.name,()=>{
 const evaluation=decide(row);
 expect(evaluation.decisions.filter(decision=>decision.verdict==="admit").map(decision=>decision.id).sort(),row.name).toEqual([...row.expectedAdmitted].sort());
});

test("a patient head holds back every growth that would leave less than its need, however many fresh requests follow",()=>{
 const row=fixture.cases[1]!,evaluation=decide(row);
 expect(evaluation.headroomMegabytes).toBeLessThan(fixture.head.megabytes);
 for(const decision of evaluation.decisions.filter(each=>each.id!==fixture.head.id))expect(decision,decision.id).toMatchObject({verdict:"wait",reason:"queue-order"});
});

test("whatever is admitted beside a patient head books no more than the spare memory, as SQLite sums it",()=>{
 const db=new Database(":memory:");
 try{
  db.run("create table booked(megabytes integer)");
  for(const row of fixture.cases){
   const evaluation=decide(row);
   db.run("delete from booked");
   for(const decision of evaluation.decisions.filter(each=>each.verdict==="admit"))db.run("insert into booked values (?)",[decision.reservedMegabytes]);
   const verdict=db.query("select coalesce(sum(megabytes),0)<=?1 as ok from booked").get(evaluation.headroomMegabytes) as {ok:number};
   expect(verdict.ok,row.name).toBe(1);
  }
 }finally{db.close();}
});
