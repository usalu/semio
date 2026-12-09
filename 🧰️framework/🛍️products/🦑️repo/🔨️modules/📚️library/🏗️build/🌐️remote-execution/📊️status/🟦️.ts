import {observeExecutionStatusV1} from "./📥️observation/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};
import { refuseBuildV1, sayBuildV1 } from "../../📖️texts/🟦️.ts";

/** 📥️ Returns one bounded transport frame for the native public launcher. */
async function observe():Promise<void>{
 const argv=process.argv.slice(2);
 if(argv.length>1||argv[0]?.startsWith("--"))throw refuseBuildV1("invalid","remote-execution.closed-execution-status-observation-invocation-required");
 const cancellation=new AbortController(),cancel=()=>cancellation.abort();
 process.once("SIGINT",cancel);process.once("SIGTERM",cancel);
 try{
  const evidence=await observeExecutionStatusV1(process.cwd(),process.env,argv[0],cancellation.signal),frame=JSON.stringify(evidence);
  if(Buffer.byteLength(frame)>schema.definitions.Limits.const.maximumFrameBytes)throw refuseBuildV1("invalid","remote-execution.execution-status-observation-exceeded-its-bound");
  await new Promise<void>((resolve,reject)=>process.stdout.write(frame+"\n",error=>error?reject(error):resolve()));
 }finally{process.removeListener("SIGINT",cancel);process.removeListener("SIGTERM",cancel);}
}

try{await observe();process.exit(0);}
catch{sayBuildV1("remote-execution.status-observation-failed",{},"error");process.exit(1);}
