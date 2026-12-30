import {REMOTE_OPERATION_POLICY_V1,REMOTE_OPERATION_PROPERTY_V1,remoteOperationUsableMegabytesV1} from "../../🚀️offload/🛰️remote-operation/📐️policy/🟦️.ts";
import loadSchema from "../../🌡️load/🧬️schema/🔣️.json" with {type:"json"};
import {remoteExecutionMatchPropertiesV1,remoteExecutionPlatformMatchesV1,type RemoteExecutionPropertyV1} from "../../🟦️.ts";
import {remoteExecutionActionMegabytesV1,type RemoteExecutionLoadReportV1} from "../../🌡️load/🟦️.ts";
import {checkoutTestCapabilityRequestedV1} from "../../🚀️offload/🔬️checkout-test/📐️policy/🟦️.ts";
import {decideRemoteExecutionNeedV1,remoteExecutionNeedInputV1,remoteExecutionNeedMegabytesV1,remoteExecutionNeedTextV1,type RemoteExecutionNeedClassV1,type RemoteExecutionNeedVerdictV1} from "../../🌡️load/🧮️need/🟦️.ts";

/** 📋️ A machine's row in the live load table: its last report, when it arrived, and the counters the scheduler keeps for it. */
export type RemoteExecutionLoadEntryV1={report:RemoteExecutionLoadReportV1;receivedAtMs:number;offloadedIn:number;offloadedOut:number;refused:number};

/** 🧮️ The live table of the fleet: the last load report of every machine, expired after `expireMs` of silence. Pure bookkeeping over an injected clock. */
export class RemoteExecutionLoadTableV1{
 private readonly entries=new Map<string,RemoteExecutionLoadEntryV1>();
 private readonly kept=new Map<string,Pick<RemoteExecutionLoadEntryV1,"offloadedIn"|"offloadedOut"|"refused">>();
 readonly expireMs:number; private readonly clock:()=>number; constructor(expireMs:number,clock:()=>number=Date.now){this.expireMs=expireMs;this.clock=clock;}

 /** 📥️ Takes a report; the scheduler's own counters of the machine survive it. */
 accept(report:RemoteExecutionLoadReportV1):void{
  const counters=this.entries.get(report.origin)??this.kept.get(report.origin)??{offloadedIn:0,offloadedOut:0,refused:0};
  this.entries.set(report.origin,{report,receivedAtMs:this.clock(),offloadedIn:counters.offloadedIn,offloadedOut:counters.offloadedOut,refused:counters.refused});
 }

 /** 🧹️ Drops machines that were silent for `expireMs`; their counters are kept for the day they return. */
 expire():readonly string[]{
  const now=this.clock(),gone:string[]=[];
  for(const [origin,entry] of this.entries)if(now-entry.receivedAtMs>this.expireMs){this.kept.set(origin,{offloadedIn:entry.offloadedIn,offloadedOut:entry.offloadedOut,refused:entry.refused});this.entries.delete(origin);gone.push(origin);}
  return gone;
 }

 get(origin:string):RemoteExecutionLoadEntryV1|undefined{this.expire();return this.entries.get(origin);}

 /** 🧮️ The counts of every machine seen in this run, as the groups `offload.<origin>` of a counter ledger (a machine that is live counts from its entry, one that expired from the counts kept for it). */
 counts():Readonly<Record<string,Readonly<Record<string,number>>>>{
  const rows:Record<string,Record<string,number>>={};
  for(const [origin,kept] of this.kept)rows[`offload.${origin}`]={offloadedIn:kept.offloadedIn,offloadedOut:kept.offloadedOut,refused:kept.refused};
  for(const [origin,entry] of this.entries)rows[`offload.${origin}`]={offloadedIn:entry.offloadedIn,offloadedOut:entry.offloadedOut,refused:entry.refused};
  return rows;
 }
 all():readonly RemoteExecutionLoadEntryV1[]{this.expire();return [...this.entries.values()].sort((left,right)=>left.report.origin<right.report.origin?-1:1);}
 count(origin:string,field:"offloadedIn"|"offloadedOut"|"refused"):void{
  const entry=this.entries.get(origin);
  if(entry){entry[field]++;return;}
  const kept=this.kept.get(origin)??{offloadedIn:0,offloadedOut:0,refused:0};kept[field]++;this.kept.set(origin,kept);
 }
 refuse(origin:string):void{
  const entry=this.entries.get(origin);
  if(entry)this.entries.set(origin,{...entry,report:{...entry.report,headroom:false}});
 }
 /** 🚿️ Takes a machine out of the gate placement until its next report, after it refused a gate action for a momentary state of its memory: its other work is not touched. */
 refuseGate(origin:string):void{
  const entry=this.entries.get(origin);
  if(entry?.report.need!==undefined)this.entries.set(origin,{...entry,report:{...entry.report,need:{...entry.report.need,admits:false}}});
 }
}

