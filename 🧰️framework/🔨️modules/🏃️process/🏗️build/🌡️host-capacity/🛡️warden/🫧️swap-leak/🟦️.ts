import schema from "./🧬️schema/🔣️.json";

export type SwapLeakPolicyV1=Readonly<typeof schema.policy>;
export type SwapLeakHolderV1=Readonly<{pid:number;command:string;compressedMegabytes:number;class:"own"|"foreign";ageSeconds:number;cpuBasisPoints:number}>;
export type SwapLeakHostV1=Readonly<{origin:string;swapUsedMegabytes:number;swapOutMegabytesPerSecond:number;ownedShareBasisPoints:number|null;staleSeconds:number;leakSeconds:number;holders:readonly SwapLeakHolderV1[]}>;
export type SwapLeakFindingV1=Readonly<{id:"swap-leak-own"|"swap-leak-foreign"|"swap-leak-reboot";pid:number|null;command:string|null;megabytes:number;text:Readonly<{en:string;de:string}>}>;
export type SwapLeakV1=Readonly<{leak:boolean;stopStage:false;restart:readonly number[];findings:readonly SwapLeakFindingV1[]}>;

export const SWAP_LEAK_POLICY_V1:SwapLeakPolicyV1=Object.freeze(schema.policy);

const fill=(text:Readonly<{en:string;de:string}>,values:Readonly<Record<string,string|number>>):Readonly<{en:string;de:string}>=>Object.freeze({en:text.en.replace(/\{(\w+)\}/g,(_,key:string)=>String(values[key])),de:text.de.replace(/\{(\w+)\}/g,(_,key:string)=>String(values[key]))});

/** 🫧️ The swap-leak rule: a host whose swap is stale and not ours is never relieved by ending a stage, so the rule names its top holders, restarts the own idle ones through the mesh heal, reports the foreign ones and asks for a machine restart when nothing of ours holds the swap. A pure function that every language ports as written.
 * @see ./🧬️schema/🔣️.json
 * @see ../🧪️tests/🫧️swap-leak/🟦️.test.ts */
export function decideSwapLeakV1(policy:SwapLeakPolicyV1,host:SwapLeakHostV1):SwapLeakV1{
 const stale=host.swapUsedMegabytes>=policy.minimumSwapMegabytes&&host.ownedShareBasisPoints!==null&&host.ownedShareBasisPoints<policy.ownedShareBasisPoints&&host.swapOutMegabytesPerSecond<policy.staleSwapOutMegabytesPerSecond&&host.staleSeconds>=policy.staleSeconds;
 if(!stale)return Object.freeze({leak:false,stopStage:false,restart:Object.freeze([]),findings:Object.freeze([])});
 const top=[...host.holders].sort((left,right)=>right.compressedMegabytes-left.compressedMegabytes||left.pid-right.pid).slice(0,policy.holderLimit),idle=(holder:SwapLeakHolderV1):boolean=>holder.class==="own"&&holder.ageSeconds>=policy.idleAfterSeconds&&holder.cpuBasisPoints<policy.idleCpuBasisPoints;
 const findings:SwapLeakFindingV1[]=top.flatMap((holder):SwapLeakFindingV1[]=>idle(holder)?[{id:"swap-leak-own",pid:holder.pid,command:holder.command,megabytes:holder.compressedMegabytes,text:fill(schema.texts.own,{command:holder.command,idle:holder.ageSeconds,megabytes:holder.compressedMegabytes,origin:host.origin})}]:holder.class==="foreign"?[{id:"swap-leak-foreign",pid:holder.pid,command:holder.command,megabytes:holder.compressedMegabytes,text:fill(schema.texts.foreign,{command:holder.command,megabytes:holder.compressedMegabytes,origin:host.origin})}]:[]);
 const restart=top.filter(idle).map(holder=>holder.pid);
 if(restart.length===0&&host.swapUsedMegabytes>=policy.rebootSwapMegabytes&&host.leakSeconds>=policy.rebootAfterSeconds)findings.push({id:"swap-leak-reboot",pid:null,command:null,megabytes:host.swapUsedMegabytes,text:fill(schema.texts.reboot,{origin:host.origin,swap:host.swapUsedMegabytes})});
 return Object.freeze({leak:true,stopStage:false,restart:Object.freeze(restart),findings:Object.freeze(findings)});
}
