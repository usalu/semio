import {readFileSync} from "node:fs";
const R="/Users/ueli/Documents/semio/🧰️framework/",D=R+"🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🟦️.ts";
const m:any=await import(D);
const policy=JSON.parse(readFileSync(R+"🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json","utf8")).hostCapacity;
const S="/Users/Shared/semio-store/v1/origins/",now=Date.now();
for(const mac of ["g1-m11","g1-m15","g1-m16","g1-m18","g1-m07"]){
 const g=JSON.parse(readFileSync(S+mac+"/grants.json","utf8")),w=JSON.parse(readFileSync(S+mac+"/waiters.json","utf8")),h=JSON.parse(readFileSync(S+mac+"/host.json","utf8"));
 const host:any={totalMegabytes:h.memory.totalMegabytes,availableMegabytes:h.memory.availableMegabytes,pressure:h.memory.pressure,swapUsedMegabytes:h.memory.swapUsedMegabytes,swapTotalMegabytes:0,cores:h.cpu?.cores??10,load:h.cpu?.load?.[0]??0,atMs:now};
 const ledger=(g.top??[]).map((x:any,i:number)=>({id:"g"+i,pid:i,operation:x.operation,priority:x.priority,reservedMegabytes:x.reservedMegabytes,observedMegabytes:x.observedMegabytes??0,jobs:1,cpu:1,admittedAtMs:now-x.ageSeconds*1000}));
 const waiters=(w.longest??[]).filter((x:any)=>x.priority!=="lent").map((x:any,i:number)=>({pid:1000+i,arrivedAtMs:now-x.waitingSeconds*1000,request:{id:"w"+i,operation:x.operation,priority:x.priority,minimumJobs:1,preferredJobs:1,fixedMegabytes:x.wantedMegabytes,perJobMegabytes:0,minimumMegabytes:x.leastMegabytes,cpuPerJob:1}}));
 const run=(l:any)=>{try{return m.hostLightLaneV1(policy,host,l,waiters).decisions.length;}catch(e:any){return "error "+e.message.slice(0,120);}};
 const resident=(x:any)=>x.operation==="interactive-service"||now-x.admittedAtMs>=(policy.wait.agingMilliseconds??Infinity);
 const cured=ledger.map((x:any)=>resident(x)?{...x,reservedMegabytes:Math.max(x.reservedMegabytes,1025)}:x);
 const small=waiters.filter((x:any)=>m.hostLightSmallV1(policy.lightLane,ledger,x)).length,used=ledger.filter((x:any)=>m.hostLaneGrantV1(policy.lightLane,x)).reduce((s:number,x:any)=>s+x.reservedMegabytes,0);
 let floor:any="?";try{floor=m.hostFloorMegabytesV1?.(policy,host);}catch{}
 console.log(mac,"grants shown",ledger.length,"of",g.count,"| lane",m.hostLightLaneMegabytesV1(policy.lightLane,host),"MB, used by grants up to 1024:",used,"| small waiting",small,"| admitted by the lane today",run(ledger),"| without the residents",run(cured),"| pressure",host.pressure,"floor",floor);
}
console.log("aging",policy.wait.agingMilliseconds);
