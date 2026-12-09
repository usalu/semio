import {snapshotWorkerReplyV1} from "../🚪️worker/🟦️.ts";
import {createHash} from "node:crypto";
import {compareUtf8V1} from "../../🧂️text-bytes/🟨️.mjs";
import {profileMarkV1} from "../../⏱️profile/🟨️.mjs";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};
import {snapshotFingerprintExecutableV1} from "../📋️inventory/🪪️fingerprint/🟦️.ts";
import { refuseBuildV1 } from "../../📖️texts/🟦️.ts";

const protocol=schema.definitions.Protocol.const;
type DigestV1=Readonly<{digest:string;files:number}>;

/** 🔑️ Binds executable source classification to the snapshot digest while retaining raw content hashes. */
export const snapshotDigestValueV1=(sha256:string,executable:boolean):string=>executable?sha256+protocol.executableMark:sha256;

/** 🔢️ Hashes source paths in canonical UTF-8 order using the declared record framing. */
export function snapshotDigestRowsV1(paths:string[],value:(path:string)=>string):DigestV1{
 const hash=createHash("sha256");
 for(const path of paths.sort(compareUtf8V1))hash.update(path+"\0"+value(path)+"\n");
 return {digest:"sha256:"+hash.digest("hex"),files:paths.length};
}

/** 🪪️ Computes a closed physical cut's digest through its bound repository executable. */
export async function snapshotSealedDigestV1(file:string,entries:Record<string,[string,string|null]>|(()=>Record<string,[string,string|null]>),signal?:AbortSignal):Promise<DigestV1>{
 const row=await snapshotWorkerReplyV1(protocol,{version:schema.definitions.Request.properties.version.const,cut:file},signal);
 if(row!==undefined){
  if(!row||typeof row!=="object"||!("version" in row)||row.version!==1||!("files" in row)||typeof row.files!=="number"||!Number.isSafeInteger(row.files)||row.files<0||!("digest" in row)||typeof row.digest!=="string"||!/^sha256:[a-f0-9]{64}$/u.test(row.digest))throw refuseBuildV1("invalid","snapshot.invalid-source-snapshot-digest");
  profileMarkV1("snapshot.native-digest",String(row.files));return {files:row.files,digest:row.digest};
 }
 const rows=typeof entries==="function"?entries():entries;
 return snapshotDigestRowsV1(Object.keys(rows),path=>{
  signal?.throwIfAborted();
  const [fingerprint,hash]=rows[path]!;
  if(hash===null)throw refuseBuildV1("invalid","snapshot.source-content-digest-required");
  return snapshotDigestValueV1(hash,snapshotFingerprintExecutableV1(fingerprint));
 });
}
