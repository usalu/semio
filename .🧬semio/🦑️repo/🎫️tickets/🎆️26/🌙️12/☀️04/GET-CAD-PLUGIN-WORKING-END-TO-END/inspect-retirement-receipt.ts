import {readFileSync} from "node:fs";
import {resolve} from "node:path";
const root=resolve(import.meta.dir,"../../../../../../..");
const file=resolve(root,"🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧹️cleanup/🎛️command/🟦️.ts");
const source=readFileSync(file,"utf8");
const platform=readFileSync(resolve(root,"🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/🟦️.ts"),"utf8");const at=platform.indexOf("function withNativePlatformFundedRetirementChildV1");console.log(platform.slice(at,at+3800));
