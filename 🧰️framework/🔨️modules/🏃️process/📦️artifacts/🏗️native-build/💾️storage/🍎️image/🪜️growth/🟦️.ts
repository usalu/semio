import schema from"./🧬️schema/🔣️.json" with { type: "json" };
import{nativeImageVolumeScaledBytesV1,appendNativeImageShardEventV1,nativeImageHostFloorBytesV1,nativeImageShardCapBytesV1,nativeImageShardCommittedBytesV1,nativeImageShardFoldV1,nativeImageShardHomeLayoutV1,nativeImageShardLayoutV1,nativeImageShardSizedBytesV1,nativeImageShardWantBytesV1,readNativeImageShardLedgerV1,NATIVE_IMAGE_SHARD_V1,type NativeImageShardLayoutV1,type NativeImageShardLifecycleV1,type NativeImageShardRuleV1}from"../🧩️shard/🟦️.ts";
import{nativeImageDetachBusyV1}from"../🔁️detach/🟦️.ts";
import{nativeImageClampV1,nativeImageShrinkV1}from"../🪫️relief/🟦️.ts";
const protocol=schema.definitions.Protocol.const,shard=NATIVE_IMAGE_SHARD_V1,align=shard.alignBytes;
type LockV1=<T>(body:()=>Promise<T>)=>Promise<T>;
/** 🪜️ Names the closed protocol of growing an image and sizing a new lane image.
 * @see ./🧬️schema/🔣️.json */
export const NATIVE_IMAGE_GROWTH_V1=protocol;
/** 🧭️ How a platform stretches an image: `detached` only while nothing holds it (macOS, the only platform with a mounted image: measured, an attached image refuses with status 35 or `Resource busy`), `unsupported` elsewhere. */
export function nativeImageGrowthModeV1(platform:string):"detached"|"unsupported"{
 return(protocol.modes as Readonly<Record<string,"detached">>)[platform]??"unsupported";
}
const alignDown=(value:number)=>Math.floor(value/align)*align;
/** 🪞️ What one image does next: nothing, grow to `targetBytes`, `wait` for a quiet moment (a detached platform and a holder), or be `refused`. */
export type NativeImageGrowthPlanV1=Readonly<{action:"none"|"grow"|"wait"|"refused";mode:"detached"|"unsupported";reason:"unsupported"|"at-cap"|"below-threshold"|"enough"|"host-short"|"budget"|"held"|"ok";targetBytes:number;deltaBytes:number}>;
/** 📈️ Decides the growth of one image from its numbers: it never shrinks (the target is above the capacity, which is at least what is used), never passes the platform cap, only starts when the peak of used and measured bytes reaches `growAtPercent` of the capacity, aims at the peak plus the rule's headroom, and is cut down to what the host can give (a share of its free bytes, the larger envelope plus the initial extent, and `hostKeepBytes` that stay free afterwards, never below the protocol's keep nor above its maximum) and to the room the commitment budget leaves; a part of the wanted growth is still growth. A detached platform whose image is held answers `wait` with the target it will take. Pure and language-agnostic.
 * @see ./🧪️tests/🐍️.py */
