/** 🪆️ Contract: a request nested in a retained grant draws the unused part of that grant's reservation (never below what its tree holds, never more than the request needs); with it a nested cargo that waited behind a head for the memory its own enclosing `capacity run` grant holds idle is admitted. The arithmetic equals an independent Python oracle.
 * @see ./🐍️.py */
import {expect,test} from "bun:test";
import {fileURLToPath} from "node:url";
import {requireTestToolV1} from "../../../../📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {evaluateHostCapacityV1,hostNestedViewV1,readHostCapacityPolicyV1,type HostGrantV1,type HostSampleV1,type HostWaiterV1} from "../../🟦️.ts";
import build from "../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json" with {type:"json"};

const request=(id:string,megabytes:number)=>({id,operation:"command",priority:"batch" as const,minimumJobs:1,preferredJobs:1,fixedMegabytes:megabytes,perJobMegabytes:0,cpuPerJob:1});
const policy=readHostCapacityPolicyV1(build.hostCapacity),origin=1000000;
const grant=(id:string,reserved:number,observed:number,extra:object={}):HostGrantV1=>({id,operation:"command",jobs:1,cpu:1,reservedMegabytes:reserved,observedMegabytes:observed,admittedAtMs:origin-10000,pid:1,bootAtMs:0,retainReservation:true,session:"s",...extra}) as never;
const cases=[
 {grants:[{id:"a",reserved:6144,observed:155,retain:true},{id:"b",reserved:6144,observed:155,retain:true}],ancestors:["a"],need:2374},
 {grants:[{id:"a",reserved:6144,observed:155,retain:true},{id:"b",reserved:1000,observed:900,retain:true}],ancestors:["a","b"],need:9000},
 {grants:[{id:"a",reserved:6144,observed:155,retain:false},{id:"b",reserved:500,observed:null,retain:true},{id:"c",reserved:700,observed:100,retain:true,lent:true}],ancestors:["a","b","c"],need:4000},
 {grants:[{id:"a",reserved:100,observed:3000,retain:true}],ancestors:["a"],need:500},
];
const python=requireTestToolV1("python"),oracle=fileURLToPath(new URL("./🐍️.py",import.meta.url));
test("the credit equals the independent oracle",()=>{
 const done=Bun.spawnSync([python,"-I",oracle],{stdin:new TextEncoder().encode(JSON.stringify(cases))});
 expect(done.exitCode,new TextDecoder().decode(done.stderr)).toBe(0);
 const expected=JSON.parse(new TextDecoder().decode(done.stdout)) as number[][];
 cases.forEach((row,at)=>{
  const ledger=row.grants.map(each=>grant(each.id,each.reserved,each.observed as number,{...each.retain?{}:{retainReservation:false},...each.lent?{lentSinceMs:origin-5000}:{},...each.observed===null?{observedMegabytes:null}:{}}));
  const got=hostNestedViewV1(ledger,ledger.filter(each=>row.ancestors.includes(each.id)),request("n",row.need)).ledger.map(each=>each.reservedMegabytes);
  expect(got).toEqual(expected[at]!);
 });
});

test("a nested cargo behind a head of the line is admitted from the memory its enclosing grant holds idle, and waits without the credit",()=>{
 const ledger=[grant("a",6144,155),grant("b",6144,155,{admittedAtMs:origin-3600000})],host:HostSampleV1={version:1,atMs:origin,platform:"darwin",cores:10,totalMegabytes:16384,availableMegabytes:7015,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:1,openFiles:100,openFilesMaximum:245760,attachedImages:0} as never;
 const waiters:HostWaiterV1[]=[{request:request("head",6144),arrivedAtMs:origin-300000,pid:2,session:"s"},{request:request("nested",2374),arrivedAtMs:origin-200000,pid:3,session:"s"}] as never;
 const without=evaluateHostCapacityV1(policy,host,ledger,waiters,origin).decisions.find(row=>row.id==="nested")!;
 expect(without.verdict+":"+without.reason).toBe("wait:memory");
 const view=hostNestedViewV1(ledger,[ledger[0]!],waiters[1]!.request),again=waiters.map(row=>row.request.id==="nested"?{...row,request:view.request}:row),withCredit=evaluateHostCapacityV1(policy,host,view.ledger,again,origin).decisions.find(row=>row.id==="nested")!;
 expect(view.credit).toBe(2374);
 expect(withCredit.verdict+":"+withCredit.reason+":"+withCredit.reservedMegabytes).toBe("admit:fits:0");
});
