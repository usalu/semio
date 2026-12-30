import schema from "./🧬️schema/🔣️.json" with {type:"json"};

/** 💥️ How many failures in a row pause a worker, for how long, and the status codes that say a job was not run.
 * @see ./🧬️schema/🔣️.json */
export const FAILING_WORKERS_POLICY_V1=schema.definitions.Policy.const;

type EntryV1=Readonly<{inRow:number;round:number;untilMs:number}>;

/** 💥️ Remembers which workers fail one job after the other, so that a broken machine that fails fast does not draw every next job. Counts rounds, not failures: what fails while the pause lasts was placed before it. Pure bookkeeping over an injected clock. */
export class FailingWorkersV1{
 private readonly rows=new Map<string,EntryV1>();
 private readonly clock:()=>number;
 private readonly policy:Readonly<{inRow:number;baseSeconds:number;maximumSeconds:number;codes:readonly number[]}>;
 constructor(clock:()=>number,policy:Readonly<{inRow:number;baseSeconds:number;maximumSeconds:number;codes:readonly number[]}>=FAILING_WORKERS_POLICY_V1){this.clock=clock;this.policy=policy;}

 /** ➕️ Records that `worker`, one of `machines`, handed a job back with the status `code`; answers the seconds of the pause that this failure opened, else `undefined`. */
 fail(worker:string,code:number,machines:number):number|undefined{
  if(!this.policy.codes.includes(code))return undefined;
  const now=this.clock(),before=this.rows.get(worker)??{inRow:0,round:0,untilMs:0};
  if(now<before.untilMs)return undefined;
  const inRow=before.inRow+1;
  if(before.round===0&&inRow<this.policy.inRow){this.rows.set(worker,{...before,inRow});return undefined;}
  const failing=[...this.rows].filter(([name,row])=>name!==worker&&row.round>0).length+1,shared=machines>1&&2*failing>=machines,seconds=shared?this.policy.baseSeconds:Math.min(this.policy.maximumSeconds,this.policy.baseSeconds*2**before.round);
  this.rows.set(worker,{inRow,round:shared?1:before.round+1,untilMs:now+seconds*1000});
  return seconds;
 }

 /** ⏳️ The pause of a worker that lasts now: its end and its round. */
 pause(worker:string):Readonly<{untilMs:number;round:number}>|undefined{const row=this.rows.get(worker);return row!==undefined&&this.clock()<row.untilMs?{untilMs:row.untilMs,round:row.round}:undefined;}

 /** 🚷️ The workers that are offered no job now. */
 held():readonly string[]{const now=this.clock();return [...this.rows].filter(([,row])=>now<row.untilMs).map(([worker])=>worker);}

 /** ✅️ A job ran on `worker`: it works. */
 succeed(worker:string):void{this.rows.delete(worker);}

 /** 🧹️ Forgets a worker that left; one that comes back under another name starts anew. */
 forget(worker:string):void{this.rows.delete(worker);}
}