/** 🧊️ A refusal cool-down of a worker that stops only the actions needing at least `peakMegabytes` (`refusedUntilMs` stops every action). */
export type PlacementCooldownV1=Readonly<{untilMs:number;peakMegabytes:number}>;

/** 👷️ A registered worker as the placement sees it; `committedMegabytes` is what its running actions still cost beyond the machine's reported free memory (`placementChargeMegabytesV1`). */
export type PlacementWorkerV1=Readonly<{id:string;name:string;origin:string;properties:readonly RemoteExecutionPropertyV1[];concurrency:number;running:number;waiting:boolean;draining:boolean;drained?:Readonly<{untilMs:number;reason:string}>;refusedUntilMs:number;cooldowns?:readonly PlacementCooldownV1[];committedMegabytes?:number}>;

/** 🎬️ A queued action as the placement sees it: the properties it requires, the workers (by origin, else name) that already failed it, who asked for it and the megabytes it needs at its peak (0 when it declares none) and its gate class when it is a gate action. */
export type PlacementOperationV1=Readonly<{id:string;platform:readonly RemoteExecutionPropertyV1[];tried:ReadonlySet<string>;requester:string|undefined;peakMegabytes?:number;needClass?:RemoteExecutionNeedClassV1}>;

/** 🧭️ The identity of a worker in `tried` and in the requester check: its origin. */
export const placementKeyV1=(worker:Pick<PlacementWorkerV1,"origin"|"name">):string=>worker.origin===""?worker.name:worker.origin;

/** 🧬️ Requires the declared platform and fills omitted properties from the requester. Checkout execution inherits the host defaults and resolves its tools on the worker. */
export function placementRequiredV1(platform:readonly RemoteExecutionPropertyV1[],requester:RemoteExecutionLoadEntryV1|undefined):readonly RemoteExecutionPropertyV1[]{
 const own=remoteExecutionMatchPropertiesV1(platform),named=new Set(own.map(row=>row.name)),identity=requester?.report.platform;
 if(!identity)return own;
 const add=(name:string,value:string|null):RemoteExecutionPropertyV1[]=>value===null||named.has(name)?[]:[{name,value}];
 const tools=checkoutTestCapabilityRequestedV1(own)?[]:[...add("semio-toolchain",identity.toolchain),...add("semio-target",identity.target)];
 return [...own,...add("Arch",identity.arch),...add("OSFamily",identity.os),...tools];
}

/** 🔬️ The need decision of a machine for a gate action of `klass`, from its last report and the scheduler's own charge (`committedMegabytes`, what the actions placed there still grow into): the very decision the worker applies when the action arrives (`decideRemoteExecutionNeedV1` over `remoteExecutionNeedInputV1`), plus the room its host capacity ledger reports for a lent job (`need.ledger`; absent for an older machine): a machine whose own lease would refuse the need is skipped with that figure named, so an action is placed only where its worker admits it. `undefined` for a machine that reports no need or does not take gate actions by everything but memory (not ready, disk, load, draining). */
export function placementNeedVerdictV1(worker:Pick<PlacementWorkerV1,"committedMegabytes">,entry:RemoteExecutionLoadEntryV1|undefined,klass:RemoteExecutionNeedClassV1,declaredMegabytes?:number):RemoteExecutionNeedVerdictV1|undefined{
 const report=entry?.report,need=report?.need;
 if(report===undefined||need===undefined||!need.admits)return undefined;
 return decideRemoteExecutionNeedV1(remoteExecutionNeedInputV1(klass,need,{totalMegabytes:report.capacity.memoryMegabytes,pressure:report.pressure},worker.committedMegabytes??0,declaredMegabytes));
}

