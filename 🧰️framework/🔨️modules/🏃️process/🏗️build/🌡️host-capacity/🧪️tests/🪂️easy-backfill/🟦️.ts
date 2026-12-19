/** 🪂️ Contract: conservative (EASY) backfilling. A later request runs ahead of a head of the line that cannot fit only when it cannot delay the head's earliest feasible start (its shadow, the first estimated end of running grants after which the head fits): when it is expected to end before the shadow and the head has not aged, or when it fits beside the head at the shadow. A head of priority `top`, a head without a shadow (no estimate, past due estimates, releases that never make it fit) and a policy without `wait.backfillMarginBasisPoints` keep the strict reservation. The decisions, the shadow and the verdict equal an independent Python oracle on language-agnostic JSON vectors, the head is admitted at its shadow whatever ran ahead, and the native evaluator is held to the same decisions when `SEMIO_NATIVE_CAPACITY_EVALUATOR` is set.
 * @see ./🐍️.py
 * @see ./🧫️fixtures/🔣️.json
 * @see ../../📏️decision/🟦️.ts (`hostBackfillShadowV1`, `hostBackfillVerdictV1`) */
import {expect,test} from "bun:test";
import {fileURLToPath} from "node:url";
import {testPythonV1} from "../../../../📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {evaluateHostCapacityV1,hostBackfillGrantEndMillisecondsV1,hostBackfillShadowV1,hostBackfillVerdictV1,readHostCapacityPolicyV1,withUnmanagedHostV1,type HostGrantV1,type HostSampleV1,type HostWaiterV1} from "../../🟦️.ts";
import {pinnedBuildPolicyV1 as buildPolicy,pinnedPolicyFileV1} from "../📌️policy/🟦️.ts";
import fixture from "./🧫️fixtures/🔣️.json";

type Item={megabytes?:number;fixedMegabytes?:number;perJobMegabytes?:number;preferredJobs?:number;expectedSeconds?:number};
type Case={name:string;availableMegabytes?:number;headWaitedSeconds:number;headMegabytes?:number;headPriority?:string;grants?:{megabytes:number;expectedSeconds?:number}[];stream:Item[]};
type Ahead={index:number;jobs:number;megabytes:number};
type Answer={queue:{ahead:Ahead[];head:boolean}[];shadows:({atSeconds:number;extraMegabytes:number}|null)[];verdicts:({by:"time"|"room";cap:number|null}|null)[]};
const python=testPythonV1()??Bun.which("python3")??"python3",oracle=fileURLToPath(new URL("./🐍️.py",import.meta.url));
const expected=(()=>{const done=Bun.spawnSync([python,"-I",oracle],{env:{...process.env,POLICY:pinnedPolicyFileV1()}});if(done.exitCode!==0)throw Error(new TextDecoder().decode(done.stderr));return JSON.parse(new TextDecoder().decode(done.stdout)) as Answer;})();
const policy=readHostCapacityPolicyV1((buildPolicy as unknown as {hostCapacity:unknown}).hostCapacity),now=1000000000,cases=fixture.cases as Case[];
const without={...policy,wait:{...policy.wait,backfillMarginBasisPoints:undefined}} as typeof policy;

