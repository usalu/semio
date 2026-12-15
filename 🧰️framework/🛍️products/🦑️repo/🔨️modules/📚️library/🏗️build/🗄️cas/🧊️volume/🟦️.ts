import {requireNativeImageMountPointBareV1} from "../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/📋️contract/📂️mount/🟦️.ts";
import {execFile,spawnSync} from "node:child_process";
import {appendFileSync,existsSync,lstatSync,mkdirSync,readdirSync,rmdirSync,statSync} from "node:fs";
import {nativeStatfsSyncV1} from "../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/📋️contract/🟦️.ts";
import {rename} from "node:fs/promises";
import {dirname,join} from "node:path";
import imageSchema from "../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧬️schema/🔣️.json" with {type:"json"};
import {applyNativeImageVolumeSilenceV1,createNativeImageVolumeSilenceSeedV1,nativeImageSeededCreateArgumentsV1} from "../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🤫️silence/🟦️.ts";
import {nativeImageGrowRetryV1} from "../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🪶️sparse/🟦️.ts";
import {issueProtectedImageOwnerV1 as casOwnerIssuerV1,detachDiskImageAsyncV1,imageRunOfThrowingV1,requireImageDetachedV1} from "../../../../../../../🔨️modules/🏃️process/💿️image-detach/🟦️.ts";
import {nativeImageHdiutilProgramV1} from "../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🛠️hdiutil/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

const protocol=schema.definitions.Protocol.const,texts=schema.definitions.Texts.const,image=imageSchema.definitions.ImageProtocol.const;
/** 🧊️ The declared protocol of the owned store volume (single source: the sibling schema document, definition `Protocol`). */
export const CAS_VOLUME_PROTOCOL_V1=Object.freeze(JSON.parse(JSON.stringify(protocol)) as typeof protocol);
/** 🧊️ What is observable about the store root and its images: platform, the elastic image (`bundle` is a sparse bundle with its `Info.plist`), the fixed image of the former layout (`legacy`), root directory (`populated` only when it carries a host store), and whether the operator asked for a reset. */
export type CasVolumeFactsV1=Readonly<{platform:"darwin"|"other";image:"absent"|"bundle"|"other";legacy:"absent"|"file";root:"absent"|"empty"|"populated"|"mounted"|"other";reset:boolean}>;
/** 🧊️ One effect of the plan, in order: `attach-legacy` mounts the fixed image of the former layout, `stage-image` prepares the elastic image beside it and `migrate` copies, verifies and swaps. */
export type CasVolumeActionV1="remove-root"|"quarantine-root"|"create-image"|"attach"|"attach-legacy"|"stage-image"|"migrate";
/** 🧊️ Why a volume is left alone. */
export type CasVolumeRefusalV1="foreign-mount"|"unsafe-image"|"unsafe-root";
/** 🧊️ The decision: `native` keeps the plain directory (other platforms), `ready` needs nothing, `change` runs the actions, `refused` names why. */
export type CasVolumePlanV1=Readonly<{outcome:"native"|"ready"|"change"|"refused";actions:readonly CasVolumeActionV1[];refusal:CasVolumeRefusalV1|null}>;
const plan=(outcome:CasVolumePlanV1["outcome"],actions:readonly CasVolumeActionV1[]=[],refusal:CasVolumeRefusalV1|null=null):CasVolumePlanV1=>Object.freeze({outcome,actions:Object.freeze([...actions]),refusal});

/** 🧊️ Decides, from the facts alone, which effects put the store root onto its elastic volume; a fixed image of the former layout moves its entries across once (copy, verify, swap) and is kept aside; pure and language-agnostic, so every implementation and an independent oracle answer the same table.
 * @see https://ss64.com/mac/hdiutil.html */
