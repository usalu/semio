import type {ScriptInvocation} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";

/** 🌐️ Plans all generated inputs without loading a playground server. */
export async function allPlaygroundGeneratedArgumentsV1(workspace:string,invocation?:ScriptInvocation):Promise<readonly (readonly string[])[]>{
 const [{playgroundGeneratedScanPortsV1},{generatedPrerequisiteArgumentsV1}]=await Promise.all([import("../🟦️.ts"),import("../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🏭️generated-owner/🟦️.ts")]);
 return generatedPrerequisiteArgumentsV1(workspace,playgroundGeneratedScanPortsV1(workspace,invocation));
}