const grantOf=(row:{megabytes:number;expectedSeconds?:number},at:number):HostGrantV1=>({id:`grant${at}xxxxxxxx`,operation:"command",jobs:1,cpu:1,reservedMegabytes:row.megabytes,admittedAtMs:now-fixture.ageSeconds*1000,observedMegabytes:row.megabytes,priority:"batch",pid:1,startMs:1,bootAtMs:0,...row.expectedSeconds===undefined?{}:{expectedMilliseconds:row.expectedSeconds*1000}});
const hostOf=(ledger:readonly HostGrantV1[],availableMegabytes:number,atMs=now):HostSampleV1=>withUnmanagedHostV1({version:1,atMs,platform:"darwin",cores:10,totalMegabytes:fixture.totalMegabytes,availableMegabytes,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:0,openFiles:1000,openFilesMaximum:245760,attachedImages:null},ledger);
const headOf=(row:Case,at=now):HostWaiterV1=>({request:{operation:"command",minimumJobs:1,cpuPerJob:1,id:"head",priority:(row.headPriority??fixture.headPriority) as "batch",preferredJobs:1,fixedMegabytes:row.headMegabytes??fixture.headMegabytes,perJobMegabytes:0},arrivedAtMs:at-row.headWaitedSeconds*1000,pid:1,startMs:1});
const scene=(row:Case)=>{
 const ledger=(row.grants??fixture.grants).map(grantOf),arrived=now-row.headWaitedSeconds*1000;
 const queue:HostWaiterV1[]=[headOf(row),...row.stream.map((item,at)=>({request:{operation:"command",minimumJobs:1,cpuPerJob:1,id:`later${at}xxxxxx`,priority:"batch" as const,preferredJobs:item.preferredJobs??1,fixedMegabytes:item.fixedMegabytes??item.megabytes??0,perJobMegabytes:item.perJobMegabytes??0,...item.expectedSeconds===undefined?{}:{expectedMilliseconds:item.expectedSeconds*1000}},arrivedAtMs:arrived+at+1,pid:1,startMs:1}))];
 return {ledger,queue,host:hostOf(ledger,row.availableMegabytes??fixture.availableMegabytes)};
};
const play=(row:Case,used=policy)=>{
 const {ledger,queue,host}=scene(row),decisions=evaluateHostCapacityV1(used,host,ledger,queue,now).decisions.filter(decision=>decision.verdict==="admit");
 return {ahead:row.stream.flatMap((_,at)=>{const found=decisions.find(decision=>decision.id===`later${at}xxxxxx`);return found===undefined?[]:[{index:at,jobs:found.jobs,megabytes:found.reservedMegabytes}];}),head:decisions.some(decision=>decision.id==="head")};
};

test("the requests that run ahead of the head, their jobs and the head itself equal the independent Python oracle",()=>{
 cases.forEach((row,index)=>expect(play(row),row.name).toEqual(expected.queue[index]!));
 expect(expected.queue.some(row=>row.ahead.length>0)&&expected.queue.some(row=>row.ahead.length===0)).toBe(true);
});

test("the shadow of a head and the verdict on a later request equal the oracle",()=>{
 fixture.shadows.forEach((row,index)=>{
  const found=hostBackfillShadowV1(0,row.roomMegabytes,row.headMegabytes,row.releases.map(item=>({endsAtMs:item.endsInSeconds*1000,megabytes:item.megabytes})));
  expect(found===undefined?null:{atSeconds:found.atMs/1000,extraMegabytes:found.extraMegabytes},row.name).toEqual(expected.shadows[index]!);
 });
 fixture.verdicts.forEach((row,index)=>{
  const found=hostBackfillVerdictV1(policy,{atMs:row.shadowSeconds*1000,extraMegabytes:row.extraMegabytes},{nowMs:0,needMegabytes:row.needMegabytes,...("expectedSeconds" in row)?{expectedMilliseconds:(row as {expectedSeconds:number}).expectedSeconds*1000}:{},headWaitedMilliseconds:row.headWaitedSeconds*1000});
  expect(found===undefined?null:{by:found.by,cap:found.cap===Infinity?null:found.cap},row.name).toEqual(expected.verdicts[index]!);
 });
});

test("without the margin of the policy nothing runs ahead of the head during its strict reservation: the decision is the old one",()=>{
 cases.forEach((row,index)=>{if(!expected.queue[index]!.head)expect(play(row,without).ahead,row.name).toEqual([]);});
 expect(play({...cases[0]!,grants:fixture.grants.map(({megabytes})=>({megabytes}))}).ahead,"no grant carries an estimate").toEqual([]);
});

