import {relative} from "node:path";
import {repositoryCommandKernelV1} from "../🧭️selection/🟦️.ts";
import type {ResourceLeaseControl} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";

/** 🏃️ Runs the selected owned command kernel under its Original phase without importing root CLI dispatch. */
export async function runOwnedBuildInvocationV1(root:string,typed:readonly string[],parent:import("../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts").ScriptInvocation,phaseControl:ResourceLeaseControl,verifiedPlanBytes?:number,verifiedTaskExecution=false):Promise<void> {
 const{normalizeBuildOptionsV1}=await import("../../⚙️operations/🔤️options/🟦️.ts"),args=normalizeBuildOptionsV1(typed),{withBuildCapacityV1,isBuildCapacityJoinedV1,reportBuildCapacityJoinedV1}=await import("../../🌡️host-capacity/🟦️.ts");
 const{withImplementationPinV1}=await import("../../📥️inputs/🔏️revision/🟨️.mjs"),{idleCollectorInvocationV1,tryAcquireIdleCollectorV1,withIdleCollectorAdmissionV1}=await import("../../🧹️cache-gc/🛌️idle/🔒️single/🟦️.ts");
 const{waitForHealthyTreeV1}=await import("../../../../🤝️shared-worktree/🔁️replica/🚒️edit-health/⏳️wait/🟦️.ts"),words=args.filter(argument=>!argument.startsWith("-"));
 if(words[0]!=="land")await waitForHealthyTreeV1({root,environment:process.env,operation:words[0]??"",paths:words.slice(1),scope:async()=>{const{snapshotEditHealthScopeV1}=await import("../../📸️snapshot/🧊️frozen/📋️used/🟦️.ts");return snapshotEditHealthScopeV1({root,cwd:process.cwd(),operation:args});},languages:["en","de"],signal:phaseControl.signal,say:line=>{process.stderr.write(`[edit-health] ${line}\n`);}}).catch(()=>undefined);
 const idle=idleCollectorInvocationV1(args),{hostCapacityDirectoryV1}=await import("../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🌡️host-capacity/🟦️.ts"),{writeResultLineV1}=await import("../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/📤️output/🟦️.ts");
 const lease=idle?tryAcquireIdleCollectorV1(hostCapacityDirectoryV1(process.env)):undefined;
 if(lease?.acquired===false){writeResultLineV1("Idle cache collector already runs (pid "+lease.holder.pid+"); not started / Der Leerlauf-Cache-Sammler läuft bereits (pid "+lease.holder.pid+"); nicht gestartet");return;}
 try{
  await withIdleCollectorAdmissionV1(args,async options=>{const outcome=await withBuildCapacityV1(args,process.env,granted=>withImplementationPinV1(async()=>{const kernel=repositoryCommandKernelV1(granted.args,process.env),{executeImplementationV1}=await import("../../🏛️sealed/📥️execution/🟦️.ts"),execute=(control:ResourceLeaseControl)=>executeImplementationV1(root,relative(root,kernel.entry).split("\\").join("/"),granted.args,parent,control);if(!granted.signal)return execute(phaseControl);const{withRequestedIssuedResourceControlV1}=await import("../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts");return withRequestedIssuedResourceControlV1(phaseControl,0,execute,granted.signal);}),{control:phaseControl,repositoryRoot:root,verifiedTaskExecution,...verifiedPlanBytes===undefined?{}:{verifiedPlanBytes},...options});if(isBuildCapacityJoinedV1(outcome))process.exitCode=reportBuildCapacityJoinedV1(outcome,line=>{process.stderr.write(line+"\n");});},writeResultLineV1);
 }finally{if(lease?.acquired===true)lease.release();}
}
