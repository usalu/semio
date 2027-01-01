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

type SnapshotDigestEntryV1=readonly [path:string,fingerprint:string,hash:string|null];

function digestOrderedRecordsV1<Row>(rows:Iterable<Row>,record:(row:Row)=>string):DigestV1{
 const hash=createHash("sha256");
 let files=0;
 for(const row of rows){hash.update(record(row));files++;}
 return {digest:"sha256:"+hash.digest("hex"),files};
}

/** 📃️ Yields a record's entries in the digest's stable UTF-8 order. */
export function* snapshotRecordDigestEntriesV1(entries:Readonly<Record<string,readonly [string,string|null]>>):Iterable<SnapshotDigestEntryV1>{
 for(const path of Object.keys(entries).sort(compareUtf8V1)){
  const [fingerprint,hash]=entries[path]!;
  yield [path,fingerprint,hash];
 }
}

/** 🔢️ Hashes source paths in canonical UTF-8 order using the declared record framing. */
export function snapshotDigestRowsV1(paths:string[],value:(path:string)=>string):DigestV1{
 return digestOrderedRecordsV1(paths.sort(compareUtf8V1),path=>path+"\0"+value(path)+"\n");
}

/** 🪪️ Computes a closed physical cut's digest through its bound repository executable. */
export async function snapshotSealedDigestV1(file:string,fallbackRows:()=>Iterable<SnapshotDigestEntryV1>,signal?:AbortSignal):Promise<DigestV1>{
 const row=await snapshotWorkerReplyV1(protocol,{version:schema.definitions.Request.properties.version.const,cut:file},signal);
 if(row!==undefined){
  if(!row||typeof row!=="object"||!("version" in row)||row.version!==1||!("files" in row)||typeof row.files!=="number"||!Number.isSafeInteger(row.files)||row.files<0||!("digest" in row)||typeof row.digest!=="string"||!/^sha256:[a-f0-9]{64}$/u.test(row.digest))throw refuseBuildV1("invalid","snapshot.invalid-source-snapshot-digest");
  profileMarkV1("snapshot.native-digest",String(row.files));return {files:row.files,digest:row.digest};
 }
 return digestOrderedRecordsV1(fallbackRows(),([path,fingerprint,hash])=>{
  signal?.throwIfAborted();
  if(hash===null)throw refuseBuildV1("invalid","snapshot.source-content-digest-required");
  return path+"\0"+snapshotDigestValueV1(hash,snapshotFingerprintExecutableV1(fingerprint))+"\n";
 });
}
