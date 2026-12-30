/** 🎛️ Integrated IFC4.3 STEP worker preview candidate. */
import {readFileSync} from "node:fs";
import {relative} from "node:path";
import {app,html,build,hash,updates as transport} from "./ifc-step-worker-transport-portable.ts";
import {workerPreviewAppSource} from "./ifc-step-worker-preview-app-overlay.ts";
export {app,html,build,hash};
export const scope="ifc-standalone-ifc4x3-step-preview-worker";
export const updates=new Map(transport);
updates.set(app,workerPreviewAppSource(readFileSync(app,"utf8")));
export const plan=[...updates].map(([file,result])=>({file:relative(process.cwd(),file).replaceAll("\\","/"),before:hash(readFileSync(file)),after:hash(result),bytes:Buffer.byteLength(result)}));
