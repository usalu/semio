import {randomBytes} from "node:crypto";
import {closeSync,mkdirSync,openSync,renameSync,rmSync,writeFileSync} from "node:fs";
import {dirname} from "node:path";

/** 📦️ Publishes a closed manifest in bounded JSON chunks, leaving the previous file visible until the write completes. */
export async function snapshotPublishManifestV1(path:string,entries:Readonly<Record<string,readonly [string,string|null]>>,signal?:AbortSignal):Promise<void>{
 signal?.throwIfAborted();
 mkdirSync(dirname(path),{recursive:true});
 const temporary=`${path}.${process.pid}.${randomBytes(8).toString("hex")}.tmp`;
 const file=openSync(temporary,"wx");
 try{
  try{
   writeFileSync(file,'{"version":1,"open":false,"entries":{');
   let rows:Record<string,readonly [string,string|null]>=Object.create(null),count=0,separator="";
   const flush=()=>{
    writeFileSync(file,separator+JSON.stringify(rows).slice(1,-1));
    separator=",";
   };
   for(const name in entries){
    if(!Object.hasOwn(entries,name))continue;
    rows[name]=entries[name]!;
    if(++count<256)continue;
    flush();
    rows=Object.create(null);
    count=0;
    await new Promise<void>(resolve=>setImmediate(resolve));
    signal?.throwIfAborted();
   }
   if(count)flush();
   writeFileSync(file,"}}");
  }finally{closeSync(file);}
  signal?.throwIfAborted();
  renameSync(temporary,path);
 }finally{rmSync(temporary,{force:true});}
}
