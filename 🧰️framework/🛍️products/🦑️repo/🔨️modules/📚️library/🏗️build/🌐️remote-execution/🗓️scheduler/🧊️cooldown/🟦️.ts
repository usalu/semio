import {REMOTE_OPERATION_PROPERTY_V1} from "../../🚀️offload/🛰️remote-operation/📐️policy/🟦️.ts";
import {checkoutTestCapabilityRequestedV1} from "../../🚀️offload/🔬️checkout-test/📐️policy/🟦️.ts";
import type {RemoteExecutionPropertyV1,RemoteExecutionRefusalV1} from "../../🟦️.ts";

/** 🧊️ What the cool-down of one refusal cause covers: only the refused request (`request`), the requests that need at least as much memory as the refused one (`class`), the requests of the same kind of work (`kind`, see {@link remoteExecutionWorkKindV1}) or every request (`worker`); the table is the policy `server.refusalScopes`. */
export type RefusalScopeV1="request"|"class"|"kind"|"worker";

/** 🧬️ The kind of work an action is, as a worker's readiness tells it apart: the remote operation it names (`operation:graph`), a checkout test (`test`) or a one-unit offload (`unit`). Pure. */
export function remoteExecutionWorkKindV1(platform:readonly RemoteExecutionPropertyV1[]):string{
 const operation=platform.find(row=>row.name===REMOTE_OPERATION_PROPERTY_V1);
 return operation!==undefined?`operation:${operation.value}`:checkoutTestCapabilityRequestedV1(platform)?"test":"unit";
}

/** 📐️ The bounds of the cool-downs: the first one, its cap, the growth per refusal in a row, the wait before a request asks a worker that was behind again, the age at which a fresh report of the worker may end a cool-down, the scope of every cause and the cap of a kind cool-down. */
export type RefusalCooldownPolicyV1=Readonly<{baseSeconds:number;maximumSeconds:number;factor:number;replicaWaitSeconds:number;revalidateSeconds:number;kindMaximumSeconds:number;scopes:Readonly<Record<RemoteExecutionRefusalV1,RefusalScopeV1>>}>;

/** 🧊️ One active cool-down of a worker: its cause, scope, the end, how many refusals for the cause came in a row and the smallest peak of the refused requests (a class cool-down lets smaller requests through). */
export type RefusalCooldownRowV1=Readonly<{cause:RemoteExecutionRefusalV1;scope:"class"|"worker";untilMs:number;streak:number;peakMegabytes:number}>;

type Entry={cause:RemoteExecutionRefusalV1;kind?:string;startedMs:number;untilMs:number;durationMs:number;streak:number;peakMegabytes:number};

/** ⏳️ The length of the cool-down after the `streak`-th refusal in a row: the base grown by the factor per further refusal and cut at the cap. Pure. */
export function refusalCooldownMillisecondsV1(policy:Pick<RefusalCooldownPolicyV1,"baseSeconds"|"maximumSeconds"|"factor">,streak:number):number{
 return Math.min(policy.maximumSeconds,policy.baseSeconds*policy.factor**Math.max(0,streak-1))*1000;
}

/** 🧊️ The cool-downs of the workers, per worker and per cause. A refusal that names the request (the replica was behind, the file differed) cools nothing down: the scheduler holds that request off the worker for the replica wait instead. Any other refusal cools the worker down for its cause only, for as long as the back-off of its streak says (a further refusal for the same cause within one more period of the end continues the streak, a quiet period or an action that completed ends it), a class cause lets requests through that need less memory than the refused one, and a kind cause (the worker is not ready for this kind of work) leaves every other kind with the worker. Pure bookkeeping over an injected clock. */
export class RefusalCooldownsV1{
 private readonly rows=new Map<string,Map<string,Entry>>();
 private readonly counted=new Map<string,Map<RemoteExecutionRefusalV1,number>>();
 readonly policy: RefusalCooldownPolicyV1;
 private readonly clock: ()=>number;
 constructor(policy:RefusalCooldownPolicyV1,clock:()=>number){ this.policy=policy;this.clock=clock;}

