import {spawn} from "node:child_process";
import { refuseBuildV1 } from "../../../📖️texts/🟦️.ts";

/** 🔑 Reads the registered Rust scheduler identity and drains the process on cancellation. */
export async function nativeCommandKeyV1(executable:string,cwd:string,nonce:string,requestedMegabytes:number,reservedMegabytes:number|undefined,args:readonly string[],environment:NodeJS.ProcessEnv,signal?:AbortSignal):Promise<string>{
 signal?.throwIfAborted();
 const child=spawn(executable,["--fingerprint-scheduled-directory-v1",cwd,nonce,String(requestedMegabytes),reservedMegabytes===undefined?"-":String(reservedMegabytes),"--",...args],{env:environment,windowsHide:true,stdio:["ignore","pipe","inherit"]});
 const chunks:Buffer[]=[];
 let bytes=0;
 const cancel=()=>{child.kill();};
 const closed=new Promise<number|null>((resolve,reject)=>{
  child.once("error",reject);
  child.once("close",resolve);
  child.stdout.on("data",(chunk:Buffer)=>{
   bytes+=chunk.length;
   if(bytes>8192){cancel();return;}
   chunks.push(chunk);
  });
 });
 signal?.addEventListener("abort",cancel,{once:true});
 try{
  if(signal?.aborted)cancel();
  const code=await closed;
  signal?.throwIfAborted();
  if(code!==0||bytes>8192)throw refuseBuildV1("failed","invocation.scheduler-directory-fingerprint-failed");
  const result=JSON.parse(Buffer.concat(chunks).toString("utf8"));
  if(typeof result.key!=="string"||!/#(?:[0-9a-f]{64})$/u.test(result.key)||
   typeof result.fingerprint!=="string"||!(/^[0-9a-f]{64}$/u.test(result.fingerprint)||result.fingerprint==="unbounded:"+nonce||result.fingerprint==="unresolved:"+nonce||result.fingerprint==="unreadable:"+nonce)){
   throw refuseBuildV1("invalid","invocation.invalid-scheduler-directory-fingerprint");
  }
  return result.key;
 }finally{signal?.removeEventListener("abort",cancel);}
}
