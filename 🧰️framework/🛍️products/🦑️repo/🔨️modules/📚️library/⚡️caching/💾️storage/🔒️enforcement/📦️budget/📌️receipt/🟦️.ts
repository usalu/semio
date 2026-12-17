import {closeSync, constants, fstatSync, lstatSync, openSync, readSync, type BigIntStats} from "node:fs";
import schema from "../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/📁️directory/🧬️schema/🔣️.json" with {type:"json"};
import {join} from "node:path";

const {receipt,maximumReceiptBytes}=schema.definitions.Growth.const;

function sameReceipt(before:BigIntStats,after:BigIntStats):boolean{
 return after.isFile()&&after.nlink===1n&&before.dev===after.dev&&before.ino===after.ino
  &&before.size===after.size&&before.mtimeNs===after.mtimeNs&&before.ctimeNs===after.ctimeNs;
}

/** 🧾️ Reads the capacity pinned by a bounded original partition receipt.
 * @see ../🧬️schema/🔣️.json */
export function readPartitionReceiptBytesV1(directory:string):number|null|"missing"{
 const path=join(directory,receipt);
 let found=false;
 try{
  const before=lstatSync(path,{bigint:true});
  found=true;
  if(!before.isFile()||before.nlink!==1n||before.size>BigInt(maximumReceiptBytes))return null;
  const descriptor=openSync(path,constants.O_RDONLY|(constants.O_NOFOLLOW??0)|(constants.O_NONBLOCK??0));
  try{
   if(!sameReceipt(before,fstatSync(descriptor,{bigint:true})))return null;
   const bytes=Buffer.alloc(Number(before.size)+1);
   let count=0;
   while(count<bytes.length){
    const read=readSync(descriptor,bytes,count,bytes.length-count,count);
    if(read===0)break;
    count+=read;
   }
   if(count!==Number(before.size)||!sameReceipt(before,fstatSync(descriptor,{bigint:true}))||!sameReceipt(before,lstatSync(path,{bigint:true})))return null;
   const record=JSON.parse(bytes.toString("utf8",0,count)) as {maximumPhysicalBytes?:unknown};
   const capacity=record.maximumPhysicalBytes;
   return typeof capacity==="number"&&Number.isSafeInteger(capacity)&&capacity%1048576===0&&capacity>=33554432?capacity:null;
  }finally{closeSync(descriptor);}
 }catch(error){return !found&&(error as NodeJS.ErrnoException)?.code==="ENOENT"?"missing":null;}
}

/** 📌️ The capacity a partition keeps: the one its receipt pins when it is born (a changed declaration takes effect only through the explicit reset that births a new partition), else the declared capacity. */
export function pinnedPartitionCapacityV1(directory:string,declaredBytes:number):number{
 const receipt=readPartitionReceiptBytesV1(directory);return typeof receipt==="number"?receipt:declaredBytes;
}
