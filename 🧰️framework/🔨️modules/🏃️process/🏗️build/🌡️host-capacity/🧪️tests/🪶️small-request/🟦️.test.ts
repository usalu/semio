/** 🪶️ Contract: a small request (least need within the light lane) is never queued behind a heavy head of the line; while a heavy grant has borrowed the lane (`lane-loan`) the small requests of other processes wait behind the loan (`queue-order`), and those of the borrower's own process are paid from the part of the borrower's reservation it does not hold yet (`light-lane`), never from the host memory beside it, and wait for memory once that part is spent; a `memory` wait always shows a spare below its need, so the printed arithmetic is the decision's arithmetic (no admission that was dropped afterwards may still have spent memory). The worlds are the live ledgers of the 2700 s `repo test-file` wait of 2026-12-12.
 * @see ./🧫️fixtures/🔣️.json
 * @see ../../📏️decision/🧪️tests/native-cases.json */
import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {fullLaneHostPolicyV1} from "../📌️policy/🟦️.ts";
import {evaluateHostCapacityV1,readHostCapacityPolicyV1,type HostGrantV1,type HostSampleV1,type HostWaiterV1} from "../../📏️decision/🟦️.ts";
import {hostWaitingLineV1} from "../../🎫️gate/🟦️.ts";
import fixture from "./🧫️fixtures/🔣️.json";

const policy=readHostCapacityPolicyV1(fullLaneHostPolicyV1 as unknown as never);
type World={name:string;host:Record<string,unknown>;ledger:unknown[];waiters:unknown[];expect:Record<string,[string,string]>};
const hostOf=(world:World)=>({...fixture.host,...world.host}) as unknown as HostSampleV1;

test("the live ledgers decide as the fixture says",()=>{
 for(const world of fixture.worlds as unknown as World[]){
  const evaluation=evaluateHostCapacityV1(policy,hostOf(world),world.ledger as HostGrantV1[],world.waiters as HostWaiterV1[],fixture.now);
  for(const [id,[verdict,reason]] of Object.entries(world.expect)){const row=evaluation.decisions.find(each=>each.id===id);expect([row?.verdict,row?.reason],`${world.name}: ${id}`).toEqual([verdict,reason]);}
 }
});

test("the spare under a loan is available - floor - charge - reserved-not-resident, read by an independent SQL computation",()=>{
 const database=new Database(":memory:");
 try{
  const world=(fixture.worlds as unknown as World[])[0]!,evaluation=evaluateHostCapacityV1(policy,hostOf(world),world.ledger as HostGrantV1[],[],fixture.now);
  const spare=(database.query("select ?1 - ?2 - ?3 - (?4 - ?5) as spare").get(6728,3276,1228,3000,1760) as {spare:number}).spare;
  expect(spare).toBe(984);
  expect(evaluation.headroomMegabytes).toBe(spare);
 }finally{database.close();}
});

test("a waiting small request shows a spare below its need exactly when it waits for memory",()=>{
 const world=(fixture.worlds as unknown as World[])[8]!,host=hostOf(world),ledger=world.ledger as HostGrantV1[],waiters=world.waiters as HostWaiterV1[],evaluation=evaluateHostCapacityV1(policy,host,ledger,waiters,fixture.now);
 const mine=waiters[0]!,line=hostWaitingLineV1("en",mine.request,host,evaluation,1,0,policy,ledger,waiters,fixture.now);
 const [,need,spare]=/need (\d+) MB; (-?\d+) MB spare/u.exec(line)!.map(Number);
 expect(Number(spare)).toBeLessThan(Number(need));
 expect(line).not.toContain("light lane");
});

test("for every seeded world with or without a loan a memory wait has a printed spare below its need",()=>{
 let seed=11;const random=()=>{seed=(seed*1103515245+12345)&0x7fffffff;return seed/0x7fffffff;},pick=<T,>(rows:readonly T[])=>rows[Math.floor(random()*rows.length)]!;
 let loans=0;
 for(let index=0;index<4000;index++){
  const host={...fixture.host,availableMegabytes:4000+Math.floor(random()*5000),unmanagedMegabytes:pick([0,3000,6145]),compressedMegabytes:pick([0,3718]),swapUsedMegabytes:pick([1443,16384]),load:pick([1,2.5])} as unknown as HostSampleV1;
  const ledger=Array.from({length:Math.floor(random()*4)},(_,at)=>{const reserved=pick([204,1019,2594,3000]),seen=pick([null,0.2,0.6,1]);return {id:"g"+at+"0000000000000",operation:pick(["command","cargo","test-file"]),jobs:1,cpu:1,reservedMegabytes:reserved,admittedAtMs:fixture.now-pick([1000,100000,3600000]),observedMegabytes:seen===null?null:Math.floor(reserved*seen),pid:1,startMs:1,bootAtMs:0,...pick([{},{retainReservation:true}]),...at===0&&random()<0.4?{admission:{reason:"lane-loan",rule:"lane-loan",availableMegabytes:9000,spareMegabytes:0,ahead:0}}:{}} as unknown as HostGrantV1;});
  if(ledger.some(grant=>grant.admission!==undefined))loans++;
  const waiters=Array.from({length:1+Math.floor(random()*3)},(_,at)=>({request:{id:"w"+at+"0000000000000",operation:pick(["test-file","cargo","command"]),priority:pick(["batch","interactive"]),minimumJobs:1,preferredJobs:1,fixedMegabytes:pick([204,512,1019,2594]),perJobMegabytes:0,cpuPerJob:1},pid:2+at,startMs:1,arrivedAtMs:fixture.now-pick([0,50000,400000,2000000])-at}) as unknown as HostWaiterV1);
  const evaluation=evaluateHostCapacityV1(policy,host,ledger,waiters,fixture.now);
  let ahead=0;
  for(const row of evaluation.decisions){
   const waiter=waiters.find(each=>each.request.id===row.id)!;
   if(row.verdict==="wait"&&row.reason==="memory"&&ledger.every(grant=>grant.admission===undefined))expect(waiter.request.fixedMegabytes,JSON.stringify({host,ledger,waiters})).toBeGreaterThan(evaluation.headroomMegabytes-ahead);
   if(row.verdict==="wait"&&row.reason==="memory"&&ledger.some(grant=>grant.admission!==undefined))expect(waiter.request.fixedMegabytes,JSON.stringify({host,ledger,waiters})).toBeGreaterThan(evaluation.headroomMegabytes-ahead);
   ahead+=row.reservedMegabytes;
  }
 }
 expect(loans).toBeGreaterThan(200);
});
