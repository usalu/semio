import {execFile} from "node:child_process";
import {isAbsolute} from "node:path";
import inventory from "../📋️inventory/🔣️.json" with {type:"json"};

type ProtocolV1=Readonly<{argument:string;maximumRequestBytes:number;maximumReplyBytes:number;maximumMilliseconds:number}>;

/** 📬️ Exchanges one bounded JSON request with the admitted repository executable. */
export async function snapshotWorkerReplyV1(protocol:ProtocolV1,request:object,signal?:AbortSignal):Promise<unknown>{
 signal?.throwIfAborted();
 const executable=process.env[inventory.definitions.Protocol.const.environment];
 if(!executable||!isAbsolute(executable))return undefined;
 const body=JSON.stringify(request);
 if(Buffer.byteLength(body)>protocol.maximumRequestBytes)return undefined;
 return new Promise((resolve,reject)=>{
  const child=execFile(executable,[protocol.argument],{signal,timeout:protocol.maximumMilliseconds,maxBuffer:protocol.maximumReplyBytes,encoding:"utf8",windowsHide:true},(error,stdout)=>{
   if(signal?.aborted){reject(signal.reason);return;}
   if(error){
    if(!error.killed&&(error.code===1||error.code===2||error.code===75||error.code==="ENOENT"))resolve(undefined);
    else reject(error);
    return;
   }
   try{resolve(JSON.parse(stdout));}catch(cause){reject(cause);}
  });
  child.stdin?.on("error",()=>{});child.stdin?.end(body);
 });
}
