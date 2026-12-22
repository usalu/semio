import {closeSync,constants,fstatSync,lstatSync,openSync,readSync} from "node:fs";

/** 📋️ Reads one small regular record on the calling thread with a byte bound: an alias, a directory, a larger file or a file replaced while it is opened answers `undefined`. The synchronous twin of `readBoundedRecordV1` with `physical`.
 * @see ../🟦️.ts
 * @see ../🧪️tests/📋️records.json */
export function readPhysicalRecordSyncV1(path:string,maximum:number):string|undefined{
 if(!Number.isSafeInteger(maximum)||maximum<0)return undefined;
 try{
  const before=lstatSync(path);
  if(!before.isFile()||before.size>maximum)return undefined;
  const file=openSync(path,constants.O_RDONLY|(constants.O_NONBLOCK??0)|(constants.O_NOFOLLOW??0));
  try{
   const opened=fstatSync(file);
   if(!opened.isFile()||opened.dev!==before.dev||opened.ino!==before.ino||opened.size!==before.size||opened.mtimeMs!==before.mtimeMs)return undefined;
   const bytes=Buffer.alloc(opened.size+1);
   let used=0;
   while(used<bytes.length){
    const read=readSync(file,bytes,used,bytes.length-used,used);
    if(read===0)break;
    used+=read;
   }
   return used===opened.size?bytes.toString("utf8",0,used):undefined;
  }finally{closeSync(file);}
 }catch{return undefined;}
}
