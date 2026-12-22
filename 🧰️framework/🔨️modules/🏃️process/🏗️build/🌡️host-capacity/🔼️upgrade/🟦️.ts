import {hostGrowthPastDeadlineV1} from "../⛓️hold-and-wait/🟦️.ts";
import {hostSampleFreshV1} from "../🕰️freshness/🟦️.ts";
import {existsSync,readFileSync,unlinkSync,utimesSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import {checkResourceLeaseControl,type ResourceLeaseControl} from "../../../🔒️leases/🎛️control/🟦️.ts";
import {beginAdmissionWaitV1} from "../../../🧭️routing/📥️invocation/🏃️process/🐕️watchdog/🟦️.ts";
import {settleGraphPlanDecisionV1,evaluatePaidGraphHostCapacityV1,hostCapacityRefusalV1,hostGrowthReachMegabytesV1,describeHostBlockersV1,describeHostReasonV1,evaluateHostCapacityV1,hostBlockersV1,formatHostCapacityV1,hostWaitDeadlineMillisecondsV1,isHostCapacityV1,requireHostCapacityV1,settleHostGrowthV1,type HostCapacityPolicyV1,type HostGrantV1,type HostGrowthSettleV1,type HostReasonV1,type HostRequestV1,type HostSampleV1,type HostWaiterV1} from "../📏️decision/🟦️.ts";
import {hostCapacityDirectoryV1,hostUpgradePathV1,readHostCapacityPlanV1,readLiveHostCapacityPlanV1} from "../🎫️gate/🟦️.ts";
import type {HostCapacityWaitV1,HostLedgerPrimitivesV1,HostScheduleV1} from "../🎫️gate/📋️contract/🟦️.ts";
import {realHostScheduleV1} from "../🎫️gate/⏱️schedule/🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import {requireHostGrantV1} from "../🧗️ladder/🟦️.ts";

const protocol=schema.definitions.Protocol.const,limits=schema.definitions.Limits.const;

type SettledUpgradeV1="held"|"upgraded";
/** 🧭️ Whether an upgrade found no grant, already held capacity, grew the grant or found reusable work while waiting. */
export type HostUpgradeOutcomeV1="absent"|"reused"|SettledUpgradeV1;

const asking=new Map<string,number>(),settled=new Map<string,SettledUpgradeV1>();
const settle=(key:string,outcome:SettledUpgradeV1):SettledUpgradeV1=>{settled.set(key,outcome);if(settled.size>limits.settledOutcomeLimit)settled.delete(settled.keys().next().value!);return outcome;};

/** 🙋️ Says that work has to run now and returns when the run may start it: a process of the run (any child of the holder: the planner, the graph rebuild, the first action of a build tool) writes the request file beside its grant and waits until the holder has grown the quiet reservation into the full request in the fair queue, polling the grant row every `upgradePollMilliseconds` and counting as a wait for machine admission (so a deadline whose clock stops during admission waits is credited, exactly as at the door); a grant that is already complete only records that the run executed (once per process and run, so the thousands of actions of a build cost one read). Cancelling the wait (the control's signal or deadline) withdraws the request unless another asker of this process still waits, and rejects with the cancellation reason; a request file that vanished (another asker cancelled) is written again, so the holder never loses a live asker. */
export async function requestHostCapacityUpgradeV1(environment:Readonly<Record<string,string|undefined>>,control:ResourceLeaseControl,ports:Readonly<{schedule?:HostScheduleV1;now?:()=>number;pollMilliseconds?:number;reuse?:()=>Promise<boolean>}>={}):Promise<HostUpgradeOutcomeV1>{
 const id=environment[protocol.grantEnvironment];
 if(!id||!new RegExp(schema.definitions.Grant.properties.id.pattern,"u").test(id))return "absent";
 checkResourceLeaseControl(control);
 const directory=hostCapacityDirectoryV1(environment),row=join(directory,"grants",`${id}.json`),request=hostUpgradePathV1(directory,id),key=request,schedule=ports.schedule??realHostScheduleV1,now=ports.now??schedule.now,poll=ports.pollMilliseconds??protocol.upgradePollMilliseconds;
 const known=settled.get(key);
 if(known!==undefined)return known;
 const read=():HostGrantV1|undefined=>{try{const value:unknown=JSON.parse(readFileSync(row,"utf8"));return isHostCapacityV1("Grant",value)?value as HostGrantV1:undefined;}catch{return undefined;}};
 const write=():void=>{try{writeFileSync(request,JSON.stringify({pid:process.pid,askedAtMs:now()}));}catch{}};
 const first=read();
 if(!first)return "absent";
 if(first.quiet!==true){if(!existsSync(request))write();return settle(key,"held");}
 const endAdmissionWait=beginAdmissionWaitV1();let requested=false;
 try{
  for(;;){
   let budget=checkResourceLeaseControl(control);
   const current=read();
   if(!current)return "absent";
   if(current.quiet!==true)return settle(key,"upgraded");
   if(ports.reuse!==undefined){const reused=await ports.reuse();budget=checkResourceLeaseControl(control);if(reused)return "reused";}
   if(!requested){asking.set(key,(asking.get(key)??0)+1);requested=true;}
   if(!existsSync(request))write();
   try{await schedule.delay(Math.max(1,Math.min(poll,budget??Infinity)),control.signal);}catch(error){throw control.signal.aborted?control.signal.reason:error;}
  }
 }finally{
  endAdmissionWait();
  if(requested){
   const left=(asking.get(key)??1)-1;
   if(left>0)asking.set(key,left);else{asking.delete(key);const current=read();if(!current||current.quiet===true)try{unlinkSync(request);}catch{}}
  }
 }
}

/** 🧩️ Lets a process of the run take over what its grant holds now: when the grant row holds other jobs than the plan the process carries (fewer after a partial growth, where the memory that was free carries fewer jobs at the learned footprint of one; more after a grant admitted with fewer jobs grew because memory freed up), the plan in its environment and the job count variable follow the granted jobs (the cores of the grant, the memory the jobs may hold in proportion), so the build tool it starts afterwards, its `--jobs`, local resources and workers, plans with what it was granted: never more, so it never swaps the host, and no fewer, so freed memory is used. Answers whether the plan changed. */
export function adoptUpgradedHostPlanV1(environment:Record<string,string|undefined>):boolean{
 const id=environment[protocol.grantEnvironment],plan=readHostCapacityPlanV1(environment);
 if(!id||!plan||plan.id!==id)return false;
 const next=readLiveHostCapacityPlanV1(environment);
 if(next===undefined||next===plan||next.jobs===plan.jobs)return false;
 environment[protocol.planEnvironment]=JSON.stringify(next);
 if(environment.SEMIO_BUILD_PARALLEL!==undefined)environment.SEMIO_BUILD_PARALLEL=String(next.jobs);
 return true;
}

/** 🔌️ What the holder of a grant hands to the upgrade: the ledger primitives of the gate plus the readers of its ledger, the queue file name and the host sample, by value so this module imports nothing of the gate's internals. */
export type HostUpgradeLedgerV1=HostLedgerPrimitivesV1&Readonly<{readGrants:(directory:string,now:number,policy:HostCapacityPolicyV1)=>HostGrantV1[];readWaiters:(directory:string,now:number,policy:HostCapacityPolicyV1)=>HostWaiterV1[];queuePath:(directory:string,arrivedAtMs:number,id:string)=>string;sample:()=>Promise<HostSampleV1>}>;
/** 🧳️ Everything the holder knows when it upgrades its grant. */
export type HostUpgradeContextV1=Readonly<{ledger:HostUpgradeLedgerV1;directory:string;policy:HostCapacityPolicyV1;request:HostRequestV1;control:ResourceLeaseControl;state:()=>HostGrantV1;publish:(next:HostGrantV1)=>void;requested:()=>boolean;stopped:()=>boolean;now:()=>number;pid:number;language:"en"|"de";write:(line:string)=>void;session?:Readonly<{address:string;weight:number}>;rebuildAskedAtMs?:number;onWait?:(facts:HostCapacityWaitV1)=>void}>;

/** 🌿️ What the holder of a grant admitted with fewer jobs than it asked for hands to one grow attempt: the upgrade context without the asker, the full request it may grow into and the time hysteresis it carries between attempts. */
export type HostGrowContextV1=Omit<HostUpgradeContextV1,"request"|"control"|"requested"|"stopped"|"session">&Readonly<{full:HostRequestV1;settled:()=>HostGrowthSettleV1|undefined;settle:(next:HostGrowthSettleV1|undefined)=>void}>;

/** 🌱️ One grow attempt of a running grant that holds fewer jobs than its full request: under the gate lock it decides a grow request (`grow`, never written to the queue, so no other run ever waits for it) in the world of the live grants and the queue; the decision lets it grow only while nothing else of ours waits, after the reservation of its previous growth was observed (its ramp; the admission reservation counts in full while it ramps) and with the memory of the protocol's spare jobs left free, and `settleHostGrowthV1` grows it only after consecutive admitted attempts, to the fewest jobs they admitted. A growth rewrites the grant row in one atomic replace with more jobs and cores, a reservation that never shrinks and a restarted ramp, and says so in the language of the run; answers the jobs it grew to, else undefined. */
export async function growHostGrantV1(context:HostGrowContextV1):Promise<number|undefined>{
 const {ledger,directory,policy,full,now,pid,language,write}=context,host=await ledger.sample();
 if(!hostSampleFreshV1(host.atMs,now()))return undefined;
 if(!ledger.takeLock(directory,now(),policy,pid))return undefined;
 try{
  const at=now(),state=context.state();
  if(!hostSampleFreshV1(host.atMs,at))return undefined;
  if(state.quiet===true||state.lentSinceMs!==undefined||state.jobs>=full.preferredJobs)return undefined;
  const request=requireHostCapacityV1<HostRequestV1>("Request",{...full,minimumJobs:state.jobs+1}),grants=ledger.readGrants(directory,at,policy),waiters=ledger.readWaiters(directory,at,policy).filter(row=>row.request.id!==request.id);
  const evaluation=evaluateHostCapacityV1(policy,host,grants,[...waiters,requireHostCapacityV1<HostWaiterV1>("Waiter",{request,arrivedAtMs:state.arrivedAtMs??state.admittedAtMs,pid,startMs:state.startMs,upgrade:true,grow:true})],at),mine=evaluation.decisions.find(row=>row.id===request.id)!,settled=settleHostGrowthV1(context.settled(),mine);
  context.settle(settled.next);
  if(settled.jobs===undefined||!ledger.holdsLock(directory,pid))return undefined;
  const reserved=Math.max(state.reservedMegabytes,Math.min(full.fixedMegabytes+settled.jobs*full.perJobMegabytes,Math.max(0,host.totalMegabytes-evaluation.floorMegabytes)));
  context.publish(requireHostGrantV1({...state,jobs:settled.jobs,cpu:settled.jobs*full.cpuPerJob,reservedMegabytes:reserved,resumedAtMs:at,grownAtMs:at}));
  write(formatHostCapacityV1(language,"grown",{operation:full.operation,from:state.jobs,jobs:settled.jobs,preferred:full.preferredJobs,before:state.reservedMegabytes,reserved,seconds:Math.round((at-state.admittedAtMs)/1000),available:host.availableMegabytes,floor:evaluation.floorMegabytes}));
  return settled.jobs;
 }finally{ledger.releaseLock(directory,pid);}
}

/** ⏱️ The note a waiting upgrade appends once its deadline passed: the holders that keep it waiting, the grant of this very run named as such when it is the largest of them (an upgrade never waits on itself for memory, but its own reservation can be what the host has left to give).
 * @see hostWaitDeadlineMillisecondsV1 */
function hostUpgradeDeadlineNoteV1(language:"en"|"de",policy:HostCapacityPolicyV1,request:HostRequestV1,grants:readonly HostGrantV1[],waiters:readonly HostWaiterV1[],evaluation:ReturnType<typeof evaluateHostCapacityV1>,waitedMilliseconds:number,nowMs:number):string{
 const limit=hostWaitDeadlineMillisecondsV1(policy,request.priority);
 if(waitedMilliseconds<limit)return "";
 const own=grants.find(grant=>grant.id===request.id),others=hostBlockersV1(policy,grants,waiters,evaluation,request.id,nowMs),largest=others[0]?.megabytes??0,ownMegabytes=own===undefined?0:Math.max(own.observedMegabytes??0,own.reservedMegabytes);
 const text=others.length===0?describeHostBlockersV1(language,[]):describeHostBlockersV1(language,others);
 return formatHostCapacityV1(language,"pastDeadline",{limit:Math.round(limit/1000),holders:ownMegabytes>largest?`${formatHostCapacityV1(language,"blockerSelf",{megabytes:ownMegabytes})}, ${text}`:text});
}

/** 🔼️ Grows a held quiet grant into its full request in the fair queue: the run waits as an upgrade request that keeps the queue position the run arrived with (so a forecast never costs it its turn and never gives it a better one than asking for the full grant at the door would have), the decision replaces the held reservation by the full one (only the difference has to fit, the freed small reservation counts) and the grant row is rewritten under the gate lock in one atomic replace, with a restarted ramp for the new reservation; so the reservation never drops to nothing and never counts twice. An upgrade is never refused for memory while every other live grant is a quiet grant that itself waits to grow (otherwise two such runs would wait for each other forever and, as a barrier head, hold the whole queue): the decision admits the first of them in queue order at the largest size that fits now (`upgradedPartly` says so in the language of the run). A growth whose memory fits but whose cores our other runs hold is admitted with the jobs those cores leave (at least one for an agent session with nothing else running), keeping the memory of the whole request (`upgradedReduced`), and the grower of the holder adds jobs once cores free up, instead of the run waiting for another run to end. Progress lines come in the language of the run and name what the growth stands behind (the runs of ours that hold the memory or cores it needs, or the requests served first); the wait ends when the asker cancelled (the request file vanished or the control fired), in which case the small grant is kept. A run that has waited `wait.bypassMilliseconds` for all its jobs stops insisting on them: its request is rewritten with `protocol.upgradeNarrowedMinimumJobs` and one spare job of memory (`protocol.growSpareJobs`, the margin a grow keeps for a footprint above its estimate), the decision admits the largest job count whose memory fits beside the busy peers (`upgradedReduced`) and the grower adds jobs once memory frees up, so no upgrade waits longer than that window for memory that carries even one job. */
export async function upgradeHostGrantV1(context:HostUpgradeContextV1):Promise<"upgraded"|"withdrawn"|Readonly<{minimum:number;total:number;floor:number;capacity:number}>>{
 const {ledger,directory,policy,request,control,now,pid,language,write}=context,{takeLock,writeJson,remove}=ledger,started=now(),first=context.state(),rebuild=context.rebuildAskedAtMs!==undefined,arrivedAtMs=context.rebuildAskedAtMs??first.arrivedAtMs??first.admittedAtMs,waiterPath=ledger.queuePath(directory,arrivedAtMs,request.id);
 let record:HostWaiterV1=requireHostCapacityV1<HostWaiterV1>("Waiter",{request,arrivedAtMs,pid,startMs:first.startMs,upgrade:true,...rebuild?{rebuild:first.rebuildScope}:{},...context.session===undefined?{}:{session:context.session.address,weight:context.session.weight}});
 let asked=request,lastProgress=-Infinity,done=false;
 writeJson(waiterPath,record);
 try{
  for(;;){
   if(context.stopped())return "withdrawn";
   if(!context.requested()){write(formatHostCapacityV1(language,"upgradeWithdrawn",{operation:request.operation,seconds:Math.round((now()-started)/1000),reserved:context.state().reservedMegabytes}));return "withdrawn";}
   checkResourceLeaseControl(control);
   if(!rebuild&&asked===request&&request.minimumJobs>protocol.upgradeNarrowedMinimumJobs&&(request.rampSlot===true||now()-started>=policy.wait.bypassMilliseconds)){asked=requireHostCapacityV1<HostRequestV1>("Request",{...request,minimumJobs:protocol.upgradeNarrowedMinimumJobs,fixedMegabytes:request.fixedMegabytes+protocol.growSpareJobs*request.perJobMegabytes});record=requireHostCapacityV1<HostWaiterV1>("Waiter",{...record,request:asked});writeJson(waiterPath,record);}
   const host=await context.ledger.sample();
   if(!hostSampleFreshV1(host.atMs,now()))throw Error("Host capacity sample is stale; grant growth refused. / Host-Kapazitätsmessung veraltet; Wachstum abgelehnt.");
   try{utimesSync(waiterPath,new Date(),new Date());}catch{}
   let progressAt:number|undefined,waitFacts:HostCapacityWaitV1|undefined;
   if(takeLock(directory,now(),policy,pid)){
    try{
     const at=now(),grants=ledger.readGrants(directory,at,policy),waiters=ledger.readWaiters(directory,at,policy);
     if(!hostSampleFreshV1(host.atMs,at))throw Error("Host capacity sample is stale; grant growth refused. / Host-Kapazitätsmessung veraltet; Wachstum abgelehnt.");
     if(rebuild&&!grants.some(grant=>grant.id===request.id&&grant.pid===pid&&grant.rebuildScope===first.rebuildScope))return "withdrawn";
     if(!waiters.some(row=>row.request.id===request.id&&row.upgrade===true&&row.rebuild===record.rebuild)){writeJson(waiterPath,record);waiters.push(record);}
     const evaluation=evaluateHostCapacityV1(policy,host,grants,waiters,at),found=evaluation.decisions.find(row=>row.id===request.id)!,mine=request.operation==="graph-plan"?settleGraphPlanDecisionV1(found,evaluatePaidGraphHostCapacityV1(policy,host,grants,waiters,at).decisions.find(row=>row.id===request.id)):found,state=context.state();
     const limit=request.priority==="interactive"?policy.wait.deadlineInteractiveMilliseconds:policy.wait.deadlineBatchMilliseconds;
     if(mine.verdict==="wait"&&!rebuild&&limit!==undefined){
      const minimum=request.minimumMegabytes??request.fixedMegabytes+request.minimumJobs*request.perJobMegabytes,past=hostGrowthPastDeadlineV1(policy,{waitedMilliseconds:at-started,minimumMegabytes:minimum,host,ledger:grants,deadlineMilliseconds:limit});
      if(past.verdict==="refuse")throw hostCapacityRefusalV1(language,"growthBlocked",{operation:request.operation,limit:Math.round(limit/1000),from:state.reservedMegabytes,minimum,possible:past.possibleMegabytes+past.serviceMegabytes,service:past.serviceMegabytes});
     }
     if(rebuild&&mine.reason==="never")return{minimum:request.minimumMegabytes??request.fixedMegabytes,total:host.totalMegabytes,floor:evaluation.floorMegabytes,capacity:Math.floor(Math.max(0,host.totalMegabytes-evaluation.floorMegabytes)*policy.memory.budgetBasisPoints/10000)};
     if(mine.verdict==="wait"&&mine.reason==="growth-exceeds-host")throw hostCapacityRefusalV1(language,"growthExceedsHost",{operation:request.operation,wanted:request.fixedMegabytes+request.minimumJobs*request.perJobMegabytes,reach:hostGrowthReachMegabytesV1(policy,host),total:host.totalMegabytes,floor:evaluation.floorMegabytes,unmanaged:host.unmanagedMegabytes??0});
     if(mine.verdict==="admit"){
      if(!ledger.holdsLock(directory,pid)||context.stopped()||!context.requested())continue;
      const{quiet:_,lentSinceMs,...rest}=state,reserved=asked!==request&&at-started<policy.wait.bypassMilliseconds?Math.min(mine.reservedMegabytes,request.fixedMegabytes+mine.jobs*request.perJobMegabytes):mine.reservedMegabytes;
      const wanted=Math.min(asked.fixedMegabytes+asked.minimumJobs*request.perJobMegabytes,Math.max(0,host.totalMegabytes-evaluation.floorMegabytes));
      context.publish(requireHostGrantV1({...rest,...rebuild?{rebuildBookedAtMs:at}:lentSinceMs===undefined?{}:{lentSinceMs},...state.quiet===true?{wantedMegabytes:wanted}:{},jobs:mine.jobs,cpu:rebuild?state.cpu:mine.jobs*request.cpuPerJob,reservedMegabytes:reserved,resumedAtMs:at,upgradedAtMs:at,...request.rampMilliseconds===undefined?{}:{rampMilliseconds:request.rampMilliseconds},...request.rampSlot===undefined?{}:{rampSlot:request.rampSlot}}));
      remove(waiterPath);done=true;
      write(reserved===state.reservedMegabytes?formatHostCapacityV1(language,"upgradedUnchanged",{operation:request.operation,to:reserved,seconds:Math.round((at-started)/1000),jobs:mine.jobs,available:host.availableMegabytes,floor:evaluation.floorMegabytes}):mine.reason==="reduced"?formatHostCapacityV1(language,"upgradedReduced",{operation:request.operation,from:state.reservedMegabytes,to:reserved,jobs:mine.jobs,preferred:request.preferredJobs,seconds:Math.round((at-started)/1000),available:host.availableMegabytes,floor:evaluation.floorMegabytes}):reserved<wanted?formatHostCapacityV1(language,"upgradedPartly",{operation:request.operation,from:state.reservedMegabytes,to:reserved,wanted,seconds:Math.round((at-started)/1000),available:host.availableMegabytes,floor:evaluation.floorMegabytes,jobs:mine.jobs,preferred:request.preferredJobs}):formatHostCapacityV1(language,"upgraded",{operation:request.operation,from:state.reservedMegabytes,to:reserved,seconds:Math.round((at-started)/1000),jobs:mine.jobs,available:host.availableMegabytes,floor:evaluation.floorMegabytes}));
      return "upgraded";
     }
     if(at-lastProgress>=policy.wait.progressMilliseconds){
      lastProgress=at;
      const position=evaluation.decisions.findIndex(row=>row.id===request.id),before=evaluation.decisions.slice(0,position),spare=evaluation.headroomMegabytes-before.reduce((sum,row)=>sum+row.reservedMegabytes,0);
      const target=Math.min(asked.fixedMegabytes+asked.minimumJobs*request.perJobMegabytes,Math.max(0,host.totalMegabytes-evaluation.floorMegabytes));
      if(context.onWait)waitFacts={reason:mine.reason as HostCapacityWaitV1["reason"],waitedSeconds:Math.round((at-started)/1000),active:grants.filter(row=>row.id!==request.id).length,queued:position,spareMegabytes:spare,floorMegabytes:evaluation.floorMegabytes,minimumMegabytes:asked.minimumMegabytes??target};
      write(formatHostCapacityV1(language,target===state.reservedMegabytes?"rebooking":"upgrading",{operation:request.operation,seconds:Math.round((at-started)/1000),from:state.reservedMegabytes,to:target,reason:describeHostReasonV1(language,mine.reason as Exclude<HostReasonV1,"fits"|"reduced"|"override"|"shrunk"|"lent"|"backfilled">),spare,floor:evaluation.floorMegabytes,running:grants.filter(row=>row.id!==request.id).length,ahead:position,behind:describeHostBlockersV1(language,hostBlockersV1(policy,grants,waiters,evaluation,request.id,at))})+hostUpgradeDeadlineNoteV1(language,policy,request,grants,waiters,evaluation,at-started,at));
      progressAt=at;
     }
    }finally{ledger.releaseLock(directory,pid);}
   }
   if(done)return "upgraded";
    if(waitFacts!==undefined&&!control.signal.aborted)try{context.onWait?.(waitFacts);}catch{}
   if(progressAt!==undefined){await control.publish({resource:protocol.resource,mode:"shared",elapsedMs:progressAt-started});checkResourceLeaseControl(control);await control.yieldContinuation();}
   const budget=checkResourceLeaseControl(control);
   try{await ledger.delay(Math.max(1,Math.min(policy.wait.pollMilliseconds*(1-policy.wait.jitterBasisPoints/10000+Math.random()*2*policy.wait.jitterBasisPoints/10000),budget??Infinity)),control.signal);}catch(error){throw control.signal.aborted?control.signal.reason:error;}
  }
 }finally{if(!done)remove(waiterPath);}
}
