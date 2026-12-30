/** 🔒 Guard IFC4 type-layer sources independently of app composition. */
import {createHash} from "node:crypto";
import {existsSync,readFileSync} from "node:fs";
import {relative,resolve} from "node:path";
import {typeLayerOwnerUpdates} from "./ifc4-type-layer-owner-overlay.ts";
import {typeLayerEdition,typeLayerWorker,typeLayerInspector,typeLayerPanel} from "./ifc4-type-layer-ui.ts";
import plan from "./ifc4-type-layer-plan.json";
const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype"),hash=(value:string|Uint8Array)=>createHash("sha256").update(value).digest("hex");
export {plan};
export function guardedTypeLayerNonAppUpdates(inspectorSource:string,panelSource:string){
 const updates=typeLayerOwnerUpdates();for(const [name,before,transform] of [["edition.ts",readFileSync(resolve(root,"edition.ts"),"utf8"),typeLayerEdition],["edition-worker.ts",readFileSync(resolve(root,"edition-worker.ts"),"utf8"),typeLayerWorker],["material-inspector.ts",inspectorSource,typeLayerInspector],["material-panel.ts",panelSource,typeLayerPanel]] as const)updates.set(resolve(root,name),transform(before));
 const result=new Map<string,string>();for(const pin of plan){if(pin.file.endsWith("/app.ts"))continue;const file=resolve(process.cwd(),pin.file),before=pin.file.endsWith("/material-inspector.ts")?hash(inspectorSource):pin.file.endsWith("/material-panel.ts")?hash(panelSource):existsSync(file)?hash(readFileSync(file)):null,after=updates.get(file);if(before!==pin.before||after===undefined||hash(after)!==pin.after||Buffer.byteLength(after)!==pin.bytes||relative(process.cwd(),file).replaceAll(String.fromCharCode(92),"/")!==pin.file)throw Error("type layer plan mismatch: "+pin.file);result.set(file,after)}return result;
}
