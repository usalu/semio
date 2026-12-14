import {closeSync,openSync,readFileSync,statSync,unlinkSync,writeFileSync} from "node:fs";
import {execFile} from "node:child_process";
import {dirname} from "node:path";
import {nativeStatfsSyncV1} from "../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/📋️contract/🟦️.ts";
import imageSchema from "../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧬️schema/🔣️.json" with {type:"json"};
import {applyNativeImageVolumeSilenceV1} from "../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🤫️silence/🟦️.ts";
import {nativeImageGrowRetryV1} from "../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🪶️sparse/🟦️.ts";
import {nativeImageHdiutilProgramV1} from "../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🛠️hdiutil/🟦️.ts";
import volumeSchema from "../🧬️schema/🔣️.json" with {type:"json"};
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

const protocol=schema.definitions.Protocol.const,texts=schema.definitions.Texts.const,image=imageSchema.definitions.ImageProtocol.const,GIB=1073741824;
/** 📐️ The declared sizing of the owned store volume (single source: the sibling schema document, definition `Protocol`). */
export const CAS_VOLUME_SIZING_V1=Object.freeze(JSON.parse(JSON.stringify(protocol)) as typeof protocol);
/** 📐️ What the sizing of the volume reads: the declared capacity, the bytes the volume holds (`diskutil`, never `statfs`, which a clamp zeroes), the bytes `statfs` offers, the free bytes of the host volume, the bytes the host keeps, the free room asked for (the need of the capacity door) and an optional lower maximum. */
export type CasVolumeSizingFactsV1=Readonly<{capacityBytes:number;usedBytes:number;availableBytes:number;hostFreeBytes:number;hostKeepBytes?:number;needFreeBytes?:number;maximumBytes?:number}>;
/** 📐️ The decision: nothing, `grow` or `shrink` to `targetBytes`, or `refused` (the host cannot give, or the maximum is reached). */
export type CasVolumeSizingV1=Readonly<{action:"none"|"grow"|"shrink"|"refused";reason:"enough"|"ok"|"clamped"|"host-short"|"at-cap";targetBytes:number;deltaBytes:number;clamped:boolean;giveBytes:number}>;
const alignDown=(value:number)=>Math.floor(value/protocol.alignBytes)*protocol.alignBytes,alignUp=(value:number)=>Math.ceil(value/protocol.alignBytes)*protocol.alignBytes;

/** 🧮️ The bytes the volume is declared at for what it holds: what it holds plus the free room asked for (the larger of the need, `minimumFreeBytes` and `headroomPercent` of what it holds), aligned up, at least `minimumBytes`, at most the maximum, and never above what the host can give above its floor. Pure and language-agnostic. */
export function casVolumeSizedBytesV1(facts:Pick<CasVolumeSizingFactsV1,"usedBytes"|"hostFreeBytes"|"hostKeepBytes"|"needFreeBytes"|"maximumBytes">):number{
 const keep=Math.max(facts.hostKeepBytes??0,protocol.hostKeepBytes),give=alignDown(Math.max(0,facts.hostFreeBytes-keep-protocol.initialBytes)),maximum=alignDown(Math.min(facts.maximumBytes??Infinity,volumeSchema.definitions.Protocol.const.capacityBytes));
 const free=Math.max(facts.needFreeBytes??0,protocol.minimumFreeBytes,Math.ceil(facts.usedBytes*protocol.headroomPercent/100)),wanted=Math.min(maximum,Math.max(protocol.minimumBytes,alignUp(facts.usedBytes+free)));
 return Math.min(wanted,alignDown(facts.usedBytes+give));
}

/** 📐️ Decides what one volume does next: it is clamped when the host does not back its declaration (more than `slackBytes` free inside that `statfs` does not offer); a clamped volume is shrunk to its sized capacity, an unclamped one that offers less than the larger of the need and `minimumFreeBytes` grows to it, both within what the host can give above its floor; anything else is left alone. Pure and language-agnostic.
 * @see ./🧪️tests/🐍️.py */
