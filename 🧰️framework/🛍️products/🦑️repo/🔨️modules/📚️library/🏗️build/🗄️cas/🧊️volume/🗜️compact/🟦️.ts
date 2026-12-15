import {existsSync,readFileSync,renameSync,rmSync,statfsSync,writeFileSync} from "node:fs";
import {dirname,join} from "node:path";
import imageSchema from "../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧬️schema/🔣️.json" with {type:"json"};
import {applyNativeImageVolumeSilenceV1} from "../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🤫️silence/🟦️.ts";
import {detachDiskImageAsyncV1,imageRunOfThrowingV1,issueProtectedImageOwnerV1,requireImageDetachedV1} from "../../../../../../../../🔨️modules/🏃️process/💿️image-detach/🟦️.ts";
import {nativeImageHdiutilProgramV1} from "../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🛠️hdiutil/🟦️.ts";
import {DISK_WATERMARK_POLICY_V1,diskVolumeScaledBytesV1} from "../../../🌡️host-capacity/🧹️disk-watermark/🟦️.ts";
import {casVolumeImageV1,type CasVolumePortsV1} from "../🟦️.ts";
import {casVolumePhysicalBytesV1} from "../📏️physical/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

const protocol=schema.definitions.Protocol.const,texts=schema.definitions.Texts.const,image=imageSchema.definitions.ImageProtocol.const,GIB=1073741824;
/** 🗜️ The declared compaction rule of the elastic store volume (single source: the sibling schema document, definition `Protocol`). */
export const CAS_VOLUME_COMPACT_V1=Object.freeze(JSON.parse(JSON.stringify(protocol)) as typeof protocol);
/** 🗜️ What decides a compaction: the free bytes of the host, the floor of the disk policy, when the volume was last compacted and now. */
export type CasVolumeCompactFactsV1=Readonly<{hostFreeBytes:number;hostFloorBytes:number;lastAtMs?:number;nowMs:number}>;
/** 🗜️ The answer: whether to compact and why (not). */
export type CasVolumeCompactV1=Readonly<{wanted:boolean;reason:"compact"|"roomy"|"cooldown"}>;

/** 🗜️ Decides whether the idle volume gives bands back: only when the host is low on disk (less than `lowMarginBytes` above its floor) and the last compaction is older than the cooldown; pure, the same table in the vectors and the oracle.
 * @see ./🧪️tests/🐍️.py */
export function casVolumeCompactV1(facts:CasVolumeCompactFactsV1):CasVolumeCompactV1{
 if(facts.hostFreeBytes-facts.hostFloorBytes>=protocol.lowMarginBytes)return{wanted:false,reason:"roomy"};
 if(facts.lastAtMs!==undefined&&facts.nowMs-facts.lastAtMs<protocol.cooldownSeconds*1000)return{wanted:false,reason:"cooldown"};
 return{wanted:true,reason:"compact"};
}

const fill=(row:{en:string;de:string},values:Record<string,string|number>):string=>[row.en,row.de].map(text=>text.replace(/\{(\w+)\}/gu,(_,key:string)=>String(values[key]))).join(" / ");
/** 📣️ The bilingual line of one compaction outcome. */
export const casVolumeCompactTextV1=(name:keyof typeof texts,values:Record<string,string|number>):string=>fill(texts[name],values);

const hostOf=(path:string)=>{const row=statfsSync(path);return{free:row.bavail*row.bsize,floor:diskVolumeScaledBytesV1(DISK_WATERMARK_POLICY_V1.floor.engageBelow,row.blocks*row.bsize)};};
/** 🗜️ The file that asks the cache sidecar to compact: written by disk recovery, read and removed by the sidecar at its maintenance step. */
export const casVolumeCompactRequestPathV1=(root:string):string=>root+protocol.requestSuffix;
/** 🗜️ The numbers that made the request: the free bytes of the host, its disk floor and the margin between them against `lowMarginBytes`. */
export type CasVolumeCompactRequestV1=Readonly<{version:1;atMs:number;hostFreeBytes:number;hostFloorBytes:number;marginBytes:number;lowMarginBytes:number}>;
/** 📖️ The pending request of the volume at `root`, if any. */
export function readCasVolumeCompactRequestV1(root:string):CasVolumeCompactRequestV1|undefined{
 try{const row=JSON.parse(readFileSync(casVolumeCompactRequestPathV1(root),"utf8")) as CasVolumeCompactRequestV1;return row.version===1&&Number.isFinite(row.atMs)?row:undefined;}catch{return undefined;}
}
/** 🧹️ Removes the pending request. */
export const clearCasVolumeCompactRequestV1=(root:string):void=>{rmSync(casVolumeCompactRequestPathV1(root),{force:true});};
/** 🙋️ Disk recovery asks for a compaction and touches nothing else: the same verdict as `casVolumeCompactV1` (the floor of the disk policy plus `lowMarginBytes`, then the cooldown) decides, and a wanted compaction becomes a request file that holds the deciding numbers; the cache sidecar does the detach, compact and attach. */
export function requestCasVolumeCompactionV1(root:string,options:Readonly<{nowMs?:number;platform?:NodeJS.Platform;host?:Readonly<{free:number;floor:number}>}>={}):Readonly<{state:"requested"|"roomy"|"cooldown"|"absent";request?:CasVolumeCompactRequestV1}>{
 const backing=casVolumeImageV1(root);
 if((options.platform??process.platform)!=="darwin"||!existsSync(join(backing,"Info.plist")))return{state:"absent"};
 const host=options.host??hostOf(dirname(backing)),nowMs=options.nowMs??Date.now();
 let lastAtMs:number|undefined;try{const row=JSON.parse(readFileSync(root+protocol.stateSuffix,"utf8")) as {atMs?:unknown};if(Number.isSafeInteger(row.atMs))lastAtMs=row.atMs as number;}catch{}
 const verdict=casVolumeCompactV1({hostFreeBytes:host.free,hostFloorBytes:host.floor,...lastAtMs===undefined?{}:{lastAtMs},nowMs});
 if(!verdict.wanted)return{state:verdict.reason as "roomy"|"cooldown"};
 const request:CasVolumeCompactRequestV1={version:1,atMs:nowMs,hostFreeBytes:host.free,hostFloorBytes:host.floor,marginBytes:host.free-host.floor,lowMarginBytes:protocol.lowMarginBytes};
 try{writeFileSync(casVolumeCompactRequestPathV1(root)+".tmp",JSON.stringify(request));renameSync(casVolumeCompactRequestPathV1(root)+".tmp",casVolumeCompactRequestPathV1(root));}catch{}
 return{state:"requested",request};
}
const aliveV1=(pid:number):boolean=>{try{process.kill(pid,0);return true;}catch(error){return (error as NodeJS.ErrnoException).code==="EPERM";}};
const takeLockV1=(file:string):boolean=>{
 for(let attempt=0;attempt<2;attempt++){
  try{writeFileSync(file,String(process.pid),{flag:"wx"});return true;}
  catch{const holder=Number(readFileSync(file,"utf8").trim());if(Number.isInteger(holder)&&holder>0&&aliveV1(holder))return false;rmSync(file,{force:true});}
 }
 return false;
};
/** 🧾️ What one compaction did: why it did not run, or the bytes the host got back. */
export type CasVolumeCompactOutcomeV1=Readonly<{state:"compacted"|"roomy"|"cooldown"|"held"|"absent";freedBytes:number}>;