export function casVolumePlanV1(facts:CasVolumeFactsV1):CasVolumePlanV1{
 if(facts.platform!=="darwin")return plan("native");
 if(facts.image==="other")return plan("refused",[],"unsafe-image");
 if(facts.root==="other")return plan("refused",[],"unsafe-root");
 const migrate=facts.image==="absent"&&facts.legacy==="file"&&!facts.reset;
 if(facts.root==="mounted")return facts.image==="bundle"?plan("ready"):migrate?plan("change",["stage-image","migrate"]):plan("refused",[],"foreign-mount");
 const clear:CasVolumeActionV1[]=facts.root==="populated"?["quarantine-root"]:facts.root==="empty"?["remove-root"]:[];
 if(migrate)return plan("change",[...clear,"attach-legacy","stage-image","migrate"]);
 return plan("change",[...clear,...facts.image==="absent"?["create-image" as const]:[],"attach"]);
}

/** 🔎️ Reads the facts of a root and its images without following links. */
export function observeCasVolumeV1(root:string,backing:string,reset:boolean,platform:NodeJS.Platform=process.platform):CasVolumeFactsV1{
 const kind=(path:string)=>{try{const row=lstatSync(path);return row.isSymbolicLink()?"other":row.isFile()?"file":row.isDirectory()?"directory":"other";}catch(error){if((error as NodeJS.ErrnoException).code==="ENOENT")return"absent";throw error;}};
 const picture=kind(backing),state=kind(root),old=kind(root+protocol.legacyImageSuffix);
 const rootFact=():CasVolumeFactsV1["root"]=>{
  if(state==="absent")return"absent";if(state!=="directory")return"other";
  try{if(statSync(root).dev!==statSync(dirname(root)).dev)return"mounted";}catch{return"other";}
  const names=readdirSync(root);return names.length===0?"empty":names.includes(protocol.marker)?"populated":"other";
 };
 const bundle=picture==="directory"&&existsSync(join(backing,"Info.plist"));
 return Object.freeze({platform:platform==="darwin"?"darwin":"other",image:picture==="absent"?"absent":bundle?"bundle":"other",legacy:old==="file"?"file":"absent",root:rootFact(),reset});
}

/** 🩹️ Whether the store root is the mounted volume: its device differs from the one of its parent. */
export const casVolumeMountedV1=(root:string):boolean=>{try{return statSync(root).dev!==statSync(dirname(root)).dev;}catch{return false;}};

/** 🏠️ The image next to a store root. */
export const casVolumeImageV1=(root:string):string=>root+protocol.imageSuffix;

/** 🔌️ What the effects need from the host: a command runner, a line reporter and the cancellation of the run. */
export type CasVolumePortsV1=Readonly<{run(program:string,args:readonly string[],signal:AbortSignal):Promise<unknown>;say(line:string):void;signal:AbortSignal}>;
const fill=(row:{en:string;de:string},values:Record<string,string|number>):string=>[row.en,row.de].map(text=>text.replace(/\{(\w+)\}/gu,(_,key:string)=>String(values[key]))).join(" / ");
/** 📣️ The bilingual line of one outcome. */
export const casVolumeTextV1=(name:keyof typeof texts,values:Record<string,string|number>):string=>fill(texts[name],values);

/** ⚙️ The default runner: one program with a closed argument list, cancellable, bounded in time. */
export const casVolumeRunV1=(program:string,args:readonly string[],signal:AbortSignal):Promise<string>=>new Promise((done,fail)=>{logCasVolumeCallV1(program,args);execFile(program,[...args],{signal,timeout:protocol.commandMilliseconds,maxBuffer:1<<24,encoding:"utf8"},(error,stdout)=>error?fail(error):done(stdout));});

