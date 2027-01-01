import {createHash} from "node:crypto";
import {existsSync,mkdirSync,readFileSync,renameSync,writeFileSync} from "node:fs";
import {dirname,join} from "node:path";
import {snapshotReadManifestV1,type SnapshotModeV1,type SnapshotReceiptV1} from "../🟦️.ts";
import {type SnapshotPolicyV1} from "../🪨️lane-store/🟦️.ts";
import {snapshotRecordDigestEntriesV1,snapshotSealedDigestV1} from "../🧮️digest/🟦️.ts";
import {snapshotLeaseTakeV1} from "../🔒️lease/🟦️.ts";
import {SnapshotRefusalV1} from "../🎯️source/🟦️.ts";
import {snapshotTextV1,type SnapshotTextKeyV1} from "../📖️texts/🟦️.ts";

/** 🔁️ What a run asks to keep and reuse: the key of its task and roots, the pin the dev typed (`last` or a digest) or the automatic one from the environment, and whether a pin that cannot be kept refuses (typed) or recaptures (automatic). */
export type SnapshotRetainV1=Readonly<{key:string;task:string;roots:readonly string[];pin?:string;explicit:boolean}>;

/** 📒️ The snapshot a task of one checkout ran on last: its digest and the lane that holds it. */
export type SnapshotRecordV1=Readonly<{version:1;task:string;roots:readonly string[];digest:string;lane:string}>;

/** 🔑️ The key of the task and the extra roots it runs with: one record per pair, so a retry of the same task finds the snapshot of its first attempt and no other. */
export const snapshotReuseKeyV1=(task:string,roots:readonly string[]):string=>createHash("sha256").update(JSON.stringify([task,[...roots]])).digest("hex").slice(0,16);

const fileV1=(base:string,key:string):string=>join(base,".reuse",key+".json");

/** 📝️ Records the snapshot a task runs on, atomically beside the lanes of its checkout. */
export function snapshotReuseWriteV1(base:string,key:string,record:SnapshotRecordV1):void{
 const file=fileV1(base,key),temporary=`${file}.${process.pid}.tmp`;
 mkdirSync(dirname(file),{recursive:true});writeFileSync(temporary,JSON.stringify(record));renameSync(temporary,file);
}

/** 📖️ Reads the record of a key, nothing when there is none or it is not one. */
export function snapshotReuseReadV1(base:string,key:string):SnapshotRecordV1|undefined{
 try{const record=JSON.parse(readFileSync(fileV1(base,key),"utf8")) as SnapshotRecordV1;return record.version===1&&typeof record.digest==="string"&&typeof record.lane==="string"?record:undefined;}catch{return undefined;}
}

/** 🧭️ The answer of a reuse: the lane leased again with the receipt it was captured with, or the reason it cannot be reused. */
export type SnapshotReuseV1=Readonly<{kind:"reused";lane:string;release:()=>void;receipt:SnapshotReceiptV1}>|Readonly<{kind:"refused";reason:"none"|"other"|"busy"|"moved";values:Readonly<Record<string,string>>}>;

/** ♻️ Takes the recorded snapshot of a task again instead of capturing a new one: the pin must name the recorded digest, the lane must be free to lease, and the lane must still hold exactly that digest (its receipt and the digest sealed over its manifest agree and the folder exists). The lane is not touched, so what the first attempt compiled from stays what the retry compiles from. */
export async function snapshotReuseTakeV1(base:string,retain:SnapshotRetainV1,mode:SnapshotModeV1,limits:SnapshotPolicyV1,signal?:AbortSignal):Promise<SnapshotReuseV1>{
 const record=snapshotReuseReadV1(base,retain.key);
 if(record===undefined)return {kind:"refused",reason:"none",values:{}};
 if(retain.pin!=="last"&&retain.pin!==record.digest)return {kind:"refused",reason:"other",values:{recorded:record.digest,digest:retain.pin??""}};
 const release=await snapshotLeaseTakeV1(base,record.lane,limits.storage.lockSuffix,process.pid,false);
 if(release===undefined)return {kind:"refused",reason:"busy",values:{lane:record.lane}};
 let handedOff=false;
 try{
  signal?.throwIfAborted();
  const receipt=JSON.parse(readFileSync(join(base,record.lane+".receipt.json"),"utf8")) as SnapshotReceiptV1,manifest=join(base,record.lane+"."+limits.storage.manifestFile);
  const sealed=await snapshotSealedDigestV1(manifest,()=>snapshotRecordDigestEntriesV1(snapshotReadManifestV1(manifest).entries),signal);
  signal?.throwIfAborted();
  if(receipt.digest===record.digest&&sealed.digest===record.digest&&receipt.consistent&&receipt.mode===mode&&existsSync(receipt.snapshotRoot)){
   handedOff=true;
   return {kind:"reused",lane:record.lane,release,receipt};
  }
 }catch{signal?.throwIfAborted();}
 finally{if(!handedOff)release();}
 return {kind:"refused",reason:"moved",values:{lane:record.lane,digest:record.digest}};
}

/** 🗣️ The refusal of a typed pin in the chosen languages, each with the reason in that language. */
export const snapshotReuseRefusalV1=(languages:readonly ("en"|"de")[],task:string,answer:Extract<SnapshotReuseV1,{kind:"refused"}>):SnapshotRefusalV1=>new SnapshotRefusalV1(languages.map(language=>snapshotTextV1(language,"pin.refused",{task,reason:snapshotTextV1(language,`pin.reason.${answer.reason}` as SnapshotTextKeyV1,answer.values)})).join("\n"));
