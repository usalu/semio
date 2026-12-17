import {advanceScriptInvocation,type ScriptInvocation} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

/** 🎯️ Selects the complete generated-input scan route. */
export function isAllGeneratedStageV1(value:Readonly<{stage:unknown;scan?:unknown}>):boolean{return value.stage===schema.$defs.Route.const.stage&&value.scan===schema.$defs.Route.const.scan;}

/** 🌐️ Plans all generated inputs without loading a playground server. */
export async function allPlaygroundGeneratedArgumentsV1(workspace:string,invocation?:ScriptInvocation):Promise<readonly (readonly string[])[]>{
 const [{generatedScanPortsV1},{generatedPrerequisiteArgumentsV1}]=await Promise.all([import("../🟦️.ts"),import("../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🏭️generated-owner/🟦️.ts")]);
 const ports={...generatedScanPortsV1(workspace),...invocation===undefined?{}:{signal:invocation.control.signal,report:(stage:import("../../../../../../../../🔨️modules/🏃️process/🧭️routing/📥️invocation/🟦️.ts").ScriptProgress["stage"])=>advanceScriptInvocation(invocation,"playground:generated-inputs",stage)}};
 return generatedPrerequisiteArgumentsV1(workspace,ports);
}