/** 🔎️ Appends one line to `<root>.volume-calls.log` next to the volume for every `hdiutil` call that detaches, compacts or attaches: the time, the program and its arguments, this process, its parent and the parent's command line, so a volume that disappears can be traced to its caller. */
function logCasVolumeCallV1(program:string,args:readonly string[]):void{
 if(!/hdiutil$/u.test(program)||!["compact","attach","detach"].includes(args[0]??""))return;
 try{
  const parent=spawnSync("ps",["-o","command=","-p",String(process.ppid)],{encoding:"utf8",timeout:2000}).stdout?.trim().slice(0,200)??"";
  const frames=(new Error().stack??"").split("\n").slice(2,8).map(row=>row.trim()).join(" < ");
  appendFileSync((args[0]==="detach"?String(args[1]):String(args[args.length-1]).replace(/\.sparsebundle$/u,""))+".volume-calls.log",`${new Date().toISOString()} pid ${process.pid} ppid ${process.ppid} parent "${parent}" ${program} ${args.join(" ")} at ${frames}\n`);
 }catch{}
}

/** 🧮️ What a tree holds: its files (links count as files) and their bytes, without the names the volume itself keeps (`inventoryExcluded`); the check that a copy equals its source. */
export function casVolumeInventoryV1(root:string,signal?:AbortSignal):Readonly<{files:number;bytes:number}>{
 let files=0,bytes=0;const pending=[root];
 for(let directory=pending.pop();directory!==undefined;directory=pending.pop()){
  signal?.throwIfAborted();
  for(const entry of readdirSync(directory,{withFileTypes:true})){
   if(directory===root&&protocol.inventoryExcluded.includes(entry.name))continue;
   if(entry.isDirectory())pending.push(join(directory,entry.name));else{files++;try{bytes+=lstatSync(join(directory,entry.name)).size;}catch{}}
  }
 }
 return Object.freeze({files,bytes});
}

/** 🌱️ Creates the elastic image: a sparse bundle declared at the capacity of the protocol (the policy maximum) that carries the silence markers of its seed from the first mount, occupies only the bands that are written and grows without a detach. See https://ss64.com/mac/hdiutil.html */
export function casVolumeCreateArgumentsV1(image:string,seed:string,capacityBytes:number=protocol.capacityBytes):readonly string[]{
 const unit=imageSchema.definitions.ImageProtocol.const.unitBytes;
 if(!Number.isSafeInteger(capacityBytes)||capacityBytes<=0||capacityBytes%unit!==0)throw Error("Unit-aligned elastic volume size required");
 return Object.freeze(["create","-size",String(capacityBytes/unit)+"m","-format",protocol.imageFormat,"-nospotlight","-fs",imageSchema.definitions.ImageProtocol.const.filesystem,"-volname","semio","-srcfolder",seed,image]);
}

/** 🧊️ Puts the store root onto its elastic volume: removes an empty plain directory that sits where the volume belongs and moves one with content aside once as `<root>.unexpected-<stamp>` (never deleted; the write gate keeps a correct mount point empty while unmounted), each only after a fresh check that the path is not a mount point, creates the seeded sparse bundle, attaches it at the root and verifies the silence markers (also on an already mounted volume). A fixed image of the former layout is attached, its entries are copied onto a staged elastic image (rsync, repeated until equal), compared by file count and bytes, and only then is the fixed volume detached without force (retried while readers hold it), the staged image put in place and attached, and the fixed image kept aside; while readers still hold it nothing is swapped and the copy waits for the next start.
 * @see https://ss64.com/mac/hdiutil.html */
