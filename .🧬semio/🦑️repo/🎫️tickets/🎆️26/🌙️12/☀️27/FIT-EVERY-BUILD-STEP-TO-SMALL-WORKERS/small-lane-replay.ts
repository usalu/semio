/** 🛤️ Replays the ledger published by g1-m16 on 30 December, 18:20 (eight resident services, two builds) through a decision module: who of the waiting small and large calls is admitted? `bun small-lane-replay.ts <checkout> [key=value of lightLane]...` */
const root=process.argv[2]!,H=root+"/🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🟦️.ts",P=root+"/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json";
const {evaluateHostCapacityV1}=await import(H),policy=structuredClone((await Bun.file(P).json()).hostCapacity);
for(const pair of process.argv.slice(3)){const [key,value]=pair.split("=");policy.lightLane[key!]=Number(value);}
const now=1e10,grant=(id:string,operation:string,reservedMegabytes:number,observedMegabytes:number,age:number,priority="interactive")=>({id,operation,jobs:1,cpu:1,reservedMegabytes,observedMegabytes,admittedAtMs:now-age*1000,priority,pid:Number(id.slice(1)),startMs:1,bootAtMs:1});
const services=[381,379,370,370,368,368,368,367].map((mb,index)=>grant("g"+(10+index),"interactive-service",mb,mb-128,3000)),build=grant("g30","run",2481,1900,4000,"batch");
const waiter=(id:string,operation:string,fixed:number,least:number,waited:number,pid:number)=>({request:{id,operation,priority:"batch",minimumJobs:1,preferredJobs:1,fixedMegabytes:fixed,perJobMegabytes:0,cpuPerJob:1,...least<fixed?{minimumMegabytes:least}:{}},pid,startMs:1,arrivedAtMs:now-waited*1000,weight:1});
const waiters=[waiter("large","cargo",3832,1788,100,50),waiter("query512","tool-query",512,512,60,51),waiter("query256","tool-query",512,256,50,52),waiter("format128","tool-format",128,128,40,53),waiter("test","test-file",768,512,30,54),waiter("command","command",2048,1024,20,55)];
for(const [name,available,pressure,ledger] of [["services and a build",3600,"normal",[...services,build]],["the same without services",3600,"normal",[build]],["the same at pressure warn",2600,"warn",[...services,build]],["the same at critical",1200,"critical",[...services,build]]] as const){
 const host={version:1,atMs:now,platform:"darwin",cores:10,totalMegabytes:16384,availableMegabytes:available,pressure,swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:3,openFiles:1000,openFilesMaximum:245760,attachedImages:0};
 const out=evaluateHostCapacityV1(policy,host,ledger,waiters,now);
 console.log(name+" | headroom "+out.headroomMegabytes+" | "+out.decisions.map((row:{id:string;verdict:string;reason:string;reservedMegabytes:number})=>row.id+": "+(row.verdict==="admit"?"ADMIT "+row.reservedMegabytes:"wait")+" ("+row.reason+")").join(", "));
}
