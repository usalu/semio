import {requestRemoteCancellationV1} from "./📡️request/🟦️.ts";
import contract from "./🧬️schema/🔣️.json" with {type:"json"};
import { refuseBuildV1 } from "../../../📖️texts/🟦️.ts";

/** 🛂️ Emits exactly one bounded receipt for the native public cancellation owner. */
async function observe():Promise<void>{
 const [target,join,...extra]=process.argv.slice(2);
 if(target===undefined||extra.length)throw refuseBuildV1("invalid","remote-execution.closed-cancellation-invocation-required");
 const control=new AbortController(),cancel=()=>control.abort();
 process.once("SIGINT",cancel);process.once("SIGTERM",cancel);
 try{
  const result=await requestRemoteCancellationV1(process.cwd(),process.env,target,join,control.signal),frame=JSON.stringify(result);
  if(Buffer.byteLength(frame)>=contract.definitions.Protocol.const.maximumFrameBytes)throw refuseBuildV1("invalid","remote-execution.cancellation-frame-exceeds-its-bound");
  await new Promise<void>((ready,failed)=>process.stdout.write(frame+"\n",error=>error?failed(error):ready()));
 }finally{process.removeListener("SIGINT",cancel);process.removeListener("SIGTERM",cancel);}
}
try{await observe();process.exit(0);}
catch{process.exit(1);}
