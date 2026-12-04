import {spawn} from "node:child_process";
import {createInterface} from "node:readline";
import {pipeline} from "node:stream/promises";

/** 📄️ Streams the stdout records of an owned executable under its caller's cancellation signal. */
export async function observeProcessLinesV1(command:string,args:readonly string[],signal:AbortSignal|undefined,observe:(line:string)=>void,input?:string|AsyncIterable<Uint8Array>):Promise<number|null>{
 if(signal?.aborted)return null;
 const child=spawn(command,args,{stdio:[input===undefined?"ignore":"pipe","pipe","ignore"],windowsHide:true});
 const stdout=child.stdout!;
 const lines=createInterface({input:stdout,crlfDelay:Infinity});
 const settled=new Promise<number|null>(resolve=>{
  child.once("exit",resolve);
  child.once("error",()=>{lines.close();stdout.destroy();resolve(null);});
 });
 if(input!==undefined){
  child.stdin?.on("error",()=>{});
  if(typeof input==="string")child.stdin?.end(input);
  else void pipeline(input,child.stdin!,{signal}).catch(()=>child.stdin?.destroy());
 }
 const abort=()=>{child.kill("SIGKILL");};
 signal?.addEventListener("abort",abort,{once:true});
 if(signal?.aborted)abort();
 try{
  for await(const line of lines){
   if(signal?.aborted)break;
   observe(line);
  }
  const code=await settled;
  return signal?.aborted?null:code;
 }finally{
  lines.close();
  signal?.removeEventListener("abort",abort);
  if(child.exitCode===null&&child.signalCode===null)abort();
 }
}
