import type {RemoteExecutionRefusalV1} from "../../🟦️.ts";

/** 🧊️ What the cool-down of one refusal cause covers: only the refused request (`request`), the requests that need at least as much memory as the refused one (`class`) or every request (`worker`); the table is the policy `server.refusalScopes`. */
export type RefusalScopeV1="request"|"class"|"worker";

/** 📐️ The bounds of the cool-downs: the first one, its cap, the growth per refusal in a row, the wait before a request asks a worker that was behind again, the age at which a fresh report of the worker may end a cool-down, and the scope of every cause. */
export type RefusalCooldownPolicyV1=Readonly<{baseSeconds:number;maximumSeconds:number;factor:number;replicaWaitSeconds:number;revalidateSeconds:number;scopes:Readonly<Record<RemoteExecutionRefusalV1,RefusalScopeV1>>}>;

/** 🧊️ One active cool-down of a worker: its cause, scope, the end, how many refusals for the cause came in a row and the smallest peak of the refused requests (a class cool-down lets smaller requests through). */
export type RefusalCooldownRowV1=Readonly<{cause:RemoteExecutionRefusalV1;scope:Exclude<RefusalScopeV1,"request">;untilMs:number;streak:number;peakMegabytes:number}>;

type Entry={startedMs:number;untilMs:number;durationMs:number;streak:number;peakMegabytes:number};

/** ⏳️ The length of the cool-down after the `streak`-th refusal in a row: the base grown by the factor per further refusal and cut at the cap. Pure. */
export function refusalCooldownMillisecondsV1(policy:Pick<RefusalCooldownPolicyV1,"baseSeconds"|"maximumSeconds"|"factor">,streak:number):number{
 return Math.min(policy.maximumSeconds,policy.baseSeconds*policy.factor**Math.max(0,streak-1))*1000;
}

/** 🧊️ The cool-downs of the workers, per worker and per cause. A refusal that names the request (the replica was behind, the file differed) cools nothing down: the scheduler holds that request off the worker for the replica wait instead. Any other refusal cools the worker down for its cause only, for as long as the back-off of its streak says (a further refusal for the same cause within one more period of the end continues the streak, a quiet period or an action that completed ends it), and a class cause lets requests through that need less memory than the refused one. Pure bookkeeping over an injected clock. */
export class RefusalCooldownsV1{
 private readonly rows=new Map<string,Map<RemoteExecutionRefusalV1,Entry>>();
 private readonly counted=new Map<string,Map<RemoteExecutionRefusalV1,number>>();
 readonly policy: RefusalCooldownPolicyV1;
 private readonly clock: ()=>number;
 constructor(policy:RefusalCooldownPolicyV1,clock:()=>number){ this.policy=policy;this.clock=clock;}

 /** 🧊️ Records a refusal; returns the cool-down it started or extended, `undefined` for a cause that only names the request and for a `momentary` refusal (a gate action refused for the momentary memory state of the machine: counted, never cooled down, its next report says whether the state is over). */
 refuse(worker:string,cause:RemoteExecutionRefusalV1,peakMegabytes:number,momentary:boolean=false):RefusalCooldownRowV1|undefined{
  const scope=this.policy.scopes[cause],tally=this.counted.get(worker)??new Map<RemoteExecutionRefusalV1,number>();
  tally.set(cause,(tally.get(cause)??0)+1);this.counted.set(worker,tally);
  if(scope==="request"||momentary)return undefined;
  const now=this.clock(),causes=this.rows.get(worker)??new Map<RemoteExecutionRefusalV1,Entry>(),before=causes.get(cause);
  const streak=before!==undefined&&now<before.untilMs+before.durationMs?before.streak+1:1,durationMs=refusalCooldownMillisecondsV1(this.policy,streak);
  const peak=scope==="class"?before!==undefined&&now<before.untilMs?Math.min(before.peakMegabytes,peakMegabytes):peakMegabytes:0;
  causes.set(cause,{startedMs:now,untilMs:now+durationMs,durationMs,streak,peakMegabytes:peak});this.rows.set(worker,causes);
  return {cause,scope,untilMs:now+durationMs,streak,peakMegabytes:peak};
 }

 /** 📋️ The active cool-downs of a worker. */
 active(worker:string):readonly RefusalCooldownRowV1[]{
  const now=this.clock(),rows:RefusalCooldownRowV1[]=[];
  for(const [cause,row] of this.rows.get(worker)??[])if(now<row.untilMs)rows.push({cause,scope:this.policy.scopes[cause] as "class"|"worker",untilMs:row.untilMs,streak:row.streak,peakMegabytes:row.peakMegabytes});
  return rows;
 }

 /** 🚧️ The active cool-downs that stop a request of `peakMegabytes` on the worker. */
 blocking(worker:string,peakMegabytes:number):readonly RefusalCooldownRowV1[]{
  return this.active(worker).filter(row=>row.scope==="worker"||peakMegabytes>=row.peakMegabytes);
 }

 /** ✅️ An action completed on the worker: its streaks end (the cool-downs in force run out by themselves). */
 succeed(worker:string):void{
  const causes=this.rows.get(worker);
  if(causes===undefined)return;
  for(const row of causes.values())row.streak=0;
 }

 /** 🔁️ Judges the cool-downs of a worker again by a fresh report of its machine received now: a cool-down at least `revalidateSeconds` old ends when that report says the machine admits work now (a worker-wide one) and, for a memory class, when its free memory covers the smallest refused request. The refusal flag therefore follows the machine as it is, a refused request is never held against it for longer than one report period. Returns the causes that ended. */
 revalidate(worker:string,fresh:Readonly<{admitted:boolean;freeMegabytes:number}>):readonly RemoteExecutionRefusalV1[]{
  const causes=this.rows.get(worker),ended:RemoteExecutionRefusalV1[]=[],now=this.clock();
  if(causes===undefined||!fresh.admitted)return ended;
  for(const [cause,row] of causes)if(now<row.untilMs&&now-row.startedMs>=this.policy.revalidateSeconds*1000&&(this.policy.scopes[cause]==="worker"||fresh.freeMegabytes>=row.peakMegabytes)){causes.delete(cause);ended.push(cause);}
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