/** 🗣️️ Why a machine is no candidate for a gate action: the numbers of its need decision in English and German, or that it does not take gate actions now. */
export function placementNeedWhyV1(worker:Pick<PlacementWorkerV1,"committedMegabytes">,entry:RemoteExecutionLoadEntryV1|undefined,klass:RemoteExecutionNeedClassV1,declaredMegabytes?:number):string{
 const verdict=placementNeedVerdictV1(worker,entry,klass,declaredMegabytes);
 if(verdict===undefined)return entry?.report.need===undefined?"no report of the need / kein Bericht des Bedarfs":"not ready for gate work / nicht bereit für Gate-Arbeit";
 const refused:RemoteExecutionNeedVerdictV1=verdict.verdict==="yield"?{verdict:"refuse",reason:"memory",facts:verdict.facts}:verdict;
 return `${remoteExecutionNeedTextV1("en",klass,refused)} / ${remoteExecutionNeedTextV1("de",klass,refused)}`;
}

/** ⚖️ The megabytes a plain action is placed by: the peak it declares, else what the lease of a worker books for an action that declares none. */
export const placementBookedMegabytesV1=(peakMegabytes:number|undefined):number=>peakMegabytes!==undefined&&peakMegabytes>0?peakMegabytes:remoteExecutionActionMegabytesV1();

/** 🧮️ Remaining room of a machine for one more sized action: the free memory of its capacity ledger, bounded by the largest lent job its own lease would admit now (`need.ledger`: its waiting local requests, reservations and the one large unit at a time count there; absent for an older machine) and for remote operations by the physical memory above the worker reserve, less what the scheduler already placed there.
 * @see ../../🛰️agent/🎟️lease/🟦️.ts `remoteExecutionLeaseRoomV1` */
export function placementOperationRoomV1(worker:Pick<PlacementWorkerV1,"committedMegabytes">,entry:RemoteExecutionLoadEntryV1|undefined,platform:readonly RemoteExecutionPropertyV1[]):number{
 const report=entry?.report;
 if(!report)return 0;
 const physical=platform.some(item=>item.name===REMOTE_OPERATION_PROPERTY_V1)?remoteOperationUsableMegabytesV1(report.need?.availableMegabytes??0):Infinity;
 return Math.max(0,Math.min(report.freeMegabytes,report.need?.ledger?.roomMegabytes??Infinity,physical)-(worker.committedMegabytes??0));
}

/** 🚦️ Whether a worker has headroom to be given one more action now: not draining and a free slot, and either (a gate action, `needClass`) its machine's need decision admits it (`placementNeedVerdictV1`: the memory physically free against the need of the class, whatever the host capacity ledger says, and only a worker-wide refusal cool-down stops it) or (any other action) not in a refusal cool-down that covers the action (a worker-wide one, or one of a memory class the action's declared peak reaches) and, when its machine reports, neither critical pressure nor its own admission saying no. An action with a declared peak (`peakMegabytes`) also needs the machine's reported free memory, less what the scheduler already placed on it, to cover that peak, so a machine that has not reported never gets one; an action that declares none is judged by what the lease of the worker books for it (`placementBookedMegabytesV1`). A machine that has not reported yet has headroom for every other action. */
export function placementHasHeadroomV1(worker:PlacementWorkerV1,entry:RemoteExecutionLoadEntryV1|undefined,nowMs:number,peakMegabytes:number=0,needClass?:RemoteExecutionNeedClassV1,platform:readonly RemoteExecutionPropertyV1[]=[]):boolean{
 if(worker.draining||worker.running>=worker.concurrency||nowMs<worker.refusedUntilMs)return false;
 if(needClass!==undefined)return placementNeedVerdictV1(worker,entry,needClass,peakMegabytes>0?peakMegabytes:undefined)?.verdict==="admit";
 const booked=placementBookedMegabytesV1(peakMegabytes);
 if((worker.cooldowns??[]).some(row=>nowMs<row.untilMs&&booked>=row.peakMegabytes))return false;
 if(entry===undefined)return peakMegabytes<=0;
 return entry.report.pressure!=="critical"&&entry.report.headroom&&placementOperationRoomV1(worker,entry,platform)>=booked;
}

