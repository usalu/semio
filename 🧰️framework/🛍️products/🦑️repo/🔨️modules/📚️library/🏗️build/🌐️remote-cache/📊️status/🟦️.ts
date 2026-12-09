import {observeRemoteCacheStatusV1} from "./📥️observation/🟦️.ts";
import limits from "./🔣️observation.json" with {type:"json"};
import { refuseBuildV1, sayBuildV1 } from "../../📖️texts/🟦️.ts";

/** 📨️ Obtains redacted observations using the credentialed transport for the calling checkout. */
async function main():Promise<void>{
 if(process.argv.length!==2)throw refuseBuildV1("invalid","remote-cache.closed-remote-cache-observation-invocation-required");
 const root=process.cwd();
 const {buildBackendIdsV1}=await import("../../🔌️backends/🟦️.ts");
 const {loadBuildBackendV1}=await import("../../🔌️backends/🚚️loading/🟦️.ts");
 const cancellation=new AbortController(),cancel=()=>cancellation.abort();
 process.once("SIGINT",cancel);process.once("SIGTERM",cancel);
 let result;
 try{
  result=await observeRemoteCacheStatusV1({root,environment:process.env,signal:cancellation.signal,progress:async()=>{},tools:()=>Promise.all(buildBackendIdsV1().map(async id=>(await loadBuildBackendV1(id)).remoteCache()))});
 }finally{process.removeListener("SIGINT",cancel);process.removeListener("SIGTERM",cancel);}
 const document=JSON.stringify(result);
 if(new TextEncoder().encode(document).length>limits.maximumFrameBytes)throw refuseBuildV1("invalid","remote-cache.remote-cache-observation-exceeded-its-bound");
 await new Promise<void>((resolve,reject)=>process.stdout.write(document+"\n",error=>error?reject(error):resolve()));
}

try{await main();process.exit(0);}
catch{sayBuildV1("remote-cache.observation-failed",{},"error");process.exit(1);}
