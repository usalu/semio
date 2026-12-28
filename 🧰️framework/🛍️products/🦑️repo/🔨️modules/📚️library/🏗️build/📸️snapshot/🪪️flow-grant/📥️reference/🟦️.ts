import {isAbsolute,resolve} from "node:path";
import {snapshotSiteSelectionV1} from "../../🪪️site-grant/🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
/** 🎟️ The authored environment key carrying a scoped Flow grant reference. */
export const SNAPSHOT_FLOW_GRANT_ENVIRONMENT_V1 = schema.definitions.policy.const.environment;
/** 📋️ Extracts only a Flow grant reference; the parent lease remains the authority. */
export function snapshotFlowCallerReferenceV1(root:string,origin:string|undefined,selection:readonly string[],mode:string,holder:string|undefined):Readonly<{version:1;holder:string;target:string;producer:string}>|undefined{
 const site=snapshotSiteSelectionV1(selection);if(!isAbsolute(root)||resolve(root)!==root||!origin||!isAbsolute(origin)||resolve(origin)!==origin||origin===root||mode!=="release"||!site||!holder||!/^[a-f0-9]{32}$/u.test(holder))return;
 return Object.freeze({version:1,holder,target:site.target,producer:schema.properties.producer.const});
}