/** 💸️ What one running action still costs on top of its machine's reported free memory, so it is charged once over its life: the free memory already shows what the action holds, so only the part of its declared peak it has not grown into yet is reserved. With the action's measured memory (heartbeat of a worker that reports it) that is `max(0, declared - measured)`: nothing before it is declared, all of it before it grew, nothing at its peak. Without a measurement (a worker that does not report it, or before its first heartbeat) the whole declared peak is reserved (a gate action: its `startingBasisPoints` share of it) until a load report arrived `rampMs` after the action started, from then on the free memory is trusted. */
export function placementChargeMegabytesV1(task:Readonly<{declaredMegabytes:number;measuredMegabytes?:number;startedAtMs:number;startingBasisPoints?:number}>,reportAtMs:number|undefined,rampMs:number):number{
 if(task.declaredMegabytes<=0)return 0;
 if(task.measuredMegabytes!==undefined)return Math.max(0,task.declaredMegabytes-task.measuredMegabytes);
 return reportAtMs!==undefined&&reportAtMs>=task.startedAtMs+rampMs?0:Math.ceil(task.declaredMegabytes*(task.startingBasisPoints??10000)/10000);
}

/** 📏️ How loaded the machine of a worker is, lower is better: its local work (running and queued builds beside the remote actions it reports) plus the remote actions the scheduler knows about, per core, a raised pressure level and the load average. */
export function placementScoreV1(worker:PlacementWorkerV1,entry:RemoteExecutionLoadEntryV1|undefined):number{
 if(entry===undefined)return 1000+worker.running;
 const report=entry.report,cores=Math.max(1,report.capacity.cores),local=Math.max(0,report.running-report.worker.running)+report.queued;
 return (local+worker.running)/cores+(report.pressure==="warn"?1:0)+0.25*(report.load??0)/cores;
}

/** 🛟️ Whether a worker takes this action by what it serves. A worker that offers the recovery property of the remote-operation policy cannot run anything from its checkout: it takes an operation of a recovery capability and a plain action (a declared compiler or command format, `recovery.plain`, without any mark of work that runs from a checkout), whose inputs all come from the content store, and a job of a requester whose sealed group it holds (`recovery.implementation`); any other worker takes any action. Pure.
 * @see ../../🚀️offload/🔬️checkout-test/🍽️serves/🧬️schema/🔣️.json */
export function placementServesV1(platform:readonly RemoteExecutionPropertyV1[],offered:readonly RemoteExecutionPropertyV1[]):boolean{
 const{property,value,capabilities,plain,implementation}=REMOTE_OPERATION_POLICY_V1.recovery,recovers:readonly string[]=capabilities,formats:readonly string[]=plain.values,sealed:readonly string[]=plain.sealed;
 return !offered.some(row=>row.name===property&&row.value===value)||platform.some(row=>row.name===REMOTE_OPERATION_PROPERTY_V1&&recovers.includes(row.value))||platform.some(row=>row.name===plain.property&&formats.includes(row.value))&&!platform.some(row=>sealed.includes(row.name))||platform.some(row=>row.name===implementation&&offered.some(other=>other.name===implementation&&other.value===row.value));
}

/** 🤝️ Whether the worker may take the action by platform, by what it serves ({@link placementServesV1}), exclusion and requester (headroom is a separate question). */
export function placementCompatibleV1(operation:PlacementOperationV1,worker:PlacementWorkerV1,required:readonly RemoteExecutionPropertyV1[],nowMs:number=Date.now()):boolean{
 const key=placementKeyV1(worker);
 return !operation.tried.has(key)&&key!==operation.requester&&remoteExecutionPlatformMatchesV1(required,worker.properties,nowMs)&&placementServesV1(operation.platform,worker.properties);
}

/** 🏛️ Whether the coordinator is left out for this action: it is strained (its busy cores at or above `coordinatorBusyCeilingPermille`, or the unit would leave less than `coordinatorKeptMegabytes` free) and another machine could ever take the action (not a coordinator, not draining, compatible, physically large enough). Work that only the coordinator can run is never spared.
 * @see ../../🌡️load/🧬️schema/🔣️.json */
