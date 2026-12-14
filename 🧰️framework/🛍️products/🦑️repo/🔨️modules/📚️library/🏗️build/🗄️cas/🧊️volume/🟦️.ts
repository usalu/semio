import {requireNativeImageMountPointBareV1} from "../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/📋️contract/📂️mount/🟦️.ts";
import {execFile} from "node:child_process";
import {lstatSync,mkdirSync,readdirSync,statSync} from "node:fs";
import {nativeStatfsSyncV1} from "../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/📋️contract/🟦️.ts";
import {rm} from "node:fs/promises";
import {dirname} from "node:path";
import imageSchema from "../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧬️schema/🔣️.json" with {type:"json"};
import {applyNativeImageVolumeSilenceV1,createNativeImageVolumeSilenceSeedV1,nativeImageSeededCreateArgumentsV1} from "../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🤫️silence/🟦️.ts";
import {nativeImageGrowRetryV1,nativeImageSparseGrowArgumentsV1} from "../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🪶️sparse/🟦️.ts";
import {nativeImageHdiutilProgramV1} from "../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🛠️hdiutil/🟦️.ts";
import {casVolumeSizedBytesV1} from "./📐️sizing/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

const protocol=schema.definitions.Protocol.const,texts=schema.definitions.Texts.const,image=imageSchema.definitions.ImageProtocol.const;
/** 🧊️ The declared protocol of the owned store volume (single source: the sibling schema document, definition `Protocol`). */
export const CAS_VOLUME_PROTOCOL_V1=Object.freeze(JSON.parse(JSON.stringify(protocol)) as typeof protocol);
/** 🧊️ What is observable about the store root and its image: platform, image file, root directory (`populated` only when it carries a host store), and whether the operator asked for a reset. */
export type CasVolumeFactsV1=Readonly<{platform:"darwin"|"other";image:"absent"|"file"|"other";root:"absent"|"empty"|"populated"|"mounted"|"other";reset:boolean}>;
/** 🧊️ One effect of the plan, in order. */
export type CasVolumeActionV1="remove-root"|"create-image"|"attach";
/** 🧊️ Why a volume is left alone. */
export type CasVolumeRefusalV1="foreign-mount"|"unsafe-image"|"unsafe-root"|"legacy-store";
/** 🧊️ The decision: `native` keeps the plain directory (other platforms), `ready` needs nothing, `change` runs the actions, `refused` names why. */
export type CasVolumePlanV1=Readonly<{outcome:"native"|"ready"|"change"|"refused";actions:readonly CasVolumeActionV1[];refusal:CasVolumeRefusalV1|null}>;
const plan=(outcome:CasVolumePlanV1["outcome"],actions:readonly CasVolumeActionV1[]=[],refusal:CasVolumeRefusalV1|null=null):CasVolumePlanV1=>Object.freeze({outcome,actions:Object.freeze([...actions]),refusal});

/** 🧊️ Decides, from the facts alone, which effects put the store root onto its own volume; pure and language-agnostic, so every implementation and an independent oracle answer the same table.
 * @see https://ss64.com/mac/hdiutil.html */
export function casVolumePlanV1(facts:CasVolumeFactsV1):CasVolumePlanV1{
 if(facts.platform!=="darwin")return plan("native");
 if(facts.image==="other")return plan("refused",[],"unsafe-image");
 if(facts.root==="other")return plan("refused",[],"unsafe-root");
 if(facts.root==="mounted")return facts.image==="file"?plan("ready"):plan("refused",[],"foreign-mount");
 if(facts.root==="populated"&&!facts.reset)return plan("refused",[],"legacy-store");
 const make:CasVolumeActionV1[]=facts.image==="absent"?["create-image","attach"]:["attach"];
 return plan("change",facts.root==="populated"?["remove-root",...make]:make);
}

/** 🔎️ Reads the facts of a root and its image without following links. */
export function observeCasVolumeV1(root:string,backing:string,reset:boolean,platform:NodeJS.Platform=process.platform):CasVolumeFactsV1{
 const kind=(path:string)=>{try{const row=lstatSync(path);return row.isSymbolicLink()?"other":row.isFile()?"file":row.isDirectory()?"directory":"other";}catch(error){if((error as NodeJS.ErrnoException).code==="ENOENT")return"absent";throw error;}};
 const picture=kind(backing),state=kind(root);
 const rootFact=():CasVolumeFactsV1["root"]=>{
  if(state==="absent")return"absent";if(state!=="directory")return"other";
  try{if(statSync(root).dev!==statSync(dirname(root)).dev)return"mounted";}catch{return"other";}
  const names=readdirSync(root);return names.length===0?"empty":names.includes(protocol.marker)?"populated":"other";
 };
 return Object.freeze({platform:platform==="darwin"?"darwin":"other",image:picture==="absent"?"absent":picture==="file"?"file":"other",root:rootFact(),reset});
}

