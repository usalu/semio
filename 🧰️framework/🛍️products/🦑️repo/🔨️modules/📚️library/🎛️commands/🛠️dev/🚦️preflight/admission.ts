import {withRootCommandCapacityV1} from "../../../🏗️build/🌡️host-capacity/🟦️.ts";
import type {PreflightPortsV1} from "./🟦️.ts";

type Admission=(body:()=>Promise<number|undefined>,signal:AbortSignal|undefined,environment:NodeJS.ProcessEnv)=>Promise<number|undefined>;
const admit:Admission=(body,signal,environment)=>withRootCommandCapacityV1("root:dev playground:preflight",()=>body(),{signal,environment});

/** 🎟️ Holds the normal host capacity reservation throughout the playground preflight. */
export function admittedPreflightGateV1(root:string,args:readonly string[],environment:NodeJS.ProcessEnv=process.env,write:(line:string)=>void=console.log,ports?:PreflightPortsV1,signal?:AbortSignal,guard:Admission=admit):Promise<number|undefined>{
 return guard(async()=>{signal?.throwIfAborted();const {preflightGateV1}=await import("./🚪️gate/🟦️.ts");return preflightGateV1(root,args,environment,write,ports,signal);},signal,environment);
}