export function placementSparedV1(operation:PlacementOperationV1,worker:PlacementWorkerV1,workers:readonly PlacementWorkerV1[],table:Pick<RemoteExecutionLoadTableV1,"get">,required:readonly RemoteExecutionPropertyV1[],nowMs:number):boolean{
 const{coordinatorOriginSuffix:suffix,coordinatorBusyCeilingPermille:ceiling,coordinatorKeptMegabytes:kept}=loadSchema.definitions.Policy.const,report=table.get(worker.origin)?.report;
 if(!worker.origin.endsWith(suffix)||report===undefined)return false;
 const peak=operation.peakMegabytes??0,need=operation.needClass===undefined?undefined:report.need,free=(need===undefined?report.freeMegabytes:need.availableMegabytes-need.floorMegabytes)-(worker.committedMegabytes??0);
 const busy=report.load!==null&&report.load*1000>=Math.max(1,report.capacity.cores)*ceiling;
 if(!busy&&free-peak>=kept)return false;
 return workers.some(other=>!other.origin.endsWith(suffix)&&!other.draining&&placementCompatibleV1(operation,other,required,nowMs)&&(table.get(other.origin)?.report.capacity.memoryMegabytes??(peak>0?0:Infinity))>peak);
}

/** 🎯️ One decision of a dispatch round. */
export type PlacementAssignmentV1=Readonly<{operation:string;worker:string}>;

/** 🗓️ Plans one dispatch round: the queue is served first come first served, each action goes to the least loaded waiting worker that is compatible with it (platform key including the toolchain build, not a worker that already failed it, not its requester) and has headroom; an action nobody can take stays queued without blocking the ones behind it; a waiting worker receives at most one action per round. Pure. */
export function planDispatchV1(queue:readonly PlacementOperationV1[],workers:readonly PlacementWorkerV1[],table:Pick<RemoteExecutionLoadTableV1,"get">,nowMs:number):readonly PlacementAssignmentV1[]{
 const free=new Map(workers.filter(worker=>worker.waiting).map(worker=>[worker.id,worker])),plan:PlacementAssignmentV1[]=[];
 for(const operation of queue){
  if(free.size===0)break;
  const required=placementRequiredV1(operation.platform,operation.requester===undefined?undefined:table.get(operation.requester));
  let best:PlacementWorkerV1|undefined,bestScore=Infinity;
  for(const worker of free.values()){
   if(!placementCompatibleV1(operation,worker,required,nowMs)||!placementHasHeadroomV1(worker,table.get(worker.origin),nowMs,operation.peakMegabytes??0,operation.needClass,operation.platform)||placementSparedV1(operation,worker,workers,table,required,nowMs))continue;
   const score=placementScoreV1(worker,table.get(worker.origin));
   if(score<bestScore||score===bestScore&&best!==undefined&&(worker.running<best.running||worker.running===best.running&&worker.name<best.name)){best=worker;bestScore=score;}
  }
  if(best===undefined)continue;
  plan.push({operation:operation.id,worker:best.id});free.delete(best.id);
 }
 return plan;
}

/** 🧮️ How many actions of `peakMegabytes` a worker with headroom can take at once: its free action slots, and for a sized action also the whole multiples of the peak its machine's reported free memory, less what the scheduler already placed on it, still covers (for a gate action the smaller of the memory its machine reports available above its floor and the room of its host capacity ledger, against the need of the action; at least one: headroom already said one fits). A machine that has not reported counts its free action slots. */
export function placementSlotsV1(worker:PlacementWorkerV1,entry:RemoteExecutionLoadEntryV1|undefined,peakMegabytes:number=0,needClass?:RemoteExecutionNeedClassV1,platform:readonly RemoteExecutionPropertyV1[]=[]):number{
 const actions=Math.max(1,worker.concurrency-worker.running);
 if(needClass!==undefined){
  const need=entry?.report.need;
  return need===undefined?1:Math.max(1,Math.min(actions,Math.floor((Math.min(need.availableMegabytes-need.floorMegabytes,need.ledger?.roomMegabytes??Infinity)-(worker.committedMegabytes??0))/remoteExecutionNeedMegabytesV1(needClass,peakMegabytes>0?peakMegabytes:undefined,undefined,need.learned?.[needClass]))));
 }
 if(entry===undefined)return actions;
 return Math.max(1,Math.min(actions,Math.floor(placementOperationRoomV1(worker,entry,platform)/placementBookedMegabytesV1(peakMegabytes))));
}

