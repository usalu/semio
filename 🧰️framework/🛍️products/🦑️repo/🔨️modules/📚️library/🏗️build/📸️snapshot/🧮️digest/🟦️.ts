import {snapshotWorkerReplyV1} from "../🚪️worker/🟦️.ts";
import {createHash} from "node:crypto";
import {compareUtf8V1} from "../../🧂️text-bytes/🟨️.mjs";
import {profileMarkV1} from "../../⏱️profile/🟨️.mjs";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

const protocol=schema.definitions.Protocol.const;
type DigestV1=Readonly<{digest:string;files:number}>;

/** 🔢️ Hashes source paths in canonical UTF-8 order using the declared record framing. */
export function snapshotDigestRowsV1(paths:string[],value:(path:string)=>string):DigestV1{
 const hash=createHash("sha256");
 for(const path of paths.sort(compareUtf8V1))hash.update(path+"\0"+value(path)+"\n");
 return {digest:"sha256:"+hash.digest("hex"),files:paths.length};
}

/** 🪪️ Computes a closed physical cut's digest through its bound repository executable. */
export async function snapshotSealedDigestV1(file:string,entries:Record<string,[string,string|null]>,signal?:AbortSignal):Promise<DigestV1>{
 const row=await snapshotWorkerReplyV1(protocol,{version:1,cut:file},signal);
 if(row!==undefined){
  if(!row||typeof row!=="object"||!("version" in row)||row.version!==1||!("files" in row)||typeof row.files!=="number"||!Number.isSafeInteger(row.files)||row.files<0||!("digest" in row)||typeof row.digest!=="string"||!/^sha256:[a-f0-9]{64}$/u.test(row.digest))throw Error("Invalid source snapshot digest / Ungültige Quellprüfsumme");
  profileMarkV1("snapshot.native-digest",String(row.files));return {files:row.files,digest:row.digest};
 }
 return snapshotDigestRowsV1(Object.keys(entries),path=>{
  signal?.throwIfAborted();
  const hash=entries[path]![1];
  if(hash===null)throw Error("Source content digest required / Quellprüfsumme erforderlich");
  return hash;
 });
}
