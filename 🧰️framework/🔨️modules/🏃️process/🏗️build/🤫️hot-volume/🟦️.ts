import{execFileSync}from"node:child_process";
import{join}from"node:path";
import{bindCatalogV1,handleTextV1}from"../🗣️language/📖️catalog/🟦️.ts";
import{applyNativeImageVolumeSilenceV1,hasNativeImageVolumeSilenceMarkerV1,nativeImageSeededCreateArgumentsV1,observeNativeImageVolumeSilenceV1,type NativeImageVolumeSilenceHooksV1}from"../../📦️artifacts/🏗️native-build/💾️storage/🍎️image/🤫️silence/🟦️.ts";
import{nativeImageHdiutilProgramV1}from"../../📦️artifacts/🏗️native-build/💾️storage/🍎️image/🛠️hdiutil/🟦️.ts";
import{nativeImageAttachArgumentsV1,nativeImageAttachProgramV1}from"../../📦️artifacts/🏗️native-build/💾️storage/🍎️image/👤️owners/🟦️.ts";
import schema from"./🧬️schema/🔣️.json"with{type:"json"};

/** 🤫️ The protocol of the hot volume: which mounts are the system data volume, the name and size of the dedicated volume.
 * @see ./🧬️schema/🔣️.json */
export const HOT_VOLUME_PROTOCOL_V1=schema.definitions.Protocol.const;
/** 🗣️ The bilingual catalog of what `repo` says about the volume of the machine state. */
export const HOT_VOLUME_TEXTS_V1=bindCatalogV1("hot-volume",schema.definitions.Messages.const);
export type HotVolumeActionV1=(typeof schema.definitions.Actions.enum)[number];
export type HotVolumeFactsV1=Readonly<{platform:string;kind:"system"|"volume"|"unknown";marker:"present"|"absent"|"unsafe"}>;
export type HotVolumeLanguageV1="en"|"de"|"both";

/** ⚖️ The whole decision, pure: only macOS has a file event log to silence; a volume whose mount cannot be determined counts as logging; a marker that is there means silent; the system data volume cannot be silenced by a user and needs a volume of its own (`provision`); any other mount is silenced in place (`silence`), which also refuses an unsafe marker. The independent Python oracle judges the same table.
 * @see ./🧪️tests/🟦️.ts */
export function decideHotVolumeV1(facts:HotVolumeFactsV1):HotVolumeActionV1{
 if(facts.platform!==HOT_VOLUME_PROTOCOL_V1.platform)return"not-applicable";
 if(facts.kind==="unknown")return"unknown";
 if(facts.marker==="present")return"silent";
 return facts.kind==="system"?"provision":"silence";
}

/** 🔌️ What the reader of the facts needs from the machine: the platform and the mount point that holds a directory. */
export type HotVolumePortsV1=Readonly<{platform:string;mountOf(directory:string):string|null}>;

/** 🔎️ The mount point holding a directory, read with `df -P` (macOS and Linux share its layout), `null` when it cannot be read. */
export function mountOfDirectoryV1(directory:string):string|null{
 try{
  const rows=execFileSync("df",["-P",directory],{encoding:"utf8",timeout:HOT_VOLUME_PROTOCOL_V1.dfTimeoutMilliseconds,stdio:["ignore","pipe","ignore"]}).trim().split("\n");
  return/^\S+\s+\d+\s+\d+\s+\d+\s+\d+%\s+(.+)$/u.exec(rows.at(-1)??"")?.[1]??null;
 }catch{return null;}
}

