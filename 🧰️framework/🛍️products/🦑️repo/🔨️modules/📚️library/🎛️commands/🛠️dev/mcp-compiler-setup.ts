import {dirname,resolve} from "node:path";
import {runOwnedCommand} from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️execution/🟦️.ts";
import {probeNativeDirectoryCaseSensitivityV1} from "../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/📁️directory/🟦️.ts";
import {repositoryPartitionBaseDirectoryV1} from "../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/🟦️.ts";
import {repositoryFundedDarwinCompilerPlacementV1,repositoryFundedDarwinCompilerPresentV1} from "../../⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🍎️substrate/📍️layout/⚓️active.ts";
import {readNativeCallerAuthorityV1} from "../../⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🟦️.ts";
import {provisionCommandLineV1,provisionEnvironmentV1} from "../🗂️registry/🥾️provision/🟦️.ts";
import type {ScriptInvocation} from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";

/** 🪺️ Provisions the stock Darwin compiler through its existing independently issued setup owner. */
export async function ensureMcpCompilerSubstrateV1(root:string,invocation:ScriptInvocation,signal:AbortSignal,environment:NodeJS.ProcessEnv,ports={platform:process.platform,caseSensitive:probeNativeDirectoryCaseSensitivityV1,present:repositoryFundedDarwinCompilerPresentV1,run:runOwnedCommand}):Promise<void>{
 signal.throwIfAborted();if(ports.platform!=="darwin")return;
 const authority=readNativeCallerAuthorityV1(invocation.capabilities);
 if(resolve(root)!==resolve(authority.repositoryRoot)||resolve(root)!==resolve(authority.originalRoot))throw Error("Original MCP compiler setup workspace required");
 if(ports.caseSensitive(dirname(repositoryPartitionBaseDirectoryV1(root,"rust"))))return;
 if(ports.present(repositoryFundedDarwinCompilerPlacementV1(root)))return;
 const command=provisionCommandLineV1(root);
 if(command.at(-2)!=="dependencies"||command.at(-1)!=="ensure")throw Error("Original repository setup launcher required");
 await ports.run(process.execPath,[...command.slice(0,-2),"tools","setup","all"],root,"compiler setup",0,{env:provisionEnvironmentV1(environment),signal,outputStyle:"stream",stdout:"stderr"});
 signal.throwIfAborted();
}
