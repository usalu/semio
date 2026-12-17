import policy from "./🔁️readiness.json";
import readiness from "../../🚀️offload/🛰️remote-operation/🧾️process-matrix/🚦️readiness/🔣️.json";

/** 🧹️ Removes inherited command authority before the native door issues a fresh invocation. */
export function processReadinessEnvironmentV1(environment:Readonly<Record<string,string|undefined>>):Record<string,string|undefined>{
 const next={...environment,SEMIO_REPO_SELF_REINSTALL:"off"};
 for(const name of ["SEMIO_SCRIPT_PROCESS_INVOCATION","SEMIO_SCRIPT_CAPABILITIES","SEMIO_BUILD_MODE","SEMIO_BUILD_TOOL","SEMIO_BUILD_GRAPH_PATH","SEMIO_BUILD_GRAPH_DIGEST","SEMIO_BUILD_REUSE_GRAPH","SEMIO_RETAINED_HUB_CHILD","SEMIO_OWNED_JOINED_SERVE_NONCE_V1","SEMIO_OWNED_CAD_SERVE_NONCE_V1","SEMIO_PROCESS_MATRIX_READINESS"])delete next[name];
 return next;
}

/** 🔁️ Keeps the advisory one-shot single-flight and cools down on a refusal. */
export async function runProcessReadinessLoopV1(ports:Readonly<{signal:AbortSignal;ready:(signal:AbortSignal)=>Promise<boolean>;busy:()=>boolean;run:(signal:AbortSignal)=>Promise<boolean>;wait:(milliseconds:number,signal:AbortSignal)=>Promise<void>}>):Promise<void>{
 while(!ports.signal.aborted){
  let delay=policy.idleDelayMilliseconds;
  try{
   if(!ports.busy()&&await ports.ready(ports.signal)&&!ports.signal.aborted&&!ports.busy()){
    const success=await ports.run(AbortSignal.any([ports.signal,AbortSignal.timeout(readiness.policy.commandMaximumMilliseconds)]));
    delay=success?policy.successDelayMilliseconds:policy.failureDelayMilliseconds;
   }
  }catch{delay=policy.failureDelayMilliseconds;}
  if(!ports.signal.aborted)await ports.wait(delay,ports.signal).catch(()=>undefined);
 }
}
