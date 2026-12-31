/** 🏋️ The free memory at which a large request starts beside old resident services, with the decision text of live, of the stage `residents-leave-the-light-lane-stage`, or of that stage with line 593 changed. Reads only. usage: light-lane-large-requests.ts <live|stage|stage+593> */
import{readFileSync}from"node:fs";import{homedir}from"node:os";
const R="/Users/ueli/Documents/semio/",H="🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🟦️.ts",which=process.argv[2];
let t=readFileSync((which==="live"?R:homedir()+"/.local/share/semio/residents-leave-the-light-lane-stage/tree/")+H,"utf8");
if(which==="stage+593"){const a="others.some(grant=>hostLaneGrantV1(spec,grant)))return evaluation;";if(t.split(a).length!==2)throw 1;t=t.replace(a,"others.some(grant=>hostLaneGrantV1(spec,grant)&&!hostResidentGrantV1(policy,grant,nowMs)))return evaluation;");}
Bun.plugin({name:"x",setup(b){b.onLoad({filter:/📏️decision\/🟦️\.ts$/u},()=>({contents:t,loader:"ts"}));}});
const d=await import(R+H) as any,P=JSON.parse(readFileSync(R+"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json","utf8")).hostCapacity,policy=d.readHostCapacityPolicyV1(P),NOW=1_800_000_000_000;
const old=[0,1,2,3].map(i=>({id:"s"+i,operation:"interactive-service",priority:"interactive",jobs:1,cpu:1,reservedMegabytes:340,observedMegabytes:340,admittedAtMs:NOW-3600000,pid:10+i,startMs:1,bootAtMs:1}));
const out:string[]=[];
for(const need of [2000,3000,4000]){const w=[{request:{id:"heavy",operation:"cargo",priority:"batch",minimumJobs:1,preferredJobs:1,fixedMegabytes:need,perJobMegabytes:0,minimumMegabytes:need,cpuPerJob:1},arrivedAtMs:NOW-1200000,pid:99,startMs:1}];
 let least=0;for(let a=3000;a<=14000;a+=50){const host={version:1,atMs:NOW,platform:"darwin",cores:10,totalMegabytes:16384,availableMegabytes:a,pressure:"normal",load:null,swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,openFiles:100,openFilesMaximum:100000,attachedImages:null};if(d.evaluateHostCapacityV1(policy,host,old,w,NOW).decisions[0].verdict==="admit"){least=a;break;}}out.push(need+" MB needs "+least+" MB available");}
console.log(which!.padEnd(10),out.join(" | "));