export function nativeImageGrowthPlanV1(platform:string,rule:Pick<NativeImageShardRuleV1,"maximumImageBytes"|"volumeBytes"|"headroomPercent">,facts:Readonly<{capacityBytes:number;usedBytes:number;measuredBytes?:number;hostFreeBytes:number;hostKeepBytes?:number;budgetRoomBytes?:number;held:boolean}>):NativeImageGrowthPlanV1{
 const mode=nativeImageGrowthModeV1(platform),no=(action:NativeImageGrowthPlanV1["action"],reason:NativeImageGrowthPlanV1["reason"],targetBytes=facts.capacityBytes):NativeImageGrowthPlanV1=>Object.freeze({action,mode,reason,targetBytes,deltaBytes:targetBytes-facts.capacityBytes});
 if(mode==="unsupported")return no("refused","unsupported");
 const base=alignDown(nativeImageShardCapBytesV1(platform,rule)),platformCap=alignDown(nativeImageShardCapBytesV1(platform,{volumeBytes:rule.volumeBytes})),growth=shard.volume.hostGrowth,extra=Math.min(growth.maximumBytes,Math.max(growth.minimumBytes,Math.floor(facts.hostFreeBytes*growth.shareBasisPoints/10000)));
 const cap=facts.capacityBytes>=platformCap&&facts.capacityBytes>=base?Math.max(base,alignDown(Math.min(growth.imageMaximumBytes,nativeImageVolumeScaledBytesV1(shard.volume.imageMaximum,rule.volumeBytes),rule.maximumImageBytes??Infinity,facts.capacityBytes+extra))):base;
 if(facts.capacityBytes>=cap)return no("none","at-cap");
 const peak=Math.max(facts.usedBytes,facts.measuredBytes??0);
 if(peak*100<facts.capacityBytes*protocol.growAtPercent)return no("none","below-threshold");
 const wanted=Math.min(cap,nativeImageShardWantBytesV1(rule,peak));
 if(wanted<=facts.capacityBytes)return no("none","enough");
 const keep=Math.min(protocol.hostKeepMaximumBytes,Math.max(protocol.hostKeepBytes,facts.hostKeepBytes??0)),share=Math.max(0,facts.hostFreeBytes-nativeImageHostFloorBytesV1(rule.volumeBytes)),left=facts.hostFreeBytes-keep-protocol.initialBytes;
 const allowed=alignDown(Math.max(0,Math.min(share,left))),budget=facts.budgetRoomBytes===undefined?Infinity:alignDown(Math.max(0,facts.budgetRoomBytes));
 if(allowed<align)return no("refused","host-short");
 if(budget<align)return no("refused","budget");
 const target=Math.min(wanted,facts.capacityBytes+allowed,facts.capacityBytes+budget);
 return facts.held?no("wait","held",target):no("grow","ok",target);
}
/** 🧮️ The sizing of a new lane image from the lanes measured so far: the high percentile of their sizes (at least `floorBytes`) is the least a lane image must hold (the gate that refuses a host with too little room), the preferred size keeps the rule's own headroom around the larger of the declared need and the largest lane, so a host with room is born exactly as before while a small host that can hold the measured need no longer waits for room it does not need. `rule` is the rule to give the birth, `measuredNeedBytes` its preferred need; the rule is the given one when nothing was measured. A need above what the cap holds with its headroom is cut to that (`platform` known): the image is then born at the cap instead of being refused for a size it can never have. Pure and language-agnostic.
 * @see ./🧪️tests/🐍️.py */
