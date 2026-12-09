import {spawn} from "node:child_process";
import {isAbsolute} from "node:path";
import inventory from "../📋️inventory/🔣️.json" with {type:"json"};
import clone from "./🧬️schema/🔣️.json" with {type:"json"};
import { refuseBuildV1 } from "../../📖️texts/🟦️.ts";

const protocol = clone.definitions.Protocol.const;

/** 🪞️ Requests a private native directory clone and verifies its single terminal reply. */
export async function nativeDirectoryClone(source:string,target:string,signal?:AbortSignal):Promise<boolean>{
 const executable=process.env[inventory.definitions.Protocol.const.environment];
 if(!executable||!isAbsolute(executable)||!isAbsolute(source)||!isAbsolute(target))return false;
 const body=JSON.stringify({source,target});
 if(Buffer.byteLength(body)>protocol.maximumRequestBytes)return false;
 signal?.throwIfAborted();
 return new Promise((resolve,reject)=>{
  const child=spawn(executable,[protocol.argument],{stdio:["pipe","pipe","ignore"],signal,windowsHide:true});
  let output="",size=0;
  let problem:Error|undefined;
  child.once("error",error=>{problem=error;});
  child.stdout.on("data",(chunk:Buffer)=>{
   size+=chunk.length;
   if(size<=protocol.maximumReplyBytes)output+=chunk.toString("utf8");
   else if(!problem){problem=refuseBuildV1("invalid","snapshot.invalid-snapshot-clone-response");child.kill();}
  });
  child.stdin.on("error",()=>{});
  child.once("close",status=>{
   if(signal?.aborted){reject(signal.reason);return;}
   if(problem&&(problem as NodeJS.ErrnoException).code!=="ENOENT"){reject(problem);return;}
   if(status!==0){resolve(false);return;}
   try{
    const reply:unknown=JSON.parse(output);
    if(!reply||typeof reply!=="object"||Object.keys(reply).length!==1||!("cloned" in reply)||typeof reply.cloned!=="boolean")throw refuseBuildV1("invalid","snapshot.invalid-snapshot-clone-response");
    resolve(reply.cloned);
   }catch(error){reject(error);}
  });
  child.stdin.end(body);
 });
}
