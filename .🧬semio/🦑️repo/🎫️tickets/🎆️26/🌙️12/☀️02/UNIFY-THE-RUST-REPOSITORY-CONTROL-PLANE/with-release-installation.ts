import {createBuildBootstrapCapabilitiesV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️caller/📤️child/🟦️.ts";
import {createScriptProcessEnvelope,receiveScriptProcessInvocation,withScriptProcessEnvelope,type ScriptInvocation} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";

export async function withReleaseInstallationInvocation<T>(root:string,run:(invocation:ScriptInvocation)=>Promise<T>){
 if(process.env.SEMIO_SCRIPT_PROCESS_INVOCATION!==undefined)return receiveScriptProcessInvocation(process.env,run);
 const args=["repo","run","repo-mcp:install:release"];
 const capabilities=await createBuildBootstrapCapabilitiesV1(root,args,process.env);
 const policy={version:1 as const,owner:"repository:build",maximumElapsedMilliseconds:0};
 return withScriptProcessEnvelope(createScriptProcessEnvelope(policy,capabilities,Date.now()),run);
}
