/** 💽️ What a stopped stage teaches about the disk it needs: the disk guard ends a stage before the disk is full, and what the stage had written by then is the least a whole run needs.
 * @see ./🧬️schema/🔣️.json
 * @see ./🧪️vectors.json
 * @see ./🐍️.py the independent model */
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

const policy=schema.definitions.Policy.const;

/** 🧾️ The facts of a finished stage run that this rule reads. */
export type ReadyStoppedRunV1=Readonly<{stage:string;outcome:string;growthMegabytes?:number|null;stopBy?:Readonly<{reason:string}>}>;

/** 📈️ The megabytes a stage must find free after its supervisor stopped it: the largest growth of the stopped runs since its last success, times `factor`, and at least that growth above the floor of the disk guard. `null` when no such run exists: a success proves the need anew. Pure.
 * @see ./🧪️tests/🟦️.ts */
export function readyStoppedNeedV1(stage:string,runs:readonly ReadyStoppedRunV1[],factor:number,floorMegabytes:number):number|null{
 let most:number|null=null;
 for(const run of runs){
  if(run.stage!==stage)continue;
  if(run.outcome==="ok")most=null;
  else if(run.outcome===policy.outcome&&run.stopBy?.reason===policy.reason&&typeof run.growthMegabytes==="number"&&run.growthMegabytes>0)most=Math.max(most??0,run.growthMegabytes);
 }
 return most===null?null:Math.ceil(Math.max(most*factor,most+floorMegabytes));
}

/** 🗣️ Whether a refusal stays visible while the worker is ready and only its refresh waits for disk space. Pure. */
export const readyDiskRefusalStaysV1=(code:string):boolean=>(policy.keptRefusals as readonly string[]).includes(code);
