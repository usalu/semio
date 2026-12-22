import {createHash} from "node:crypto";
import {isAbsolute,resolve} from "node:path";
import {BUILD_HOST_CAPACITY_POLICY_V1} from "../../../../../🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🎛️control/🟦️.ts";
import schema from "../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧬️schema/🔣️.json" with {type:"json"};
import admissionSchema from "./🧬️schema/🔣️.json" with {type:"json"};
import {hostCapacityDirectoryV1,hostProfileV1,newHostCapacityIdV1,sizeHostRequestV1,withHostCapacityV1,type HostCapacityHandleV1,type HostCapacityOptionsV1} from "../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🟦️.ts";
import {withScriptInvocationCapacityV1,type ScriptInvocation} from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";

/** 🎟️ The gate a launcher build is admitted through; a port so tests replace the host. */
export type McpBuildGateV1=(options:HostCapacityOptionsV1,body:(handle:HostCapacityHandleV1)=>Promise<unknown>)=>Promise<unknown>;

/** 🧼 The environment of a build child that is a `repo run` of its own: the grant, plan, phase-mark and handover variables of a held capacity grant removed, so the child acquires its own growable grant at the gate exactly like a `repo run` typed in a shell, instead of running nested under a fixed grant nobody grows; the child, as the holder of its grant, is what the host warden finds admitted.
 * @see ../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🟦️.ts (`withHostCapacityV1`) */
export function mcpBuildChildEnvironmentV1(environment:NodeJS.ProcessEnv):NodeJS.ProcessEnv{
 const {grantEnvironment,planEnvironment,marksEnvironment,handoverEnvironment}=schema.definitions.Protocol.const,held=new Set<string>([grantEnvironment,planEnvironment,marksEnvironment,handoverEnvironment]);
 return Object.fromEntries(Object.entries(environment).filter(([key])=>!held.has(key)));
}

/** 🧰️ Completes the independently admitted prerequisite before beginning MCP staging. */
export async function withMcpStagingPrerequisiteV1<T>(environment:NodeJS.ProcessEnv,signal:AbortSignal,ensure:(environment:NodeJS.ProcessEnv,signal:AbortSignal)=>Promise<void>,stage:()=>Promise<T>):Promise<T>{
 signal.throwIfAborted();
 await ensure(mcpBuildChildEnvironmentV1(environment),signal);
 signal.throwIfAborted();
 return stage();
}

/** 🎟️ Identifies an MCP native publication for the host broker's exclusive admission. */
export function mcpStagingAdmissionKeyV1(manifest:string,mode:string,purpose:"staging"|"probe"="staging"):string{
 if(!isAbsolute(manifest)||!(mode==="prototype"||mode==="release")||!admissionSchema.definitions.AdmissionPurpose.enum.includes(purpose))throw Error("Canonical MCP staging manifest and build mode required");
 return createHash("sha256").update(JSON.stringify([purpose==="probe"?"mcp-source-probe":"mcp-staging",resolve(manifest),mode])).digest("hex");
}

let queue:Promise<unknown>=Promise.resolve();

/** 🎟️ Runs one in-process MCP build under its retained command grant. The admitted environment is scoped to the issued invocation and passed to the body, while a separately admitted `repo run` uses `mcpBuildChildEnvironmentV1`. Builds of one launcher run one at a time; the wait is cancelled with `signal` and reports through `progress`.
 * @see ../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🟦️.ts (`unadmittedWardenRootsV1`) */
export function withMcpBuildCapacityV1<T>(label:string,signal:AbortSignal,progress:(line:string)=>void,body:(environment:NodeJS.ProcessEnv)=>Promise<T>,ports:Readonly<{exclusiveKey?:string;gate?:McpBuildGateV1;environment?:NodeJS.ProcessEnv;directory?:string;invocation?:ScriptInvocation}>={}):Promise<T>{
 const run=async():Promise<T>=>{
  signal.throwIfAborted();
  const environment=ports.environment??process.env,policy=BUILD_HOST_CAPACITY_POLICY_V1,sized=sizeHostRequestV1(policy,{id:newHostCapacityIdV1(),operation:"command",host:hostProfileV1(environment),environment});
  if(sized===undefined)return body({...environment});
  const request={...sized,...ports.exclusiveKey===undefined?{}:{exclusiveKey:ports.exclusiveKey},retainReservation:true,label:label.slice(0,120)},gate=ports.gate??(withHostCapacityV1 as McpBuildGateV1);
  const control={signal,remainingMilliseconds:()=>null,publish:()=>undefined,yieldContinuation:()=>new Promise<void>(done=>setImmediate(done))};
  return await gate({directory:ports.directory??hostCapacityDirectoryV1(environment),policy,request,control,environment,write:progress},async handle=>{
   const run=()=>body({...environment,...handle.environment});
   return ports.invocation?withScriptInvocationCapacityV1(ports.invocation,handle.environment,run):run();
  }) as T;
 };
 const next=queue.then(run,run);
 queue=next.catch(()=>undefined);
 return next;
}
