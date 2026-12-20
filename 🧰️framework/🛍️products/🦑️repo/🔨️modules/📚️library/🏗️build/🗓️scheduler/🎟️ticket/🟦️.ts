import {decideSubmitV1,schedulerJobPartsV1,schedulerTextV1,schedulerTicketStateV1,type JobRequestV1,type SchedulerEventV1,type SchedulerExitV1,type SchedulerProgressV1,type SchedulerStateV1,type SchedulerTicketStateV1} from "../🟦️.ts";
import {diagnoseV1} from "../../🩺️diagnostics/🟨️.mjs";
import {wardenProcessStartV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🔁️loop/🟦️.ts";
import {holdWardenClaimV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🪪️hold/🟦️.ts";
import {schedulerPidNamespaceV1,type SchedulerStoreV1,type SchedulerTransactionV1,type SchedulerTransactOptionsV1} from "../💾️store/🟦️.ts";
import {beginAdmissionWaitV1} from "../../../../../../../🔨️modules/🏃️process/🧭️routing/📥️invocation/🏃️process/🐕️watchdog/🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import { refuseBuildV1 } from "../../📖️texts/🟦️.ts";

/** 🎟️ Client side of the queue/ticket protocol: submit one request, wait with heartbeats, run the work when this ticket is the runner of the (possibly shared) job, or watch the shared run of another agent. Cancellation by signal or by `repo scheduler cancel` stops the work through its `AbortSignal`.
 * @see ../🧬️schema/🔣️.json events and exits */
export type ScheduledContextV1=Readonly<{jobId:string;ticket:string;reserveMegabytes:number;signal:AbortSignal;progress:(progress:SchedulerProgressV1)=>void;parts:Readonly<Record<string,string>>}>;
export type ScheduledResultV1=Readonly<{exit:"ok"|"failed"|"memory-exceeded"|"cancelled";observedPeakMegabytes?:number;reason?:string;code?:number;output?:string;parts?:Readonly<Record<string,"ok"|"failed"|"split">>}>;
export type ScheduledOutcomeV1=Readonly<{exit:SchedulerExitV1;shared:boolean;jobId:string;ticket:string;code?:number;output?:string}>;
export type ScheduledOptionsV1=Readonly<{codeOf?:(error:unknown)=>number|undefined;signal?:AbortSignal;onQueued?:(position:number)=>void;onAttached?:()=>void;onMerged?:()=>void;onSplit?:()=>void;onWatching?:(progress:SchedulerProgressV1|undefined)=>void;onWatchPoll?:()=>void;onResubmitted?:(attempt:number)=>void;hold?:()=>()=>void;collect?:()=>void;resident?:()=>number;onLight?:(beforeMegabytes:number,afterMegabytes:number)=>void;sleep?:(milliseconds:number,signal?:AbortSignal)=>Promise<void>}>;
/** 🪢️ Set in the environment of a running job, so every nested `repo` call of its tasks runs inside the job instead of queueing behind it. */
export const SCHEDULED_JOB_V1="SEMIO_SCHEDULED_JOB";
let selfStart:string|undefined;
/** 🧹️ Forgets the cached start time of this process, so the next run verifies its identity again (a test of a failed lookup must not inherit the answer of an earlier run in the same process). */
export function forgetRunnerIdentityV1():void{selfStart=undefined;}
const both=(key:string,values:Record<string,string|number>={}):string=>schedulerTextV1("en",key,values)+"\n"+schedulerTextV1("de",key,values);

/** ✂️ The longest failure reason a finished job keeps. */
export const SCHEDULER_REASON_CHARACTERS_V1=300;
/** 🔢️ The numeric exit code a failure carries (`code`, an integer from 0 to 255, as `SharedCommandExitV1` does), nothing for any other error. */
export function failureCodeOfV1(error:unknown):number|undefined{const code=(error as {code?:unknown}|null)?.code;return typeof code==="number"&&Number.isInteger(code)&&code>=0&&code<=255?code:undefined;}

/** 🧾️ The one-line reason a thrown error leaves on its finished job, so the history says why a job failed after the caller's output is gone. */
export function reasonOfV1(error:unknown):string{return(error instanceof Error?error.message:String(error)).split(/\r?\n/u).find(line=>line.trim()!=="")?.trim().slice(0,SCHEDULER_REASON_CHARACTERS_V1)??"error";}

/** ▶️ Runs `work` once for all agents that ask for the same `request.key`, or for every request merged into the queued job of its `request.merge` group (the runner gets the parts by ticket and answers per ticket; a part the merged run marks `split` asks again alone, `onSplit`); resolves with the exit of this ticket. A watcher sees the progress of the run it joined (`onWatching`), cancels only its own ticket, and when the runner of the shared job was cancelled by its own agent or lost, the watcher asks again (`onResubmitted`, at most `policy.maxResubmits` times, never after its own cancellation) instead of failing with the runner. */
export async function runScheduledV1(store:SchedulerStoreV1,request:JobRequestV1,work:(context:ScheduledContextV1)=>Promise<ScheduledResultV1>,options:ScheduledOptionsV1={}):Promise<ScheduledOutcomeV1>{
 const policy=store.policy,sleep=options.sleep??((milliseconds:number,signal?:AbortSignal)=>new Promise<void>(resolve=>{const timer=setTimeout(resolve,milliseconds);signal?.addEventListener("abort",()=>{clearTimeout(timer);resolve();},{once:true});}));
 const beatAfterMs=Math.floor(policy.heartbeatTimeoutMs/schema.definitions.StoreProtocol.const.heartbeatJournalDivisor);
 const transact=<T>(operation:string,body:(state:SchedulerStateV1,at:number)=>SchedulerTransactionV1<T>,afterCommit?:(result:T)=>void,options?:SchedulerTransactOptionsV1):Promise<T>=>store.transact(body,afterCommit,operation,options);
 let ticket=request.id,jobId="",resubmitted=0;
 const supported=process.platform==="darwin"||process.platform==="linux",start=selfStart??(supported?wardenProcessStartV1(process.pid):"");
 if(supported&&start==="")throw refuseBuildV1("invalid","scheduler.scheduler-could-not-verify-runner-process-identity");
 if(start!=="")selfStart=start;
 const pidNamespace=schedulerPidNamespaceV1();
 const submit=async(asking:JobRequestV1):Promise<void>=>{
  const {process:_,...request}=asking;
  const verified={...request,...start===""?{}:{process:{pid:process.pid,start,...pidNamespace===undefined?{}:{pidNamespace}}}};
  const submitted=await transact("submit",(state,at)=>{const decision=decideSubmitV1(policy,state,verified,at);if(decision.outcome.kind==="attached")options.onAttached?.();if(decision.outcome.kind==="merged")options.onMerged?.();return{events:decision.events,result:decision.outcome};});
  if(submitted.kind==="busy")throw Error(both("error.busy",{queued:policy.maxQueued}));
  if(submitted.kind==="invalid")throw Error(both("error.invalid",{details:submitted.details??""}));
  if(submitted.kind==="duplicate")throw Error(both("error.duplicate",{ticket:asking.id}));
  jobId=submitted.jobId!;ticket=asking.id;
 };
 const releaseClaim=(options.hold??(()=>holdWardenClaimV1("scheduler-ticket")))();
 const collect=options.collect??(()=>{(globalThis as {Bun?:{gc?:(force:boolean)=>void}}).Bun?.gc?.(true);}),resident=options.resident??(()=>Math.round(process.memoryUsage().rss/1048576));
 let lightened=false;
 const lighten=():void=>{if(lightened)return;lightened=true;try{const before=resident();collect();const after=resident();(options.onLight??((was:number,now:number)=>{diagnoseV1("timing",()=>({event:"queued-lighten",residentBeforeMegabytes:was,residentAfterMegabytes:now}));}))(before,after);}catch{}};
 try{await submit(request);}catch(error){releaseClaim();throw error;}
 let generation:number|undefined,sent:SchedulerProgressV1|undefined;
 const look=(progress?:SchedulerProgressV1):Promise<SchedulerTicketStateV1&{generation?:number;reserveMegabytes?:number;parts?:Readonly<Record<string,string>>}>=>transact<SchedulerTicketStateV1&{generation?:number;reserveMegabytes?:number;parts?:Readonly<Record<string,string>>}>("heartbeat",(state,at)=>{const job=state.jobs[state.ticketJob[ticket]!];if(generation!==undefined&&job?.seq!==generation)return{events:[],result:{status:"unknown"}};const seen=job?.tickets[ticket]?.lastSeen;return{events:[...seen===undefined||at-seen>=beatAfterMs?[{type:"heartbeat" as const,at,ticket}]:[],...progress===undefined?[]:[{type:"progressed" as const,at,ticket,progress}]],result:{...schedulerTicketStateV1(policy,state,ticket,at),generation:job?.seq,reserveMegabytes:job?.reserveMegabytes,...job?.group===undefined?{}:{parts:schedulerJobPartsV1(state,job.id)}}};},()=>{if(progress!==undefined)sent=progress;},{optimistic:true});
 let aborted=false,pending:Promise<unknown>=Promise.resolve(),cancelFailure:unknown,active:AbortController|undefined;const cancel=async():Promise<void>=>{if(aborted)return;aborted=true;active?.abort();pending=transact("cancel",(state,at)=>({events:generation===undefined||state.jobs[state.ticketJob[ticket]!]?.seq===generation?[{type:"cancelled",at,ticket}]:[],result:undefined})).catch(error=>{cancelFailure=error;});await pending;};
 options.signal?.addEventListener("abort",()=>{void cancel();},{once:true});
 if(options.signal?.aborted)await cancel();
 const release=():Promise<void>=>transact("complete",(state,at)=>{const job=state.jobs[jobId],owns=job!==undefined&&job.status==="running"&&job.runner===ticket&&state.ticketJob[ticket]===jobId&&job.tickets[ticket]?.state==="cancelled"&&job.stopping===true;return{events:owns?[{type:"completed" as const,at,jobId,exit:"cancelled" as const}]:[],result:undefined};});
 let reported=0,ranHere=false,watched:string|undefined,endQueueWait:(()=>void)|undefined,alone=false,base:JobRequestV1=request;
 const splitAgain=async():Promise<void>=>{alone=true;ranHere=false;reported=0;watched=undefined;generation=undefined;options.onSplit?.();const{merge:_,...single}=request;base=single;await submit({...base,id:`${request.id}~split`});};
 const leaveQueue=():void=>{endQueueWait?.();endQueueWait=undefined;};
 try{for(;;){
  const current=await look();
  if(current.status==="queued"){endQueueWait??=beginAdmissionWaitV1();lighten();}else leaveQueue();
  if(current.status==="finished"){
   if(current.exit==="split"&&!alone&&!aborted){await splitAgain();continue;}
   if(!ranHere&&!aborted&&(current.exit==="runner-lost"||current.exit==="cancelled")&&resubmitted<policy.maxResubmits){resubmitted++;reported=0;watched=undefined;options.onResubmitted?.(resubmitted);await submit({...base,id:`${base.id}~${resubmitted}`});continue;}
   return{exit:current.exit!,shared:!ranHere,jobId,ticket,...current.code===undefined?{}:{code:current.code},...current.output===undefined?{}:{output:current.output}};
  }
  if(current.status==="cancelled"||aborted&&current.role!=="runner"){await pending;if(cancelFailure!==undefined)throw cancelFailure;await release();return{exit:"cancelled",shared:false,jobId,ticket};}
  if(current.status==="unknown")throw Error(both("error.lost"));
  if(current.status==="queued"){if(current.position!==undefined&&current.position!==reported){reported=current.position;options.onQueued?.(reported);}await sleep(policy.pollMs);continue;}
  if(current.role==="runner"){
   const reserveMegabytes=current.reserveMegabytes;if(reserveMegabytes===undefined)throw Error(both("error.lost"));
   ranHere=true;generation=current.generation;const controller=new AbortController();active=controller;if(current.stopping||aborted)controller.abort();
   const complete=async(result:ScheduledResultV1):Promise<void>=>{const accepted=await transact("complete",(state,at)=>{const job=state.jobs[jobId],row=job?.tickets[ticket];const owns=job!==undefined&&job.seq===generation&&job.status==="running"&&job.runner===ticket&&state.ticketJob[ticket]===jobId&&(row?.state==="live"||row?.state==="cancelled"&&job.stopping);return{events:owns?[{type:"completed",at,jobId,exit:result.exit,...result.observedPeakMegabytes===undefined?{}:{observedPeakMegabytes:result.observedPeakMegabytes},...result.reason===undefined?{}:{reason:result.reason.slice(0,SCHEDULER_REASON_CHARACTERS_V1)},...result.code===undefined?{}:{code:result.code},...result.output===undefined?{}:{output:result.output},...result.parts===undefined?{}:{parts:result.parts}}]:[],result:owns};});if(!accepted)throw Error(both("error.lost"));};
   let latest:SchedulerProgressV1|undefined,stop=false;sent=undefined;const wake=new AbortController();
   const beat=(async():Promise<unknown>=>{try{while(!stop){await sleep(policy.pollMs,wake.signal);if(stop)break;
     const row=await look(latest!==undefined&&latest!==sent?latest:undefined);
     if(row.status!=="running"||row.role!=="runner")throw Error(both("error.lost"));if(row.stopping)controller.abort();
   }}catch(error){controller.abort();return error;}return undefined;})();
   let result:ScheduledResultV1;
   try{result=await work({jobId,ticket,reserveMegabytes,signal:controller.signal,progress:progress=>{latest=progress;},parts:current.parts??{}});}
   catch(error){stop=true;wake.abort();const failure=await beat;await pending;active=undefined;if(failure!==undefined)throw failure;if(cancelFailure!==undefined)throw cancelFailure;const code=failureCodeOfV1(error)??options.codeOf?.(error);await complete({exit:"failed",reason:reasonOfV1(error),...code===undefined?{}:{code}});throw error;}
   stop=true;wake.abort();const failure=await beat;await pending;active=undefined;if(failure!==undefined)throw failure;if(cancelFailure!==undefined)throw cancelFailure;
   const exit=result.parts?.[ticket]??result.exit;
   await complete(result);
   if(exit==="split"&&!alone&&!aborted){await splitAgain();continue;}
   return{exit:exit==="split"?"failed":exit,shared:false,jobId,ticket,...result.code===undefined?{}:{code:result.code},...result.output===undefined?{}:{output:result.output}};
  }
  const seen=JSON.stringify(current.progress??null);
  if(seen!==watched){watched=seen;options.onWatching?.(current.progress);}
  options.onWatchPoll?.();
  await sleep(policy.pollMs);
 }}finally{leaveQueue();releaseClaim();}
}
