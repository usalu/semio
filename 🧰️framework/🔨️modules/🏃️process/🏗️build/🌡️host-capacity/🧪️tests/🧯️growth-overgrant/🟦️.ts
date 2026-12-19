/** 🧯️ Contract: a graph reservation that asks for more than it holds is never granted more than the held reservation plus the memory measured free above the floor, however much unrealized balance other ramping grants or its own process show; the decision it may act on is never larger than the plain paid decision. The numbers are the measured case of a 16 GiB worker (held 3413 MB, used 3977 MB, 1421 MB free above the 3276 MB floor, 6553 MB requested, minimum 1559 MB) in a language-agnostic fixture.
 * @see ../../📏️decision/🟦️.ts `settleGraphPlanDecisionV1`
 * @see ./🧫️cases.json */
import {expect,test} from "bun:test";
import buildPolicy from "../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json" with {type:"json"};
import {evaluateHostCapacityV1,evaluatePaidGraphHostCapacityV1,readHostCapacityPolicyV1,settleGraphPlanDecisionV1,type HostGrantV1,type HostRequestV1,type HostSampleV1,type HostWaiterV1} from "../../📏️decision/🟦️.ts";
import fixture from "./🧫️cases.json";

type Decision=Parameters<typeof settleGraphPlanDecisionV1>[0];
const policy=readHostCapacityPolicyV1(buildPolicy.hostCapacity),now=1_000_000_000;
const sample=(availableMegabytes:number):HostSampleV1=>({version:1,atMs:now,platform:"darwin",cores:10,totalMegabytes:fixture.totalMegabytes,availableMegabytes,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytes:0,swapOutMegabytesPerSecond:0,load:2,openFiles:100,openFilesMaximum:100000,attachedImages:null,compressedMegabytes:0,unmanagedMegabytes:0} as HostSampleV1);
const grant=(id:string,reservedMegabytes:number,observedMegabytes:number,over:Partial<HostGrantV1>):HostGrantV1=>({id,operation:"graph-plan",jobs:1,cpu:1,reservedMegabytes,admittedAtMs:now-600000,observedMegabytes,priority:"interactive",pid:100,bootAtMs:0,retainReservation:true,label:"graph-plan",...over} as HostGrantV1);
const waiter=(id:string):HostWaiterV1=>({arrivedAtMs:now-1000,pid:500,startMs:1,request:{queuedSinceMs:now-3600000,id,operation:"graph-plan",priority:"interactive",minimumJobs:1,preferredJobs:1,fixedMegabytes:fixture.requestedMegabytes,perJobMegabytes:0,cpuPerJob:1,retainReservation:true,label:"graph-plan",minimumMegabytes:fixture.minimumMegabytes} as HostRequestV1});

for(const [name,ledger] of [
 ["another ramping grant shows unrealized balance beside a second running grant",[grant("other",4000,300,{pid:300,retainReservation:false,operation:"build",rampMilliseconds:600000,admittedAtMs:now-1000}),grant("second",1500,1500,{pid:301})]],
 ["a ramping grant of the plan's own process is booked beside a running one",[grant("old",fixture.heldMegabytes,0,{pid:500,rampMilliseconds:600000,admittedAtMs:now-1000}),grant("second",1500,1500,{pid:301})]],
] as const)test(name,()=>{
 const unrealized=ledger.reduce((sum,row)=>sum+Math.max(0,row.reservedMegabytes-(row.observedMegabytes??0)),0),bound=fixture.heldMegabytes+fixture.freeAboveFloorMegabytes;
 const host=sample(fixture.floorMegabytes+fixture.freeAboveFloorMegabytes+unrealized),queue=[waiter("new")];
 const found=evaluateHostCapacityV1(policy,host,ledger,queue,now).decisions.find(row=>row.id==="new")!;
 const paid=evaluatePaidGraphHostCapacityV1(policy,host,ledger,queue,now).decisions.find(row=>row.id==="new")!;
 const settled=settleGraphPlanDecisionV1(found,paid);
 expect(settled.verdict==="wait"||settled.reservedMegabytes<=bound,JSON.stringify({found,paid,settled,bound})).toBe(true);
 if(settled.verdict==="admit")expect(settled.reservedMegabytes).toBeLessThanOrEqual(Math.min(found.reservedMegabytes,paid.verdict==="admit"?paid.reservedMegabytes:0));
});

for(const row of fixture.settle)test("settling a graph decision against the paid decision: "+row.name,()=>{
 const found={id:"x",jobs:1,reason:"fits",...row.found} as unknown as Decision,paid=row.paid===null?undefined:{id:"x",jobs:1,reason:"fits",...row.paid} as unknown as Decision;
 const settled=settleGraphPlanDecisionV1(found,paid);
 if(row.expect==="paid"){if(paid===undefined)throw Error(`${row.name}: a row that expects the paid decision needs one`);expect(settled).toBe(paid);}else expect(settled).toBe(found);
});

test("a decision that is not an admission, or has no paid counterpart, is kept",()=>{
 const wait:Decision={id:"x",verdict:"wait",jobs:0,reservedMegabytes:0,reason:"memory"},admit:Decision={id:"x",verdict:"admit",jobs:1,reservedMegabytes:5000,reason:"fits"};
 expect(settleGraphPlanDecisionV1(wait,admit)).toBe(wait);
 expect(settleGraphPlanDecisionV1(admit,undefined)).toBe(admit);
 expect(settleGraphPlanDecisionV1(admit,wait)).toBe(wait);
 expect(settleGraphPlanDecisionV1(admit,{...admit,reservedMegabytes:4000})).toMatchObject({reservedMegabytes:4000});
 expect(settleGraphPlanDecisionV1(admit,{...admit,reservedMegabytes:6000})).toBe(admit);
});
