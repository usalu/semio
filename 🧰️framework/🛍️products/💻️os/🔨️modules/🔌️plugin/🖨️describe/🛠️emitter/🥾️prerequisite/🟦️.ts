import {DESCRIPTOR_EMITTER_BUILD_TARGET_V1} from "../🌡️freshness/🟦️.ts";

/** 🔐️ Names the lease that lets one of several concurrent component builds republish the emitter; a `tools:` singleton, taken before any store, so it never waits under a higher rank.
 * @see ../../../../../../../🔨️modules/🏃️process/🔒️leases/🧭️order/🔣️policy.json */
export function descriptorEmitterPrerequisiteResourceV1(intent:Readonly<{mode:string;platform:string}>):string{return `tools:descriptor-emitter:${intent.mode}:${intent.platform}`;}

export type DescriptorEmitterStateV1=Readonly<{kind:"fresh"}|{kind:"missing"}|{kind:"stale";changed:number;first:string}|{kind:"unreadable";reason:string}>;
export type DescriptorEmitterPrerequisitePortsV1=Readonly<{
 inspect():Promise<DescriptorEmitterStateV1>;
 publish(publishing:(body:()=>Promise<void>)=>Promise<void>):Promise<void>;
 serialize<T>(body:()=>Promise<T>):Promise<T>;
 trySerialize?(body:()=>Promise<void>):Promise<boolean>;
 report(line:string):void;
 signal?:AbortSignal;
}>;

/** 🗣️ Names why the emitter is rebuilt, in English and German.
 * @see ../🌡️freshness/🟦️.ts */
export function descriptorEmitterRebuildReasonV1(state:Exclude<DescriptorEmitterStateV1,{kind:"fresh"}>):string{
 switch(state.kind){
  case "missing":return "Descriptor emitter is not published; building it first. / Der Deskriptor-Emitter ist nicht veröffentlicht; er wird zuerst gebaut.";
  case "stale":return `Descriptor emitter is stale (${state.changed} changed source file(s), first: ${state.first}); rebuilding it first. / Der Deskriptor-Emitter ist veraltet (${state.changed} geänderte Quelldatei(en), erste: ${state.first}); er wird zuerst neu gebaut.`;
  case "unreadable":return `Descriptor emitter publication is unusable (${state.reason}); rebuilding it first. / Die Veröffentlichung des Deskriptor-Emitters ist unbrauchbar (${state.reason}); er wird zuerst neu gebaut.`;
 }
}

/** 🧾️ The failure text with every child of an aggregate failure and the cause chain named, so the generic headline never hides the root cause. */
export function descriptorEmitterFailureDetailV1(cause:unknown,depth:number=0):string{
 const text=cause instanceof Error?cause.message:String(cause);
 const children=cause instanceof AggregateError?cause.errors.map((child,index)=>"["+(index+1)+"] "+descriptorEmitterFailureDetailV1(child,depth+1)).filter(line=>!text.includes(line)).join("; "):"";
 const root=cause instanceof Error&&cause.cause!==undefined&&depth<4&&!text.includes(String((cause.cause as Error)?.message??cause.cause))?" <- "+descriptorEmitterFailureDetailV1(cause.cause,depth+1):"";
 return text+(children?" ("+children+")":"")+root;
}

/** 🚧️ Wraps a failed prerequisite build so the dev learns the exact target to run for the full output, in English and German. */
export function descriptorEmitterBuildFailureV1(cause:unknown):Error{
 const detail=descriptorEmitterFailureDetailV1(cause);
 return new Error(`Descriptor emitter prerequisite build failed: ${detail}. Run "repo run ${DESCRIPTOR_EMITTER_BUILD_TARGET_V1}" for the full output. / Der Voraussetzungs-Build des Deskriptor-Emitters ist fehlgeschlagen: ${detail}. "repo run ${DESCRIPTOR_EMITTER_BUILD_TARGET_V1}" zeigt die vollständige Ausgabe.`,{cause});
}

/** 🥾️ Makes the published descriptor emitter current before a component build: a fresh one is left alone, a missing, stale or unusable one is rebuilt and republished through the `:build` path.
 * The inspection holds no custody when it returns, so the publisher never waits on its own reader. The build, with its registry fetch, runs outside `serialize`; publication tries the singleton without waiting while the capture holds its recipe. If busy, the capture ends before waiting and rechecking the peer publication; a still-stale peer result starts a fresh attempt.
 * @see ../🌡️freshness/🟦️.ts */
export async function ensureFreshDescriptorEmitterWithV1(ports:DescriptorEmitterPrerequisitePortsV1):Promise<"fresh"|"built">{
 const first=await ports.inspect();
 if(first.kind==="fresh")return "fresh";
 ports.report(descriptorEmitterRebuildReasonV1(first));
 for(;;){
  let published=false,deferred=false;
  try{
   await ports.publish(async body=>{const publish=async()=>{if((await ports.inspect()).kind==="fresh")return;await body();published=true;};if(ports.trySerialize)deferred=!(await ports.trySerialize(publish));else await ports.serialize(publish);});
   if(!deferred)return published?"built":"fresh";
   if((await ports.serialize(()=>ports.inspect())).kind==="fresh")return "fresh";
   ports.signal?.throwIfAborted();
  }catch(error){ports.signal?.throwIfAborted();throw descriptorEmitterBuildFailureV1(error);}
 }
}

/** 📌️ Captures a validated selection before retaining only that exact publication, without holding the reader across retention. */
export async function retainFreshDescriptorEmitterWithV1<T>(ports:Readonly<{ensure:()=>Promise<unknown>;select:()=>Promise<T>;retain:(selected:T)=>Promise<void>}>):Promise<T>{
 await ports.ensure();const selected=await ports.select();await ports.retain(selected);return selected;
}

export type DescriptorEmitterAttemptV1=Readonly<{attempt:string;mode:"prototype"|"release";platform:"darwin"|"linux"|"win32"}>;
/** 🧾️ Reports the start and successful settlement of one managed prerequisite attempt. */
export async function reportDescriptorEmitterAttemptV1(intent:DescriptorEmitterAttemptV1,report:(line:string)=>void,body:()=>Promise<"fresh"|"built">):Promise<"fresh"|"built">{
 const record={version:1,kind:"descriptor-emitter-prerequisite",...intent} as const;
 report(JSON.stringify({...record,stage:"started"}));
 const result=await body();
 report(JSON.stringify({...record,stage:"complete",result}));
 return result;
}
