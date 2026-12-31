/** 🔒 Compose and guard the isolated IFC4 material-replacement delta. */
import {createHash} from "node:crypto";
import {existsSync,readFileSync} from "node:fs";
import {relative,resolve} from "node:path";
import {materialReplaceOwner,materialReplaceOccurrenceRead,materialReplaceProofSource,materialReplaceSourcePlanner} from "./ifc4-material-replace-owner-overlay.ts";
import {materialReplaceEdition,materialReplaceDraft,materialReplaceWorker} from "./ifc4-material-replace-transport-overlay.ts";
import {materialReplaceInspector,materialReplacePanel,materialReplaceApp} from "./ifc4-material-replace-ui-overlay.ts";
import plan from "./ifc4-material-replace-plan.json";
export {materialReplaceApp,plan};
const domain=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/4️⃣4/🪆️subsets/✳️any/🚪️io"),prototype=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype"),hash=(value:string|Uint8Array)=>createHash("sha256").update(value).digest("hex"),name=(file:string)=>relative(process.cwd(),file).replaceAll(String.fromCharCode(92),"/");
export function materialReplaceUpdates(base:ReadonlyMap<string,string>=new Map()){
 const next=new Map<string,string>(),read=(file:string)=>base.get(file)??readFileSync(file,"utf8");
 for(const [file,fn] of [[resolve(domain,"name-owner.ts"),materialReplaceOwner],[resolve(domain,"occurrence-material-proof.ts"),materialReplaceOccurrenceRead],[resolve(prototype,"edition.ts"),materialReplaceEdition],[resolve(prototype,"edition-worker.ts"),materialReplaceWorker],[resolve(prototype,"draft-replay.ts"),materialReplaceDraft],[resolve(prototype,"material-inspector.ts"),materialReplaceInspector],[resolve(prototype,"material-panel.ts"),materialReplacePanel],[resolve(prototype,"app.ts"),materialReplaceApp]] as const)next.set(file,fn(read(file)));
 next.set(resolve(domain,"material-replace-proof.ts"),materialReplaceProofSource());next.set(resolve(domain,"material-replace-source.ts"),materialReplaceSourcePlanner());return next;
}
export function guardedMaterialReplaceNonAppUpdates(base:ReadonlyMap<string,string>=new Map()){
 const candidates=materialReplaceUpdates(base),result=new Map<string,string>();for(const row of plan){if(row.file.endsWith("/app.ts"))continue;const path=resolve(row.file),before=base.has(path)?base.get(path)!:existsSync(path)?readFileSync(path,"utf8"):null,after=candidates.get(path);if((before===null?null:hash(before))!==row.before||after===undefined||hash(after)!==row.after||Buffer.byteLength(after)!==row.bytes||name(path)!==row.file)throw Error("material replace guard: "+row.file);result.set(path,after)}return result;
}