/** 📐️ How many lent actions of `perFileMegabytes` a worker takes at once, from what its machine reports now: the whole multiples of the budget that fit into its free memory (less what the scheduler already placed on it), the cores still below the load ceiling (`ceilingPermille` thousandths of a load per core, one core per action) and its free slots; `count` is the smallest of the three, 0 for a machine whose own admission says no headroom, and `limit` names that smallest one (slots when the machine has not reported). Pure.
 * @see ../../🌡️load/🧬️schema/🔣️.json */
export function placementWidthV1(worker:PlacementWorkerV1,entry:RemoteExecutionLoadEntryV1|undefined,perFileMegabytes:number,ceilingPermille:number):Readonly<{count:number;limit:"memory"|"cpu"|"slots";perFileMegabytes:number;memory:number;cpu:number;slots:number}>{
 const slots=Math.max(0,worker.concurrency-worker.running);
 if(entry===undefined)return Object.freeze({count:slots,limit:"slots",perFileMegabytes,memory:slots,cpu:slots,slots});
 const report=entry.report,memory=Math.max(0,Math.floor((report.freeMegabytes-(worker.committedMegabytes??0))/perFileMegabytes)),cpu=report.load===null?slots:Math.max(0,Math.floor(ceilingPermille*Math.max(1,report.capacity.cores)/1000-report.load)),least=Math.min(slots,memory,cpu);
 return Object.freeze({count:report.headroom&&report.pressure!=="critical"?least:0,limit:least===memory&&memory<slots&&memory<=cpu?"memory":least===cpu&&cpu<slots?"cpu":"slots",perFileMegabytes,memory,cpu,slots});
}

/** 🔢️ How the registered workers stand for one action right now: all of them, those the platform key lets run it (never its requester, never one that failed it), those with headroom, and those that are both, the candidates, with the free action slots (`slots`) of the candidates, counted at the peak of the action when it declares one (`placementSlotsV1`), the width a build sizes its jobs to. The one counting behind every answer to "is another machine idle": the check at submission and the answer the build door asks for. */
export function placementIdleCountV1(operation:PlacementOperationV1,workers:readonly PlacementWorkerV1[],table:Pick<RemoteExecutionLoadTableV1,"get">,nowMs:number):Readonly<{workers:number;compatible:number;headroom:number;candidates:number;slots:number}>{
 const required=placementRequiredV1(operation.platform,operation.requester===undefined?undefined:table.get(operation.requester));
 let compatible=0,headroom=0,candidates=0,slots=0;
 for(const worker of workers){const fits=placementCompatibleV1(operation,worker,required,nowMs),room=placementHasHeadroomV1(worker,table.get(worker.origin),nowMs,operation.peakMegabytes??0,operation.needClass,operation.platform);if(fits)compatible++;if(room)headroom++;if(fits&&room&&!placementSparedV1(operation,worker,workers,table,required,nowMs)){candidates++;slots+=placementSlotsV1(worker,table.get(worker.origin),operation.peakMegabytes??0,operation.needClass,operation.platform);}}
 return Object.freeze({workers:workers.length,compatible,headroom,candidates,slots});
}

/** ⏱️ One action a worker runs now, as the prediction of its end sees it: the megabytes it gives back when it ends (what it measurably holds, else its declared peak), the milliseconds it has run and the milliseconds actions of its class usually take (`undefined` while none finished: its end cannot be predicted). */
export type PlacementRunV1=Readonly<{megabytes:number;elapsedMs:number;expectedMs:number|undefined}>;

/** 🔮️ In how many milliseconds the first worker is predicted to be able to take a gate action it cannot take now, `undefined` when none is: only a compatible worker that is not draining or cooling down, that reports (so the memory it lacks is known) and that refuses for room alone (its memory, or every action slot taken) counts; it frees room as its running actions end (each at `expectedMs - elapsedMs`, never before now, in that order), and the answer is the end after which the room above its floor covers the need (and a slot is free). A worker that refuses for load, pressure, swapping, the warden or readiness, or whose ending actions cannot be predicted, is never counted, so `undefined` means: nobody frees soon, run it here at once. Pure; `runs` lists the running actions of a worker.
 * @see ../../🌡️load/🧮️need/🟦️.ts */
