import schema from "./🧬️schema/🔣️.json" with {type:"json"};

export type SidecarListenerPolicyV1={intervalMilliseconds:number;timeoutMilliseconds:number;failuresToRestart:number;announceGraceMilliseconds:number;stallMilliseconds:number};
export type SidecarListenerStateV1=Readonly<{identity:number|undefined;failures:number}>;
export type SidecarListenerInputV1=Readonly<{identity:number|undefined;active:boolean;ageMilliseconds:number;address:string|undefined;answered:boolean|undefined;stalledMilliseconds?:number}>;
export type SidecarListenerVerdictV1=Readonly<{state:SidecarListenerStateV1;action:"none"|"restart";reason?:"silent"|"unresponsive"|"stalled"}>;

export const SIDECAR_LISTENER_POLICY_V1:SidecarListenerPolicyV1=schema.definitions.Policy.const;
export type SidecarProgressPolicyV1=Readonly<{stages:readonly string[];throttleMilliseconds:number}>;
export type SidecarProgressStateV1=Readonly<{ticks:number;sentMs:number;ready:boolean}>;
export type SidecarProgressMessageV1=Readonly<{type:"progress";entries:number;ticks:number;done:boolean}>;
export const SIDECAR_PROGRESS_POLICY_V1:SidecarProgressPolicyV1=schema.definitions.Progress.const;

/** 🫀️ Decides what a cache child tells its launcher about one event of its index read and of the collection after it: every event of a progress stage counts a tick, a message goes out at most once per throttle (`ready` always), and once `ready` was seen every later message stays done. Pure.
 * @see ./🧬️schema/🔣️.json */
export function sidecarProgressSignalV1(state:SidecarProgressStateV1,event:Readonly<{stage:string;entries?:number}>,nowMs:number,policy:SidecarProgressPolicyV1=SIDECAR_PROGRESS_POLICY_V1):Readonly<{state:SidecarProgressStateV1;message:SidecarProgressMessageV1|undefined}>{
 if(!policy.stages.includes(event.stage))return {state,message:undefined};
 const ticks=state.ticks+1,ready=state.ready||event.stage==="ready",send=event.stage==="ready"||nowMs-state.sentMs>=policy.throttleMilliseconds;
 return {state:{ticks,sentMs:send?nowMs:state.sentMs,ready},message:send?{type:"progress",entries:event.entries??0,ticks,done:ready}:undefined};
}

/** 🩺️ Decides one probe round: a child that is judged (it lives, no successor is awaited) and whose address is known must answer; failures count in a row and reset on an answer or a new child; a child that never announced its address is ended after the grace. Pure.
 * @see ./🧬️schema/🔣️.json */
export function sidecarListenerVerdictV1(state:SidecarListenerStateV1,input:SidecarListenerInputV1,policy:SidecarListenerPolicyV1=SIDECAR_LISTENER_POLICY_V1):SidecarListenerVerdictV1{
 const fresh:SidecarListenerStateV1={identity:input.identity,failures:0};
 if(!input.active||input.identity===undefined)return {state:fresh,action:"none"};
 const base=state.identity===input.identity?state:fresh;
 if(input.stalledMilliseconds!==undefined&&input.stalledMilliseconds>=policy.stallMilliseconds)return {state:fresh,action:"restart",reason:"stalled"};
 if(input.address===undefined)return input.ageMilliseconds>=policy.announceGraceMilliseconds?{state:fresh,action:"restart",reason:"silent"}:{state:base,action:"none"};
 if(input.answered!==false)return {state:{identity:input.identity,failures:0},action:"none"};
 const failures=base.failures+1;
 return failures>=policy.failuresToRestart?{state:fresh,action:"restart",reason:"unresponsive"}:{state:{identity:input.identity,failures},action:"none"};
}

/** 🔔️ The notice of a restart, English and German in one line. */
export function sidecarListenerTextV1(key:"silent"|"unresponsive"|"stalled",fields:Readonly<Record<string,string|number>>):string{
 const fill=(language:"en"|"de"):string=>schema.definitions.Texts.const[language][key].replace(/\{(\w+)\}/gu,(_all,name:string)=>String(fields[name]??""));
 return `${fill("en")} / ${fill("de")}`;
}

/** 🩺️ Asks `GET /healthz` of an address; true on a 200 within the time, false on anything else. */
export async function sidecarListenerProbeV1(address:string,timeoutMilliseconds:number):Promise<boolean>{
 try{return (await fetch(new URL("/healthz",address),{signal:AbortSignal.timeout(timeoutMilliseconds)})).status===200;}catch{return false;}
}

export type SidecarListenerWatchInputV1=Readonly<{role:string;identity:()=>number|undefined;active:()=>boolean;ageMilliseconds:()=>number;address:()=>string|undefined;stalled?:()=>Readonly<{milliseconds:number;entries:number}>|undefined;end:()=>void;say:(line:string)=>void;policy?:SidecarListenerPolicyV1;probe?:(address:string,timeoutMilliseconds:number)=>Promise<boolean>}>;

/** 🩺️ Runs the probe rounds until `stop()`: the launcher of the cache role ends a child whose listener is hung, and its loop starts the next one. A round that is still waiting for an answer is not started twice.
 * @see ./🧬️schema/🔣️.json */
export function startSidecarListenerWatchV1(input:SidecarListenerWatchInputV1):Readonly<{stop():void}>{
 const policy=input.policy??SIDECAR_LISTENER_POLICY_V1,probe=input.probe??sidecarListenerProbeV1;
 let state:SidecarListenerStateV1={identity:undefined,failures:0},running=false;
 const round=async():Promise<void>=>{
  if(running)return;running=true;
  try{
   const identity=input.identity(),address=input.address(),active=input.active();
   const answered=active&&identity!==undefined&&address!==undefined?await probe(address,policy.timeoutMilliseconds):undefined;
   const stall=active?input.stalled?.():undefined,verdict=sidecarListenerVerdictV1(state,{identity,active:active&&input.identity()===identity,ageMilliseconds:input.ageMilliseconds(),address,answered,...stall===undefined?{}:{stalledMilliseconds:stall.milliseconds}},policy);
   state=verdict.state;
   if(verdict.action==="restart"){
    input.say(sidecarListenerTextV1(verdict.reason!,{role:input.role,url:address??"",failures:policy.failuresToRestart,entries:stall?.entries??0,seconds:Math.round(verdict.reason==="silent"?policy.announceGraceMilliseconds/1000:verdict.reason==="stalled"?(stall?.milliseconds??0)/1000:policy.failuresToRestart*policy.intervalMilliseconds/1000)}));
    input.end();
   }
  }catch{}finally{running=false;}
 };
 const timer=setInterval(()=>{void round();},policy.intervalMilliseconds);timer.unref();
 return Object.freeze({stop(){clearInterval(timer);}});
}
