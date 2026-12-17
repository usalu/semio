import {readFileSync} from "node:fs";
import {join} from "node:path";

/** 🧾️ The size a partition receipt pins: a whole number of MiB of at least 32 MiB, else null for an unreadable or malformed receipt; `missing` marks a partition that is not born yet.
 * @see ../🧬️schema/🔣️.json */
export function readPartitionReceiptBytesV1(directory:string):number|null|"missing"{
 try{
  const bytes=(JSON.parse(readFileSync(join(directory,"image.json"),"utf8")) as {maximumPhysicalBytes?:unknown}).maximumPhysicalBytes;
  return Number.isSafeInteger(bytes)&&(bytes as number)%1048576===0&&(bytes as number)>=33554432?bytes as number:null;
 }catch(error){return (error as NodeJS.ErrnoException)?.code==="ENOENT"?"missing":null;}
}
/** 📌️ The capacity a partition keeps: the one its receipt pins when it is born (a changed declaration takes effect only through the explicit reset that births a new partition), else the declared capacity. */
export function pinnedPartitionCapacityV1(directory:string,declaredBytes:number):number{
 const receipt=readPartitionReceiptBytesV1(directory);return typeof receipt==="number"?receipt:declaredBytes;
}
