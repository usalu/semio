import {relative} from "node:path";
import {repositoryCommandKernelV1} from "../🧭️selection/🟦️.ts";
import type {ResourceLeaseControl} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";

/** 🏃️ Runs the selected owned command kernel under its Original phase without importing root CLI dispatch. */
export async function runOwnedBuildInvocationV1(root:string,typed:readonly string[],parent:import("../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts").ScriptInvocation,phaseControl:ResourceLeaseControl):Promise<void> {
 const{normalizeBuildOptionsV1}=await import("../../⚙️operations/🔤️options/🟦️.ts"),args=normalizeBuildOptionsV1(typed),{withBuildCapacityV1}=await import("../../🌡️host-capacity/🟦️.ts");
 const{withImplementationPinV1}=await import("../../📥️inputs/🔏️revision/🟨️.mjs"),{idleCollectorInvocationV1,tryAcquireIdleCollectorV1}=await import("../../🧹️cache-gc/🛌️idle/🔒️single/🟦️.ts");
 const{waitForHealthyTreeV1}=await import("../../../../🤝️shared-worktree/🔁️replica/🚒️edit-health/⏳️wait/🟦️.ts"),words=args.filter(argument=>!argument.startsWith("-"));
 if(words[0]!=="land")await waitForHealthyTreeV1({root,environment:process.env,operation:words[0]??"",paths:words.slice(1),languages:["en","de"],say:line=>{process.stderr.write(`[edit-health] ${line}\n`);}}).catch(()=>undefined);
 const idle=idleCollectorInvocationV1(args),{hostCapacityDirectoryV1,hostCapacityNotAdmittedV1}=await import("../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🌡️host-capacity/🟦️.ts"),{writeResultLineV1}=await import("../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/📤️output/🟦️.ts");
 const lease=idle?tryAcquireIdleCollectorV1(hostCapacityDirectoryV1(process.env)):undefined;
 if(lease?.acquired===false){writeResultLineV1("Idle cache collector already runs (pid "+lease.holder.pid+"); not started / Der Leerlauf-Cache-Sammler läuft bereits (pid "+lease.holder.pid+"); nicht gestartet");return;}
 try{
  await withBuildCapacityV1(args,process.env,granted=>withImplementationPinV1(()=>{const kernel=repositoryCommandKernelV1(granted.args,process.env);return import("../../🏛️sealed/📥️execution/🟦️.ts").then(({executeImplementationV1})=>executeImplementationV1(root,relative(root,kernel.entry).split("\\").join("/"),granted.args,parent,phaseControl));}),{control:phaseControl,repositoryRoot:root,...idle?{immediate:true}:{}});
 }catch(error){
  if(!idle||!hostCapacityNotAdmittedV1(error))throw error;
  writeResultLineV1(String((error as Error).message));
 }finally{if(lease?.acquired===true)lease.release();}
}