export function casVolumeSizingV1(facts:CasVolumeSizingFactsV1):CasVolumeSizingV1{
 const keep=Math.max(facts.hostKeepBytes??0,protocol.hostKeepBytes),giveBytes=alignDown(Math.max(0,facts.hostFreeBytes-keep-protocol.initialBytes)),maximum=alignDown(Math.min(facts.maximumBytes??Infinity,volumeSchema.definitions.Protocol.const.capacityBytes));
 const inner=Math.max(0,facts.capacityBytes-facts.usedBytes),clamped=Math.max(0,inner-facts.availableBytes)>protocol.slackBytes,targetBytes=casVolumeSizedBytesV1(facts),wantedFree=Math.max(facts.needFreeBytes??0,protocol.minimumFreeBytes);
 const answer=(action:CasVolumeSizingV1["action"],reason:CasVolumeSizingV1["reason"],target=facts.capacityBytes):CasVolumeSizingV1=>Object.freeze({action,reason,targetBytes:target,deltaBytes:target-facts.capacityBytes,clamped,giveBytes});
 if(!clamped&&facts.availableBytes>=wantedFree)return answer("none","enough");
 const room=targetBytes-alignUp(facts.usedBytes);
 if(clamped)return facts.capacityBytes-targetBytes>=protocol.alignBytes&&room>=protocol.alignBytes?answer("shrink","clamped",targetBytes):answer("refused","host-short");
 if(targetBytes-facts.capacityBytes>=protocol.alignBytes)return answer("grow","ok",targetBytes);
 return facts.capacityBytes>=maximum?answer("refused","at-cap"):answer("refused","host-short");
}

const fill=(row:{en:string;de:string},values:Record<string,string|number>):string=>[row.en,row.de].map(text=>text.replace(/\{(\w+)\}/gu,(_,key:string)=>String(values[key]))).join(" / ");
/** 📣️ The bilingual line of one sizing outcome. */
export const casVolumeSizingTextV1=(name:keyof typeof texts,values:Record<string,string|number>):string=>fill(texts[name],values);

/** 🔭️ What one reading of the volume says: its declared capacity, what it holds, what `statfs` offers and what the host volume around its image has free. */
export type CasVolumeReadingV1=Readonly<{capacityBytes:number;usedBytes:number;availableBytes:number;hostFreeBytes:number}>;
/** 🔌️ What one sizing needs from the host: a command runner that answers the standard output, a line reporter, the cancellation of the run and the reading of the volume (`undefined` when the root is not mounted from its image), replaceable in a test. */
export type CasVolumeSizingPortsV1=Readonly<{run(program:string,args:readonly string[],signal:AbortSignal):Promise<string>;say(line:string):void;signal:AbortSignal;read?(root:string,backing:string,signal:AbortSignal):Promise<CasVolumeReadingV1|undefined>;alive?(pid:number):boolean}>;
/** 🧾️ What one sizing did: the decision, whether the volume changed, why it was left alone and the bytes it offers afterwards. */
export type CasVolumeSizeOutcomeV1=Readonly<{decision:CasVolumeSizingV1|undefined;changed:boolean;state:"changed"|"enough"|"refused"|"held"|"locked"|"unmounted";availableBytes:number}>;
/** ⚙️ The default runner: one program with a closed argument list, cancellable, bounded in time, answering its standard output. */
export const casVolumeSizingRunV1=(program:string,args:readonly string[],signal:AbortSignal):Promise<string>=>new Promise((done,fail)=>{execFile(program,[...args],{signal,timeout:volumeSchema.definitions.Protocol.const.commandMilliseconds,maxBuffer:1<<22},(error,stdout)=>error?fail(error):done(String(stdout)));});
const space=(path:string)=>{const row=nativeStatfsSyncV1(path);return{total:Number(row.blocks)*row.bsize,available:Number(row.bavail)*row.bsize};};
/** 🔭️ Reads the real volume: mounted from its own image (a regular file, a device other than its parent's), the bytes it holds from `diskutil` (a clamp zeroes `statfs`), what `statfs` offers and the free bytes of the host volume. */
export async function readCasVolumeV1(root:string,backing:string,signal:AbortSignal,run:CasVolumeSizingPortsV1["run"]=casVolumeSizingRunV1):Promise<CasVolumeReadingV1|undefined>{
 try{if(!statSync(backing).isFile()||statSync(root).dev===statSync(dirname(root)).dev)return undefined;}catch{return undefined;}
 const match=/<key>CapacityInUse<\/key>\s*<integer>(\d+)<\/integer>/u.exec(await run("/usr/sbin/diskutil",["info","-plist",root],signal));
 if(!match)return undefined;
 const volume=space(root);return Object.freeze({capacityBytes:volume.total,usedBytes:Number(match[1]),availableBytes:volume.available,hostFreeBytes:space(dirname(backing)).available});
}

/** 🔒️ Takes the sizing lock next to the image (a process id; a lock of a dead process is taken over), answering its release or `undefined` while another live process holds it. */
function takeSizingLockV1(lock:string,alive:(pid:number)=>boolean,pid:number):(()=>void)|undefined{
 for(let attempt=0;attempt<2;attempt++){
  try{closeSync(openSync(lock,"wx"));writeFileSync(lock,String(pid));return()=>{try{unlinkSync(lock);}catch{}};}
  catch(error){
   if((error as NodeJS.ErrnoException).code!=="EEXIST")throw error;
   let holder=0;try{holder=Number(readFileSync(lock,"utf8"));}catch{}
   if(Number.isInteger(holder)&&holder>0&&alive(holder))return undefined;
   try{unlinkSync(lock);}catch{}
  }
 }
 return undefined;
}
const pidAliveV1=(pid:number):boolean=>{try{process.kill(pid,0);return true;}catch(error){return(error as NodeJS.ErrnoException).code==="EPERM";}};

