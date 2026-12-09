import { refuseBuildV1 } from "../../../../📖️texts/🟦️.ts";
import{GRAPH_MEMORY_POLICY_V1}from"../../../../🧠️memory/🟨️.mjs";
import schema from"../🧬️schema/🔣️.json"with{type:"json"};

const policy=schema.definitions.Policy.const,MiB=1048576;

/** 🛡️ The cases of the memory bound of the fleet publication, language-agnostic.
 * @see ../🧬️schema/🔣️.json */
export const PUBLISH_BOUND_CASES_V1=schema.definitions.PublishBoundCases.const;

/** 📏️ The resident megabytes the publication may reach: `publishCeilingBasisPoints` of the plan ceiling the host names for this process, `Infinity` where none is named or the name is no number.
 * @see ../🧬️schema/🔣️.json */
export function publishLimitMegabytesV1(environment:Readonly<Record<string,string|undefined>>):number{
 const named=Number(environment[GRAPH_MEMORY_POLICY_V1.planCeilingEnvironment]);
 return Number.isFinite(named)&&named>0?Math.floor(named*policy.publishCeilingBasisPoints/10000):Infinity;
}

/** 🛡️ The memory bound of one publication to the fleet: the publication starts while `room()` holds, `check()` throws and `signal` aborts the moment the resident size reaches the limit (a timer samples it as well, so a wait inside a network call is bound too), `arm()` starts the sampler (the bound judges the publication, never the read before it) and `stop()` ends it. The fleet is a side effect for other machines: a bound that was reached ends the publication, never the read.
 * @see ./🧪️tests/🟦️.ts */
export function publishBoundV1(input:Readonly<{environment:Readonly<Record<string,string|undefined>>;signal?:AbortSignal;resident?:()=>number}>):Readonly<{signal:AbortSignal;limitMegabytes:number;room():boolean;residentMegabytes():number;arm():void;check():void;stop():void}>{
 const limit=publishLimitMegabytesV1(input.environment),resident=input.resident??(()=>process.memoryUsage().rss),controller=new AbortController(),megabytes=()=>Math.round(resident()/MiB);
 let checkedAt=-Infinity,armed=false,timer:ReturnType<typeof setInterval>|undefined;
 const check=():void=>{
  input.signal?.throwIfAborted();
  if(controller.signal.aborted)throw controller.signal.reason;
  if(!armed)return;
  const at=performance.now();
  if(at-checkedAt<policy.publishCheckMilliseconds)return;
  checkedAt=at;
  if(megabytes()>=limit)controller.abort(Object.assign(refuseBuildV1("failed","graph.the-publication-reached-mb-of-mb",{megabytes:String(megabytes()),limit:String(limit)}),{code:"publish-bound"}));
  if(controller.signal.aborted)throw controller.signal.reason;
 };
 const arm=():void=>{if(armed)return;armed=true;if(Number.isFinite(limit)){timer=setInterval(()=>{try{check();}catch{}},policy.publishSampleMilliseconds);timer.unref?.();}};
 return Object.freeze({signal:input.signal===undefined?controller.signal:AbortSignal.any([input.signal,controller.signal]),limitMegabytes:limit,room:()=>megabytes()<limit,residentMegabytes:megabytes,arm,check,stop:()=>{if(timer!==undefined)clearInterval(timer);timer=undefined;}});
}