export async function ensureCasVolumeV1(root:string,ports:CasVolumePortsV1,options:Readonly<{mountedOf?:(root:string)=>boolean;reset?:boolean;platform?:NodeJS.Platform;capacityBytes?:number;facts?:CasVolumeFactsV1;silence?:(...arguments_:Parameters<typeof applyNativeImageVolumeSilenceV1>)=>Promise<unknown>;pause?:(milliseconds:number)=>Promise<void>}>={}):Promise<CasVolumePlanV1>{
 const backing=casVolumeImageV1(root),legacy=root+protocol.legacyImageSuffix,staged=root+protocol.migratingSuffix+protocol.imageSuffix,decision=casVolumePlanV1(options.facts??observeCasVolumeV1(root,backing,options.reset===true,options.platform)),silence=options.silence??applyNativeImageVolumeSilenceV1;
 const pause=options.pause??(milliseconds=>new Promise<void>(done=>setTimeout(done,milliseconds)));
 if(decision.refusal){ports.say(casVolumeTextV1(decision.refusal,{root,image:backing}));return decision;}
 const hdiutil=(...args:string[])=>ports.run(nativeImageHdiutilProgramV1,args,ports.signal);
 const attachAt=async(path:string,mount:string)=>{mkdirSync(mount,{recursive:true});requireNativeImageMountPointBareV1(mount);await ports.run(image.attachProgram,[...image.attachArguments,image.attachMountPointFlag,mount,path],ports.signal);};
 const owner=casOwnerIssuerV1("cas-volume");
 const detachOwn=async(mount:string,image:string)=>{const request={image,mount,force:"never",owner} as const;requireImageDetachedV1(await detachDiskImageAsyncV1(request,{run:imageRunOfThrowingV1((program,args)=>ports.run(program,args,ports.signal))}),request);};
 const detachFirmly=async(mount:string,image:string)=>{
  for(let attempt=1;;attempt++){
   try{await detachOwn(mount,image);return;}
   catch(error){if(attempt>=protocol.detachAttempts||ports.signal.aborted)throw error;if(attempt%protocol.detachReportEvery===0)ports.say(casVolumeTextV1("detach-waiting",{root:mount,attempt,attempts:protocol.detachAttempts,seconds:Math.round(attempt*protocol.detachBackoffMilliseconds/1000)}));await pause(protocol.detachBackoffMilliseconds);}
  }
 };
 const create=async(path:string)=>{
  mkdirSync(dirname(path),{recursive:true});
  const free=nativeStatfsSyncV1(dirname(path));
  if(free.bavail*free.bsize<image.minimumFilesystemBytes)throw Error(casVolumeTextV1("no-room",{image:path}));
  ports.say(casVolumeTextV1("creating",{image:path,gib:Math.round((options.capacityBytes??protocol.capacityBytes)/1073741824*10)/10}));
  const seed=createNativeImageVolumeSilenceSeedV1();
  try{await nativeImageGrowRetryV1(async()=>{await hdiutil(...casVolumeCreateArgumentsV1(path,seed.directory,options.capacityBytes));},options.pause);}finally{seed.dispose();}
 };
 const setAside=async()=>{const aside=root+protocol.unexpectedInfix+Date.now().toString(36);ports.say(casVolumeTextV1("unexpected",{root,aside}));await rename(root,aside);};
 for(const action of decision.actions){
  ports.signal.throwIfAborted();
  if(action==="remove-root"&&!(options.mountedOf??casVolumeMountedV1)(root)){try{rmdirSync(root);}catch(error){if((error as NodeJS.ErrnoException).code==="ENOTEMPTY"&&!(options.mountedOf??casVolumeMountedV1)(root))await setAside();else if((error as NodeJS.ErrnoException).code!=="ENOENT")throw error;}}
  if(action==="quarantine-root"&&!(options.mountedOf??casVolumeMountedV1)(root))await setAside();
  if(action==="create-image")await create(backing);
  if(action==="attach"){ports.say(casVolumeTextV1("attaching",{root}));await attachAt(backing,root);await applyNativeImageVolumeSilenceV1(root,"open",{check:()=>ports.signal.throwIfAborted()});}
  if(action==="attach-legacy"){ports.say(casVolumeTextV1("attaching-legacy",{root,image:legacy}));await attachAt(legacy,root);}
  if(action==="stage-image"){ports.say(casVolumeTextV1("staging",{image:staged}));if(!existsSync(join(staged,"Info.plist")))await create(staged);}
  if(action==="migrate"){
   const stage=root+protocol.stagingSuffix;
   await attachAt(staged,stage);
   let stageMounted=true;
   try{
    let source=casVolumeInventoryV1(root,ports.signal),copy=casVolumeInventoryV1(stage,ports.signal);
    for(let pass=1;pass<=protocol.copyPasses;pass++){
     ports.signal.throwIfAborted();
     ports.say(casVolumeTextV1("copying",{root,pass,passes:protocol.copyPasses}));
     await ports.run(protocol.copyProgram,[...protocol.copyArguments,root+"/",stage+"/"],ports.signal).catch((error:{code?:unknown})=>{if(!protocol.copyVanishedCodes.includes(error.code as number))throw error;});
     source=casVolumeInventoryV1(root,ports.signal);copy=casVolumeInventoryV1(stage,ports.signal);
     if(pass>=2&&source.files===copy.files&&source.bytes===copy.bytes)break;
    }
    ports.say(casVolumeTextV1("verifying",{files:copy.files,gib:Math.round(copy.bytes/1073741824*100)/100}));
    if(source.files!==copy.files||source.bytes!==copy.bytes){ports.say(casVolumeTextV1("mismatch",{root,files:source.files,copied:copy.files}));throw Error(casVolumeTextV1("mismatch",{root,files:source.files,copied:copy.files}));}
    try{await detachFirmly(root,legacy);}
    catch(error){ports.say(casVolumeTextV1("migrate-held",{root,message:String((error as Error)?.message??error).slice(0,160)}));throw error;}
    await detachFirmly(stage,staged);stageMounted=false;
    await rename(staged,backing);
    const aside=legacy+protocol.quarantineInfix+Date.now().toString(36);
    await rename(legacy,aside);
    await attachAt(backing,root);await applyNativeImageVolumeSilenceV1(root,"open",{check:()=>ports.signal.throwIfAborted()});
    ports.say(casVolumeTextV1("migrated",{root,image:backing,aside}));
   }finally{
    if(stageMounted)await detachOwn(stage,staged).catch(()=>undefined);
    try{rmdirSync(stage);}catch{}
   }
  }
 }
 if(decision.outcome==="ready")await silence(root,"open",{check:()=>ports.signal.throwIfAborted()}).catch((error:unknown)=>{if(ports.signal.aborted)throw error;ports.say(casVolumeTextV1("silence-failed",{root,message:String((error as Error)?.message??error).slice(0,200)}));});
 ports.say(casVolumeTextV1("ready",{root}));return decision;
}

