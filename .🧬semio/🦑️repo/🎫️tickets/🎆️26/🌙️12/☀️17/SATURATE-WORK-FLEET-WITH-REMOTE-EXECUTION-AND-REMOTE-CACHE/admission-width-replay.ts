/** 🔁️ Replays the recorded state of every worker (host sample, published grants, waiting requests) through the real lease decision of the tree named by the first argument and counts the test files it lends one after the other. The first waiting request is the one the refusal text named; the ones behind it are not published, so each is taken at the size of the first, but at most 1024 MB (an assumption, also reported without any). */
import {readFileSync,existsSync} from "node:fs";
const tree=process.argv[2]!,here=import.meta.dir,B=`${here}/${tree}/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/`;
const {admitRemoteExecutionActionV1}=await import(B+"🌐️remote-execution/🌡️load/🟦️.ts"),{BUILD_HOST_CAPACITY_POLICY_V1:policy}=await import(B+"🌡️host-capacity/🎛️control/🟦️.ts"),{remoteExecutionNeedMegabytesV1}=await import(B+"🌐️remote-execution/🌡️load/🧮️need/🟦️.ts");
const now=Date.now(),load=JSON.parse(readFileSync(here+"/evidence/before/load.json","utf8")).table,declared=Number(process.argv[3]??0)||undefined,need=remoteExecutionNeedMegabytesV1("test-file",declared),probe=tree==="base"?remoteExecutionNeedMegabytesV1("test-file"):Math.min(need,512);
const out:Record<string,unknown>={need};
for(const machine of load.machines){
 const name=machine.origin.slice(3),folder=`${here}/evidence/before/${name}`;
 if(!existsSync(folder+"/grants.json")||!existsSync(folder+"/host.json"))continue;
 const sample=JSON.parse(readFileSync(folder+"/host.json","utf8")),grants=JSON.parse(readFileSync(folder+"/grants.json","utf8"));
 const host={version:1,atMs:now,platform:"darwin",cores:sample.cpu.cores,totalMegabytes:sample.memory.totalMegabytes,availableMegabytes:machine.availableMegabytes??sample.memory.availableMegabytes,pressure:machine.pressure,swapUsedMegabytes:sample.memory.swapUsedMegabytes,swapOutMegabytesPerSecond:0,compressedMegabytes:sample.memory.compressedMegabytes,load:machine.load,openFiles:1000,openFilesMaximum:200000,attachedImages:null};
 const rows=grants.top.map((row:any,index:number)=>({id:"grant-"+index,operation:row.operation,label:row.label??undefined,priority:row.priority,jobs:row.jobs??1,cpu:1,reservedMegabytes:row.reservedMegabytes??row.bookedMegabytes,observedMegabytes:row.observedMegabytes??(process.env.OBSERVED&&(row.ageSeconds??0)>60?Number(process.env.OBSERVED):null),admittedAtMs:now-(row.ageMilliseconds??(row.ageSeconds??600)*1000),pid:100+index,startMs:1,bootAtMs:0,...row.retained?{retainReservation:true}:{}}));
 const text=machine.worker.why?.en??"",first=/the first, ([\w-]+), needs (\d+) MB/u.exec(text),head=first===null?1024:Number(first[2]);
 const lends=(queue:number)=>{
  const waiters=Array.from({length:queue},(_,index)=>({request:{id:"wait-"+index,operation:first?.[1]??"command",priority:"interactive",minimumJobs:1,preferredJobs:1,fixedMegabytes:index===0?head:Math.min(head,1024),perJobMegabytes:0,cpuPerJob:1},arrivedAtMs:now-20000+index,pid:9000+index,startMs:1}));
  const lent:any[]=[];let why="";
  for(;lent.length<machine.worker.concurrency;){
   const view={host:{...host,load:(host.load??0)+lent.length},grants:[...rows,...lent],waiters} as never,ask=(megabytes:number)=>{const answer=admitRemoteExecutionActionV1({view,running:0,concurrency:1,nowMs:now,policy,megabytes,held:[]});if(!answer.admit)why=answer.reason;return answer.admit;};
   if(!ask(probe)||!ask(need))break;
   lent.push({id:"lent-"+lent.length,operation:"remote-execution",priority:"lent",jobs:1,cpu:1,reservedMegabytes:need,observedMegabytes:null,admittedAtMs:now,pid:process.pid,startMs:1,bootAtMs:0,retainReservation:true});
  }
  return [lent.length,why];
 };
 out[name]={queued:machine.queued,lends:lends(machine.queued),withoutWaiters:lends(0)};
}
const names=Object.keys(out).filter(name=>name!=="need") as string[],of=(name:string)=>out[name] as {queued:number;lends:[number,string];withoutWaiters:[number,string]};
console.log(tree,"need",need,"observed",process.env.OBSERVED??"-","| total",names.reduce((sum,name)=>sum+of(name).lends[0],0),"without waiters",names.reduce((sum,name)=>sum+of(name).withoutWaiters[0],0),"|",names.map(name=>`${name}:${of(name).lends.join(" ")}/${of(name).withoutWaiters[0]}`).join("  "));
