import {spawn} from "node:child_process";
import {createHash,randomUUID} from "node:crypto";
import {mkdir,open,rename,rm} from "node:fs/promises";
import {dirname,isAbsolute,join} from "node:path";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import inventory from "../../📋️inventory/🔣️.json" with {type:"json"};
import {profileMarkV1} from "../../../⏱️profile/🟨️.mjs";

const protocol=schema.definitions.Protocol.const,ready=Buffer.from(protocol.ready+"\n");
type RequestV1=Readonly<({cut:string}|{entries:Readonly<Record<string,string|null>>})&{sources:string;toolchain:string;flags:readonly string[];used:readonly string[]}>;

/** 🧺️ Selects admitted hashes for a narrow request, retaining every lock present in the physical cut. */
export function manifestSelectedEntriesV1(cut:Readonly<{hashes:ReadonlyMap<string,string|null>;lockfiles:ReadonlyMap<string,string|null>}>,used:readonly string[]):Record<string,string|null>{
 const selected:Record<string,string|null>=Object.create(null);
 for(const [name,hash] of cut.lockfiles)selected[name]=hash;
 for(const name of used){
  const hash=cut.hashes.get(name);
  if(hash!==undefined)selected[name]=hash;
 }
 return selected;
}

/** 📜️ Publishes a complete native manifest by rename after the writer exits and its exact bytes have been hashed. */
export async function writeNativeManifestV1(file:string,request:RequestV1,signal?:AbortSignal,executable=process.env[inventory.definitions.Protocol.const.environment]):Promise<string|undefined>{
 signal?.throwIfAborted();
 if(!executable||!isAbsolute(executable))return undefined;
 const body=JSON.stringify({version:1,...request});
 if(Buffer.byteLength(body)>protocol.maximumRequestBytes)return undefined;
 await mkdir(dirname(file),{recursive:true});
 const temporary=join(dirname(file),"."+randomUUID()+".tmp"),output=await open(temporary,"wx");
 try{
  const timeout=AbortSignal.timeout(protocol.maximumMilliseconds),active=signal?AbortSignal.any([signal,timeout]):timeout;
  const child=spawn(executable,[protocol.argument],{stdio:["pipe","pipe","ignore"],windowsHide:true,signal:active});
  let failure:NodeJS.ErrnoException|undefined,matched=0,length=0;
  child.on("error",error=>{failure=error;});child.stdin.on("error",error=>{failure??=error;});
  const closed=new Promise<number|null>(resolve=>child.once("close",resolve)),hash=createHash("sha256");
  try{
   child.stdin.end(body);
   for await(const data of child.stdout){
    active.throwIfAborted();
    let chunk=Buffer.isBuffer(data)?data:Buffer.from(data);
    if(matched<ready.length){
     const count=Math.min(ready.length-matched,chunk.length);
     if(!ready.subarray(matched,matched+count).equals(chunk.subarray(0,count)))return undefined;
     matched+=count;chunk=chunk.subarray(count);
    }
    length+=chunk.length;
    if(length>protocol.maximumOutputBytes)throw Error("snapshot-manifest-too-large");
    if(chunk.length){hash.update(chunk);await output.writeFile(chunk);}
   }
   const code=await closed;
   active.throwIfAborted();
   if(matched===0&&(code===75||failure?.code==="ENOENT"||code!==0))return undefined;
   if(failure||matched!==ready.length||length===0||code!==0)throw failure??Error("snapshot-manifest-incomplete");
   await output.close();active.throwIfAborted();await rename(temporary,file);
   profileMarkV1("snapshot.execution.native-manifest",String(length));
   return hash.digest("hex");
  }finally{if(child.exitCode===null&&child.signalCode===null)child.kill();await closed;}
 }finally{await output.close().catch(()=>{});await rm(temporary,{force:true});}
}
