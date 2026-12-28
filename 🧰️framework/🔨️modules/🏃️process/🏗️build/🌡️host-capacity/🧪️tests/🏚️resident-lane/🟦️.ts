/** 🏚️ Contract: a small grant that has held for longer than `wait.agingMilliseconds` does not keep the idle light lane from the lent class, a young one does; and whatever is admitted, what the machine then uses (what it uses now, what running grants have not grown into yet and the new unit) stays below what the floor and the pressure charge leave, as for a machine without any small grant.
 * @see ../../📏️decision/🟦️.ts (`lendHostLaneToLentV1`) */
import {expect,test} from "bun:test";
import {join} from "node:path";
import shipped from "../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json" with {type:"json"};
import fixture from "./🔣️.json" with {type:"json"};
import {admissionHostV1,evaluateHostCapacityV1,hostChargeViewV1,hostFloorMegabytesV1,readHostCapacityPolicyV1,withUnmanagedHostV1,type HostGrantV1,type HostSampleV1,type HostWaiterV1} from "../../📏️decision/🟦️.ts";

const policy=readHostCapacityPolicyV1(shipped.hostCapacity),NOW=1_800_000_000_000,total=fixture.totalMegabytes;
type Row=(typeof fixture.cases)[number];
const ledgerOf=(rows:Row["grants"]):HostGrantV1[]=>rows.map((row,at)=>({id:row.id,operation:row.operation,priority:row.priority,jobs:1,cpu:1,reservedMegabytes:row.reservedMegabytes,observedMegabytes:row.observedMegabytes,admittedAtMs:NOW-row.ageSeconds*1000,..."retainReservation" in row?{retainReservation:true}:{},pid:100+at,startMs:1,bootAtMs:1}) as unknown as HostGrantV1);
const sample=(available:number,swap:number):HostSampleV1=>({version:1,atMs:NOW,platform:"darwin",cores:10,totalMegabytes:total,availableMegabytes:available,pressure:"normal",load:null,swapUsedMegabytes:swap,swapOutMegabytesPerSecond:0,openFiles:100,openFilesMaximum:100000,attachedImages:null}) as unknown as HostSampleV1;
const decide=(available:number,swap:number,ledger:readonly HostGrantV1[],ask:number)=>{
 const host=withUnmanagedHostV1(sample(available,swap),ledger),waiter:HostWaiterV1={request:{id:"candidate",operation:"remote-execution",priority:"lent",minimumJobs:1,preferredJobs:1,fixedMegabytes:ask,perJobMegabytes:0,cpuPerJob:1},arrivedAtMs:NOW,pid:1,startMs:1};
 const evaluation=evaluateHostCapacityV1(policy,host,ledger,[waiter],NOW);
 return {admits:evaluation.decisions.find(row=>row.id==="candidate")!.verdict==="admit",room:Math.max(0,Math.round(evaluation.headroomMegabytes)),host};
};

test("each case lends what the floor, the charge and the running grants leave",()=>{
 const charged=fixture.cases.map(row=>{const ledger=ledgerOf(row.grants),view=hostChargeViewV1(policy,admissionHostV1(policy,sample(row.availableMegabytes,row.swapUsedMegabytes)),ledger,NOW);return {...row,grants:row.grants.map((grant,at)=>({...grant,charged:Math.round(view.reservationOf(ledger[at]!))}))};});
 const oracle=Bun.spawnSync(["python3","-I",join(import.meta.dir,"🐍️.py")],{stdin:Buffer.from(JSON.stringify({policy:shipped.hostCapacity,totalMegabytes:total,cases:charged}))});
 expect(oracle.stderr.toString()).toBe("");
 const expected=JSON.parse(oracle.stdout.toString()) as {name:string;admits:boolean;room:number}[];
 for(const [at,row] of fixture.cases.entries()){
  const found=decide(row.availableMegabytes,row.swapUsedMegabytes,ledgerOf(row.grants),row.askMegabytes);
  expect({name:row.name,admits:found.admits,room:found.room}).toEqual(expected[at]!);
  expect(found.admits,row.name).toBe(row.admits);
 }
});

test("over a sweep of hosts no admission exceeds what the guard allows",()=>{
 const sweep=fixture.sweep,ledgers=fixture.cases.map(row=>ledgerOf(row.grants));
 let admitted=0;
 for(let available=sweep.availableFrom;available<=sweep.availableTo;available+=sweep.availableStep)for(const swap of sweep.swapUsedMegabytes)for(const ledger of ledgers)for(const ask of sweep.askMegabytes){
  const found=decide(available,swap,ledger,ask);
  if(!found.admits)continue;
  admitted++;
  const view=hostChargeViewV1(policy,admissionHostV1(policy,found.host),ledger,NOW),unrealized=ledger.reduce((sum,grant)=>sum+view.unrealizedOf(grant),0),charge=available-admissionHostV1(policy,found.host).availableMegabytes;
  expect(total-available+unrealized+ask).toBeLessThanOrEqual(total-hostFloorMegabytesV1(policy,found.host)-charge);
  const without=decide(available,swap,ledger.map(grant=>({...grant,priority:"lent" as const})),ask);
  expect(without.admits).toBe(true);
 }
 expect(admitted).toBeGreaterThan(100);
});
