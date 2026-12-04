import {dirname,resolve} from "node:path";
import type {OwnedBuildPlugin} from "@semio-tech/ui-react/build-tooling";
import {STDIO_FORMAT_CLAIMS_PATH,stdioFormatClaimsTextV1} from "../📜️generate.ts";

/** 🧭️ Supplies authored stdio claims to the browser without a generated-file prerequisite. */
export function stdioFormatClaimsVitePluginV1(workspace:string):OwnedBuildPlugin {
 const source="./🤖️generated/stdio-format-claims.json",catalog=resolve(workspace,dirname(STDIO_FORMAT_CLAIMS_PATH),"../🟦️.ts").replaceAll("\\","/"),module="\0semio-stdio-format-claims.json";
 return {name:"semio-stdio-format-claims",enforce:"pre",resolveId(id,importer){if(id===source&&importer?.replaceAll("\\","/")===catalog)return module;},load(id){if(id===module)return stdioFormatClaimsTextV1(workspace);}};
}
