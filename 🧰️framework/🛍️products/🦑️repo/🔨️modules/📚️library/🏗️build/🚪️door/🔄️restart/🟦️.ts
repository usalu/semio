import {runWithStaleReexecV1} from "../../🧷️format-stamps/🔄️reexec/🟨️.mjs";
import {useProcessWideImplementationPinV1} from "../../📥️inputs/🔏️revision/🟨️.mjs";
import {graphQueueYieldPolicyV1,waitGraphQueueYieldV1} from "../../🕸️graph/🕰️generations/🛌️yield/🟨️.mjs";
import {settleRestartCustodiesV1} from "../../../../../../../🔨️modules/📁️filesystem/🧾️observation/🔁️churn/🟦️.ts";
import {supervisionOfV1} from "../../🧷️format-stamps/🔄️reexec/🤝️supervision/🟨️.mjs";
import {tmpdir} from "node:os";
import {join} from "node:path";

const invocationEnvironmentV1="SEMIO_SCRIPT_PROCESS_INVOCATION";
/** 🔖️ The environment variable that marks a command started inside another one, spelled as the routing module spells it (a law compares the two) so the front door need not load the routing module to know whether it is the outermost command. */
export const BUILD_DOOR_INVOCATION_ENVIRONMENT_V1:string=invocationEnvironmentV1;

/** 🚶️ Lets this command wait for host capacity outside: hangs the port up that the gate asks, when the command line is one that may be started again and the front door has said that it can wait outside (one that runs the text from before would only start the command again and again). Loaded late and without insisting: where a part is missing or still has the text from before (files reach a machine one by one), the command waits in place as before.
 * @see ../🚶️outside/🟦️.ts */
async function letWaitOutsideV1(argv:readonly string[],environment:NodeJS.ProcessEnv,canRestart:()=>boolean):Promise<(()=>void)|undefined>{
 const supervisor=supervisionOfV1(environment);if(supervisor===undefined)return undefined;
 try{
  const{HOST_OUTSIDE_POLICY_V1,hostOutsideAllowedV1,hostOutsideCommandV1,hostOutsideRoundV1,installHostQueuePortV1}=await import("../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🚶️outside/🟦️.ts"),allowed=hostOutsideAllowedV1(environment);
  if(environment[HOST_OUTSIDE_POLICY_V1.doorEnvironment]!==String(supervisor.pid)||!hostOutsideCommandV1(argv)||!allowed&&hostOutsideRoundV1(environment)===0)return undefined;
  const[{canStandOutsideV1},...parts]=await Promise.all([import("../🚶️outside/🟦️.ts"),import("../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🟦️.ts"),import("../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🤝️handover/🟦️.ts"),import("../../🌡️host-capacity/🟦️.ts"),import("../../🧷️format-stamps/🔄️reexec/🟨️.mjs")]);
  return canStandOutsideV1()&&parts.every(part=>"WAITS_OUTSIDE_V1" in part)?installHostQueuePortV1(()=>allowed&&canRestart()):undefined;
 }catch{return undefined;}
}

/** ♻️ Runs the build implementation of one command line as the unit a fresh process can run again: the loading of the implementation is part of `run`, so a module a peer is moving or half editing while it loads, a raw filesystem race and a moved format stamp all end in the declared restart (the outermost command starts again with the current implementation, bounded, paused and announced in both languages by the format stamp protocol) instead of an uncaught failure; a nested command only yields its exit code. The outermost command also offers its children a yield ticket: a run that only waits for a peer's graph build ends with the restart code and a ticket, and this front door waits ALONE (no loader, no child) for the next generation before it starts the same command again (see `../../🕸️graph/🕰️generations/🛌️yield`). A command whose request for host capacity waits goes outside the same way, where a small program keeps its place (see `../🚶️outside`). This process is one invocation unless it is the resident service, which runs invocations side by side and never opts into the process-wide pin.
 * @see ../../🧷️format-stamps/🔄️reexec/🟨️.mjs */
export async function runBuildWithRestartV1(run:()=>Promise<void>,argv:readonly string[],environment:NodeJS.ProcessEnv=process.env,canRestart:()=>boolean=()=>true):Promise<void>{
 const service=argv.slice(0,3).includes("service");
 if(!service)useProcessWideImplementationPinV1();
 const outermost=environment[invocationEnvironmentV1]===undefined,ticket=graphQueueYieldPolicyV1().environment.ticket;
 if(!outermost||service)delete environment[ticket];else if(environment[ticket]===undefined)environment[ticket]=join(tmpdir(),"semio-graph-yield-"+process.pid+".json");
 const withdraw=outermost&&!service?await letWaitOutsideV1(argv,environment,canRestart):undefined;
 const outcome=await runWithStaleReexecV1(run,{environment,outermost,canRestart,yielded:async next=>{
  if(next[ticket]===undefined)return undefined;
  const waiting=(await import("../../🌡️host-capacity/🎛️control/🟦️.ts")).createCapacityControlV1(undefined,"graph-yield-wait-cancelled");
  try{return await waitGraphQueueYieldV1({environment:next,signal:waiting.control.signal,onAccepted:settleRestartCustodiesV1});}
  finally{waiting.dispose();}
 }}).finally(()=>withdraw?.());
 if(outcome.status!=="completed")process.exit(outcome.code);
}