/** 🔎️ Reads what the decision needs about the volume that holds a directory: its kind (the system data volume, another mount, or unknown) and the state of its `no_log` marker. */
export function readHotVolumeFactsV1(directory:string,ports:HotVolumePortsV1={platform:process.platform,mountOf:mountOfDirectoryV1}):Readonly<{facts:HotVolumeFactsV1;mount:string|null}>{
 const unknown=(mount:string|null):Readonly<{facts:HotVolumeFactsV1;mount:string|null}>=>Object.freeze({facts:Object.freeze<HotVolumeFactsV1>({platform:ports.platform,kind:"unknown",marker:"absent"}),mount});
 if(ports.platform!==HOT_VOLUME_PROTOCOL_V1.platform)return unknown(null);
 const mount=ports.mountOf(directory);
 if(mount===null)return unknown(null);
 const kind:HotVolumeFactsV1["kind"]=HOT_VOLUME_PROTOCOL_V1.systemMounts.includes(mount)?"system":"volume";
 let marker:HotVolumeFactsV1["marker"]="absent";
 try{marker=hasNativeImageVolumeSilenceMarkerV1(mount)?"present":observeNativeImageVolumeSilenceV1(mount).marker==="other"?"unsafe":"absent";}catch{marker="unsafe";}
 return Object.freeze({facts:Object.freeze<HotVolumeFactsV1>({platform:ports.platform,kind,marker}),mount});
}

/** 🧱️ The two closed command lists that give the machine state a volume of its own with the event log switched off from its first mount: the seeded creation of the image (grown to `bytes` afterwards) and its attach at the directory by the stack the cache images use. Pure; `seed` is the folder of `createNativeImageVolumeSilenceSeedV1`. */
export function hotVolumeProvisionPlanV1(directory:string,imageFolder:string,seed:string,bytes:number=HOT_VOLUME_PROTOCOL_V1.imageBytes):Readonly<{create:readonly string[];attach:readonly string[]}>{
 const image=join(imageFolder,HOT_VOLUME_PROTOCOL_V1.imageName);
 return Object.freeze({create:nativeImageSeededCreateArgumentsV1(bytes,image,seed),attach:nativeImageAttachArgumentsV1(directory,image)});
}

/** 🗣️ The bilingual line for a decision. */
export function hotVolumeTextV1(action:HotVolumeActionV1,values:Readonly<{directory:string;mount?:string|null;create?:string;attach?:string}>,language:HotVolumeLanguageV1="both"):string{
 const one=(lang:"en"|"de")=>handleTextV1(HOT_VOLUME_TEXTS_V1,"hot."+action,lang,action==="not-applicable"||action==="unknown"?{directory:values.directory}:action==="provision"?{directory:values.directory,mount:values.mount??"",create:values.create??"",attach:values.attach??""}:{directory:values.directory,mount:values.mount??""});
 return language==="both"?one("en")+" / "+one("de"):one(language);
}

/** 🔇️ Makes the volume of the machine state silent where a user can: reads the facts, and for a mount of its own writes the `no_log` marker through the existing image silence (idempotent, cancellable); for the system data volume it only says, in both languages, how to give the state a volume of its own; elsewhere it does nothing. Answers the action and the line.
 * @see ./🧪️tests/🟦️.ts */
export async function ensureHotVolumeSilenceV1(directory:string,hooks:NativeImageVolumeSilenceHooksV1,options:Readonly<{ports?:HotVolumePortsV1;imageFolder?:string;seed?:string;language?:HotVolumeLanguageV1}>={}):Promise<Readonly<{action:HotVolumeActionV1;line:string}>>{
 const{facts,mount}=readHotVolumeFactsV1(directory,options.ports),action=decideHotVolumeV1(facts);
 if(action==="silence"&&mount!==null)await applyNativeImageVolumeSilenceV1(mount,"open",hooks);
 const plan=action==="provision"?hotVolumeProvisionPlanV1(directory,options.imageFolder??directory+".image",options.seed??"<seed>"):undefined;
 return Object.freeze({action,line:hotVolumeTextV1(action,{directory,mount,...plan===undefined?{}:{create:nativeImageHdiutilProgramV1+" "+plan.create.join(" "),attach:nativeImageAttachProgramV1+" "+plan.attach.join(" ")}},options.language)});
}