/** 📈️ Sizes the mounted store volume at `root` to what the host can back: reads the volume (what it holds, what it offers, what the host has free), decides with `casVolumeSizingV1` and, for a grow or a shrink, detaches the volume without force (a busy volume answers `held` and stays mounted), stretches or shrinks its image in place (`hdiutil resize`, the content stays) and attaches it again whatever happens, switching the event log off again. One run at a time per image; progress and cancellation come from the ports (the volume is attached again even when cancelled). Changes nothing on a root that is not mounted from its own image. @see ../🟦️.ts */
export async function sizeCasVolumeV1(root:string,ports:CasVolumeSizingPortsV1,options:Readonly<{needFreeBytes?:number;hostKeepBytes?:number;maximumBytes?:number;platform?:NodeJS.Platform;dryRun?:boolean}>={}):Promise<CasVolumeSizeOutcomeV1>{
 const backing=root+volumeSchema.definitions.Protocol.const.imageSuffix,say=(name:keyof typeof texts,values:Record<string,string|number>={})=>ports.say(casVolumeSizingTextV1(name,{root,...values})),gib=(bytes:number)=>Math.round(bytes/GIB*100)/100;
 const read=ports.read??((path,image,signal)=>readCasVolumeV1(path,image,signal,ports.run)),before=(options.platform??process.platform)==="darwin"?await read(root,backing,ports.signal):undefined;
 if(before===undefined){say("unmounted");return{decision:undefined,changed:false,state:"unmounted",availableBytes:0};}
 const{capacityBytes,usedBytes,availableBytes,hostFreeBytes}=before;
 const facts={capacityBytes,usedBytes,availableBytes,hostFreeBytes,...options.hostKeepBytes===undefined?{}:{hostKeepBytes:options.hostKeepBytes},...options.needFreeBytes===undefined?{}:{needFreeBytes:options.needFreeBytes},...options.maximumBytes===undefined?{}:{maximumBytes:options.maximumBytes}};
 const decision=casVolumeSizingV1(facts),keep=Math.max(options.hostKeepBytes??0,protocol.hostKeepBytes);
 const shown={capacity:gib(capacityBytes),used:gib(usedBytes),available:gib(availableBytes),host:gib(hostFreeBytes),keep:gib(keep),target:gib(decision.targetBytes)};
 if(decision.action==="none"){say("enough",shown);return{decision,changed:false,state:"enough",availableBytes};}
 say("sizing",shown);
 if(decision.action==="refused"){say(decision.reason==="at-cap"?"at-cap":"host-short",{...shown,give:gib(decision.giveBytes)});return{decision,changed:false,state:"refused",availableBytes};}
 if(options.dryRun===true)return{decision,changed:false,state:"refused",availableBytes};
 const release=takeSizingLockV1(backing+protocol.lockSuffix,ports.alive??pidAliveV1,process.pid);
 if(release===undefined){say("locked");return{decision,changed:false,state:"locked",availableBytes};}
 const reattach=new AbortController();
 try{
  ports.signal.throwIfAborted();
  try{await ports.run(nativeImageHdiutilProgramV1,["detach",root],ports.signal);}
  catch(error){say("held",{message:String((error as Error)?.message??error).slice(0,160)});return{decision,changed:false,state:"held",availableBytes};}
  let failure:unknown;
  try{
   ports.signal.throwIfAborted();
   await nativeImageGrowRetryV1(async()=>{await ports.run(nativeImageHdiutilProgramV1,["resize","-size",String(decision.targetBytes/image.unitBytes)+"m",backing],ports.signal);});
  }catch(error){failure=error;}
  try{await ports.run(image.attachProgram,[...image.attachArguments,image.attachMountPointFlag,root,backing],reattach.signal);await applyNativeImageVolumeSilenceV1(root,"open",{check:()=>{}}).catch(()=>undefined);}
  catch(error){failure??=error;}
  if(failure!==undefined)throw failure;
 }finally{release();}
 const after=(await read(root,backing,reattach.signal))?.availableBytes??0;
 say(decision.action==="grow"?"grown":"shrunk",{from:gib(capacityBytes),to:gib(decision.targetBytes),available:gib(after)});
 return{decision,changed:true,state:"changed",availableBytes:after};
}