/** 🗜️ Gives the freed bands of the idle elastic volume at `root` back to the host: only when the host is low (or `always` asks), and only when the volume detaches without force, so a reader is never disturbed; the volume is attached again, silence markers included, whatever happens. The moment is written beside the image.
 * @see https://ss64.com/mac/hdiutil.html */
export async function compactCasVolumeV1(root:string,ports:CasVolumePortsV1,options:Readonly<{always?:boolean;nowMs?:number;platform?:NodeJS.Platform}>={}):Promise<CasVolumeCompactOutcomeV1>{
 const backing=casVolumeImageV1(root),say=(name:keyof typeof texts,values:Record<string,string|number>={})=>ports.say(casVolumeCompactTextV1(name,{root,...values})),state=root+protocol.stateSuffix;
 if((options.platform??process.platform)!=="darwin"||!existsSync(join(backing,"Info.plist"))){say("absent");return{state:"absent",freedBytes:0};}
 const host=hostOf(dirname(backing)),nowMs=options.nowMs??Date.now(),shown={host:Math.round(host.free/GIB*100)/100,floor:Math.round(host.floor/GIB*100)/100};
 let lastAtMs:number|undefined;try{const row=JSON.parse(readFileSync(state,"utf8")) as {atMs?:unknown};if(Number.isSafeInteger(row.atMs))lastAtMs=row.atMs as number;}catch{}
 const verdict=options.always===true?{wanted:true,reason:"compact" as const}:casVolumeCompactV1({hostFreeBytes:host.free,hostFloorBytes:host.floor,...lastAtMs===undefined?{}:{lastAtMs},nowMs});
 if(!verdict.wanted){say(verdict.reason as "roomy"|"cooldown",shown);return{state:verdict.reason as "roomy"|"cooldown",freedBytes:0};}
 ports.signal.throwIfAborted();
 const lock=root+protocol.lockSuffix;
 if(!takeLockV1(lock)){say("held",{message:"another compaction runs"});return{state:"held",freedBytes:0};}
 try{
 const before=casVolumePhysicalBytesV1(backing);
 try{const request={image:backing,mount:root,force:"never",owner:issueProtectedImageOwnerV1("cas-volume")} as const;requireImageDetachedV1(await detachDiskImageAsyncV1(request,{run:imageRunOfThrowingV1((program,args)=>ports.run(program,args,ports.signal))}),request);}
 catch(error){say("held",{message:String((error as Error)?.message??error).slice(0,160)});return{state:"held",freedBytes:0};}
 say("compacting",shown);
 try{await ports.run(protocol.program,[protocol.verb,backing],ports.signal);}
 finally{
  await ports.run(image.attachProgram,[...image.attachArguments,image.attachMountPointFlag,root,backing],new AbortController().signal);
  await applyNativeImageVolumeSilenceV1(root,"open",{check:()=>undefined}).catch(()=>undefined);
  try{writeFileSync(state+".tmp",JSON.stringify({atMs:nowMs}));renameSync(state+".tmp",state);}catch{}
 }
 const after=casVolumePhysicalBytesV1(backing),freedBytes=Math.max(0,before-after);
 say("compacted",{freed:Math.round(freedBytes/GIB*100)/100,before:Math.round(before/GIB*100)/100,after:Math.round(after/GIB*100)/100});
 return{state:"compacted",freedBytes};
 }finally{rmSync(lock,{force:true});}
}
