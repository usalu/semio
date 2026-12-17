import {isAbsolute,resolve} from "node:path";
import {createNativeBuildCallerCapabilitiesV1} from "../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️caller/🟦️.ts";

/** 🪪️ Issues native authority only for the exact direct retained guest command. */
export function retainedGuestCallerV1(root:string,argv:readonly string[],environment:NodeJS.ProcessEnv){
 if(!isAbsolute(root)||resolve(root)!==root||argv.length!==1||argv[0]!=="guest-retained-check")throw Error("Exact direct retained guest request required");
 return createNativeBuildCallerCapabilitiesV1(root,["./🌎️hub/🧩️compositions/🏙️bim/📦️packages/🦀️rust/📜️script.ts",...argv],environment.SEMIO_BUILD_TOOL??"nx",environment);
}
