import{isRepoErrorV1,type RepoErrorV1}from"../../../../../../🏗️build/🗣️language/🚨️error/🟦️.ts";
import{refuseNativeBuildV1}from"../../../../📖️texts/🟦️.ts";
import schema from"./🧬️schema/🔣️.json"with{type:"json"};

const policy=schema.definitions.Policy.const;
/** 🪫️ What an existing-only opener observed of the image directory: `mounted` is attached and verified, `inactive` is a verified published backing that is not attached, `absent` has no published image. */
export type NativeExistingImageStateV1="mounted"|"inactive"|"absent";
/** 🔌️ `mounted` observes only an attached image and refuses otherwise; `remounting` also remounts a verified inactive backing under the maintenance custody. */
export type NativeExistingOpenRequestV1="mounted"|"remounting";
/** ⚖️ `use` the attached image, `remount` the verified inactive backing, or `refuse` with a typed refusal. */
export type NativeExistingOpenVerdictV1="use"|"remount"|"refuse";

/** 🔎️ Recognizes a unique, unmounted image inventory during the read-only reserved remounting inspection. This grants no authority to alter the image; the exclusive owner must inspect again. */
export function isNativeExistingStrandedReadV1(input:Readonly<{request:string;stage:string;retirement:boolean;image:string;root:string;images:readonly unknown[];maximumEntities:number}>):boolean{
 if(input.request!=="remounting"||input.stage!=="reserved"||input.retirement||!Number.isSafeInteger(input.maximumEntities)||input.maximumEntities<1)return false;
 const record=(value:unknown):value is Record<string,unknown>=>!!value&&typeof value==="object"&&!Array.isArray(value),device=(value:unknown):value is string=>typeof value==="string"&&/^\/dev\/disk[0-9]+(?:s[0-9]+)*$/u.test(value),whole=(value:string)=>value.replace(/(?:s[0-9]+)+$/u,"");
 if(input.images.some(row=>!record(row)||!Array.isArray(row["system-entities"])||row["system-entities"].length>input.maximumEntities))return false;
 const rows=input.images as Record<string,unknown>[],matching=rows.filter(row=>row["image-path"]===input.image);
 if(matching.length!==1)return false;
 const entities=matching[0]!["system-entities"] as unknown[];
 if(entities.some(entity=>!record(entity)||!device(entity["dev-entry"])||"mount-point" in entity&&entity["mount-point"]!==""))return false;
 const entries=entities as Record<string,unknown>[],names=entries.map(entity=>entity["dev-entry"] as string),physical=entries.filter(entity=>entity["content-hint"]==="GUID_partition_scheme");
 if(new Set(names).size!==names.length||physical.length!==1||!/^\/dev\/disk[0-9]+$/u.test(physical[0]!["dev-entry"] as string))return false;
 const disks=new Set(names.map(whole));
 return rows.every(row=>row===matching[0]||(row["system-entities"] as unknown[]).every(entity=>record(entity)&&device(entity["dev-entry"])&&!disks.has(whole(entity["dev-entry"]))&&(!("mount-point" in entity)||typeof entity["mount-point"]==="string"&&entity["mount-point"]!==input.root&&!entity["mount-point"].startsWith(input.root+"/"))));
}

/** ⚖️ Decides one existing-only open from the observed state: an attached image is used, a verified inactive backing is remounted only when remounting was requested, and an absent image is always refused because nothing publishes it here.
 * @see ./🧪️tests/🟦️.ts */
export function decideNativeExistingOpenV1(input:Readonly<{request:NativeExistingOpenRequestV1;state:NativeExistingImageStateV1}>):NativeExistingOpenVerdictV1{
 if(input.state==="mounted")return"use";
 return input.state==="inactive"&&input.request==="remounting"?"remount":"refuse";
}

/** 🚨️ The typed refusal of an existing-only open that found no attached image; it names the image directory and the observed state in both languages. */
export function refuseNativeExistingImageNotMountedV1(directory:string,state:Exclude<NativeExistingImageStateV1,"mounted">):RepoErrorV1{
 return refuseNativeBuildV1("refused",state==="inactive"?"storage.existing-native-image-inactive":"storage.existing-native-image-absent",{directory});
}

/** 🔎️ The observed state of an existing-only refusal, or `undefined` when the value is any other error; the message key, never the machine line, tells it. */
export function nativeExistingImageNotMountedStateV1(error:unknown):Exclude<NativeExistingImageStateV1,"mounted">|undefined{
 if(!isRepoErrorV1(error))return undefined;
 return error.key==="native-build."+policy.inactiveKey?"inactive":error.key==="native-build."+policy.absentKey?"absent":undefined;
}

/** 🔁️ Opens one existing image attached through the single `remounting` request: the opener observes the image under its existing shared custody and, when it finds a verified inactive backing, remounts it under the exclusive custody inside the same admitted operation and says so in both languages. No refusal is thrown and caught in between, because a refusal thrown inside an admitted operation closes the process admission and a second open under the same control then fails with it; an absent image refuses with its typed refusal.
 * @see ./🧪️tests/🟦️.ts */
export function openNativeExistingRemountingV1<T>(open:(mode:"remounting")=>Promise<T>):Promise<T>{return open("remounting");}
