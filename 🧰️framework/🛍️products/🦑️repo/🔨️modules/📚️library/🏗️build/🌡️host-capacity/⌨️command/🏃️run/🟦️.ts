import {execFile} from "node:child_process";
import {awaitBlockingStdioExitV1,spawnBlockingStdioV1} from "../🌊️relay/🟦️.ts";
import {existsSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};
import { refuseBuildV1 } from "../../../📖️texts/🟦️.ts";

const protocol=schema.definitions.Protocol.const;
type Dispatch=Readonly<{id:string;address:string;weight:number;language:"en"|"de";scheduler?:Readonly<{id:string;agent:string;options:readonly string[]}>}>;

/** 🏃 Starts the bound Rust owner after scheduling and disk admission, preserving the command streams. */
export async function runPhysicalCapacityCommandV1(directory:string,dispatch:Dispatch,flags:readonly string[],command:readonly string[],
 environment:NodeJS.ProcessEnv,cwd:string|undefined,signal:AbortSignal,onChildStart?:()=>void):Promise<number>{
 const executable=environment.SEMIO_TOOL_REPO;
 if(!executable)throw refuseBuildV1("failed","host-capacity.missing-registered-repo-executable");
 if(signal.aborted)return 130;
 const control=mkdtempSync(join(directory,protocol.prefix));
 let ticker:ReturnType<typeof setInterval>|undefined,started=false;
 const announce=()=>{
  if(!started&&onChildStart&&existsSync(join(control,protocol.started))){started=true;onChildStart();}
 };
 const cancel=()=>writeFileSync(join(control,protocol.cancel),"",{mode:0o600});
 try{
  writeFileSync(join(control,protocol.request),JSON.stringify({version:1,parentPid:process.pid,...dispatch}),{flag:"wx",mode:0o600});
  const child=spawnBlockingStdioV1(executable,[protocol.worker,control,...flags,"--",...command],{
   windowsHide:true,env:{...environment,SEMIO_HOST_CAPACITY_DIRECTORY:directory},cwd
  });
  signal.addEventListener("abort",cancel,{once:true});
  if(signal.aborted)cancel();
  if(onChildStart)ticker=setInterval(announce,25);
  const {code:status,signal:by}=await awaitBlockingStdioExitV1(child);
  const code=status??(by==="SIGINT"?130:by==="SIGTERM"?143:1);
  announce();
  return signal.aborted?130:code;
 }finally{
  if(ticker!==undefined)clearInterval(ticker);
  signal.removeEventListener("abort",cancel);
  rmSync(control,{recursive:true,force:true});
 }
}

/** 📒️ Reads a bounded unit peak from the registered physical owner selected for this Source. */
export async function readPhysicalCompilerPeakV1(root:string,unit:string,environment:NodeJS.ProcessEnv,signal?:AbortSignal):Promise<number|undefined>{
 const executable=environment.SEMIO_TOOL_REPO;
 if(!executable)return undefined;
 signal?.throwIfAborted();
 const output=await new Promise<string|undefined>(resolve=>{
  execFile(executable,[protocol.historyWorker,unit],{cwd:root,env:{...environment,SEMIO_WORKSPACE_ROOT:root},
   timeout:protocol.maximumHistoryMilliseconds+1000,maxBuffer:4096,windowsHide:true,...signal?{signal}:{}},
   (error,stdout)=>resolve(error?undefined:stdout));
 });
 signal?.throwIfAborted();
 if(output===undefined)return undefined;
 try{
  const result=JSON.parse(output);
  if(result?.version===1&&Object.keys(result).length===2&&Number.isSafeInteger(result.peakMegabytes)&&result.peakMegabytes>=0)return result.peakMegabytes;
 }catch{}
 return undefined;
}
