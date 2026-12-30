/** 🔒 Guard the R315 custody and exact direct-occurrence material delta. */
import {createHash} from "node:crypto";
import {existsSync,readFileSync} from "node:fs";
import {relative,resolve} from "node:path";
import {layerUsageUpdates} from "./ifc4-layer-usage-ui.ts";
import plan from "./ifc4-layer-usage-plan.json";
const hash=(v:string|Uint8Array)=>createHash("sha256").update(v).digest("hex");
export {plan};
export function guardedLayerUsageUpdates(){
 const all=layerUsageUpdates(),result=new Map<string,string>();
 for(const pin of plan){const file=resolve(process.cwd(),pin.file),before=existsSync(file)?hash(readFileSync(file)):null,after=all.get(file);if(before!==pin.before||after===undefined||hash(after)!==pin.after||Buffer.byteLength(after)!==pin.bytes||relative(process.cwd(),file).replaceAll(String.fromCharCode(92),"/")!==pin.file)throw Error("occurrence material plan mismatch: "+pin.file);result.set(file,after)}return result;
}

export function guardedLayerUsageNonAppUpdates(){
 const all=layerUsageUpdates(false),result=new Map<string,string>();
 for(const pin of plan){if(pin.file.endsWith("/app.ts"))continue;const file=resolve(process.cwd(),pin.file),before=existsSync(file)?hash(readFileSync(file)):null,after=all.get(file);if(before!==pin.before||after===undefined||hash(after)!==pin.after||Buffer.byteLength(after)!==pin.bytes||relative(process.cwd(),file).replaceAll(String.fromCharCode(92),"/")!==pin.file)throw Error("layer usage non-app plan mismatch: "+pin.file);result.set(file,after)}return result;
}