/** 🏠️ The image next to a store root. */
export const casVolumeImageV1=(root:string):string=>root+protocol.imageSuffix;

/** 🔌️ What the effects need from the host: a command runner, a line reporter and the cancellation of the run. */
export type CasVolumePortsV1=Readonly<{run(program:string,args:readonly string[],signal:AbortSignal):Promise<void>;say(line:string):void;signal:AbortSignal}>;
const fill=(row:{en:string;de:string},values:Record<string,string|number>):string=>[row.en,row.de].map(text=>text.replace(/\{(\w+)\}/gu,(_,key:string)=>String(values[key]))).join(" / ");
/** 📣️ The bilingual line of one outcome. */
export const casVolumeTextV1=(name:keyof typeof texts,values:Record<string,string|number>):string=>fill(texts[name],values);

/** ⚙️ The default runner: one program with a closed argument list, cancellable, bounded in time. */
export const casVolumeRunV1=(program:string,args:readonly string[],signal:AbortSignal):Promise<void>=>new Promise((done,fail)=>{execFile(program,[...args],{signal,timeout:protocol.commandMilliseconds,maxBuffer:1<<20},error=>error?fail(error):done());});

/** 🧊️ Puts the store root onto its own volume: removes a legacy store only when `reset` asks, creates the seeded image (it carries `.fseventsd/no_log` from its first mount) and stretches it to its declared size without writing a byte, attaches it at the root and verifies the silence markers (also on an already mounted volume: a volume whose event log cannot be switched off is reported, not hidden). Reports every step in both languages, stops when cancelled and changes nothing on other platforms. */
export async function ensureCasVolumeV1(root:string,ports:CasVolumePortsV1,options:Readonly<{reset?:boolean;platform?:NodeJS.Platform;capacityBytes?:number;facts?:CasVolumeFactsV1;silence?:(...arguments_:Parameters<typeof applyNativeImageVolumeSilenceV1>)=>Promise<unknown>}>={}):Promise<CasVolumePlanV1>{
 const backing=casVolumeImageV1(root),decision=casVolumePlanV1(options.facts??observeCasVolumeV1(root,backing,options.reset===true,options.platform)),silence=options.silence??applyNativeImageVolumeSilenceV1;
 if(decision.refusal){ports.say(casVolumeTextV1(decision.refusal,{root,image:backing}));return decision;}
 for(const action of decision.actions){
  ports.signal.throwIfAborted();
  if(action==="remove-root"){ports.say(casVolumeTextV1("resetting",{root}));await rm(root,{recursive:true,force:true});}
  if(action==="create-image"){
   mkdirSync(dirname(backing),{recursive:true});
   const free=nativeStatfsSyncV1(dirname(backing)),hostFreeBytes=free.bavail*free.bsize,capacity=Math.floor((options.capacityBytes===undefined?casVolumeSizedBytesV1({usedBytes:0,hostFreeBytes}):Math.min(options.capacityBytes,hostFreeBytes/2))/image.unitBytes)*image.unitBytes;
   if(capacity<image.minimumFilesystemBytes)throw Error(casVolumeTextV1("no-room",{image:backing}));
   ports.say(casVolumeTextV1("creating",{image:backing,gib:Math.round(capacity/1073741824*10)/10}));
   const seed=createNativeImageVolumeSilenceSeedV1();
   try{
    await ports.run(nativeImageHdiutilProgramV1,nativeImageSeededCreateArgumentsV1(capacity,backing,seed.directory),ports.signal);
    const grow=nativeImageSparseGrowArgumentsV1(capacity,backing);
    if(grow)await nativeImageGrowRetryV1(()=>ports.run(nativeImageHdiutilProgramV1,grow,ports.signal));
   }finally{seed.dispose();}
  }
  if(action==="attach"){
   ports.say(casVolumeTextV1("attaching",{root}));mkdirSync(root,{recursive:true});requireNativeImageMountPointBareV1(root);
   await ports.run(image.attachProgram,[...image.attachArguments,image.attachMountPointFlag,root,backing],ports.signal);
   await applyNativeImageVolumeSilenceV1(root,"open",{check:()=>ports.signal.throwIfAborted()});
  }
 }
 if(decision.outcome==="ready")await silence(root,"open",{check:()=>ports.signal.throwIfAborted()}).catch((error:unknown)=>{if(ports.signal.aborted)throw error;ports.say(casVolumeTextV1("silence-failed",{root,message:String((error as Error)?.message??error).slice(0,200)}));});
 ports.say(casVolumeTextV1("ready",{root}));return decision;
}
