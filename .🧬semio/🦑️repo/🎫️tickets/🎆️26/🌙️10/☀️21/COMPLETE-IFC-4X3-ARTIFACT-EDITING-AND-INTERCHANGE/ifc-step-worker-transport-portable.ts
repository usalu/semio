/** 🧵 Isolated STEP worker test composition without app wiring. */
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {dirname,join,relative} from "node:path";
import {app,geometry} from "./ifc-step-geometry-ownership-overlay.ts";
import {workerGeometrySource} from "./ifc-step-worker-geometry-overlay.ts";
import {editionSource,workerSource} from "./ifc-step-worker-transport-overlay.ts";
const root=dirname(app);export {app};
export const html=join(root,"index.html"),build=join(root,"build.ts"),scope="ifc-step-worker-transport";
export const hash=(value:string|Buffer)=>createHash("sha256").update(value).digest("hex");
const edition=join(root,"edition.ts"),worker=join(root,"edition-worker.ts");
export const updates=new Map([[geometry,workerGeometrySource(readFileSync(geometry,"utf8"))],[edition,editionSource(readFileSync(edition,"utf8"))],[worker,workerSource(readFileSync(worker,"utf8"))]]);
export const plan=[...updates].map(([file,result])=>({file:relative(process.cwd(),file),before:hash(readFileSync(file)),after:hash(result),bytes:Buffer.byteLength(result)}));
