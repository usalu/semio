import schema from "./🧬️schema/batch-files.json" with {type:"json"};
import {snapshotWorkerReplyV1} from "../🚪️worker/🟦️.ts";
import { refuseBuildV1 } from "../../📖️texts/🟦️.ts";

const protocol=schema.definitions.Protocol.const;
const pair=schema.definitions.Result.properties.results.items.anyOf[0]!.items!;
const fingerprint=new RegExp(pair[0]!.pattern!),sha256=new RegExp(pair[1]!.pattern!);
const version=schema.definitions.Request.properties.version.const;
export const snapshotCopyMaximumV1=protocol.maximumFiles;

/** 🪞️ Copies and hashes one bounded set of regular files using the admitted executable. */
export async function snapshotBatchCopyV1(source:string,target:string,paths:readonly string[],retries:number,signal?:AbortSignal):Promise<([string,string]|null|false)[]|undefined>{
 const reply=await snapshotWorkerReplyV1(protocol,{version,source,target,paths,retries},signal);
 if(reply===undefined)return undefined;
 if(!reply||typeof reply!=="object"||Object.keys(reply).length!==2||!("version" in reply)||reply.version!==version||!("results" in reply)||!Array.isArray(reply.results)
    ||reply.results.length!==paths.length||!reply.results.every(value=>value===false||value===null||Array.isArray(value)&&value.length===2&&typeof value[0]==="string"&&fingerprint.test(value[0])
      &&typeof value[1]==="string"&&sha256.test(value[1]))){
  throw refuseBuildV1("invalid","snapshot.invalid-snapshot-batch-copy-reply");
 }
 return reply.results;
}