/** 🩹️ Keeps the store on its volume: when the elastic image exists but the root is not its mounted volume (something detached it), notices in both languages are said, the plain spill that formed in the meantime is moved aside and the image is attached again through `ensureCasVolumeV1`. Answers `absent` (no elastic volume here), `mounted` (nothing to do), `healed` or `failed`.
 * @see https://ss64.com/mac/hdiutil.html */
export async function healCasVolumeV1(root:string,ports:CasVolumePortsV1,options:Readonly<{platform?:NodeJS.Platform;mountedOf?:(root:string)=>boolean;silence?:(...arguments_:Parameters<typeof applyNativeImageVolumeSilenceV1>)=>Promise<unknown>;pause?:(milliseconds:number)=>Promise<void>}>={}):Promise<"absent"|"mounted"|"healed"|"failed">{
 if((options.platform??process.platform)!=="darwin"||!existsSync(join(casVolumeImageV1(root),"Info.plist")))return"absent";
 const mounted=options.mountedOf??casVolumeMountedV1;
 if(mounted(root))return"mounted";
 ports.say(casVolumeTextV1("unmounted",{root}));
 await ensureCasVolumeV1(root,ports,{mountedOf:mounted,platform:options.platform??"darwin",...options.silence===undefined?{}:{silence:options.silence},...options.pause===undefined?{}:{pause:options.pause}});
 if(!mounted(root)){ports.say(casVolumeTextV1("heal-failed",{root}));return"failed";}
 ports.say(casVolumeTextV1("healed",{root}));return"healed";
}
