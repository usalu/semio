import{execFile}from"node:child_process";
import{refuseProcessV1}from"../../../../../📖️texts/🟦️.ts";
import schema from"./🧬️schema/🔣️.json" with {type:"json"};
const protocol=schema.definitions.Protocol.const;

/** 🩺️ Whether the StorageKit daemon answers: `healthy` (the probe ended, by any status) or `wedged` (it did not answer within the bound and its child was killed). */
export type StorageKitVerdictV1="healthy"|"wedged";
/** 🏃️ The command runner of the probe; its signal kills the probe child. */
export type StorageKitRunnerV1=(program:string,args:readonly string[],signal?:AbortSignal)=>Promise<string>;
const verdicts=new Map<string,Readonly<{verdict:StorageKitVerdictV1;atMs:number}>>();

/** 🩺️ Asks `diskutil` one question that needs the StorageKit roster (`image attach --help`) within `probeMilliseconds`, kills and reaps the child at the bound, and remembers the verdict for the declared time (`healthyTtlMilliseconds`, a wedged verdict `wedgedTtlMilliseconds` so a restarted daemon is noticed); one probe per cache, concurrent callers share it. Injectable clock, timer and cache for tests.
 * @see ./🧬️schema/🔣️.json */
export async function probeStorageKitV1(run:StorageKitRunnerV1,options:Readonly<{now?:()=>number;cache?:Map<string,Readonly<{verdict:StorageKitVerdictV1;atMs:number}>>;key?:string;setTimer?:(work:()=>void,milliseconds:number)=>unknown;clearTimer?:(timer:unknown)=>void}>={}):Promise<StorageKitVerdictV1>{
 const now=options.now??Date.now,cache=options.cache??verdicts,key=options.key??"host",known=cache.get(key);
 if(known!==undefined&&now()-known.atMs<(known.verdict==="healthy"?protocol.healthyTtlMilliseconds:protocol.wedgedTtlMilliseconds))return known.verdict;
 const child=new AbortController(),setTimer=options.setTimer??((work,milliseconds)=>setTimeout(work,milliseconds)),clearTimer=options.clearTimer??(timer=>clearTimeout(timer as ReturnType<typeof setTimeout>));
 const verdict=await new Promise<StorageKitVerdictV1>(done=>{
  const timer=setTimer(()=>{child.abort();done("wedged");},protocol.probeMilliseconds);
  run(protocol.program,[...protocol.probeArguments],child.signal).then(()=>{clearTimer(timer);done("healthy");},()=>{clearTimer(timer);done(child.signal.aborted?"wedged":"healthy");});
 });
 cache.set(key,Object.freeze({verdict,atMs:now()}));
 return verdict;
}
/** 👁️ The remembered verdict of this process (`undefined` when none was taken or it is older than its time), for callers that must not wait on a probe. */
export function cachedStorageKitVerdictV1(now:()=>number=Date.now,key:string="host"):StorageKitVerdictV1|undefined{const known=verdicts.get(key);return known!==undefined&&now()-known.atMs<(known.verdict==="healthy"?protocol.healthyTtlMilliseconds:protocol.wedgedTtlMilliseconds)?known.verdict:undefined;}
/** 🩺️ The synchronous probe for callers that cannot await (the land overlay volume): `run` is a synchronous command with a kill timeout and answers whether it timed out. */
export function probeStorageKitSyncV1(run:(program:string,args:readonly string[],milliseconds:number)=>Readonly<{timedOut:boolean}>,now:()=>number=Date.now,key:string="host"):StorageKitVerdictV1{
 const cached=cachedStorageKitVerdictV1(now,key);if(cached!==undefined)return cached;
 const verdict:StorageKitVerdictV1=run(protocol.program,[...protocol.probeArguments],protocol.probeMilliseconds).timedOut?"wedged":"healthy";
 verdicts.set(key,Object.freeze({verdict,atMs:now()}));return verdict;
}
/** 🧪️ Forgets the remembered verdicts (a test, or a host that was told the daemon restarted). */
export const forgetStorageKitVerdictsV1=():void=>{verdicts.clear();};
/** 🖼️ Whether the image is of the ASIF format, which `hdiutil` cannot attach: by its extension. */
export const nativeImageIsAsifV1=(image:string):boolean=>protocol.asifExtensions.some((extension:string)=>image.endsWith(extension));
/** 🛑️ The typed bilingual refusal of an image that only `diskutil` can attach while StorageKit does not answer; it names the remedy. */
export const refuseStorageKitWedgedV1=(image:string)=>refuseProcessV1("refused","nativeBuild.storagekit-wedged",{image,remedy:protocol.remedy,seconds:protocol.probeMilliseconds/1000});

/** 🏃️ The real runner of the probe: `execFile` whose child is killed with SIGKILL when the signal aborts. */
export const storageKitRunnerV1:StorageKitRunnerV1=(program,args,signal)=>new Promise((resolve,reject)=>{execFile(program,[...args],{...signal===undefined?{}:{signal},killSignal:"SIGKILL",timeout:0},(error,stdout)=>error===null?resolve(String(stdout)):reject(error));});
/** 🔭️ The watch of the replica daemon: every `watchMilliseconds` it probes StorageKit and tells the daemon `wedged` or `healthy`, which notes or resolves the failure `storagekit-wedged` that the attestation carries to the fleet warning of the same name. A probe runs one at a time; `close` stops it.
 * @see ../../../../../../../🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🩺️attest/🟦️.ts */
export function createStorageKitWatchV1(input:Readonly<{probe:()=>Promise<StorageKitVerdictV1>;report:(verdict:StorageKitVerdictV1)=>void;milliseconds?:number}>):Readonly<{start(signal?:AbortSignal):void;close():void;tick():Promise<StorageKitVerdictV1|undefined>}>{
 let timer:ReturnType<typeof setInterval>|undefined,busy=false;
 const tick=async():Promise<StorageKitVerdictV1|undefined>=>{if(busy)return undefined;busy=true;try{const verdict=await input.probe();input.report(verdict);return verdict;}catch{return undefined;}finally{busy=false;}};
 const close=():void=>{if(timer!==undefined)clearInterval(timer);timer=undefined;};
 return Object.freeze({tick,close,start(signal){if(timer!==undefined)return;void tick();timer=setInterval(()=>{void tick();},input.milliseconds??protocol.watchMilliseconds);timer.unref?.();signal?.addEventListener("abort",close,{once:true});}});
}
/** 🗝️ The failure kind and the window of the warning, declared once for the daemon and the attestation. */
export const STORAGEKIT_FAILURE_V1=Object.freeze({kind:protocol.failureKind,warnMilliseconds:protocol.warnMilliseconds});
