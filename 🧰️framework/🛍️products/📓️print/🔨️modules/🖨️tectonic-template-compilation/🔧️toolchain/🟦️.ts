import type { ScriptInvocation } from "../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { createIssuedResourceControlV1 } from "../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { captureOwnedCommandV1 } from "../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️owned-execution/🟦️.ts";
import { withPrintOperationV1, withPrintStorageTaskV1 } from "../../../📦️artifacts/🎛️operation/🟦️.ts";
import { withPreparedPrintMaterialV1 } from "../../../📦️artifacts/📥️material/📤️producer/🟦️.ts";
import { printScratchOwnerV1 } from "../../../📦️artifacts/🟦️.ts";
import { tectonicDistributionV1 } from "../../../📦️artifacts/📥️material/🟦️.ts";
import { withArtifactScratchV1, withArtifactDestinationTaskV1 } from "../../../../🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/📦️artifacts/💾️storage/🟦️.ts";

import hookSchema from "../../../../🦑️repo/🔨️modules/📚️library/🏗️build/🧰️tool-setup/⏱️hook-bound/🧬️schema/🔣️.json" with {type:"json"};

/** 🏃️ Runs the `VerifyScript` command under the caller's roots and invocation. */
export async function runVerifyScript(context: Readonly<{ root: string; repoRoot: string; invocation: ScriptInvocation }>, args:string[]): Promise<void> {
 if(args.length)throw new Error("Tectonic verification accepts no arguments");
 const invocation=context.invocation,phaseControl=createIssuedResourceControlV1(invocation,"print:toolchain:verify",0),phase=(index:number)=>console.log(hookSchema.definitions.TectonicPhases.const[index]);
 phase(0);
 await withPrintOperationV1({workspace:context.repoRoot,invocation,phaseControl,kind:"toolchain"},(operation,actualPhase)=>{
  phase(1);
  return withPrintStorageTaskV1(operation,actualPhase,async(accepted,context)=>{
   const diagnostics=context.store("diagnostics");phase(2);
   await withArtifactScratchV1({workspace:context.workspace,invocation,storage:diagnostics.storage,control:diagnostics.control,phaseControl:context.phaseControl,request:{version:1,mode:context.mode,owner:printScratchOwnerV1("verify-tectonic")}},destination=>withArtifactDestinationTaskV1(destination,invocation,sink=>{
    phase(3);
    return withPreparedPrintMaterialV1(accepted,"tectonic",sink.control,async material=>{
     if(!material.executable)throw new Error("Actual retained Tectonic executable required");
     const environment={...context.store("tools").environment,...sink.environment};delete environment.SEMIO_SCRIPT_PROCESS_INVOCATION;phase(4);
     const output=await captureOwnedCommandV1(material.executable,["--version"],sink.directory,{control:material.control,env:environment,output:{maximumBytes:65536,maximumLines:256}});
     if(output.trim()!==`Tectonic ${tectonicDistributionV1(process.platform,process.arch).version}`)throw new Error("Prepared Tectonic version mismatch");
     phase(5);await material.recheck();console.log("Verified pinned Tectonic executable PASS");
    });
   }));
  });
 });
 phase(6);
}
