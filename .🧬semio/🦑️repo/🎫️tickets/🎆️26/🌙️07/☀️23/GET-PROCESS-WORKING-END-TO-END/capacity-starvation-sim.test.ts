import {evaluateHostCapacityV1,readHostCapacityPolicyV1,type HostGrantV1,type HostSampleV1,type HostWaiterV1} from "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🟦️.ts";
import shipped from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json";
const policy=readHostCapacityPolicyV1(shipped.hostCapacity as never),origin=1000000;
const req=(id:string,mb:number,priority:"batch"|"interactive")=>({id,operation:"command",priority,minimumJobs:1,preferredJobs:1,fixedMegabytes:mb,perJobMegabytes:0,cpuPerJob:1});
const grant=(id:string,mb:number,at:number):HostGrantV1=>({id,operation:"command",jobs:1,cpu:1,reservedMegabytes:mb,admittedAtMs:at,observedMegabytes:mb,pid:1,bootAtMs:0}) as never;
function run(o:{headPri:"batch"|"interactive";smallPri:"batch"|"interactive";pressure:"normal"|"warn";foreign:number;head:number;small:number;every:number;runS:number}){
 let ledger:HostGrantV1[]=[grant("a",2600,origin-100000),grant("b",2600,origin-50000)];const ends=new Map([["a",100],["b",150]]);
 let queue:HostWaiterV1[]=[{request:req("head",o.head,o.headPri),arrivedAtMs:origin,pid:1}];let n=0,small=0,at:number|null=null;
 for(let s=0;s<3600&&at===null;s+=5){const now=origin+s*1000;ledger=ledger.filter(r=>!(ends.has(r.id)&&ends.get(r.id)!<=s));
  if(s%o.every===0)queue.push({request:req("s"+n++,o.small,o.smallPri),arrivedAtMs:now,pid:1});
  const used=ledger.reduce((a,r)=>a+r.reservedMegabytes,0);
  const host={version:1,atMs:now,platform:"darwin",cores:16,totalMegabytes:16384,availableMegabytes:16384-o.foreign-used,pressure:o.pressure,swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:0,openFiles:1000,openFilesMaximum:245760,attachedImages:0} as HostSampleV1;
  const ev=evaluateHostCapacityV1(policy,host,ledger,queue,now);if(s>=600&&s<=640)console.log("DBG",s,used,JSON.stringify(ev.decisions.map(d=>[d.id,d.verdict,d.reason])),ledger.length);
  for(const d of ev.decisions.filter(d=>d.verdict==="admit")){if(d.id==="head"){at=s;continue;}small++;ledger.push(grant(d.id,d.reservedMegabytes,now));ends.set(d.id,s+o.runS);}
  queue=queue.filter(w=>!ev.decisions.some(d=>d.id===w.request.id&&d.verdict==="admit"));}
 return {headAt:at,smallAdmitted:small};}
import {test} from "bun:test";test("sim",()=>{for(const [head,foreign,every,runS] of [[3072,2500,10,300],[3072,4000,20,300],[7000,2500,10,300],[7000,2500,3,900],[3072,2500,30,600]] as const)for(const headPri of ["batch","interactive"] as const)for(const pressure of ["normal","warn"] as const)
 console.log(head,foreign,every,runS,headPri,"small=interactive",pressure,JSON.stringify(run({headPri,smallPri:"interactive",pressure,foreign,head,small:2600,every,runS})));});
