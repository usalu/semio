/** 🧪️ Reproducible replay of the incident behind `capacity-backfill-and-slice-pool.md`: two 4096 MB grants run on a 16 GB host with 2626 MB of room, two 4096 MB requests (edit-health, typecheck) queue behind them and a stream of 512 MB `run` requests arrives every ten seconds. The real `evaluateHostCapacityV1` decides every second; the policy is the build policy once without (before) and once with (after) `wait.backfillMarginBasisPoints`. Run: `repo tools exec --light bun -- run ./capacity-backfill-simulation.ts` from this folder (prints one JSON document).
 * @see ../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🪂️easy-backfill/🟦️.ts */
import {evaluateHostCapacityV1,readHostCapacityPolicyV1,withUnmanagedHostV1,type HostGrantV1,type HostWaiterV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🟦️.ts";
import buildPolicy from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json" with {type:"json"};

const base=readHostCapacityPolicyV1((buildPolicy as unknown as {hostCapacity:unknown}).hostCapacity),origin=1_000_000_000;
const plan={totalMegabytes:16384,foreignMegabytes:3518,headMegabytes:4096,smallMegabytes:512,smallSeconds:6,heads:[{id:"edit-health",endsOfRunning:90,runSeconds:120},{id:"typecheck",endsOfRunning:180,runSeconds:120}],smalls:17,smallEverySeconds:10,horizonSeconds:600};
type Row={id:string;megabytes:number;seconds:number;arrived:number;expected:boolean;startedAt?:number;endsAt?:number};

const play=(enabled:boolean,estimateError:number)=>{
 const policy=enabled?base:{...base,wait:{...base.wait,backfillMarginBasisPoints:undefined}} as typeof base;
 const rows:Row[]=[...plan.heads.map(head=>({id:head.id,megabytes:plan.headMegabytes,seconds:head.runSeconds,arrived:0,expected:true})),...Array.from({length:plan.smalls},(_,at)=>({id:`run-${at}`,megabytes:plan.smallMegabytes,seconds:plan.smallSeconds,arrived:10+at*plan.smallEverySeconds,expected:true}))];
 const running=new Map<string,{row:Row;grant:HostGrantV1}>();
 const seed=(id:string,megabytes:number,endsAt:number)=>{running.set(id,{row:{id,megabytes,seconds:endsAt,arrived:-3600,expected:true,startedAt:-600,endsAt},grant:{id,operation:"run",jobs:1,cpu:1,reservedMegabytes:megabytes,admittedAtMs:origin-600_000,observedMegabytes:megabytes,pid:1,startMs:1,bootAtMs:0,expectedMilliseconds:Math.round((endsAt*1000+600_000)/1.5*estimateError)}});};
 seed("running-a",4096,plan.heads[0]!.endsOfRunning);seed("running-b",4096,plan.heads[1]!.endsOfRunning);
 for(let second=0;second<plan.horizonSeconds;second++){
  const now=origin+second*1000;
  for(const [id,{row}] of [...running])if(row.endsAt!==undefined&&row.endsAt<=second)running.delete(id);
  const ledger=[...running.values()].map(entry=>entry.grant),held=ledger.reduce((sum,grant)=>sum+grant.observedMegabytes!,0);
  const host=withUnmanagedHostV1({version:1,atMs:now,platform:"darwin",cores:10,totalMegabytes:plan.totalMegabytes,availableMegabytes:plan.totalMegabytes-plan.foreignMegabytes-held,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:0,openFiles:1000,openFilesMaximum:245760,attachedImages:0},ledger);
  const queue:HostWaiterV1[]=rows.filter(row=>row.startedAt===undefined&&row.arrived<=second).map(row=>({request:{operation:"run",minimumJobs:1,preferredJobs:1,cpuPerJob:1,id:row.id,priority:"batch",fixedMegabytes:row.megabytes,perJobMegabytes:0,expectedMilliseconds:Math.round(row.seconds*1000*estimateError)},arrivedAtMs:origin+row.arrived*1000,pid:1,startMs:1}));
  if(queue.length===0&&running.size===0)break;
  for(const decision of evaluateHostCapacityV1(policy,host,ledger,queue,now).decisions)if(decision.verdict==="admit"){
   const row=rows.find(each=>each.id===decision.id)!;row.startedAt=second;row.endsAt=second+row.seconds;
   running.set(row.id,{row,grant:{id:row.id,operation:"run",jobs:1,cpu:1,reservedMegabytes:decision.reservedMegabytes,admittedAtMs:now,observedMegabytes:decision.reservedMegabytes,pid:1,startMs:1,bootAtMs:0,expectedMilliseconds:Math.round(row.seconds*1000*estimateError)}});
  }
 }
 const smalls=rows.filter(row=>row.id.startsWith("run-")),waits=smalls.map(row=>(row.startedAt??plan.horizonSeconds)-row.arrived).sort((left,right)=>left-right);
 return {heads:Object.fromEntries(rows.filter(row=>!row.id.startsWith("run-")).map(row=>[row.id,row.startedAt])),smallWaitSeconds:{first:waits[0],median:waits[Math.floor(waits.length/2)],max:waits[waits.length-1],mean:Math.round(waits.reduce((sum,each)=>sum+each,0)/waits.length)},smallServed:smalls.filter(row=>row.startedAt!==undefined).length,firstSmall:{arrived:smalls[0]!.arrived,startedAt:smalls[0]!.startedAt}};
};

console.log(JSON.stringify({plan,exactEstimates:{before:play(false,1),after:play(true,1)},estimatesTwentyPercentLow:{before:play(false,0.8),after:play(true,0.8)},estimatesFiftyPercentLow:{before:play(false,0.5),after:play(true,0.5)}},null,1));
