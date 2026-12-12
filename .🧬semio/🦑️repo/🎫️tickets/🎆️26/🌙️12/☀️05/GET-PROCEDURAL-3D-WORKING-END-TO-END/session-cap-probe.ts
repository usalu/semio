import {evaluateHostCapacityV1,readHostCapacityPolicyV1} from "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🟦️.ts";
import build from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json" with {type:"json"};
import fixture from "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🧪️tests/native-cases.json" with {type:"json"};
const base=readHostCapacityPolicyV1(build.hostCapacity),now=fixture.now;
const run=(name:string,mut:(p:any)=>any)=>{
 const policy=mut({...base,memory:{...base.memory,sessionCapBasisPoints:4000}});
 for(const prefix of ["a session-limited request is admitted when","an older session-limited"]){
  const s:any=fixture.scenarios.find(r=>r.name.startsWith(prefix))!;
  const host:any={version:1,atMs:now,platform:"darwin",cores:8,totalMegabytes:16384,availableMegabytes:12000,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:1,openFiles:0,openFilesMaximum:1,attachedImages:0,...s.host};
  const ledger:any=(s.grants??[]).map((r:any,at:number)=>({id:"",operation:"command",pid:at+10,bootAtMs:0,jobs:1,cpu:1,reservedMegabytes:1024,observedMegabytes:null,admittedAtMs:now-r.age,...r}));
  const waiters:any=s.requests.map((r:any,at:number)=>({pid:at+30,arrivedAtMs:now-(r.age??2),session:r.session,request:{operation:"command",priority:"batch",minimumJobs:1,preferredJobs:1,fixedMegabytes:0,perJobMegabytes:0,cpuPerJob:1,...r}}));
  const e=evaluateHostCapacityV1(policy,host,ledger,waiters,now);
  console.log(name,"|",prefix.slice(0,20),e.binding,e.headroomMegabytes,e.decisions.map((d:any)=>d.id+":"+d.verdict+":"+d.reason).join(" "));
 }};
run("current",p=>p);
run("lane0",p=>({...p,lightLane:{...p.lightLane,megabytes:0}}));
run("charge0",p=>({...p,memory:{...p.memory,pressureCharge:{...p.memory.pressureCharge,maximumBasisPoints:0}}}));
run("both0",p=>({...p,lightLane:{...p.lightLane,megabytes:0},memory:{...p.memory,pressureCharge:{...p.memory.pressureCharge,maximumBasisPoints:0}}}));