export function nativeImageLaneSizingV1(rule:NativeImageShardRuleV1,root:number,samples:readonly number[],platform?:string):Readonly<{rule:NativeImageShardRuleV1;measuredNeedBytes:number|undefined;needBytes:number|undefined}>{
 const sorted=samples.filter(value=>Number.isFinite(value)&&value>0).sort((a,b)=>a-b),declared=rule.roots[root];
 if(sorted.length===0||declared===undefined)return Object.freeze({rule,measuredNeedBytes:undefined,needBytes:undefined});
 const sizing=protocol.laneSizing,cap=platform===undefined?Infinity:nativeImageShardSizedBytesV1(platform,rule,{needBytes:nativeImageShardCapBytesV1(platform,rule)}),reach=platform===undefined?Infinity:Math.floor(cap*100/(100+sizing.headroomPercent)),needBytes=Math.min(reach,Math.max(sizing.floorBytes,sorted[Math.max(0,Math.ceil(sorted.length*sizing.percentileBasisPoints/10000)-1)]!));
 const roots=rule.roots.map((row,index)=>index===root?{...row,needBytes}:row),preferred=Math.ceil(Math.max(declared.needBytes,sorted[sorted.length-1]!)*(100+rule.headroomPercent)/(100+sizing.headroomPercent));
 return Object.freeze({rule:Object.freeze({...rule,headroomPercent:sizing.headroomPercent,roots}),measuredNeedBytes:preferred,needBytes});
}
/** 💬️ Renders one closed growth message in one language. */
export function nativeImageGrowthTextV1(language:"en"|"de",key:keyof typeof protocol.messages,values:Readonly<Record<string,string|number>>):string{
 return protocol.messages[key][language].replace(/\{(\w+)\}/gu,(_,name:string)=>String(values[name]??""));
}
/** 🧾️ What one planned growth of a shard answered. */
export type NativeImageShardGrowthOutcomeV1=Readonly<{kind:"grown";capacityBytes:number}|{kind:"none"|"wait"|"refused";reason:NativeImageGrowthPlanV1["reason"]|"busy"}>;
/** 🛗️ Grows the image of one shard by its plan while builds may run: the plan (never below what is used, within the cap, the host keep and the commitment budget) decides, a detached platform takes the exclusive nonwaiting lease of the image first (`lease` answers `undefined` while a holder has it: `wait`, nothing changes), counts the processes that keep files open on it (`holders`: any is `wait` at once, a detach would only retry for minutes) and a busy detach is `wait` as well (the image is mounted again whatever happens) ; the growth is logged only after it happened. @see ../📈️grow/🟦️.ts */
export async function growNativeImageShardPlannedV1(given:Readonly<{directory:string;rule:NativeImageShardRuleV1;platform:string;id:string;measure(layout:NativeImageShardLayoutV1):Readonly<{usedBytes:number;hostFreeBytes:number}>|undefined;measuredNeedBytes?:()=>number|undefined;budgetBytes?:()=>number|undefined;hostRoomBytes?:()=>number|undefined;hostKeepBytes?:()=>number|undefined;lease?(layout:NativeImageShardLayoutV1):Promise<(()=>void)|undefined>;holders?(layout:NativeImageShardLayoutV1):Promise<number>;now:()=>number;lifecycle:NativeImageShardLifecycleV1;lock:LockV1;check?:()=>void}>):Promise<NativeImageShardGrowthOutcomeV1>{
 return given.lock(async()=>{
  const live=nativeImageShardFoldV1(readNativeImageShardLedgerV1(given.directory)),record=live.get(given.id);if(record===undefined)return{kind:"none",reason:"at-cap"}as const;
  const layout=nativeImageShardLayoutV1(given.directory,record),facts=given.measure(layout);if(facts===undefined)return{kind:"none",reason:"below-threshold"}as const;
  const budget=given.budgetBytes?.(),hostRoom=given.hostRoomBytes?.(),room=budget===undefined&&hostRoom===undefined?undefined:Math.min(budget===undefined?Infinity:budget-nativeImageShardCommittedBytesV1(live,record.root),hostRoom??Infinity),measured=given.measuredNeedBytes?.(),keep=given.hostKeepBytes?.();
  const plan=nativeImageGrowthPlanV1(given.platform,given.rule,{capacityBytes:record.capacityBytes,usedBytes:facts.usedBytes,hostFreeBytes:facts.hostFreeBytes,held:false,...measured===undefined?{}:{measuredBytes:measured},...keep===undefined?{}:{hostKeepBytes:keep},...room===undefined?{}:{budgetRoomBytes:room}});
  if(plan.action!=="grow")return{kind:plan.action==="wait"?"wait":plan.action==="none"?"none":"refused",reason:plan.reason}as const;
  let release:(()=>void)|undefined;
  if(given.lease!==undefined){release=await given.lease(layout);if(release===undefined)return{kind:"wait",reason:"held"}as const;}
  try{
   given.check?.();
   if(given.holders!==undefined&&await given.holders(layout)>0)return{kind:"wait",reason:"busy"}as const;
   await given.lifecycle.resize(layout,plan.targetBytes,nativeImageShardHomeLayoutV1(given.directory));
  }catch(error){if(nativeImageDetachBusyV1(error))return{kind:"wait",reason:"busy"}as const;throw error;}
  finally{release?.();}
  appendNativeImageShardEventV1(given.directory,{type:"grown",id:given.id,capacityBytes:plan.targetBytes,atMs:given.now()});
  return{kind:"grown",capacityBytes:plan.targetBytes}as const;
 });
}