test("a backfilled request never delays the head: at the shadow, with every grant that is expected to have ended gone, the head is admitted",()=>{
 let checked=0;
 for(const [index,row] of cases.entries()){
  const run=expected.queue[index]!;
  if(run.ahead.length===0||run.head||row.headPriority==="top")continue;
  const base=(row.grants??fixture.grants).map(grantOf),stretched=(seconds:number)=>Math.ceil(seconds*1000*1.5);
  const first=scene(row),room=evaluateHostCapacityV1(policy,first.host,first.ledger,[],now).headroomMegabytes,need=row.headMegabytes??fixture.headMegabytes;
  let freed=room;
  const shadow=base.flatMap(grant=>{const end=hostBackfillGrantEndMillisecondsV1(policy,grant);return end===undefined||end<=now?[]:[{end,megabytes:grant.observedMegabytes!}];}).sort((left,right)=>left.end-right.end).find(row=>(freed+=row.megabytes)>=need)!.end;
  const ran=run.ahead.map(item=>({item,row:row.stream[item.index]!})),running=[...base.filter(grant=>(hostBackfillGrantEndMillisecondsV1(policy,grant)??Infinity)>shadow),
   ...ran.filter(({row:found})=>found.expectedSeconds===undefined||now+stretched(found.expectedSeconds)>shadow).map(({item},at)=>({...grantOf({megabytes:item.megabytes},100+at),admittedAtMs:now,jobs:item.jobs}))];
  const later=shadow,held=running.reduce((sum,grant)=>sum+grant.observedMegabytes!,0),foreign=fixture.totalMegabytes-(row.availableMegabytes??fixture.availableMegabytes)-base.reduce((sum,grant)=>sum+grant.observedMegabytes!,0);
  const head=headOf(row,later),decisions=evaluateHostCapacityV1(policy,hostOf(running,fixture.totalMegabytes-foreign-held,later),running,[head],later).decisions;
  expect(decisions[0]!.verdict,row.name).toBe("admit");
  checked++;
 }
 expect(checked).toBeGreaterThan(5);
});

/** 🤫️ A quiet request (the door of a run) runs ahead of a head that cannot fit under the same rule as any other request: it is admitted when it fits beside the head's shadow and refused when it would delay the head's projected start. */
test("a quiet request runs ahead of the head exactly when the same loud request does, and is refused when it would delay the head",()=>{
 let admitted=0,refused=0;
 for(const row of cases){
  const loud=scene(row),quiet=scene(row),quietQueue=quiet.queue.map((waiter,at)=>at===0?waiter:{...waiter,request:{...waiter.request,quiet:true}});
  const answer=(queue:HostWaiterV1[],used:typeof loud)=>evaluateHostCapacityV1(policy,used.host,used.ledger,queue,now).decisions.filter(decision=>decision.verdict==="admit"&&decision.id!=="head").map(decision=>decision.id).sort();
  const loudAhead=answer(loud.queue,loud),quietAhead=answer(quietQueue,quiet);
  expect(quietAhead,row.name).toEqual(loudAhead);
  admitted+=quietAhead.length;refused+=row.stream.length-quietAhead.length;
 }
 expect(admitted).toBeGreaterThan(0);
 expect(refused).toBeGreaterThan(0);
});

const native=process.env.SEMIO_NATIVE_CAPACITY_EVALUATOR;
test.skipIf(!native)("the native evaluator decides every vector like the TypeScript one",()=>{
 const rows=cases.map(row=>{const {ledger,queue,host}=scene(row);return {name:row.name,policy,host,ledger,waiters:queue,now};});
 const done=Bun.spawnSync([native!],{stdin:Buffer.from(JSON.stringify(rows)),stdout:"pipe",stderr:"pipe"});
 expect(done.exitCode,done.stderr.toString()).toBe(0);
 const answers=JSON.parse(done.stdout.toString()) as {decisions:{id:string;verdict:string;jobs:number;reservedMegabytes:number}[]}[];
 cases.forEach((row,index)=>{
  const admitted=answers[index]!.decisions.filter(decision=>decision.verdict==="admit");
  expect(row.stream.flatMap((_,at)=>{const found=admitted.find(decision=>decision.id===`later${at}xxxxxx`);return found===undefined?[]:[{index:at,jobs:found.jobs,megabytes:found.reservedMegabytes}];}),row.name).toEqual(expected.queue[index]!.ahead);
 });
});