 /** 🧊️ Records a refusal; returns the cool-down it started or extended, `undefined` for a cause that only names the request and for a `momentary` refusal (a gate action refused for the momentary memory state of the machine: counted, never cooled down, its next report says whether the state is over). */
 refuse(worker:string,cause:RemoteExecutionRefusalV1,peakMegabytes:number,momentary:boolean=false,kind:string="unit"):Readonly<Omit<RefusalCooldownRowV1,"scope">&{scope:Exclude<RefusalScopeV1,"request">}>|undefined{
  const scope=this.policy.scopes[cause],tally=this.counted.get(worker)??new Map<RemoteExecutionRefusalV1,number>();
  tally.set(cause,(tally.get(cause)??0)+1);this.counted.set(worker,tally);
  if(scope==="request"||momentary)return undefined;
  const now=this.clock(),causes=this.rows.get(worker)??new Map<string,Entry>(),key=scope==="kind"?`${cause} ${kind}`:cause,before=causes.get(key);
  const streak=before!==undefined&&now<before.untilMs+before.durationMs?before.streak+1:1,durationMs=Math.min(refusalCooldownMillisecondsV1(this.policy,streak),scope==="kind"?this.policy.kindMaximumSeconds*1000:Infinity);
  const peak=scope==="class"?before!==undefined&&now<before.untilMs?Math.min(before.peakMegabytes,peakMegabytes):peakMegabytes:0;
  causes.set(key,{cause,...scope==="kind"?{kind}:{},startedMs:now,untilMs:now+durationMs,durationMs,streak,peakMegabytes:peak});this.rows.set(worker,causes);
  return {cause,scope,untilMs:now+durationMs,streak,peakMegabytes:peak};
 }

 /** 📋️ The active cool-downs of a worker that stop work of every kind. */
 active(worker:string):readonly RefusalCooldownRowV1[]{
  const now=this.clock(),rows:RefusalCooldownRowV1[]=[];
  for(const row of this.rows.get(worker)?.values()??[])if(row.kind===undefined&&now<row.untilMs)rows.push({cause:row.cause,scope:this.policy.scopes[row.cause] as "class"|"worker",untilMs:row.untilMs,streak:row.streak,peakMegabytes:row.peakMegabytes});
  return rows;
 }

 /** 🚧️ The active cool-downs that stop a request of `peakMegabytes` on the worker. */
 blocking(worker:string,peakMegabytes:number):readonly RefusalCooldownRowV1[]{
  return this.active(worker).filter(row=>row.scope==="worker"||peakMegabytes>=row.peakMegabytes);
 }

 /** 🚷️ Whether the worker is cooled down for this kind of work. */
 shunned(worker:string,kind:string):boolean{
  const now=this.clock();
  return [...this.rows.get(worker)?.values()??[]].some(row=>row.kind===kind&&now<row.untilMs);
 }

 /** ✅️ An action completed on the worker: the streaks of its kind and of every cause that is no kind cause end (the cool-downs in force run out by themselves). */
 succeed(worker:string,kind:string="unit"):void{
  const causes=this.rows.get(worker);
  if(causes===undefined)return;
  for(const row of causes.values())if(row.kind===undefined||row.kind===kind)row.streak=0;
 }

 /** 🔁️ Judges the cool-downs of a worker again by a fresh report of its machine received now: a cool-down at least `revalidateSeconds` old ends when that report says the machine admits work now (a worker-wide one) and, for a memory class, when its free memory covers the smallest refused request. The refusal flag therefore follows the machine as it is, a refused request is never held against it for longer than one report period. Returns the causes that ended. */
 revalidate(worker:string,fresh:Readonly<{admitted:boolean;freeMegabytes:number}>):readonly RemoteExecutionRefusalV1[]{
  const causes=this.rows.get(worker),ended:RemoteExecutionRefusalV1[]=[],now=this.clock();
  if(causes===undefined||!fresh.admitted)return ended;
  for(const [key,row] of causes)if(row.kind===undefined&&now<row.untilMs&&now-row.startedMs>=this.policy.revalidateSeconds*1000&&(this.policy.scopes[row.cause]==="worker"||fresh.freeMegabytes>=row.peakMegabytes)){causes.delete(key);ended.push(row.cause);}
  return ended;
 }

 /** 🔢️ How many refusals of each cause the worker answered, a cause that never came is absent; with no worker the sum over all workers. */
 counts(worker?:string):Readonly<Record<string,number>>{
  const sum:Record<string,number>={};
  for(const [name,tally] of this.counted)if(worker===undefined||name===worker)for(const [cause,count] of tally)sum[cause]=(sum[cause]??0)+count;
  return sum;
 }

 /** 🧹️ Forgets a worker that left. */
 forget(worker:string):void{this.rows.delete(worker);}
}
