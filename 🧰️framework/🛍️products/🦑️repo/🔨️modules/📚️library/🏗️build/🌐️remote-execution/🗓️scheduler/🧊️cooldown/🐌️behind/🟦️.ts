import schema from "./🧬️schema/🔣️.json" with {type:"json"};

/** 🐌️ The pauses of a worker that is behind and the causes that say so.
 * @see ./🧬️schema/🔣️.json */
export const BEHIND_WORKERS_POLICY_V1=schema.definitions.Policy.const;

type EntryV1=Readonly<{worker:string;untilMs:number;count:number;code:string|undefined}>;

/** 🐌️ Remembers for each requester which workers are behind it, so that not every new job meets the same outdated machine again. A worker is asked again as soon as it reports another code generation, else after its pause, which doubles with every further refusal; a job that completes there ends the memory. Pure bookkeeping over an injected clock. */
export class BehindWorkersV1{
 private readonly rows=new Map<string,Map<string,EntryV1>>();
 private readonly clock:()=>number;
 private readonly policy:Readonly<{baseSeconds:number;maximumSeconds:number;causes:readonly string[]}>;
 constructor(clock:()=>number,policy:Readonly<{baseSeconds:number;maximumSeconds:number;causes:readonly string[]}>=BEHIND_WORKERS_POLICY_V1){this.clock=clock;this.policy=policy;}

 /** ➕️ Records a refusal of `worker`, which runs `code`, for a job of `requester`; a cause that is no lag is ignored. */
 refuse(worker:string,requester:string,cause:string,code:string|undefined):void{
  if(!this.policy.causes.includes(cause))return;
  const held=this.rows.get(requester)??new Map<string,EntryV1>(),count=(held.get(worker)?.code===code?held.get(worker)?.count??0:0)+1;
  held.set(worker,{worker,count,code,untilMs:this.clock()+Math.min(this.policy.maximumSeconds,this.policy.baseSeconds*2**(count-1))*1000});
  this.rows.set(requester,held);
 }

 /** 🚷️ The workers a job of `requester` is not offered to now; `codeOf` answers the code generation a worker reports. */
 held(requester:string,codeOf:(worker:string)=>string|undefined):readonly string[]{
  const now=this.clock();
  return [...this.rows.get(requester)?.values()??[]].filter(row=>now<row.untilMs&&codeOf(row.worker)===row.code).map(row=>row.worker);
 }

 /** ✅️ A job of `requester` completed on `worker`: it is not behind any more. */
 succeed(worker:string,requester:string):void{this.rows.get(requester)?.delete(worker);}

 /** 🧹️ Forgets a worker that left. */
 forget(worker:string):void{for(const held of this.rows.values())held.delete(worker);}
}