/** 🧾️ What one planned shrink of a shard answered: it `shrunk` from a capacity to a smaller one holding `usedBytes`, nothing needed shrinking (`none`), or the image is held (`wait`). */
export type NativeImageShardShrinkOutcomeV1=Readonly<{kind:"shrunk";fromBytes:number;capacityBytes:number;usedBytes:number}|{kind:"none"}|{kind:"wait";reason:"held"|"busy"}>;
/** 📉️ Shrinks the image of one shard in place when the host clamps it: its filesystem reports (almost) nothing available (`available`, the `statfs` of its mount) although it holds room inside, and its declaration exceeds the capacity it is sized for, so the host cannot back it and every write answers `ENOSPC`. The content stays: the image is detached when nobody holds it (`lease`, `holders`, a busy detach all answer `wait` and change nothing), resized to `nativeImageShrinkV1`'s target, mounted again whatever happens and the new capacity is logged only after it happened.
 * @see ../🪫️relief/🟦️.ts */
export async function shrinkNativeImageShardPlannedV1(given:Readonly<{directory:string;rule:NativeImageShardRuleV1;platform:string;id:string;measure(layout:NativeImageShardLayoutV1):Readonly<{usedBytes:number;hostFreeBytes:number}>|undefined;available(layout:NativeImageShardLayoutV1):number|undefined;measuredNeedBytes?:()=>number|undefined;lease?(layout:NativeImageShardLayoutV1):Promise<(()=>void)|undefined>;holders?(layout:NativeImageShardLayoutV1):Promise<number>;now:()=>number;lifecycle:NativeImageShardLifecycleV1;lock:LockV1;check?:()=>void}>):Promise<NativeImageShardShrinkOutcomeV1>{
 if(nativeImageGrowthModeV1(given.platform)!=="detached")return{kind:"none"};
 return given.lock(async()=>{
  const record=nativeImageShardFoldV1(readNativeImageShardLedgerV1(given.directory)).get(given.id);if(record===undefined)return{kind:"none"}as const;
  const layout=nativeImageShardLayoutV1(given.directory,record),facts=given.measure(layout),available=given.available(layout);if(facts===undefined||available===undefined)return{kind:"none"}as const;
  const sized=nativeImageShardSizedBytesV1(given.platform,given.rule,{needBytes:given.rule.roots[record.root]!.needBytes,measuredBytes:Math.max(facts.usedBytes,given.measuredNeedBytes?.()??0)});
  const plan=nativeImageShrinkV1({capacityBytes:record.capacityBytes,usedBytes:facts.usedBytes,sizedBytes:sized,clamped:nativeImageClampV1({capacityBytes:record.capacityBytes,usedBytes:facts.usedBytes,availableBytes:available}).clamped});
  if(!plan.shrink)return{kind:"none"}as const;
  let release:(()=>void)|undefined;
  if(given.lease!==undefined){release=await given.lease(layout);if(release===undefined)return{kind:"wait",reason:"held"}as const;}
  try{
   given.check?.();
   if(given.holders!==undefined&&await given.holders(layout)>0)return{kind:"wait",reason:"busy"}as const;
   await given.lifecycle.resize(layout,plan.targetBytes,nativeImageShardHomeLayoutV1(given.directory));
  }catch(error){if(nativeImageDetachBusyV1(error))return{kind:"wait",reason:"busy"}as const;throw error;}
  finally{release?.();}
  appendNativeImageShardEventV1(given.directory,{type:"shrunk",id:given.id,capacityBytes:plan.targetBytes,atMs:given.now()});
  return{kind:"shrunk",fromBytes:record.capacityBytes,capacityBytes:plan.targetBytes,usedBytes:facts.usedBytes}as const;
 });
}
