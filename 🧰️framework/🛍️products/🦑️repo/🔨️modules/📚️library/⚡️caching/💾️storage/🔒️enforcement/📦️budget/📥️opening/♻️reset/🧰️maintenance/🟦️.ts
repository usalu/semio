import {lstatSync} from "node:fs";
import {requireIssuedResourceControlInvocationV1,withRequestedIssuedResourceControlV1,type ScriptInvocation} from "../../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {checkResourceLeaseControl,type ResourceLeaseControl} from "../../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {captureOwnedCommandV1,captureOwnedCommandResultV1} from "../../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️owned-execution/🟦️.ts";
import type {RepositoryCachePartitionIdV1} from "../../../🟦️.ts";

/** 🎚️ Issues the adapter's bounded signal through the same Original before capturing an image command. */
export function repositoryImageCommandRunnerV1(control:ResourceLeaseControl,directory:string,output:Readonly<{maximumBytes:number;maximumLines:number}>){
 return (program:string,args:readonly string[],signal?:AbortSignal)=>withRequestedIssuedResourceControlV1(control,0,
  async actual=>{
   if(program!=="lsof"||args.length!==4||args[0]!=="-F"||args[1]!=="pc"||args[2]!=="--")return captureOwnedCommandV1(program,args,directory,{control:actual,output});
   try{lstatSync(args[3]!);}catch(error){if((error as NodeJS.ErrnoException).code==="ENOENT")return "";throw error;}
   const result=await captureOwnedCommandResultV1(program,args,directory,{control:actual,output});
   if(result.signal===null&&result.status===0&&result.stderr.trim()==="")return result.stdout;
   if(result.signal===null&&result.status===1&&result.stderr.trim()==="")return result.stdout;
   throw Error(`${program} ${args.join(" ")} exited with status ${result.status} signal ${result.signal}\n${result.stderr}`);
  },signal);
}


/** 🚫️ Refuses image reclaim until the fixed Native cleanup owner provides its scoped adapter. */
export async function reclaimImageIfQuiescentV1(invocation:ScriptInvocation,control:ResourceLeaseControl,partition:RepositoryCachePartitionIdV1,_progress?:(done:number,total:number)=>void,_recovery?:unknown,_options?:Readonly<{onlineOnly?:boolean}>):Promise<Readonly<{outcome:"skipped";reason:string;detail?:string}|{outcome:"reclaimed";beforeBytes:number;afterBytes:number}>>{
 requireIssuedResourceControlInvocationV1(control,invocation);checkResourceLeaseControl(control);throw Error("Scoped fixed Native reclaim adapter unavailable for "+partition+" / Adapter für die gebundene Native-Freigabe fehlt für "+partition);
}