export function placementFreeInMillisecondsV1(operation:PlacementOperationV1,workers:readonly PlacementWorkerV1[],table:Pick<RemoteExecutionLoadTableV1,"get">,nowMs:number,runs:(worker:PlacementWorkerV1)=>readonly PlacementRunV1[]):number|undefined{
 const klass=operation.needClass;
 if(klass===undefined)return undefined;
 const required=placementRequiredV1(operation.platform,operation.requester===undefined?undefined:table.get(operation.requester)),declared=operation.peakMegabytes??0;
 let soonest:number|undefined;
 for(const worker of workers){
  if(!placementCompatibleV1(operation,worker,required,nowMs)||worker.draining||nowMs<worker.refusedUntilMs)continue;
  const entry=table.get(worker.origin),report=entry?.report;
  if(report===undefined||report.need===undefined||!report.need.admits)continue;
  const verdict=placementNeedVerdictV1(worker,entry,klass,declared>0?declared:undefined);
  if(verdict===undefined)continue;
  const slotsFull=worker.running>=worker.concurrency,short=verdict.verdict==="admit"?0:verdict.verdict==="yield"||(verdict.verdict==="refuse"&&verdict.reason==="memory")?verdict.facts.need-verdict.facts.room:verdict.verdict==="refuse"&&verdict.reason==="ledger"?-verdict.facts.usable:undefined;
  if(short===undefined||(short<=0&&!slotsFull))continue;
  const ends=runs(worker).filter(row=>row.expectedMs!==undefined).map(row=>({at:Math.max(0,row.expectedMs!-row.elapsedMs),megabytes:row.megabytes})).sort((left,right)=>left.at-right.at);
  let freed=0,ended=0;
  for(const row of ends){
   freed+=row.megabytes;ended++;
   if(freed>=short&&ended>=(slotsFull?1:0)){if(soonest===undefined||row.at<soonest)soonest=row.at;break;}
  }
 }
 return soonest;
}

/** 🔭️ Whether any registered worker other than the requester could take the action right now (waiting or not): the question `semio-offload=if-idle` asks at submission. */
export function placementIdleElsewhereV1(operation:PlacementOperationV1,workers:readonly PlacementWorkerV1[],table:Pick<RemoteExecutionLoadTableV1,"get">,nowMs:number):boolean{
 return placementIdleCountV1(operation,workers,table,nowMs).candidates>0;
}

/** 🔁️ Whether any registered worker could still take the action although it failed on `tried` (used to fail back to the requester at once instead of waiting for a worker that does not exist). */
export function placementAnyCandidateV1(operation:PlacementOperationV1,workers:readonly PlacementWorkerV1[],table:Pick<RemoteExecutionLoadTableV1,"get">):boolean{
 const required=placementRequiredV1(operation.platform,operation.requester===undefined?undefined:table.get(operation.requester));
 return workers.some(worker=>placementCompatibleV1(operation,worker,required));
}

/** ⏳️ How long an older worker of the same machine that still runs actions and was heard from keeps them after a newer one registered (a restart that hands over: the old process finishes what it runs while the new one serves). */
export const PLACEMENT_REPLACED_GRACE_MILLISECONDS_V1=30_000;

/** 🔁️ What a newer registration of the same machine does to an older worker: `drain` (it takes no new action and keeps the ones it runs) when it runs actions and was heard from within `PLACEMENT_REPLACED_GRACE_MILLISECONDS_V1`, else `drop` (an idle or silent worker is a stale process; its actions go back to the queue). Pure.
 * @see ../🧪️tests/🔁️replaced/🔣️.json */
export function placementReplacedV1(older:Readonly<{running:number;lastSeenMs:number}>,nowMs:number,graceMs:number=PLACEMENT_REPLACED_GRACE_MILLISECONDS_V1):"drain"|"drop"{
 return older.running>0&&nowMs-older.lastSeenMs<=graceMs?"drain":"drop";
}
