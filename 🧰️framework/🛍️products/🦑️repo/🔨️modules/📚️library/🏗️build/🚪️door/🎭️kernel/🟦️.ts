import{fileURLToPath}from"node:url";
import selection from"../../⌨️command/🧭️selection/🧬️schema/🔣️.json"with{type:"json"};
import type{CapturedBuildCommandProofV1}from"../../📥️source/🔏️closure/🚪️command/🟦️.ts";
import{sealedWorkspaceRootV1}from"../../🏛️sealed/🏠️workspace/🟦️.ts";
import{watchOrphanV1}from"../../🏛️sealed/🪦️orphan/🟦️.ts";
import policy from"../🔣️.json"with{type:"json"};

/** 🎭️ The role under which a verb kernel serves the whole command line of the front door (`door` of the kernel schema). */
export const doorKernelRoleV1:string=selection.properties.door.const.role;

/** 🧭️ The command line behind the door role, `undefined` when the arguments are no entry under it.
 * @see ./🧪️tests/🟦️.ts */
export function doorKernelRoleArgumentsV1(args:readonly string[]):readonly string[]|undefined{
 return args[0]===doorKernelRoleV1?args.slice(1):undefined;
}

/** 🚪️ Serves one command line as the front door body: what the sealed front door used to run in its own process (planning, help and refusals, the light command families, the snapshot capture, the dashboard hand-over, the claim and the whole CLI of the full commands) runs here, in the kernel the trampoline pinned for the command, so the closure of the door holds none of it. The entry script a restart starts again is the live one, named by the policy as data.
 * @see ../../🏛️sealed/🚪️entry/🟦️.ts the front door that enters this role, ../🏃️main/🟦️.ts the body */
export async function runDoorKernelRoleV1(argv:readonly string[],proof:CapturedBuildCommandProofV1):Promise<void>{
 watchOrphanV1();
 process.argv=[process.execPath,fileURLToPath(new URL("../"+policy.script,import.meta.url)),...argv];process.execArgv=[];
 const{runBuildDoorMainV1}=await import("../🏃️main/🟦️.ts");
 await runBuildDoorMainV1(sealedWorkspaceRootV1(proof.root,process.env),argv,process.env);
}
