import {isAbsolute,resolve} from "node:path";
import {createNativeBuildCallerCapabilitiesV1} from "../../🏗️build/📥️caller/🟦️.ts";
import schema from "../../⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🧬️schema/🔣️.json" with {type:"json"};

/** 🪪️ Issues native authority for one declared direct setup dependency request. */
export function setupDependenciesCallerV1(root:string,argv:readonly string[],environment:NodeJS.ProcessEnv){
 if(!isAbsolute(root)||resolve(root)!==root||argv.length!==3||argv[0]!=="setup"||argv[1]!=="deps"||!schema.$defs.NativeDependencyKind.enum.some(kind=>kind===argv[2]))throw Error("Exact direct setup dependency request required");
 return createNativeBuildCallerCapabilitiesV1(root,["./🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🔧️setup/📜️script.ts",...argv],environment.SEMIO_BUILD_TOOL??"nx",environment);
}
